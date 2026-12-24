//! Guarda la conversación y dirige cada turno.

mod repositorio;
mod turno;

use contratos::avisos::Aviso;
use contratos::hilos::*;
use contratos::motores::{Ia, Motor};
use contratos::permisos::{Modo, Permisos, Respuesta};
use contratos::proyectos::{ErrorProyectos, Proyecto, Proyectos};
use nucleo::{Avisos, Base};
use repositorio::{Repositorio, ocupado};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

const CONTINUA: &str = "Continúa donde quedaste. Revisa primero qué quedó hecho.";

pub struct ModuloHilos(Arc<Interno>);

/// Por hilo con un turno en marcha, su señal de detenerse.
type Activos = HashMap<i64, Arc<AtomicBool>>;

struct Interno {
    repo: Repositorio,
    avisos: Avisos,
    proyectos: Arc<dyn Proyectos>,
    permisos: Arc<dyn Permisos>,
    motores: Vec<Arc<dyn Motor>>,
    activos: Mutex<Activos>,
    termino: Condvar,
    cerrado: AtomicBool,
}

impl ModuloHilos {
    pub fn abrir(
        base: Base,
        avisos: Avisos,
        proyectos: Arc<dyn Proyectos>,
        permisos: Arc<dyn Permisos>,
        motores: Vec<Arc<dyn Motor>>,
    ) -> Result<Self, ErrorHilos> {
        let interno = Interno {
            repo: Repositorio::nuevo(base)?,
            avisos,
            proyectos,
            permisos,
            motores,
            activos: Mutex::default(),
            termino: Condvar::new(),
            cerrado: AtomicBool::new(false),
        };
        // Lo que quedó a medias no se reenvía: podría repetir acciones.
        for hilo in interno.repo.a_medias()? {
            interno.interrumpir(hilo, Motivo::AppCerrada)?;
            let _ = interno.permisos.vencer(Some(hilo));
        }
        Ok(Self(Arc::new(interno)))
    }
}

impl Interno {
    fn activos(&self) -> MutexGuard<'_, Activos> {
        self.activos.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn publicar(&self, hilo: i64, eventos: Vec<Evento>, estado: Option<&Estado>) {
        for evento in eventos {
            self.avisos.publicar(Aviso::HiloEvento { hilo, evento });
        }
        if let Some(estado) = estado {
            self.avisos.publicar(Aviso::HiloEstado { hilo, estado: estado.clone() });
        }
    }

    fn guardar(
        &self,
        hilo: i64,
        turno: i64,
        contenidos: &[Contenido],
        estado: Option<Estado>,
    ) -> Result<(), ErrorHilos> {
        let eventos = self.repo.guardar(hilo, turno, contenidos, estado.as_ref())?;
        self.publicar(hilo, eventos, estado.as_ref());
        Ok(())
    }

    /// Interrumpe fuera de un turno en marcha; el evento va en el último que hubo.
    fn interrumpir(&self, hilo: i64, motivo: Motivo) -> Result<(), ErrorHilos> {
        let estado = Some(Estado::Interrumpido(motivo.clone()));
        let sin_respuesta = self.permisos.pendientes().unwrap_or_default().into_iter().filter(|s| s.hilo == hilo);
        let mut contenidos: Vec<Contenido> = sin_respuesta
            .map(|s| Contenido::PermisoResuelto { solicitud: s.id, respuesta: Respuesta::Vencida })
            .collect();
        contenidos.push(Contenido::Interrumpido(motivo));
        match self.repo.ultimo_turno(hilo)? {
            Some((turno, ..)) => self.guardar(hilo, turno, &contenidos, estado),
            None => self.guardar(hilo, 0, &[], estado),
        }
    }

    /// Sin turno en marcha, «trabajando» significa que no se pudo guardar el cierre.
    fn reparar(&self, activos: &Activos, hilo: i64) -> Result<Estado, ErrorHilos> {
        let estado = self.repo.hilo(hilo)?.estado;
        if activos.contains_key(&hilo) || !ocupado(&estado) {
            return Ok(estado);
        }
        let motivo = Motivo::Error("No se pudo guardar cómo terminó el turno".into());
        self.interrumpir(hilo, motivo.clone())?;
        Ok(Estado::Interrumpido(motivo))
    }

    fn proyecto(&self, id: i64) -> Result<Proyecto, ErrorHilos> {
        self.proyectos.obtener(id).map_err(|e| match e {
            ErrorProyectos::NoExiste => ErrorHilos::NoExiste,
            otro => ErrorHilos::Base(format!("{otro:?}")),
        })
    }

    /// El mensaje del último turno, si la IA no llegó a recibirlo.
    fn no_recibido(&self, hilo: i64, proyecto: &Proyecto) -> Result<Option<EnCola>, ErrorHilos> {
        let Some((_, mensaje, false)) = self.repo.ultimo_turno(hilo)? else { return Ok(None) };
        let (ia, _) = self.elegir(proyecto, mensaje.envio.modo)?;
        Ok((!self.repo.recibio(mensaje.id, ia)?).then_some(mensaje))
    }

    /// La IA que toca según las reglas de ahora, si ofrece ese modo.
    fn elegir(&self, proyecto: &Proyecto, modo: Modo) -> Result<(Ia, Arc<dyn Motor>), ErrorHilos> {
        let ia = *proyecto.reglas.ias.first().ok_or(ErrorHilos::IaNoPermitida)?;
        let motor = self.motores.iter().find(|m| m.ia() == ia && m.modos().contains(&modo));
        Ok((ia, motor.ok_or(ErrorHilos::ModoNoDisponible)?.clone()))
    }
}

impl Hilos for ModuloHilos {
    fn principal(&self, proyecto: i64) -> Result<Hilo, ErrorHilos> {
        self.0.proyecto(proyecto)?;
        self.0.repo.principal(proyecto)
    }

    fn enviar(&self, hilo: i64, envio: Envio) -> Result<EnCola, ErrorHilos> {
        let interno = &self.0;
        let proyecto = interno.repo.hilo(hilo)?.proyecto;
        if envio.texto.trim().is_empty() {
            return Err(ErrorHilos::TextoVacio);
        }
        let proyecto = interno.proyecto(proyecto)?;
        interno.elegir(&proyecto, envio.modo)?;
        let (id, al_guardar) = interno.repo.encolar(hilo, &envio)?;
        interno.avisos.publicar(Aviso::HiloCola { hilo });

        let mut activos = interno.activos();
        if !activos.contains_key(&hilo) && !interno.cerrado.load(Ordering::SeqCst) {
            // El mensaje ya está guardado: un fallo de aquí en adelante no se le devuelve a quien envió.
            let huerfano = interno.repo.hilo(hilo).is_ok_and(|h| ocupado(&h.estado));
            // Enviado mientras trabajaba y ese turno se interrumpió: la cola no avanza sola.
            if let Ok(estado) = interno.reparar(&activos, hilo)
                && (huerfano || !ocupado(&al_guardar))
            {
                // El que la IA no recibió sale antes, salvo que la persona lo haya detenido.
                let detenido = estado == Estado::Interrumpido(Motivo::Detenido);
                let anterior = if detenido { None } else { interno.no_recibido(hilo, &proyecto).ok().flatten() };
                interno.lanzar(&mut activos, hilo, anterior);
            }
        }
        Ok(EnCola { id, envio })
    }

    fn cola(&self, hilo: i64) -> Result<Vec<EnCola>, ErrorHilos> {
        self.0.repo.hilo(hilo)?;
        self.0.repo.cola(hilo)
    }

    fn retirar(&self, mensaje: i64) -> Result<(), ErrorHilos> {
        let hilo = self.0.repo.retirar(mensaje)?;
        self.0.avisos.publicar(Aviso::HiloCola { hilo });
        Ok(())
    }

    fn detener(&self, hilo: i64) -> Result<(), ErrorHilos> {
        let interno = &self.0;
        interno.repo.hilo(hilo)?;
        let activos = interno.activos();
        let Some(parar) = activos.get(&hilo).cloned() else {
            interno.reparar(&activos, hilo)?;
            return Err(ErrorHilos::SinTurno);
        };
        parar.store(true, Ordering::SeqCst);
        let _libre = interno
            .termino
            .wait_while(activos, |a| a.get(&hilo).is_some_and(|otro| Arc::ptr_eq(otro, &parar)))
            .unwrap_or_else(PoisonError::into_inner);
        Ok(())
    }

    fn continuar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        let interno = &self.0;
        let proyecto = interno.repo.hilo(hilo)?.proyecto;
        // Un turno que la IA acabó no se repite: solo queda sacar la cola.
        let pendiente = match interno.repo.ultimo_turno(hilo)?.filter(|(.., acabado)| !acabado) {
            Some((_, mut ultimo, _)) => {
                let (ia, _) = interno.elegir(&interno.proyecto(proyecto)?, ultimo.envio.modo)?;
                // Si la IA no lo recibió, va el mensaje original: pedirle que continúe lo perdería.
                if interno.repo.recibio(ultimo.id, ia)? {
                    ultimo.envio.texto = CONTINUA.into();
                }
                Some(ultimo)
            }
            None => None,
        };

        let mut activos = interno.activos();
        let estado = interno.reparar(&activos, hilo)?;
        if activos.contains_key(&hilo)
            || interno.cerrado.load(Ordering::SeqCst)
            || !matches!(estado, Estado::Interrumpido(_))
            || (pendiente.is_none() && interno.repo.cola(hilo)?.is_empty())
        {
            return Err(ErrorHilos::NadaQueContinuar);
        }
        interno.lanzar(&mut activos, hilo, pendiente);
        Ok(())
    }

    fn historia(&self, hilo: i64, antes_de: Option<i64>, cuantos: u32) -> Result<Vec<Evento>, ErrorHilos> {
        self.0.repo.hilo(hilo)?;
        self.0.repo.historia(hilo, antes_de, cuantos)
    }

    fn cerrar(&self) {
        let interno = &self.0;
        let activos = interno.activos();
        interno.cerrado.store(true, Ordering::SeqCst);
        activos.values().for_each(|parar| parar.store(true, Ordering::SeqCst));
        let _vacio = interno.termino.wait_while(activos, |a| !a.is_empty()).unwrap_or_else(PoisonError::into_inner);
    }
}
