//! Guarda la conversación y dirige cada turno.

mod espacio;
mod lugares;
mod medir;
mod paquete;
mod repositorio;
mod resultados;
mod turno;
mod vida;

use contratos::avisos::Aviso;
use contratos::consumo::Consumos;
use contratos::contexto::Contexto;
use contratos::cuotas::Cuotas;
use contratos::git::Git;
use contratos::hilos::*;
use contratos::motores::{Ia, Motor};
use contratos::permisos::{Modo, Permisos, Respuesta};
use contratos::proyectos::{ErrorProyectos, Proyecto, Proyectos};
use contratos::reparto::{Caso, Eleccion, Reparto};
use lugares::Lugares;
use nucleo::{Avisos, Base};
use repositorio::{Repositorio, en_marcha, espera_sola, estado_tapado, sin_carpeta};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use turno::Salida;

/// Lo que `hilos` pide a los demás módulos.
#[derive(Clone)]
pub struct Servicios {
    pub proyectos: Arc<dyn Proyectos>,
    pub permisos: Arc<dyn Permisos>,
    pub cuotas: Arc<dyn Cuotas>,
    pub reparto: Arc<dyn Reparto>,
    pub contexto: Arc<dyn Contexto>,
    pub git: Arc<dyn Git>,
    pub consumo: Arc<dyn Consumos>,
    pub motores: Vec<Arc<dyn Motor>>,
    /// Donde nacen las copias de los hilos. Ruta real, sin enlaces.
    pub copias: PathBuf,
}

/// Donde quedan las carpetas de los hilos borrados.
pub fn papelera(copias: &Path) -> PathBuf {
    copias.join(".papelera")
}

pub struct ModuloHilos(Arc<Interno>);

/// Por hilo con un turno en marcha, su señal de detenerse.
type Activos = HashMap<i64, Arc<AtomicBool>>;

struct Interno {
    repo: Repositorio,
    avisos: Avisos,
    servicios: Servicios,
    activos: Mutex<Activos>,
    termino: Condvar,
    cerrado: AtomicBool,
    /// Una sola carpeta de hilo cambia de lugar a la vez.
    mudanza: Mutex<()>,
    lugares: Mutex<Lugares>,
}

impl ModuloHilos {
    pub fn abrir(base: Base, avisos: Avisos, servicios: Servicios) -> Result<Self, ErrorHilos> {
        let interno = Arc::new(Interno {
            repo: Repositorio::nuevo(base)?,
            avisos,
            servicios,
            activos: Mutex::default(),
            termino: Condvar::new(),
            cerrado: AtomicBool::new(false),
            mudanza: Mutex::default(),
            lugares: Mutex::default(),
        });
        let a_medias = interno.repo.a_medias()?;
        for (hilo, estado) in &a_medias {
            // Lo que quedó a medias no se reenvía: podría repetir acciones.
            if !espera_sola(estado) {
                interno.interrumpir(*hilo, Motivo::AppCerrada)?;
                let _ = interno.servicios.permisos.vencer(Some(*hilo));
            }
        }
        interno.medir_pendientes();
        let mut esperan = Vec::new();
        for (hilo, estado) in a_medias.into_iter().filter(|(_, e)| espera_sola(e)) {
            esperan.push((interno.repo.espera(hilo)?, hilo, estado));
        }
        // El número del mensaje dice quién llegó primero.
        esperan.sort_by_key(|(salida, ..)| salida.as_ref().map(|s| s.mensaje));
        interno.formar(esperan.iter().filter(|(_, _, e)| *e == Estado::EsperaLugar).map(|(_, hilo, _)| *hilo));
        for (salida, hilo, _) in esperan {
            interno.lanzar(&mut interno.activos(), hilo, salida);
        }
        Ok(Self(interno))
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
            self.avisos.publicar(Aviso::HiloEstado { hilo, estado: estado_tapado(estado) });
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
        let sin_respuesta =
            self.servicios.permisos.pendientes().unwrap_or_default().into_iter().filter(|s| s.hilo == hilo);
        let mut contenidos: Vec<Contenido> = sin_respuesta
            .map(|s| Contenido::PermisoResuelto { solicitud: s.id, respuesta: Respuesta::Vencida })
            .collect();
        match self.repo.ultimo_turno(hilo)? {
            Some((turno, ..)) => {
                contenidos.extend(self.creados_sin_anotar(hilo, turno).map(Contenido::Creados));
                contenidos.push(Contenido::Interrumpido(motivo));
                self.guardar(hilo, turno, &contenidos, estado)
            }
            None => self.guardar(hilo, 0, &[], estado),
        }
    }

    /// Sin turno en marcha, «trabajando» significa que no se pudo guardar el cierre.
    fn reparar(&self, activos: &Activos, hilo: i64) -> Result<Estado, ErrorHilos> {
        let estado = self.repo.hilo(hilo)?.estado;
        if activos.contains_key(&hilo) || !en_marcha(&estado) {
            return Ok(estado);
        }
        let motivo = Motivo::Error("No se pudo guardar cómo terminó el turno".into());
        self.interrumpir(hilo, motivo.clone())?;
        Ok(Estado::Interrumpido(motivo))
    }

    fn proyecto(&self, id: i64) -> Result<Proyecto, ErrorHilos> {
        self.servicios.proyectos.obtener(id).map_err(|e| match e {
            ErrorProyectos::NoExiste => ErrorHilos::NoExiste,
            otro => ErrorHilos::Base(format!("{otro:?}")),
        })
    }

    /// Dónde trabaja el hilo. Se comprueba cada vez: cambiada por un enlace, la IA trabajaría donde nadie aprobó.
    fn carpeta(&self, hilo: &Hilo, proyecto: &Proyecto) -> Result<PathBuf, Motivo> {
        let real = |c: &Path| c.canonicalize().is_ok_and(|r| r == c);
        if !real(&proyecto.carpeta) {
            let carpeta = proyecto.carpeta.display();
            return Err(Motivo::Error(format!("La carpeta {carpeta} ya no está ahí o ahora es un enlace a otra")));
        }
        let Some(copia) = &hilo.copia else { return Ok(proyecto.carpeta.clone()) };
        self.copia_valida(proyecto, copia).map_err(Motivo::Error)?;
        Ok(copia.clone())
    }

    fn copia_valida(&self, proyecto: &Proyecto, copia: &Path) -> Result<(), String> {
        // Trabajar ahí se saltaría la lista de IAs del otro proyecto.
        let otros = self.servicios.proyectos.listar().map_err(|e| format!("{e:?}"))?;
        if let Some(otro) = otros.iter().find(|p| p.id != proyecto.id && copia.starts_with(&p.carpeta)) {
            return Err(format!("Esa copia está dentro del proyecto «{}»", otro.nombre));
        }
        if !self.servicios.git.reconoce(&proyecto.carpeta, copia) {
            return Err(format!("La carpeta {} ya no es una copia de este proyecto", copia.display()));
        }
        Ok(())
    }

    /// El mensaje del último turno, si ninguna IA llegó a recibirlo.
    fn no_recibido(&self, hilo: i64) -> Result<Option<Salida>, ErrorHilos> {
        let Some((_, mensaje, false)) = self.repo.ultimo_turno(hilo)? else { return Ok(None) };
        Ok((!self.repo.recibido(mensaje.id, None)?).then(|| Salida::nueva(mensaje.id)))
    }

    /// Las que ofrecen ese modo aquí.
    fn disponibles(&self, modo: Modo) -> Vec<Ia> {
        self.servicios.motores.iter().filter(|m| m.modos().contains(&modo)).map(|m| m.ia()).collect()
    }

    /// Antes de aceptar un mensaje: que alguna IA permitida lo pueda atender.
    fn comprobar(&self, proyecto: &Proyecto, modo: Modo, pedida: Option<Ia>) -> Result<(), ErrorHilos> {
        let permitidas = &proyecto.reglas.ias;
        if permitidas.is_empty() || pedida.is_some_and(|ia| !permitidas.contains(&ia)) {
            return Err(ErrorHilos::IaNoPermitida);
        }
        // Se enciende en Ajustes, con aviso: un mensaje no puede traerlo por su cuenta.
        if modo == Modo::SinFreno && proyecto.reglas.modo != Modo::SinFreno {
            return Err(ErrorHilos::ModoNoDisponible);
        }
        let disponibles = self.disponibles(modo);
        let sirve = |ia: &Ia| disponibles.contains(ia) && pedida.is_none_or(|p| p == *ia);
        if permitidas.iter().any(sirve) { Ok(()) } else { Err(ErrorHilos::ModoNoDisponible) }
    }

    /// El mensaje, con las reglas de ahora. `None`: lo retiraron de la cola.
    fn cargar(&self, hilo: i64, salida: &Salida) -> Result<Option<(Hilo, Proyecto, Envio)>, ErrorHilos> {
        let hilo = self.repo.hilo(hilo)?;
        let proyecto = self.proyecto(hilo.proyecto)?;
        let Some(mut envio) = self.repo.envio(salida.mensaje, salida.en_cola)? else { return Ok(None) };
        // Lo apagaron con el mensaje en cola.
        if envio.modo == Modo::SinFreno && proyecto.reglas.modo != Modo::SinFreno {
            envio.modo = proyecto.reglas.modo;
        }
        // Sale sin la persona delante: vale lo más estricto entre lo que pidió y lo que dice hoy el proyecto.
        if salida.sola || salida.tarde || espera_sola(&hilo.estado) {
            let orden = [Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno];
            let (pedido, de_hoy) = (envio.modo, proyecto.reglas.modo);
            envio.modo = orden.into_iter().find(|m| *m == pedido || *m == de_hoy).unwrap_or(pedido);
        }
        Ok(Some((hilo, proyecto, envio)))
    }

    /// Las cuotas se leen aquí, cada vez.
    fn elegir(&self, hilo: i64, proyecto: &Proyecto, envio: &Envio, salida: &Salida) -> Result<Eleccion, ErrorHilos> {
        let actual = self.repo.ultima_ia(hilo)?;
        let pedida = if salida.sola {
            None
        } else if self.repo.recibido(salida.mensaje, None)? {
            actual
        } else {
            envio.ia
        };
        let permitidas = proyecto.reglas.ias.clone();
        let agotadas = permitidas
            .iter()
            .filter(|ia| salida.forzada != Some(**ia))
            .filter_map(|ia| Some((*ia, self.servicios.cuotas.agotada(*ia).ok()??)))
            .collect();
        Ok(self.servicios.reparto.elegir(&Caso {
            permitidas,
            disponibles: self.disponibles(envio.modo),
            agotadas,
            intentadas: salida.intentadas.clone(),
            actual,
            pedida: salida.forzada.or(pedida),
            relevo: proyecto.reglas.relevo,
        }))
    }
}

impl Hilos for ModuloHilos {
    fn principal(&self, proyecto: i64) -> Result<Hilo, ErrorHilos> {
        self.0.proyecto(proyecto)?;
        self.0.repo.abrir_hilo(proyecto, "")
    }

    fn de_copia(&self, proyecto: i64, copia: &Path) -> Result<Hilo, ErrorHilos> {
        let proyecto = self.0.proyecto(proyecto)?;
        if copia.starts_with(papelera(&self.0.servicios.copias)) {
            return Err(ErrorHilos::EnPapelera);
        }
        self.0.copia_valida(&proyecto, copia).map_err(ErrorHilos::CopiaInvalida)?;
        let ilegible = || ErrorHilos::CopiaInvalida("El nombre de esa carpeta no se puede guardar".into());
        let hilo = self.0.repo.abrir_hilo(proyecto.id, copia.to_str().ok_or_else(ilegible)?)?;
        match hilo.situacion {
            // Hay otra carpeta donde estaba la suya.
            Situacion::EnPapelera => Err(ErrorHilos::EnPapelera),
            Situacion::Vaciado => self.0.situar(hilo.id, Situacion::Abierto),
            _ => Ok(hilo),
        }
    }

    fn abrir(&self, proyecto: i64, nuevo: Nuevo) -> Result<Abierto, ErrorHilos> {
        let (hilo, creada) = self.0.crear(proyecto, &nuevo)?;
        self.enviar(hilo, nuevo.envio)?;
        let hilo = self.0.repo.hilo(hilo)?;
        Ok(Abierto { hilo, sin_guardar: creada.sin_guardar, con_lfs: creada.con_lfs })
    }

    fn terminar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.terminar(hilo)
    }

    fn archivar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.archivar(hilo)
    }

    fn borrar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.borrar(hilo)
    }

    fn restaurar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.restaurar(hilo)
    }

    fn vaciar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.vaciar(hilo)
    }

    fn todos(&self, proyecto: i64) -> Result<Vec<Hilo>, ErrorHilos> {
        self.0.repo.todos(proyecto)
    }

    fn enviar(&self, hilo: i64, envio: Envio) -> Result<EnCola, ErrorHilos> {
        let interno = &self.0;
        let proyecto = interno.repo.hilo(hilo)?.proyecto;
        if envio.texto.trim().is_empty() {
            return Err(ErrorHilos::TextoVacio);
        }
        let proyecto = interno.proyecto(proyecto)?;
        interno.comprobar(&proyecto, envio.modo, envio.ia)?;
        // La eligió viéndola agotada: se intenta de todos modos.
        let insiste = envio.ia.is_some_and(|ia| matches!(interno.servicios.cuotas.agotada(ia), Ok(Some(_))));
        let (id, al_guardar) = interno.repo.encolar(hilo, &envio, insiste)?;
        if al_guardar.situacion != Situacion::Abierto {
            interno.avisos.publicar(Aviso::Hilo(interno.repo.hilo(hilo)?));
        }
        interno.avisos.publicar(Aviso::HiloCola { hilo });

        let mut activos = interno.activos();
        if !activos.contains_key(&hilo) && !interno.cerrado.load(Ordering::SeqCst) {
            // El mensaje ya está guardado: un fallo de aquí en adelante no se le devuelve a quien envió.
            let ahora = interno.repo.hilo(hilo);
            let huerfano = ahora.as_ref().is_ok_and(|h| en_marcha(&h.estado));
            // Lo borraron entretanto: el mensaje espera en la cola.
            let se_fue = ahora.is_ok_and(|h| sin_carpeta(h.situacion));
            // Enviado mientras trabajaba y ese turno se interrumpió: la cola no avanza sola.
            if let Ok(estado) = interno.reparar(&activos, hilo)
                && !se_fue
                && (huerfano || !en_marcha(&al_guardar.estado))
            {
                // El que ninguna IA recibió sale antes, salvo que la persona lo haya detenido.
                let detenido = estado == Estado::Interrumpido(Motivo::Detenido);
                let anterior = if detenido { None } else { interno.no_recibido(hilo).ok().flatten() };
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

    fn continuar(&self, hilo: i64, ia: Option<Ia>) -> Result<(), ErrorHilos> {
        let interno = &self.0;
        let proyecto = interno.repo.hilo(hilo)?.proyecto;
        // Un turno que la IA acabó no se repite: solo queda sacar la cola.
        let pendiente = match interno.repo.espera(hilo)? {
            Some(salida) if interno.repo.envio(salida.mensaje, salida.en_cola)?.is_some() => Some(salida),
            _ => match interno.repo.ultimo_turno(hilo)? {
                Some((_, mensaje, false)) => Some(Salida::nueva(mensaje.id)),
                _ => interno.repo.siguiente(hilo)?,
            },
        };
        let pendiente =
            pendiente.map(|s| Salida { forzada: ia.or(s.forzada), en_cola: s.en_cola, ..Salida::nueva(s.mensaje) });
        if let Some(salida) = &pendiente
            && let Some(envio) = interno.repo.envio(salida.mensaje, salida.en_cola)?
        {
            interno.comprobar(&interno.proyecto(proyecto)?, envio.modo, ia)?;
        }

        let mut activos = interno.activos();
        let situacion = interno.repo.hilo(hilo)?.situacion;
        if sin_carpeta(situacion) {
            return Err(ErrorHilos::EnPapelera);
        }
        let estado = interno.reparar(&activos, hilo)?;
        if activos.contains_key(&hilo)
            || interno.cerrado.load(Ordering::SeqCst)
            || !matches!(estado, Estado::Interrumpido(_))
            || pendiente.is_none()
        {
            return Err(ErrorHilos::NadaQueContinuar);
        }
        if situacion != Situacion::Abierto {
            interno.situar(hilo, Situacion::Abierto)?;
        }
        interno.lanzar(&mut activos, hilo, pendiente);
        Ok(())
    }

    fn historia(&self, hilo: i64, antes_de: Option<i64>, cuantos: u32) -> Result<Vec<Evento>, ErrorHilos> {
        self.0.repo.hilo(hilo)?;
        self.0.repo.historia(hilo, antes_de, cuantos)
    }

    fn entorno(&self, hilo: i64) -> Result<Entorno, ErrorHilos> {
        self.0.entorno(hilo)
    }

    fn resultados(&self, proyecto: i64) -> Result<Vec<Resultado>, ErrorHilos> {
        self.0.resultados(proyecto)
    }

    fn desglose(&self, hilo: i64, ia: Ia) -> Result<Option<Desglose>, ErrorHilos> {
        self.0.repo.hilo(hilo)?;
        self.0.desglose(hilo, ia)
    }

    fn liberar(&self, hilo: i64, ia: Ia) -> Result<(), ErrorHilos> {
        let interno = &self.0;
        interno.repo.hilo(hilo)?;
        // Con el candado puesto ningún turno empieza mientras se suelta su sesión.
        let activos = interno.activos();
        if activos.contains_key(&hilo) {
            return Err(ErrorHilos::Ocupado);
        }
        let evento = interno.repo.soltar_sesion(hilo, ia)?.ok_or(ErrorHilos::NadaQueLiberar)?;
        interno.publicar(hilo, vec![evento], None);
        Ok(())
    }

    fn cerrar(&self) {
        let interno = &self.0;
        let activos = interno.activos();
        interno.cerrado.store(true, Ordering::SeqCst);
        activos.values().for_each(|parar| parar.store(true, Ordering::SeqCst));
        let _vacio = interno.termino.wait_while(activos, |a| !a.is_empty()).unwrap_or_else(PoisonError::into_inner);
    }
}
