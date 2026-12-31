//! El mismo trabajo dos veces en hilos ciegos, y la persona elige sin saber cuál es cuál. Ver los ADR 0024 y 0028.

mod repositorio;
mod tapado;

use contratos::aprendizaje::{Aprendizaje, Comparado};
use contratos::avisos::Aviso;
use contratos::comparaciones::*;
use contratos::git::{Cambio, Cambios, Detalle, Linea};
use contratos::hilos::*;
use contratos::permisos::Permisos;
use contratos::proyectos::{ErrorProyectos, Proyectos};
use nucleo::{Avisos, Base, ErrorBase, ahora, leer_ajustes, tapar};
use repositorio::{Fila, Guardada};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tapado::sin_nombres;

/// Caracteres. Lo mismo que cabe en una decisión.
const LARGO_REGLA: usize = 2000;

pub struct ModuloComparaciones {
    base: Base,
    avisos: Avisos,
    hilos: Arc<dyn Hilos>,
    permisos: Arc<dyn Permisos>,
    aprendizaje: Arc<dyn Aprendizaje>,
    proyectos: Arc<dyn Proyectos>,
    /// Abrir y elegir, de una en una. Lo que protege está en disco.
    turno: Mutex<()>,
}

fn de_base(error: ErrorBase) -> ErrorComparaciones {
    ErrorComparaciones::Base(error.to_string())
}

fn en_marcha(estado: &Estado) -> bool {
    !matches!(estado, Estado::Listo | Estado::Interrumpido(_))
}

impl ModuloComparaciones {
    pub fn abrir(
        base: Base,
        avisos: Avisos,
        hilos: Arc<dyn Hilos>,
        permisos: Arc<dyn Permisos>,
        aprendizaje: Arc<dyn Aprendizaje>,
        proyectos: Arc<dyn Proyectos>,
    ) -> Result<Self, ErrorComparaciones> {
        repositorio::migrar(&base).map_err(de_base)?;
        let modulo = Self { base, avisos, hilos, permisos, aprendizaje, proyectos, turno: Mutex::default() };
        modulo.recuperar()?;
        Ok(modulo)
    }

    /// Un hilo ciego sin comparación por resolver no se vería en ningún lado.
    fn recuperar(&self) -> Result<(), ErrorComparaciones> {
        let proyectos = self.proyectos.listar().map_err(|e| ErrorComparaciones::Base(format!("{e:?}")))?;
        for proyecto in proyectos {
            let filas = repositorio::de_proyecto(&self.base, proyecto.id).map_err(de_base)?;
            let abierta =
                |hilo: i64| filas.iter().any(|f| f.eleccion.is_none() && f.partes.iter().any(|p| p.hilo == Some(hilo)));
            for hilo in self.hilos.ciegos(proyecto.id).map_err(ErrorComparaciones::Hilo)? {
                if !abierta(hilo.id) {
                    let titulo = hilo.titulo.unwrap_or_default();
                    self.hilos.descubrir(hilo.id, &titulo).map_err(ErrorComparaciones::Hilo)?;
                }
            }
        }
        Ok(())
    }

    fn turno(&self) -> MutexGuard<'_, ()> {
        self.turno.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn fila(&self, id: i64) -> Result<Fila, ErrorComparaciones> {
        repositorio::una(&self.base, id).map_err(de_base)?.ok_or(ErrorComparaciones::NoExiste)
    }

    fn sin_elegir(&self, id: i64) -> Result<Fila, ErrorComparaciones> {
        let fila = self.fila(id)?;
        if fila.eleccion.is_some() { Err(ErrorComparaciones::YaElegida) } else { Ok(fila) }
    }

    /// Cómo está el hilo de cada parte. `None`: no se llegó a abrir. Con un mensaje por salir, todavía trabaja.
    fn estados(&self, fila: &Fila) -> Result<Vec<Option<(i64, Estado)>>, ErrorComparaciones> {
        let ciegos = self.hilos.ciegos(fila.proyecto).map_err(ErrorComparaciones::Hilo)?;
        let estado = |parte: &Guardada| {
            let Some(hilo) = parte.hilo.and_then(|id| ciegos.iter().find(|h| h.id == id)) else { return Ok(None) };
            let por_salir = hilo.estado == Estado::Listo && !self.hilos.cola(hilo.id)?.is_empty();
            Ok(Some((hilo.id, if por_salir { Estado::Trabajando } else { hilo.estado.clone() })))
        };
        fila.partes.iter().map(estado).collect::<Result<_, _>>().map_err(ErrorComparaciones::Hilo)
    }

    fn armar(&self, fila: Fila) -> Result<Comparacion, ErrorComparaciones> {
        let resuelta = fila.eleccion.is_some();
        let estados = if resuelta { vec![None; fila.partes.len()] } else { self.estados(&fila)? };
        let en_marcha = estados.iter().flatten().any(|(_, e)| en_marcha(e));
        let suyos: Vec<i64> = estados.iter().flatten().map(|(h, _)| *h).collect();
        let piden = self.permisos.pendientes().unwrap_or_default();
        let ver = !en_marcha;
        let partes = fila.partes.iter().zip(estados).filter(|_| ver);
        Ok(Comparacion {
            en_marcha,
            piden: piden.into_iter().filter(|s| suyos.contains(&s.hilo)).collect(),
            partes: partes.map(|(parte, estado)| self.parte(parte, estado.map(|(_, e)| e), resuelta)).collect(),
            id: fila.id,
            proyecto: fila.proyecto,
            titulo: fila.titulo,
            objetivo: fila.objetivo,
            creada: fila.creada,
            sin_guardar: fila.sin_guardar,
            eleccion: fila.eleccion,
            ensaya: fila.ensaya,
        })
    }

    fn parte(&self, parte: &Guardada, estado: Option<Estado>, resuelta: bool) -> Candidata {
        let limpio = |texto: String| if resuelta { texto } else { sin_nombres(&texto) };
        let falla = match estado {
            Some(Estado::Interrumpido(motivo)) => Some(match motivo {
                Motivo::SinCuota { .. } => Falla::SinCuota,
                Motivo::Detenido | Motivo::AppCerrada => Falla::Detenida,
                Motivo::SinSesion => Falla::Error("No pudo abrir su conversación anterior".into()),
                Motivo::Error(detalle) => Falla::Error(limpio(detalle)),
            }),
            None if parte.hilo.is_none() => Some(Falla::SinAbrir),
            _ => None,
        };
        let cambios = parte.hilo.and_then(|h| self.hilos.cambios(h, Periodo::TodoElHilo).ok());
        let cambios = cambios.map(|c| Cambios {
            archivos: c
                .archivos
                .into_iter()
                .map(|a| Cambio { ruta: limpio(a.ruta), antes: a.antes.map(limpio), ..a })
                .collect(),
            total: c.total,
        });
        Candidata {
            letra: parte.letra,
            falla,
            resumen: limpio(parte.hilo.and_then(|h| self.hilos.resumen(h).ok()).unwrap_or_default()),
            cambios,
            quien: resuelta.then(|| parte.quien.clone()),
            hilo: parte.hilo.filter(|_| resuelta),
            con_regla: parte.con_regla.filter(|_| resuelta),
        }
    }

    fn avisar(&self, proyecto: i64) {
        self.avisos.publicar(Aviso::Comparacion { proyecto });
    }
}

impl Comparaciones for ModuloComparaciones {
    fn comparar(&self, proyecto: i64, mut que: AComparar) -> Result<Comparacion, ErrorComparaciones> {
        if !leer_ajustes(&self.base).map_err(de_base)?.comparar {
            return Err(ErrorComparaciones::Apagado);
        }
        if let Some(ensayo) = &mut que.ensaya {
            ensayo.regla = ensayo.regla.trim().into();
            let larga = ensayo.regla.chars().count() > LARGO_REGLA;
            if ensayo.regla.is_empty() || larga || tapar(&ensayo.regla) != ensayo.regla {
                return Err(ErrorComparaciones::ReglaInvalida);
            }
        }
        let [una, otra] = &que.ias;
        if que.ensaya.is_none() && (una.ia, &una.modelo) == (otra.ia, &otra.modelo) {
            return Err(ErrorComparaciones::Iguales);
        }
        let reglas = self.proyectos.obtener(proyecto).map_err(|e| match e {
            ErrorProyectos::NoExiste => ErrorComparaciones::NoExiste,
            otro => ErrorComparaciones::Base(format!("{otro:?}")),
        })?;
        if !que.ias.iter().all(|q| reglas.reglas.ias.contains(&q.ia)) {
            return Err(ErrorComparaciones::Hilo(ErrorHilos::IaNoPermitida));
        }
        let _turno = self.turno();
        let id = repositorio::crear(&self.base, proyecto, &que).map_err(de_base)?;
        for (n, parte) in self.fila(id)?.partes.into_iter().enumerate() {
            let envio = Envio {
                texto: que.objetivo.clone(),
                ia: Some(parte.quien.ia),
                modelo: parte.quien.modelo,
                esfuerzo: parte.quien.esfuerzo,
                modo: que.modo,
                tarea: Some(que.tarea),
                nivel: None,
                imagenes: Vec::new(),
                formato: None,
                revisor: None,
            };
            let nuevo = Nuevo {
                titulo: que.titulo.clone(),
                repositorio: que.repositorio.clone(),
                envio,
                agente: None,
                ciego: true,
                ensaya: que.ensaya.as_ref().filter(|_| parte.con_regla == Some(true)).map(|e| e.regla.clone()),
                despues_de: Vec::new(),
                pull: None,
                desde: None,
            };
            match self.hilos.abrir(proyecto, nuevo) {
                Ok(abierto) => {
                    repositorio::abierto(&self.base, id, parte.letra, abierto.hilo.id, abierto.sin_guardar)
                        .map_err(de_base)?;
                }
                Err(error) if n == 0 => {
                    repositorio::olvidar(&self.base, id).map_err(de_base)?;
                    return Err(ErrorComparaciones::Hilo(error));
                }
                // La otra ya trabaja: se ve que a esta no se le pudo pedir.
                Err(_) => {}
            }
        }
        self.avisar(proyecto);
        self.una(id)
    }

    fn abiertas(&self, proyecto: i64) -> Result<Vec<Comparacion>, ErrorComparaciones> {
        let filas = repositorio::de_proyecto(&self.base, proyecto).map_err(de_base)?;
        filas.into_iter().filter(|f| f.eleccion.is_none()).map(|f| self.armar(f)).collect()
    }

    fn una(&self, id: i64) -> Result<Comparacion, ErrorComparaciones> {
        self.armar(self.fila(id)?)
    }

    fn detalle(&self, id: i64, letra: Letra, archivo: u32) -> Result<Detalle, ErrorComparaciones> {
        let fila = self.fila(id)?;
        if fila.eleccion.is_none() && self.estados(&fila)?.iter().flatten().any(|(_, e)| en_marcha(e)) {
            return Err(ErrorComparaciones::EnMarcha);
        }
        let hilo = fila.partes.iter().find(|p| p.letra == letra).and_then(|p| p.hilo);
        let hilo = hilo.ok_or(ErrorComparaciones::NoExiste)?;
        let cambios = self.hilos.cambios(hilo, Periodo::TodoElHilo).map_err(ErrorComparaciones::Hilo)?;
        let cual = cambios.archivos.get(archivo as usize).ok_or(ErrorComparaciones::NoExiste)?;
        let detalle = self.hilos.detalle(hilo, Periodo::TodoElHilo, &cual.ruta, cual.antes.as_deref());
        let detalle = detalle.map_err(ErrorComparaciones::Hilo)?;
        if fila.eleccion.is_some() {
            return Ok(detalle);
        }
        let limpia = |linea: Linea| Linea { texto: sin_nombres(&linea.texto), ..linea };
        Ok(match detalle {
            Detalle::Texto(trozos) => {
                Detalle::Texto(trozos.into_iter().map(|t| t.into_iter().map(limpia).collect()).collect())
            }
            Detalle::Enlace(a_donde) => Detalle::Enlace(sin_nombres(&a_donde)),
            otro => otro,
        })
    }

    fn detener(&self, id: i64) -> Result<(), ErrorComparaciones> {
        for (hilo, estado) in self.estados(&self.sin_elegir(id)?)?.into_iter().flatten() {
            if en_marcha(&estado) {
                match self.hilos.detener(hilo) {
                    // Acabó mientras tanto.
                    Ok(()) | Err(ErrorHilos::SinTurno) => {}
                    Err(error) => return Err(ErrorComparaciones::Hilo(error)),
                }
            }
        }
        Ok(())
    }

    fn seguir(&self, id: i64) -> Result<(), ErrorComparaciones> {
        for (hilo, estado) in self.estados(&self.sin_elegir(id)?)?.into_iter().flatten() {
            if matches!(estado, Estado::Interrumpido(_)) {
                self.hilos.continuar(hilo, None).map_err(ErrorComparaciones::Hilo)?;
            }
        }
        Ok(())
    }

    fn elegir(&self, id: i64, eleccion: Quedo) -> Result<Comparacion, ErrorComparaciones> {
        let _turno = self.turno();
        let fila = self.sin_elegir(id)?;
        let estados = self.estados(&fila)?;
        if estados.iter().flatten().any(|(_, e)| en_marcha(e)) {
            return Err(ErrorComparaciones::EnMarcha);
        }
        let se_queda = |letra: Letra| match eleccion {
            Quedo::Una(elegida) => elegida == letra,
            Quedo::Ninguna => false,
            Quedo::LasDos => true,
        };
        if fila.partes.iter().any(|p| eleccion == Quedo::Una(p.letra) && p.hilo.is_none()) {
            return Err(ErrorComparaciones::NoExiste);
        }
        // Primero lo que puede fallar. Repetirlo después de un corte da lo mismo.
        for parte in &fila.partes {
            let Some(hilo) = parte.hilo else { continue };
            let movida = if se_queda(parte.letra) { self.hilos.restaurar(hilo) } else { self.hilos.borrar(hilo) };
            match movida {
                Ok(()) | Err(ErrorHilos::EnPapelera) => {}
                Err(error) => return Err(ErrorComparaciones::Hilo(error)),
            }
        }
        repositorio::elegir(&self.base, id, eleccion).map_err(de_base)?;
        for parte in &fila.partes {
            let Some(hilo) = parte.hilo else { continue };
            let titulo = match eleccion {
                Quedo::Una(elegida) if elegida == parte.letra => fila.titulo.clone(),
                _ => format!("{} ({:?})", fila.titulo, parte.letra),
            };
            // La persona acaba de verlo aquí.
            let _ = self.hilos.visto(hilo);
            self.hilos.descubrir(hilo, &titulo).map_err(ErrorComparaciones::Hilo)?;
        }
        let terminaron = estados.iter().all(|e| matches!(e, Some((_, Estado::Listo))));
        if let (Quedo::Una(letra), true, [a, b]) = (eleccion, terminaron, &fila.partes[..]) {
            let (elegida, otra) = if a.letra == letra { (a, b) } else { (b, a) };
            if elegida.quien.ia != otra.quien.ia {
                // Aprender es aparte: si falla, la elección ya quedó.
                let _ = self.aprendizaje.comparar(&Comparado {
                    comparacion: id,
                    proyecto: fila.proyecto,
                    elegida: elegida.quien.ia,
                    otra: otra.quien.ia,
                    cuando: ahora(),
                });
            }
        }
        self.avisar(fila.proyecto);
        self.una(id)
    }
}
