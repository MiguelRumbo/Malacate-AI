//! El ciclo de un turno: un hilo del sistema por cada hilo de conversación con trabajo.

use crate::{Activos, Interno};
use contratos::avisos::Aviso;
use contratos::hilos::*;
use contratos::motores::*;
use contratos::permisos::{Respuesta, Veredicto};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

const PASO: Duration = Duration::from_millis(100);
const CADA_CUANTO_SE_GUARDA: Duration = Duration::from_millis(500);
const PARA_CERRAR: Duration = Duration::from_secs(10);
/// Una IA en bucle llenaría el disco y congelaría la ventana.
const TEXTO_MAXIMO: usize = 64 * 1024;

/// Cómo terminó un turno: `motivo` es `None` si la IA acabó.
struct Cierre {
    turno: Option<i64>,
    motivo: Option<Motivo>,
    /// Peticiones que nadie llegó a contestar.
    pendientes: Vec<Pendiente>,
}

struct Pendiente {
    solicitud: i64,
    /// Id con que la pidió la IA.
    peticion: String,
    motivo: String,
}

/// Lo que ya se guardó y todavía no recibe la IA.
struct Listo {
    turno: i64,
    ia: Ia,
    motor: Arc<dyn Motor>,
    pedido: Pedido,
}

struct Curso<'a> {
    hilo: i64,
    turno: i64,
    texto: String,
    desde: Instant,
    pendientes: &'a mut Vec<Pendiente>,
}

fn fallo(error: ErrorHilos) -> Motivo {
    Motivo::Error(match error {
        ErrorHilos::Base(causa) => format!("No se pudo guardar: {causa}"),
        ErrorHilos::IaNoPermitida => "El proyecto no permite ninguna IA".into(),
        ErrorHilos::ModoNoDisponible => "La IA del proyecto no ofrece ese modo".into(),
        otro => format!("{otro:?}"),
    })
}

fn motivo_motor(error: ErrorMotor) -> Motivo {
    match error {
        ErrorMotor::SinSesion => Motivo::SinSesion,
        otro => Motivo::Error(otro.to_string()),
    }
}

const OLVIDO: &str = "\n\nLa IA no pudo abrir su conversación anterior dos veces seguidas. Si continúas, empezará sin recordarla; \
                      aquí sigue guardada completa.";

fn recortar(mut texto: String) -> String {
    if texto.len() > TEXTO_MAXIMO {
        let sobra = texto.len() - TEXTO_MAXIMO;
        texto.truncate(texto.floor_char_boundary(TEXTO_MAXIMO));
        texto.push_str(&format!("\n\n[Malacate recortó {} KB]", sobra.div_ceil(1024)));
    }
    texto
}

fn negar(motivo: &str) -> Decision {
    Decision::Negar { motivo: format!("No autorizado: {motivo}. No busques otra forma de hacerlo.") }
}

fn responder(sesion: &mut dyn Sesion, peticion: &str, decision: Decision) -> Result<(), Motivo> {
    match sesion.responder(peticion, decision) {
        Ok(()) | Err(ErrorMotor::PermisoVencido) => Ok(()),
        Err(error) => Err(motivo_motor(error)),
    }
}

impl Interno {
    pub(crate) fn lanzar(self: &Arc<Self>, activos: &mut Activos, hilo: i64, primero: Option<EnCola>) {
        let parar = Arc::new(AtomicBool::new(false));
        activos.insert(hilo, parar.clone());
        let interno = self.clone();
        thread::spawn(move || {
            if catch_unwind(AssertUnwindSafe(|| interno.atender(hilo, &parar, primero))).is_err() {
                let mut activos = interno.activos();
                let _ = interno.interrumpir(hilo, Motivo::Error("El turno falló por dentro".into()));
                activos.remove(&hilo);
                interno.termino.notify_all();
                drop(activos);
                let _ = interno.permisos.vencer(Some(hilo));
            }
        });
    }

    /// Lleva `primero` y luego la cola, hasta vaciarla o interrumpirse.
    fn atender(&self, hilo: i64, parar: &AtomicBool, mut primero: Option<EnCola>) {
        let detenido = || parar.load(Ordering::SeqCst) || self.cerrado.load(Ordering::SeqCst);
        loop {
            {
                let mut activos = self.activos();
                let hay = primero.is_some() || self.repo.cola(hilo).is_ok_and(|c| !c.is_empty());
                if hay && detenido() {
                    let _ = self.interrumpir(hilo, self.por_que_para());
                }
                if !hay || detenido() {
                    activos.remove(&hilo);
                    self.termino.notify_all();
                    return;
                }
            }
            let Some(cierre) = self.un_turno(hilo, parar, primero.take()) else { continue };
            let _ = self.permisos.vencer(Some(hilo));
            // El cierre se guarda con el candado puesto: `enviar` lo ve entero o no lo ve.
            let mut activos = self.activos();
            if !self.cerrar_turno(hilo, cierre) {
                activos.remove(&hilo);
                self.termino.notify_all();
                return;
            }
        }
    }

    /// `true` si la cola puede seguir.
    fn cerrar_turno(&self, hilo: i64, cierre: Cierre) -> bool {
        let Some(turno) = cierre.turno else {
            if let Some(motivo) = cierre.motivo {
                let _ = self.interrumpir(hilo, motivo);
            }
            return false;
        };
        let mut contenidos: Vec<Contenido> = cierre
            .pendientes
            .iter()
            .map(|p| Contenido::PermisoResuelto { solicitud: p.solicitud, respuesta: Respuesta::Vencida })
            .collect();
        let (ultimo, estado, sigue) = match cierre.motivo {
            None => (Contenido::Fin, Estado::Listo, true),
            Some(motivo) => (Contenido::Interrumpido(motivo.clone()), Estado::Interrumpido(motivo), false),
        };
        contenidos.push(ultimo);
        match self.guardar(hilo, turno, &contenidos, Some(estado)) {
            Ok(()) => sigue,
            Err(error) => {
                let _ = self.interrumpir(hilo, fallo(error));
                false
            }
        }
    }

    fn por_que_para(&self) -> Motivo {
        if self.cerrado.load(Ordering::SeqCst) { Motivo::AppCerrada } else { Motivo::Detenido }
    }

    /// `None` si el mensaje se retiró antes de salir.
    fn un_turno(&self, hilo: i64, parar: &AtomicBool, primero: Option<EnCola>) -> Option<Cierre> {
        let mut pendientes = Vec::new();
        let listo = match self.preparar(hilo, primero) {
            Ok(listo) => listo?,
            Err(motivo) => return Some(Cierre { turno: None, motivo: Some(motivo), pendientes }),
        };
        let turno = listo.turno;
        let motivo = self.conducir(hilo, listo, parar, &mut pendientes).err();
        Some(Cierre { turno: Some(turno), motivo, pendientes })
    }

    /// Deja en disco el mensaje y el turno. Las reglas se leen aquí, cada vez.
    fn preparar(&self, hilo: i64, primero: Option<EnCola>) -> Result<Option<Listo>, Motivo> {
        let de_cola = primero.is_none();
        let mensaje = match primero {
            Some(mensaje) => mensaje,
            None => match self.repo.cola(hilo).map_err(fallo)?.into_iter().next() {
                Some(mensaje) => mensaje,
                None => return Ok(None),
            },
        };
        let proyecto = self.proyecto(self.repo.hilo(hilo).map_err(fallo)?.proyecto).map_err(fallo)?;
        // Cambiada por un enlace, la IA trabajaría en una carpeta que nadie aprobó.
        if proyecto.carpeta.canonicalize().ok().as_ref() != Some(&proyecto.carpeta) {
            let carpeta = proyecto.carpeta.display();
            return Err(Motivo::Error(format!("La carpeta {carpeta} ya no está ahí o ahora es un enlace a otra")));
        }
        let Envio { texto, modelo, esfuerzo, modo } = mensaje.envio;
        let (ia, motor) = self.elegir(&proyecto, modo).map_err(fallo)?;
        let pedido = Pedido {
            carpeta: proyecto.carpeta,
            mensaje: texto.clone(),
            modo,
            modelo: modelo.clone(),
            esfuerzo: esfuerzo.clone(),
            sesion_previa: self.repo.sesion(hilo, ia).map_err(fallo)?,
            ayudantes: None,
        };
        let inicio = [Contenido::Mensaje(texto), Contenido::Inicio { ia, modelo, esfuerzo, modo }];
        let Some((turno, eventos)) = self.repo.abrir_turno(hilo, mensaje.id, de_cola, ia, &inicio).map_err(fallo)?
        else {
            return Ok(None);
        };
        self.publicar(hilo, eventos, Some(&Estado::Trabajando));
        self.avisos.publicar(Aviso::HiloCola { hilo });
        Ok(Some(Listo { turno, ia, motor, pedido }))
    }

    /// La sesión se suelta al salir, por la vía que sea: nada sigue corriendo sin quedar escrito.
    fn conducir(
        &self,
        hilo: i64,
        listo: Listo,
        parar: &AtomicBool,
        pendientes: &mut Vec<Pendiente>,
    ) -> Result<(), Motivo> {
        let detenido = || parar.load(Ordering::SeqCst) || self.cerrado.load(Ordering::SeqCst);
        if detenido() {
            return Err(self.por_que_para());
        }
        let (modo, carpeta) = (listo.pedido.modo, listo.pedido.carpeta.clone());
        let mut sesion = listo.motor.iniciar(listo.pedido).map_err(motivo_motor)?;
        let mut curso = Curso { hilo, turno: listo.turno, texto: String::new(), desde: Instant::now(), pendientes };
        loop {
            if detenido() {
                self.parar_sesion(&mut *sesion, listo.ia, &mut curso)?;
                return Err(self.por_que_para());
            }
            self.contestar(&mut *sesion, &mut curso)?;
            if curso.desde.elapsed() >= CADA_CUANTO_SE_GUARDA {
                self.volcar(&mut curso)?;
            }
            let evento = match sesion.siguiente(PASO) {
                Ok(Some(evento)) => evento,
                Ok(None) => continue,
                Err(error) => {
                    self.volcar(&mut curso)?;
                    return Err(motivo_motor(error));
                }
            };
            match evento {
                EventoMotor::Permiso(peticion) => {
                    self.volcar(&mut curso)?;
                    self.decidir(&mut *sesion, peticion, modo, &carpeta, &mut curso)?;
                }
                EventoMotor::Limite { reinicio, .. } => {
                    self.volcar(&mut curso)?;
                    return Err(Motivo::SinCuota { reinicio });
                }
                EventoMotor::Error(mut detalle) => {
                    self.volcar(&mut curso)?;
                    if self.repo.olvidar_sesion(hilo, listo.turno, listo.ia).map_err(fallo)? {
                        detalle.push_str(OLVIDO);
                    }
                    return Err(Motivo::Error(detalle));
                }
                EventoMotor::Fin => return self.volcar(&mut curso),
                otro => self.anotar(listo.ia, otro, &mut curso)?,
            }
        }
    }

    /// Guarda lo que no cambia el rumbo del turno.
    fn anotar(&self, ia: Ia, evento: EventoMotor, curso: &mut Curso) -> Result<(), Motivo> {
        let contenido = match evento {
            EventoMotor::Texto(texto) => {
                if curso.texto.is_empty() {
                    curso.desde = Instant::now();
                }
                curso.texto.push_str(&texto);
                return Ok(());
            }
            EventoMotor::Sesion(id) => {
                return self.repo.guardar_sesion(curso.hilo, curso.turno, ia, &id).map_err(fallo);
            }
            EventoMotor::AccionInicia { id, que } => Contenido::AccionInicia { id, que: recortar(que) },
            EventoMotor::AccionTermina { id, bien, salida } => {
                Contenido::AccionTermina { id, bien, salida: recortar(salida) }
            }
            EventoMotor::Consumo(consumo) => Contenido::Consumo(consumo),
            EventoMotor::Contexto { usados, ventana } => Contenido::Contexto { usados, ventana },
            _ => return Ok(()),
        };
        self.volcar(curso)?;
        self.guardar(curso.hilo, curso.turno, &[contenido], None).map_err(fallo)
    }

    fn volcar(&self, curso: &mut Curso) -> Result<(), Motivo> {
        if curso.texto.is_empty() {
            return Ok(());
        }
        let texto = Contenido::Texto(recortar(std::mem::take(&mut curso.texto)));
        self.guardar(curso.hilo, curso.turno, &[texto], None).map_err(fallo)
    }

    fn decidir(
        &self,
        sesion: &mut dyn Sesion,
        peticion: SolicitudPermiso,
        modo: contratos::permisos::Modo,
        carpeta: &Path,
        curso: &mut Curso,
    ) -> Result<(), Motivo> {
        match self.permisos.evaluar(modo, &peticion.accion, carpeta) {
            Veredicto::Permitir => responder(sesion, &peticion.id, Decision::Permitir),
            Veredicto::Negar { motivo } => responder(sesion, &peticion.id, negar(&motivo)),
            Veredicto::Preguntar { motivo } => {
                let Ok(solicitud) = self.permisos.pedir(curso.hilo, &peticion.accion, &motivo) else {
                    return responder(sesion, &peticion.id, negar(&motivo));
                };
                curso.pendientes.push(Pendiente { solicitud: solicitud.id, peticion: peticion.id, motivo });
                let contenido = Contenido::Permiso(solicitud);
                self.guardar(curso.hilo, curso.turno, &[contenido], Some(Estado::EsperaPermiso)).map_err(fallo)
            }
        }
    }

    /// Pasa a la IA lo que ya se decidió, después de guardarlo.
    fn contestar(&self, sesion: &mut dyn Sesion, curso: &mut Curso) -> Result<(), Motivo> {
        let mut indice = 0;
        while indice < curso.pendientes.len() {
            let respuesta = match self.permisos.respuesta(curso.pendientes[indice].solicitud) {
                Ok(None) => {
                    indice += 1;
                    continue;
                }
                Ok(Some(respuesta)) => respuesta,
                Err(_) => Respuesta::Negada,
            };
            self.volcar(curso)?;
            let solicitud = curso.pendientes[indice].solicitud;
            let estado = (curso.pendientes.len() == 1).then_some(Estado::Trabajando);
            let contenido = Contenido::PermisoResuelto { solicitud, respuesta };
            self.guardar(curso.hilo, curso.turno, &[contenido], estado).map_err(fallo)?;
            let pendiente = curso.pendientes.remove(indice);
            let decision = match respuesta {
                Respuesta::Permitida => Decision::Permitir,
                Respuesta::Negada | Respuesta::Vencida => negar(&pendiente.motivo),
            };
            responder(sesion, &pendiente.peticion, decision)?;
        }
        Ok(())
    }

    /// Interrumpe y recoge lo que la IA alcance a decir antes de cerrar.
    fn parar_sesion(&self, sesion: &mut dyn Sesion, ia: Ia, curso: &mut Curso) -> Result<(), Motivo> {
        let _ = sesion.interrumpir();
        let hasta = Instant::now() + PARA_CERRAR;
        while Instant::now() < hasta {
            match sesion.siguiente(PASO) {
                Ok(Some(evento)) if evento.termina() => break,
                Ok(Some(EventoMotor::Permiso(peticion))) => {
                    let _ = sesion.responder(&peticion.id, negar("el turno se está deteniendo"));
                }
                Ok(Some(evento)) => self.anotar(ia, evento, curso)?,
                Ok(None) => {}
                Err(_) => break,
            }
        }
        self.volcar(curso)
    }
}
