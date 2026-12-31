//! El ciclo de un turno: un hilo del sistema por cada hilo de conversación con trabajo.

use crate::conectores::{Consulta, Nombrada, PLAZO, Quien, con_su_nombre, presentar};
use crate::deshacer::DESHECHO;
use crate::repositorio::{Sabe, espera_sola, sin_carpeta};
use crate::resultados::creados;
use crate::{Activos, Interno};
use contratos::avisos::Aviso;
use contratos::delegacion::{Alcance, Delegacion};
use contratos::hilos::*;
use contratos::instrucciones::{Como, Dado, Lectura, Manda, Sitio};
use contratos::motores::*;
use contratos::permisos::{Accion, Lugar, Modo, Respuesta, Veredicto};
use contratos::reparto::{Eleccion, PorQue};
use nucleo::{DeQuien, ahora, pesado, tapar};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, MutexGuard, mpsc};
use std::thread;
use std::time::{Duration, Instant};

pub(crate) const PASO: Duration = Duration::from_millis(100);
const CADA_CUANTO_SE_GUARDA: Duration = Duration::from_millis(500);
/// Una pausa así no parte una palabra: se muestra también la última.
const PAUSA: Duration = Duration::from_secs(2);
const PARA_CERRAR: Duration = Duration::from_secs(10);
/// Una IA en bucle llenaría el disco y congelaría la ventana.
const TEXTO_MAXIMO: usize = 64 * 1024;

/// Las reglas y las cuotas pueden cambiar durante la espera.
const CADA_CUANTO_SE_REVISA: Duration = Duration::from_secs(1);
/// La cuota no vuelve en el segundo exacto que se anunció.
const MARGEN: i64 = 5;

const CONTINUA: &str = "Continúa donde quedaste. Revisa primero qué quedó hecho.";

const UNA_HORA: i64 = 60 * 60 * 1000;

/// Para un mismo mensaje y sin la persona: 5 turnos por hora y 20 por día. Una IA que anuncia siempre un reinicio
/// cercano no puede gastar sin fin.
fn son_demasiados(intentos: &[i64], ahora: i64) -> bool {
    let desde = |horas| intentos.iter().filter(|i| ahora - **i < horas * UNA_HORA).count();
    desde(1) >= 5 || desde(24) >= 20
}

/// Un mensaje por llevar. Se guarda si tiene que esperar: al reabrir la app no hay que adivinar cuál era.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Salida {
    pub mensaje: i64,
    /// Todavía no ha salido de la cola.
    pub en_cola: bool,
    /// Sigue sin que la persona lo pida: no se anota como mensaje suyo.
    pub sola: bool,
    /// Salió de la cola después de una espera: la persona pudo irse.
    pub tarde: bool,
    /// Se intenta aunque parezca no tener cuota.
    pub forzada: Option<Ia>,
    /// Las que llegaron a su límite con este mensaje sin decir cuándo vuelven.
    pub intentadas: Vec<Ia>,
    /// Cuándo acabó cada turno de este mensaje.
    pub intentos: Vec<i64>,
}

impl Salida {
    pub fn nueva(mensaje: i64) -> Self {
        Self {
            mensaje,
            en_cola: false,
            sola: false,
            tarde: false,
            forzada: None,
            intentadas: Vec::new(),
            intentos: Vec::new(),
        }
    }
}

/// Qué pasó al intentar un turno.
enum Vuelta {
    /// El mensaje se retiró antes de salir.
    Retirado,
    Espera {
        ia: Ia,
        hasta: i64,
        salida: Salida,
    },
    SinCuota {
        reinicio: Option<i64>,
        salida: Salida,
    },
    /// Ya trabajan todos los que se permiten.
    SinLugar(Salida),
    Turno(Cierre),
}

/// Lo que decide `preparar`.
enum Preparado {
    Otra(Vuelta),
    Listo(Box<Listo>),
}

/// Cómo terminó un turno: `motivo` es `None` si la IA acabó.
struct Cierre {
    turno: Option<i64>,
    /// Lo que se llevó, para que otra IA lo siga.
    salida: Option<Salida>,
    motivo: Option<Motivo>,
    /// Peticiones que nadie llegó a contestar.
    pendientes: Vec<Pendiente>,
    /// Lo que apareció en la carpeta.
    creados: Option<Vec<String>>,
}

struct Pendiente {
    solicitud: i64,
    quien: Quien,
    motivo: String,
    desde: Instant,
    accion: Accion,
}

impl Pendiente {
    /// La IA no pide permiso: espera una respuesta.
    fn es_pregunta(&self) -> bool {
        matches!(self.accion, Accion::Preguntar { .. })
    }
}

/// La CLI dice la misma acción de dos formas: al filtro y al pedir permiso.
fn es_la_misma(a: &Accion, b: &Accion) -> bool {
    match (a, b) {
        (Accion::Ejecutar { comando: a, .. }, Accion::Ejecutar { comando: b, .. }) => a == b,
        _ => a == b,
    }
}

/// Lo que ya se guardó y todavía no recibe la IA.
struct Listo {
    proyecto: i64,
    /// El del proyecto al elegir.
    modo: Modo,
    turno: i64,
    ia: Ia,
    motor: Arc<dyn Motor>,
    pedido: Pedido,
    /// Lo que la IA sabrá al recibir el mensaje.
    sabe: Sabe,
    salida: Salida,
    alcance: Alcance,
    sitio: Sitio,
    /// Trabaja a ciegas: sin conectores, para que las dos partes tengan lo mismo.
    ciego: bool,
}

/// La llave de un turno: se cierra al salir de él por la vía que sea, también con un pánico.
struct Llave(Arc<dyn Delegacion>, i64);

impl Drop for Llave {
    fn drop(&mut self) {
        self.0.cerrar(self.1);
    }
}

struct Curso<'a> {
    hilo: i64,
    turno: i64,
    ia: Ia,
    sabe: Sabe,
    texto: String,
    desde: Instant,
    /// Cuándo llegó lo último.
    llego: Instant,
    pendientes: &'a mut Vec<Pendiente>,
    /// Las herramientas de conectores que se le dieron.
    de_conectores: Vec<Nombrada>,
    /// Lo que la persona permitió en el filtro. Si la IA lo consulta después por su cuenta, ya está contestado.
    aprobadas: Vec<Accion>,
    /// Lo hace un revisor, en una sesión que no se guarda.
    aparte: bool,
    /// Debe contestar con un `Recorrido`: a pedazos no se entendería.
    en_un_texto: bool,
    sitio: Sitio,
    /// Las acciones que ya empezaron, y si ocupan un turno de lo pesado.
    en_curso: HashMap<String, bool>,
    /// Ya recibió su mensaje: antes no se le agrega nada.
    recibio: bool,
    /// Lo de la cola que se le mandó y todavía no toma.
    ofrecido: Option<EnCola>,
    /// Cuándo se miró la cola. `None`: ya no se le ofrece nada en este turno.
    miro: Option<Instant>,
}

/// Con qué trabaja el turno. Lo que pida otra cosa es otro turno.
struct Suyo {
    modo: Modo,
    modelo: Option<String>,
    esfuerzo: Option<String>,
}

const CADA_CUANTO_SE_OFRECE: Duration = Duration::from_millis(500);

fn es_pesada(accion: &Accion) -> bool {
    matches!(accion, Accion::Ejecutar { comando, .. } if pesado(comando))
}

pub(crate) fn fallo(error: ErrorHilos) -> Motivo {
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

const OLVIDO: &str = "\n\nLa IA no pudo abrir su conversación anterior dos veces seguidas. Si continúas, empezará \
                      una nueva con lo que quedó guardado aquí.";

/// Sin secretos y con un tope de tamaño. Lo que no se va a guardar no se revisa: una salida puede medir megas.
pub(crate) fn guardable(texto: &str) -> String {
    let mut fin = texto.len();
    if fin > 2 * TEXTO_MAXIMO {
        let tope = texto.floor_char_boundary(2 * TEXTO_MAXIMO);
        // Entre palabras: media llave no se reconocería.
        fin = texto[..tope].rfind(char::is_whitespace).unwrap_or(tope);
    }
    let mut limpio = tapar(&texto[..fin]);
    let sobra = texto.len() - fin + limpio.len().saturating_sub(TEXTO_MAXIMO);
    if sobra > 0 {
        limpio.truncate(limpio.floor_char_boundary(TEXTO_MAXIMO));
        limpio.push_str(&format!("\n\n[Malacate recortó {} KB]", sobra.div_ceil(1024)));
    }
    limpio
}

/// Si lo que siga después puede ser el resto de un secreto: guardado en dos partes no se reconocería.
fn a_medio_secreto(texto: &str) -> bool {
    let sonda = "a1B2".repeat(10);
    [format!(" {sonda}"), format!("={sonda}"), "A1B2".repeat(4), sonda]
        .iter()
        .any(|sonda| !tapar(&format!("{texto}{sonda}")).ends_with(sonda))
}

fn esquema(formato: Formato) -> &'static str {
    match formato {
        Formato::Revision => {
            r#"{"type":"object","additionalProperties":false,"required":["veredicto","hallazgos"],"properties":{"veredicto":{"type":"string","enum":["BIEN","CORREGIR"]},"hallazgos":{"type":"array","items":{"type":"string"},"description":"Uno por problema: dónde está y qué rompe."}}}"#
        }
        Formato::Recorrido => crate::recorrido::ESQUEMA,
    }
}

/// Si no trae la forma pedida, se muestra tal cual.
fn con_formato(dicho: &str) -> Contenido {
    if let Some(recorrido) = crate::recorrido::leido(dicho) {
        return Contenido::Recorrido(recorrido);
    }
    #[derive(serde::Deserialize)]
    enum Veredicto {
        #[serde(rename = "BIEN")]
        Bien,
        #[serde(rename = "CORREGIR")]
        Corregir,
    }
    #[derive(serde::Deserialize)]
    struct Dicho {
        veredicto: Veredicto,
        hallazgos: Vec<String>,
    }
    match serde_json::from_str::<Dicho>(dicho) {
        Ok(Dicho { veredicto, hallazgos }) => Contenido::Dictamen(Dictamen {
            bien: matches!(veredicto, Veredicto::Bien),
            hallazgos: hallazgos.iter().map(|h| guardable(h)).collect(),
        }),
        Err(_) => Contenido::Texto(guardable(dicho)),
    }
}

/// Lo aprobado de los archivos de IA, si esa sesión no lo tenía igual, y lo que sabrá.
fn aprobado(dado: Option<&Dado>, sabia: Option<&str>) -> (Option<String>, String) {
    let texto = dado.map(|d| d.texto.clone()).unwrap_or_default();
    if texto == sabia.unwrap_or_default() {
        return (None, texto);
    }
    let quitado = "Ya no vale nada de lo que recibiste antes de los archivos de instrucciones del proyecto.";
    (Some(if texto.is_empty() { quitado.into() } else { texto.clone() }), texto)
}

const SIN_CONTESTAR: &str = "La persona no contestó. Decide tú con lo que sabes, dilo en tu respuesta y sigue.";

fn negar(motivo: &str) -> Decision {
    Decision::Negar { motivo: format!("No autorizado: {motivo}. No busques otra forma de hacerlo.") }
}

fn responder(sesion: &mut dyn Sesion, quien: Quien, decision: Decision) -> Result<(), Motivo> {
    let peticion = match quien {
        Quien::Ia(peticion) => peticion,
        // Si ya nadie espera, el turno sigue igual.
        Quien::Conector(contesta) | Quien::Filtro(contesta) => {
            let _ = contesta.send(decision);
            return Ok(());
        }
    };
    match sesion.responder(&peticion, decision) {
        Ok(()) | Err(ErrorMotor::PermisoVencido) => Ok(()),
        Err(error) => Err(motivo_motor(error)),
    }
}

impl Interno {
    pub(crate) fn lanzar(self: &Arc<Self>, activos: &mut Activos, hilo: i64, primero: Option<Salida>) {
        let parar = Arc::new(AtomicBool::new(false));
        activos.insert(hilo, parar.clone());
        let interno = self.clone();
        thread::spawn(move || {
            if catch_unwind(AssertUnwindSafe(|| interno.atender(hilo, &parar, primero))).is_err() {
                let activos = interno.activos();
                let _ = interno.interrumpir(hilo, Motivo::Error("El turno falló por dentro".into()));
                interno.soltar(activos, hilo);
                let _ = interno.servicios.permisos.vencer(Some(hilo));
                interno.medir_pendientes();
            }
            interno.al_quedar_quieto(hilo);
        });
    }

    /// Ya no hay trabajo en el hilo.
    pub(crate) fn soltar(&self, mut activos: MutexGuard<'_, Activos>, hilo: i64) {
        // Si se detuvo sin terminar, sus ayudantes también. Al cerrar la app ya paran todos.
        let detenido = || self.repo.hilo(hilo).is_ok_and(|h| matches!(h.estado, Estado::Interrumpido(_)));
        if !self.cerrado.load(Ordering::SeqCst) && detenido() {
            self.parar_ayudantes(&activos, hilo);
        }
        self.dejar_lugar(hilo);
        activos.remove(&hilo);
        self.termino.notify_all();
    }

    /// Lleva `primero` y luego la cola, hasta vaciarla o interrumpirse.
    fn atender(&self, hilo: i64, parar: &AtomicBool, mut primero: Option<Salida>) {
        let detenido = || parar.load(Ordering::SeqCst) || self.cerrado.load(Ordering::SeqCst);
        let mut espero = false;
        loop {
            {
                let activos = self.activos();
                let hay = primero.is_some() || self.repo.cola(hilo).is_ok_and(|c| !c.is_empty());
                if hay && detenido() {
                    let _ = self.interrumpir(hilo, self.por_que_para());
                }
                // Retiraron el mensaje que esperaba.
                if !hay && self.repo.hilo(hilo).is_ok_and(|h| espera_sola(&h.estado)) {
                    let _ = self.guardar(hilo, 0, &[], Some(Estado::Listo));
                }
                // Un mensaje guardado justo antes de borrar el hilo espera a que lo restauren.
                let se_fue = self.repo.hilo(hilo).is_ok_and(|h| sin_carpeta(h.situacion));
                if !hay || detenido() || se_fue {
                    return self.soltar(activos, hilo);
                }
            }
            let cierre = match self.un_turno(hilo, parar, primero.take(), espero) {
                Vuelta::Retirado => {
                    self.dejar_lugar(hilo);
                    continue;
                }
                Vuelta::SinLugar(salida) => {
                    if !self.esperar_lugar(hilo, parar, &salida) {
                        return;
                    }
                    primero = Some(salida);
                    continue;
                }
                Vuelta::Espera { ia, hasta, salida } => {
                    self.dejar_lugar(hilo);
                    if !self.esperar(hilo, parar, ia, hasta, &salida) {
                        return;
                    }
                    primero = Some(salida);
                    espero = true;
                    continue;
                }
                Vuelta::SinCuota { reinicio, salida } => {
                    let _ = self.repo.guardar_espera(hilo, &salida);
                    let activos = self.activos();
                    // Sin evento: el turno que llegó al límite ya lo dice.
                    let _ = self.guardar(hilo, 0, &[], Some(Estado::Interrumpido(Motivo::SinCuota { reinicio })));
                    return self.soltar(activos, hilo);
                }
                Vuelta::Turno(cierre) => cierre,
            };
            let _ = self.servicios.permisos.vencer(Some(hilo));
            if let Some(Motivo::SinCuota { .. }) = cierre.motivo {
                primero = cierre.salida.clone();
            } else {
                // Entre un mensaje y otro pasa el que esperaba. Un relevo conserva su lugar.
                self.dejar_lugar(hilo);
            }
            // El cierre se guarda con el candado puesto: `enviar` lo ve entero o no lo ve.
            let activos = self.activos();
            let sigue = self.cerrar_turno(hilo, cierre);
            if sigue {
                drop(activos);
            } else {
                self.soltar(activos, hilo);
            }
            self.medir_pendientes();
            if !sigue {
                return;
            }
        }
    }

    /// Mantiene el hilo esperando la cuota. `true`: ya puede intentarse otra vez.
    fn esperar(&self, hilo: i64, parar: &AtomicBool, mut ia: Ia, mut hasta: i64, salida: &Salida) -> bool {
        let desde = match self.repo.hilo(hilo) {
            Ok(Hilo { estado: Estado::EsperaCuota { desde, .. }, .. }) => desde,
            _ => ahora(),
        };
        let guardada = self
            .repo
            .guardar_espera(hilo, salida)
            .and_then(|()| self.guardar(hilo, 0, &[], Some(Estado::EsperaCuota { ia, hasta, desde })));
        if let Err(error) = guardada {
            let activos = self.activos();
            let _ = self.interrumpir(hilo, fallo(error));
            self.soltar(activos, hilo);
            return false;
        }
        let mut revisado = Instant::now();
        loop {
            // Al cerrar la app el estado se queda: al abrirla sigue esperando.
            if self.cerrado.load(Ordering::SeqCst) {
                self.soltar(self.activos(), hilo);
                return false;
            }
            if parar.load(Ordering::SeqCst) {
                let activos = self.activos();
                let _ = self.interrumpir(hilo, Motivo::Detenido);
                self.soltar(activos, hilo);
                return false;
            }
            let segundos = ahora() / 1000;
            if segundos >= hasta + MARGEN {
                return true;
            }
            if segundos < hasta && revisado.elapsed() >= CADA_CUANTO_SE_REVISA {
                revisado = Instant::now();
                let eleccion = self.cargar(hilo, salida).and_then(|cargado| match cargado {
                    Some((_, proyecto, envio, _)) => self.elegir(hilo, &proyecto, &envio, salida).map(Some),
                    None => Ok(None),
                });
                match eleccion {
                    Ok(Some(Eleccion::Espera { ia: otra, hasta: hora })) => {
                        if (otra, hora) != (ia, hasta) {
                            (ia, hasta) = (otra, hora);
                            let _ = self.guardar(hilo, 0, &[], Some(Estado::EsperaCuota { ia, hasta, desde }));
                        }
                    }
                    // Al intentarlo se dice qué cambió.
                    _ => return true,
                }
            }
            thread::sleep(PASO);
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
        contenidos.extend(cierre.creados.map(Contenido::Creados));
        let (ultimo, estado, sigue) = match cierre.motivo {
            None => (Contenido::Fin, Estado::Listo, true),
            // Falta ver si sigue otra IA o se espera; hasta entonces el hilo no se ha detenido.
            Some(motivo @ Motivo::SinCuota { .. }) => (Contenido::Interrumpido(motivo), Estado::Trabajando, true),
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

    pub(crate) fn por_que_para(&self) -> Motivo {
        if self.cerrado.load(Ordering::SeqCst) { Motivo::AppCerrada } else { Motivo::Detenido }
    }

    fn un_turno(&self, hilo: i64, parar: &AtomicBool, primero: Option<Salida>, tarde: bool) -> Vuelta {
        let mut pendientes = Vec::new();
        let mut listo = match self.preparar(hilo, primero, tarde) {
            Ok(Preparado::Listo(listo)) => listo,
            Ok(Preparado::Otra(vuelta)) => return vuelta,
            Err(motivo) => {
                return Vuelta::Turno(Cierre {
                    turno: None,
                    salida: None,
                    motivo: Some(motivo),
                    pendientes,
                    creados: None,
                });
            }
        };
        let (turno, ia, mut salida) = (listo.turno, listo.ia, listo.salida.clone());
        let carpeta = listo.pedido.carpeta.clone();
        // Antes de contar y marcar los archivos: lo que deje la preparación no es de la IA.
        let corta = || parar.load(Ordering::SeqCst) || self.cerrado.load(Ordering::SeqCst);
        match self.preparar_copia(hilo, turno, &carpeta, &corta) {
            Ok(None) => {}
            Ok(Some(aviso)) => listo.pedido.mensaje = format!("{}\n\n{aviso}", listo.pedido.mensaje),
            Err(motivo) => {
                return Vuelta::Turno(Cierre {
                    turno: Some(turno),
                    salida: Some(salida),
                    motivo: Some(motivo),
                    pendientes,
                    creados: None,
                });
            }
        }
        let antes = self.inventario(&carpeta);
        if let Some(antes) = &antes {
            // Si no se guarda, solo se pierde saber qué creó un turno que la app no alcanzó a cerrar.
            let _ = self.repo.guardar_antes(turno, antes);
        }
        self.marcar(hilo, turno, &carpeta, listo.pedido.modo);
        let motivo = self.conducir(hilo, *listo, parar, &mut pendientes).err();
        // Lo que no tomó sigue en la cola.
        self.ofrecidos().remove(&hilo);
        let creados = antes.and_then(|antes| creados(Some(&antes), self.inventario(&carpeta).as_ref()));
        // Con hora, `cuotas` ya la da por agotada hasta entonces.
        if let Some(Motivo::SinCuota { reinicio: None }) = motivo {
            salida.intentadas.push(ia);
        }
        salida.intentos.push(ahora());
        salida = Salida { en_cola: false, sola: true, forzada: None, ..salida };
        if motivo.is_none() {
            let _ = self.servicios.cuotas.quitar_limite(ia);
        }
        // Aparte: preguntar tarda segundos y el siguiente mensaje no espera por eso.
        let cuotas = self.servicios.cuotas.clone();
        thread::spawn(move || cuotas.actualizar(ia));
        Vuelta::Turno(Cierre { turno: Some(turno), salida: Some(salida), motivo, pendientes, creados })
    }

    /// Deja en disco el mensaje, el paquete y el turno.
    fn preparar(&self, hilo: i64, primero: Option<Salida>, tarde: bool) -> Result<Preparado, Motivo> {
        let salida = match primero {
            Some(salida) => salida,
            None => match self.repo.siguiente(hilo).map_err(fallo)? {
                Some(salida) => Salida { tarde, ..salida },
                None => return Ok(Preparado::Otra(Vuelta::Retirado)),
            },
        };
        let Some((antes, proyecto, envio, autor)) = self.cargar(hilo, &salida).map_err(fallo)? else {
            return Ok(Preparado::Otra(Vuelta::Retirado));
        };
        let carpeta = self.carpeta(&antes, &proyecto)?;
        let actual = self.repo.ultima_ia(hilo).map_err(fallo)?;
        let sin_cuota = |reinicio, salida| Ok(Preparado::Otra(Vuelta::SinCuota { reinicio, salida }));
        let vuelve = |ia: Option<Ia>| self.servicios.cuotas.agotada(ia?).ok()?;
        if salida.sola && son_demasiados(&salida.intentos, ahora()) {
            return sin_cuota(vuelve(actual), salida);
        }
        let eleccion = self.elegir(hilo, &proyecto, &envio, &salida).map_err(fallo)?;
        // Con otra IA, la comparación sería de una sola.
        let suya = matches!(&eleccion, Eleccion::Trabaja { ia, .. } if Some(*ia) == envio.ia);
        let sin_ella = matches!(eleccion, Eleccion::Trabaja { .. } | Eleccion::Espera { .. }) && !suya;
        if sin_ella && self.es_ciego(hilo) {
            return sin_cuota(vuelve(envio.ia), salida);
        }
        let (ia, releva, sugerido, regla) = match eleccion {
            Eleccion::Trabaja { ia, releva, modelo, esfuerzo, regla } => (ia, releva, (modelo, esfuerzo), regla),
            Eleccion::Espera { ia, hasta } => return Ok(Preparado::Otra(Vuelta::Espera { ia, hasta, salida })),
            Eleccion::SinCuota { reinicio } => return sin_cuota(reinicio, salida),
            Eleccion::Pregunta => return sin_cuota(vuelve(actual.or(envio.ia)), salida),
            Eleccion::SinModo => return Err(fallo(ErrorHilos::ModoNoDisponible)),
            Eleccion::SinPermitidas => return Err(fallo(ErrorHilos::IaNoPermitida)),
        };
        // En el principal está la persona: no espera a nadie.
        // Un ayudante tampoco: su padre podría estar esperándolo con el último lugar.
        if antes.copia.is_some() && antes.padre.is_none() && !self.tomar_lugar(hilo).map_err(fallo)? {
            return Ok(Preparado::Otra(Vuelta::SinLugar(salida)));
        }
        let motor = self.servicios.motores.iter().find(|m| m.ia() == ia).cloned();
        let motor = motor.ok_or_else(|| fallo(ErrorHilos::ModoNoDisponible))?;

        // Solo el encargo de otra IA trae tarea en un ayudante; lo que la persona le escribe, no.
        let quien = match autor {
            Autor::Principal => "el chat principal",
            Autor::Malacate | Autor::GitHub => "Malacate",
            Autor::Persona if antes.padre.is_some() && envio.tarea.is_some() => "la IA que te llamó",
            Autor::Persona => "la persona",
        };
        let Envio { texto, ia: para, modelo, esfuerzo, modo, tarea, nivel, imagenes, formato, revisor } = envio;
        // Un revisor trabaja en una sesión de paso: ni sigue la de esa IA ni la reemplaza.
        let sesion = if revisor.is_some() { None } else { self.repo.sesion(hilo, ia).map_err(fallo)? };
        // Lo que ya recibió una IA no se le repite: podría hacerlo dos veces.
        let (dicho, texto, imagenes) = if !self.repo.recibido(salida.mensaje, None).map_err(fallo)? {
            let relevado = releva.is_some_and(|(_, por_que)| por_que != PorQue::APeticion);
            let texto = if relevado { tapar(&texto) } else { texto };
            (texto.clone(), texto, imagenes)
        } else if sesion.is_some() && self.repo.recibido(salida.mensaje, Some(ia)).map_err(fallo)? {
            (CONTINUA.into(), CONTINUA.into(), Vec::new())
        } else {
            // El paquete puede recortar el pedido; aquí va entero.
            (CONTINUA.into(), format!("{CONTINUA}\n\nLo que pidió {quien}:\n{}", tapar(&texto)), imagenes)
        };
        let texto = match formato {
            Some(Formato::Recorrido) => self.pedido_del_recorrido(&antes).map_err(fallo)?,
            _ => texto,
        };
        // Los mensajes del corte 1A no dicen para qué IA era el modelo: era la que los llevó.
        let para = para.or(self.repo.primera_ia(salida.mensaje).map_err(fallo)?);
        let eligio = para == Some(ia) && (modelo.is_some() || esfuerzo.is_some());
        let (modelo, esfuerzo) = if eligio { (modelo, esfuerzo) } else { sugerido };
        let (paquete, mut sabe) = match revisor {
            Some(_) => (None, Sabe::default()),
            None => self.paquete(&antes, &carpeta, ia, sesion.as_ref())?,
        };
        let ciego = self.es_ciego(hilo);
        let skills = if ciego { Vec::new() } else { self.skills(antes.proyecto, ia, modo) };
        let sabia = sesion.as_ref().map(|(_, sabe)| sabe.skills.as_str());
        let (nuevas, conoce) = presentar(&skills, sabia);
        sabe.skills = conoce;
        let propio = antes.copia.as_deref().and_then(|c| self.repo_de(&proyecto, c)).unwrap_or(&proyecto.carpeta);
        let sitio = Sitio { proyecto: proyecto.id, repositorio: propio.into(), carpeta: carpeta.clone() };
        // El revisor de una CLI recibe solo su orden.
        let dado = if revisor.is_some() { None } else { self.servicios.instrucciones.para(&sitio, ia) };
        let sabia = sesion.as_ref().map(|(_, sabe)| sabe.instrucciones.as_str());
        let (aprobado, conoce) = aprobado(dado.as_ref(), sabia);
        sabe.instrucciones = conoce;
        let dados = dado.filter(|_| aprobado.is_some()).map(|d| d.archivos).unwrap_or_default();
        let deshecho = self.repo.hechos(hilo).map_err(fallo)?.first().is_some_and(|h| h.deshecho.is_some());
        let antes_del_mensaje: Vec<&str> = paquete
            .iter()
            .map(|p| p.texto.as_str())
            .chain(nuevas.as_deref())
            .chain(aprobado.as_deref())
            .chain(deshecho.then_some(DESHECHO))
            .collect();
        let mensaje = if antes_del_mensaje.is_empty() {
            texto
        } else {
            format!("{}\n\nMensaje actual:\n{texto}", antes_del_mensaje.join("\n\n"))
        };
        // Al empezar conversación, también si la sigue otra IA: así el papel no depende de quién lo haga.
        let mensaje = match self.papel(&antes).filter(|_| sesion.is_none()) {
            Some(papel) => format!("{papel}\n\n{mensaje}"),
            None => mensaje,
        };
        let manual = if revisor.is_some() { None } else { self.manual(&antes, &proyecto.reglas) }.unwrap_or_default();
        let sabia = sesion.as_ref().map_or("", |(_, sabe)| sabe.manual.as_str());
        let mensaje = if manual.is_empty() || manual == sabia { mensaje } else { format!("{manual}\n\n{mensaje}") };
        sabe.manual = manual;
        let mut lecturas =
            self.servicios.contexto.lecturas(antes.proyecto, ia).map_err(|e| Motivo::Error(format!("{e:?}")))?;
        // Las de un plugin comparten su carpeta.
        for raiz in skills.iter().map(|s| &s.raiz) {
            if !lecturas.contains(raiz) {
                lecturas.push(raiz.clone());
            }
        }
        // Lo que otro hilo entregó se puede leer donde está. Quien compara a ciegas no ve a nadie.
        if !ciego {
            let vecinos = self.repo.todos(antes.proyecto).map_err(fallo)?;
            let visibles = |h: &Hilo| {
                h.id != hilo && matches!(h.situacion, Situacion::Abierto | Situacion::Terminado) && !self.es_ciego(h.id)
            };
            let copias = vecinos.into_iter().filter(visibles).filter_map(|h| h.copia);
            lecturas.extend(copias.filter_map(|c| nucleo::ruta_real(std::path::Path::new(&c)).ok()));
        }
        let pedido = Pedido {
            proyecto: Some(antes.proyecto),
            carpeta,
            mensaje,
            modo,
            modelo: modelo.clone(),
            esfuerzo: esfuerzo.clone(),
            sesion_previa: sesion.map(|(id, _)| id),
            ayudantes: None,

            filtro: None,
            skills,
            ofrecidas: Vec::new(),
            // A ciegas, lo que hiciera ahí diría cuál es.
            de_cuenta: if ciego || revisor.is_some() { Vec::new() } else { self.de_cuenta(antes.proyecto, ia) },
            sin_archivos: self.servicios.instrucciones.manda(antes.proyecto) == Manda::Encendido,
            lecturas,
            imagenes: imagenes.iter().map(|id| self.ruta_de_imagen(*id)).collect::<Result<_, _>>().map_err(fallo)?,
            formato: formato.map(|f| esquema(f).to_string()),
            revisor: revisor.map(|cual| self.revision(&antes, cual)).transpose()?,
        };
        let espero = match antes.estado {
            Estado::EsperaCuota { desde, .. } => Some(Contenido::Espero { desde }),
            _ => None,
        };
        let inicio: Vec<Contenido> = [
            espero,
            (!salida.sola).then_some(match autor {
                Autor::Persona => Contenido::Mensaje(dicho),
                Autor::Principal => Contenido::Encargo(dicho),
                Autor::Malacate => Contenido::Retoma(dicho),
                Autor::GitHub => Contenido::DeGitHub(dicho),
            }),
            (!salida.sola && !imagenes.is_empty()).then_some(Contenido::Imagenes(imagenes)),
            releva.map(|(de, por_que)| Contenido::Relevo { de, a: ia, por_que }),
            Some(Contenido::Inicio { ia, modelo, esfuerzo, modo, paquete: paquete.map(|p| p.id), regla, tarea, nivel }),
        ]
        .into_iter()
        .flatten()
        .collect();
        let abierto = self.repo.abrir_turno(hilo, salida.mensaje, salida.en_cola, ia, &inicio).map_err(fallo)?;
        let Some((turno, eventos)) = abierto else { return Ok(Preparado::Otra(Vuelta::Retirado)) };
        self.publicar(hilo, eventos, Some(&Estado::Trabajando));
        self.anunciar(Aviso::HiloCola { hilo });
        if antes.copia.is_none() && antes.padre.is_none() {
            // Lo que ya va en este mensaje no hace falta avisarlo después.
            let _ = self.repo.saldar_entregados(hilo, sabe.entregas);
        }
        if !dados.is_empty() {
            let rutas: Vec<_> = dados.into_iter().map(Into::into).collect();
            self.servicios.instrucciones.anotar(&Lectura {
                sitio: &sitio,
                turno,
                ia,
                rutas: &rutas,
                como: Como::Entregada,
            });
        }
        Ok(Preparado::Listo(Box::new(Listo {
            proyecto: proyecto.id,
            modo: proyecto.reglas.modo,
            turno,
            ia,
            motor,
            pedido,
            sabe,
            salida,
            alcance: self.alcance(&antes, ia).map_err(fallo)?,
            sitio,
            ciego,
        })))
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
        let modo = listo.pedido.modo;
        let lugar = Lugar {
            proyecto: listo.proyecto,
            hilo,
            carpeta: listo.pedido.carpeta.clone(),
            lecturas: listo.pedido.lecturas.clone(),
        };
        // Armar el paquete tarda: en ese rato pudieron quitar a esta IA de la lista o cambiar el modo.
        let reglas = self.proyecto(listo.proyecto).map_err(fallo)?.reglas;
        if !reglas.ias.contains(&listo.ia) || reglas.modo != listo.modo {
            return Err(Motivo::Error("Las reglas del proyecto cambiaron justo antes de empezar".into()));
        }
        let mut pedido = listo.pedido;
        // Antes que la sesión: se sueltan después de ella.
        let abierta = self.abrir_ventanilla(listo.motor.clone(), lugar.clone(), listo.turno, listo.ciego);
        let de_conectores = abierta.nombres();
        let delegacion = self.servicios.delegacion.clone();
        let _llave = Llave(delegacion.clone(), hilo);
        if listo.alcance != Alcance::Nada || !de_conectores.is_empty() {
            pedido.ayudantes = delegacion.abrir(hilo, listo.alcance);
            pedido.ofrecidas = self.ofrecidas(hilo);
        }
        if listo.motor.filtra() {
            pedido.filtro = delegacion.filtro(hilo);
        }
        let aparte = pedido.revisor.is_some();
        let en_un_texto = pedido.formato.as_deref() == Some(crate::recorrido::ESQUEMA);
        let suyo = Suyo { modo, modelo: pedido.modelo.clone(), esfuerzo: pedido.esfuerzo.clone() };
        let mut sesion = listo.motor.iniciar(pedido).map_err(motivo_motor)?;
        let mut curso = Curso {
            hilo,
            turno: listo.turno,
            ia: listo.ia,
            sabe: listo.sabe,
            texto: String::new(),
            desde: Instant::now(),
            llego: Instant::now(),
            pendientes,
            de_conectores,
            aprobadas: Vec::new(),
            en_curso: HashMap::new(),
            recibio: false,
            ofrecido: None,
            miro: Some(Instant::now()),
            aparte,
            en_un_texto,
            sitio: listo.sitio,
        };
        loop {
            if detenido() {
                self.servicios.capacidades.terminar(hilo);
                self.servicios.navegador.terminar(hilo);
                self.servicios.escritorio.terminar(hilo);
                self.parar_sesion(&mut *sesion, &mut curso)?;
                return Err(self.por_que_para());
            }
            self.contestar(&mut *sesion, &mut curso)?;
            self.ofrecer(&mut *sesion, &mut curso, &suyo)?;
            while let Some(Consulta { accion, motivo, del_filtro, contesta }) = abierta.siguiente() {
                self.volcar(&mut curso)?;
                let quien = if del_filtro { Quien::Filtro(contesta) } else { Quien::Conector(contesta) };
                match motivo {
                    Some(motivo) => {
                        self.preguntar(&mut *sesion, &accion, quien, (motivo, false, Vec::new()), &lugar, &mut curso)?;
                    }
                    None => {
                        self.decidir(&mut *sesion, &accion, quien, modo, &lugar, &mut curso)?;
                    }
                }
            }
            if curso.desde.elapsed() >= CADA_CUANTO_SE_GUARDA && !curso.en_un_texto {
                self.volcar_parte(&mut curso)?;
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
                    let quien = Quien::Ia(peticion.id);
                    self.decidir(&mut *sesion, &peticion.accion, quien, modo, &lugar, &mut curso)?;
                }
                EventoMotor::Limite { reinicio, .. } => {
                    self.volcar(&mut curso)?;
                    return Err(Motivo::SinCuota { reinicio: self.anotar_limite(listo.ia, reinicio, detenido) });
                }
                EventoMotor::Error(mut detalle) => {
                    self.volcar(&mut curso)?;
                    if self.repo.olvidar_sesion(hilo, listo.turno, listo.ia).map_err(fallo)? {
                        detalle.push_str(OLVIDO);
                    }
                    return Err(Motivo::Error(detalle));
                }
                EventoMotor::Fin => return self.volcar(&mut curso),
                otro => self.anotar(otro, &mut curso)?,
            }
        }
    }

    /// Lo que la persona escribe mientras la IA trabaja le llega sin cortarla, si esa CLI lo admite. Si no, le toca al
    /// acabar, como siempre. Ver ADR 0062.
    fn ofrecer(&self, sesion: &mut dyn Sesion, curso: &mut Curso, suyo: &Suyo) -> Result<(), Motivo> {
        let toca = curso.miro.is_some_and(|m| m.elapsed() >= CADA_CUANTO_SE_OFRECE);
        if !toca || !curso.recibio || curso.aparte || curso.ofrecido.is_some() {
            return Ok(());
        }
        curso.miro = Some(Instant::now());
        // Mientras se decide, nadie lo quita.
        let mut ofrecidos = self.ofrecidos();
        let Some(sigue) = self.repo.cola(curso.hilo).map_err(fallo)?.into_iter().next() else { return Ok(()) };
        let e = &sigue.envio;
        let igual = |pide: &Option<String>, lleva: &Option<String>| pide.is_none() || pide == lleva;
        let cabe = sigue.autor == Autor::Persona
            && e.modo == suyo.modo
            && e.ia.is_none_or(|ia| ia == curso.ia)
            && igual(&e.modelo, &suyo.modelo)
            && igual(&e.esfuerzo, &suyo.esfuerzo)
            && e.imagenes.is_empty()
            && e.formato.is_none()
            && e.revisor.is_none()
            // Una orden de la CLI va sola.
            && !e.texto.trim_start().starts_with('/');
        if !cabe {
            return Ok(());
        }
        match sesion.agregar(&sigue.id.to_string(), &e.texto) {
            Ok(true) => {
                ofrecidos.insert(curso.hilo, sigue.id);
                curso.ofrecido = Some(sigue);
            }
            Ok(false) => {}
            // Se cerró: lo dice `siguiente`.
            Err(_) => curso.miro = None,
        }
        Ok(())
    }

    fn agregado(&self, curso: &mut Curso) -> Result<(), Motivo> {
        let Some(EnCola { id, envio, .. }) = curso.ofrecido.take() else { return Ok(()) };
        self.volcar(curso)?;
        let eventos =
            self.repo.agregado(curso.hilo, curso.turno, id, &Contenido::Agregado(envio.texto)).map_err(fallo)?;
        self.ofrecidos().remove(&curso.hilo);
        self.publicar(curso.hilo, eventos, None);
        self.anunciar(Aviso::HiloCola { hilo: curso.hilo });
        Ok(())
    }

    /// Preguntar la hora a la IA puede tardar medio minuto: `detener` no lo espera.
    fn anotar_limite(&self, ia: Ia, reinicio: Option<i64>, detenido: impl Fn() -> bool) -> Option<i64> {
        let (enviar, recibir) = mpsc::channel();
        let cuotas = self.servicios.cuotas.clone();
        thread::spawn(move || enviar.send(cuotas.anotar_limite(ia, reinicio)));
        loop {
            match recibir.recv_timeout(PASO) {
                Ok(hasta) => return hasta.ok().flatten(),
                Err(mpsc::RecvTimeoutError::Timeout) if !detenido() => {}
                Err(_) => return None,
            }
        }
    }

    /// Guarda lo que no cambia el rumbo del turno.
    fn anotar(&self, evento: EventoMotor, curso: &mut Curso) -> Result<(), Motivo> {
        let contenido = match evento {
            EventoMotor::Texto(texto) => {
                if curso.texto.is_empty() {
                    curso.desde = Instant::now();
                }
                curso.llego = Instant::now();
                curso.texto.push_str(&texto);
                return Ok(());
            }
            EventoMotor::Agregado(_) => return self.agregado(curso),
            EventoMotor::NoAgregado(_) => {
                self.ofrecidos().remove(&curso.hilo);
                (curso.ofrecido, curso.miro) = (None, None);
                return Ok(());
            }
            EventoMotor::Sesion(id) => {
                curso.recibio = true;
                let Curso { hilo, turno, ia, ref sabe, .. } = *curso;
                if curso.aparte {
                    return self.repo.recibio_aparte(turno).map_err(fallo);
                }
                return self.repo.guardar_sesion(hilo, turno, ia, &id, sabe).map_err(fallo);
            }
            EventoMotor::Cuota(ventanas) => {
                let _ = self.servicios.cuotas.anotar(curso.ia, &ventanas);
                return Ok(());
            }
            EventoMotor::Leyo { rutas, sola } => {
                let como = if sola { Como::Sola } else { Como::Abierta };
                let Curso { ref sitio, turno, ia, .. } = *curso;
                self.servicios.instrucciones.anotar(&Lectura { sitio, turno, ia, rutas: &rutas, como });
                return Ok(());
            }
            EventoMotor::AccionInicia { id, que } => {
                curso.en_curso.insert(id.clone(), pesado(&que));
                Contenido::AccionInicia { id, que: guardable(&con_su_nombre(&que, &curso.de_conectores)) }
            }
            EventoMotor::AccionTermina { id, bien, salida } => {
                // No todas las CLI dicen el comando entero: si ya no corre nada, tampoco lo pesado.
                let era = curso.en_curso.remove(&id).unwrap_or(false);
                if !curso.en_curso.values().any(|p| *p) && (era || curso.en_curso.is_empty()) {
                    self.servicios.turnos.soltar(DeQuien::Hilo(curso.hilo));
                }
                Contenido::AccionTermina { id, bien, salida: guardable(&salida) }
            }
            EventoMotor::ConFormato(dicho) => con_formato(&dicho),
            EventoMotor::ImagenesSinVer => Contenido::ImagenesSinVer,
            EventoMotor::Consumo(consumo) => Contenido::Consumo(consumo),
            EventoMotor::Uso(uso) => Contenido::Uso(uso),
            EventoMotor::Contexto { usados, ventana } => Contenido::Contexto { usados, ventana },
            _ => return Ok(()),
        };
        self.volcar(curso)?;
        self.guardar(curso.hilo, curso.turno, &[contenido], None).map_err(fallo)
    }

    /// Guarda lo que ya llegó, hasta la última palabra completa y sin partir un secreto.
    fn volcar_parte(&self, curso: &mut Curso) -> Result<(), Motivo> {
        curso.desde = Instant::now();
        let lleno = curso.texto.len() >= TEXTO_MAXIMO;
        let corte = if curso.llego.elapsed() >= PAUSA {
            curso.texto.len()
        } else {
            curso.texto.rfind(char::is_whitespace).unwrap_or(0)
        };
        if corte > 0 && !a_medio_secreto(&curso.texto[..corte]) {
            let resto = curso.texto.split_off(corte);
            self.volcar(curso)?;
            curso.texto = resto;
        } else if lleno {
            // Una llave privada abierta sigue abierta: lo que falta de ella también se tapa.
            let llave = curso.texto.rfind("-----BEGIN ").and_then(|i| curso.texto[i..].lines().next());
            let resto = llave.map(|cabecera| format!("{cabecera}\n")).unwrap_or_default();
            self.volcar(curso)?;
            curso.texto = if a_medio_secreto(&resto) { resto } else { String::new() };
        }
        Ok(())
    }

    /// Lo que no está guardado en Git; si todo lo está, desde que nació la copia.
    fn revision(&self, hilo: &Hilo, cual: Revisor) -> Result<Revision, Motivo> {
        let proyecto = self.proyecto(hilo.proyecto).map_err(fallo)?;
        let carpeta = self.carpeta(hilo, &proyecto)?;
        let suelto = self.servicios.git.cambios(&carpeta, None).is_ok_and(|c| c.total > 0);
        let desde = if suelto { None } else { self.repo.desde(hilo.id).map_err(fallo)? };
        Ok(Revision { cual, desde })
    }

    fn volcar(&self, curso: &mut Curso) -> Result<(), Motivo> {
        if curso.texto.is_empty() {
            return Ok(());
        }
        let texto = std::mem::take(&mut curso.texto);
        // La CLI que no admite formatos lo escribe en su respuesta.
        let recorrido = if curso.en_un_texto { crate::recorrido::leido(&texto) } else { None };
        let texto = recorrido.map_or_else(|| Contenido::Texto(guardable(&texto)), Contenido::Recorrido);
        self.guardar(curso.hilo, curso.turno, &[texto], None).map_err(fallo)
    }

    fn decidir(
        &self,
        sesion: &mut dyn Sesion,
        accion: &Accion,
        quien: Quien,
        modo: Modo,
        lugar: &Lugar,
        curso: &mut Curso,
    ) -> Result<(), Motivo> {
        // De un conector se pregunta al usarlo, con lo que se le manda a la vista; no dos veces.
        if matches!(accion, Accion::Herramienta { nombre } if curso.de_conectores.iter().any(|n| n.clave == *nombre)) {
            return responder(sesion, quien, Decision::Permitir);
        }
        if matches!(quien, Quien::Ia(_))
            && let Some(donde) = curso.aprobadas.iter().position(|a| es_la_misma(a, accion))
        {
            curso.aprobadas.remove(donde);
            return responder(sesion, quien, Decision::Permitir);
        }
        match self.servicios.permisos.evaluar(modo, accion, lugar) {
            Veredicto::Permitir => responder(sesion, quien, Decision::Permitir),
            Veredicto::Negar { motivo } => responder(sesion, quien, negar(&motivo)),
            Veredicto::Preguntar { motivo, recordable, programas } => {
                self.preguntar(sesion, accion, quien, (motivo, recordable, programas), lugar, curso)
            }
        }
    }

    fn preguntar(
        &self,
        sesion: &mut dyn Sesion,
        accion: &Accion,
        quien: Quien,
        (motivo, recordable, programas): (String, bool, Vec<String>),
        lugar: &Lugar,
        curso: &mut Curso,
    ) -> Result<(), Motivo> {
        let permisos = &self.servicios.permisos;
        let pedida = permisos.pedir(curso.hilo, lugar.proyecto, accion, &motivo, recordable, &programas);
        let Ok(solicitud) = pedida else {
            return responder(sesion, quien, negar(&motivo));
        };
        // Mientras la persona contesta, que otro aproveche.
        if matches!(quien, Quien::Ia(_)) && es_pesada(accion) {
            self.servicios.turnos.soltar(DeQuien::Hilo(curso.hilo));
        }
        let accion = accion.clone();
        curso.pendientes.push(Pendiente { solicitud: solicitud.id, quien, motivo, desde: Instant::now(), accion });
        let contenido = Contenido::Permiso(solicitud);
        self.guardar(curso.hilo, curso.turno, &[contenido], Some(Estado::EsperaPermiso)).map_err(fallo)
    }

    /// Pasa a la IA lo que ya se decidió, después de guardarlo.
    fn contestar(&self, sesion: &mut dyn Sesion, curso: &mut Curso) -> Result<(), Motivo> {
        let mut indice = 0;
        while indice < curso.pendientes.len() {
            let Pendiente { solicitud, quien, desde, .. } = &curso.pendientes[indice];
            // La CLI deja de esperar a su herramienta: un sí más tarde ya no haría nada.
            if matches!(quien, Quien::Conector(_) | Quien::Filtro(_)) && desde.elapsed() > PLAZO {
                let _ = self.servicios.permisos.vencer_una(*solicitud);
            }
            let respuesta = match self.servicios.permisos.respuesta(curso.pendientes[indice].solicitud) {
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
            let mut dicho = None;
            if curso.pendientes[indice].es_pregunta() && respuesta == Respuesta::Permitida {
                let leido = self.servicios.permisos.contestado(solicitud);
                dicho = Some(leido.map_err(|e| Motivo::Error(format!("No pude leer tu respuesta: {e:?}")))?);
            }
            // En la conversación, sin secretos; a la IA que preguntó, como lo escribió.
            let guardar = |r: &Vec<String>| r.iter().map(|t| guardable(t)).collect();
            let contestado = dicho.as_ref().map(|dicho: &Vec<Vec<String>>| Contenido::Contestado {
                solicitud,
                respuestas: dicho.iter().map(guardar).collect(),
            });
            let resuelto = Contenido::PermisoResuelto { solicitud, respuesta };
            let contenidos: Vec<Contenido> = contestado.into_iter().chain([resuelto]).collect();
            self.guardar(curso.hilo, curso.turno, &contenidos, estado).map_err(fallo)?;
            let pendiente = curso.pendientes.remove(indice);
            let decision = match (respuesta, dicho) {
                (Respuesta::Permitida, Some(dicho)) => Decision::Contestar(dicho),
                (Respuesta::Permitida, None) => Decision::Permitir,
                _ if pendiente.es_pregunta() => Decision::Negar { motivo: SIN_CONTESTAR.into() },
                (Respuesta::Negada | Respuesta::Vencida, _) => negar(&pendiente.motivo),
            };
            if decision == Decision::Permitir && matches!(pendiente.quien, Quien::Filtro(_)) {
                curso.aprobadas.push(pendiente.accion.clone());
            }
            if decision == Decision::Permitir && matches!(pendiente.quien, Quien::Ia(_)) && es_pesada(&pendiente.accion)
            {
                self.servicios.turnos.volver(DeQuien::Hilo(curso.hilo));
            }
            responder(sesion, pendiente.quien, decision)?;
        }
        Ok(())
    }

    /// Interrumpe y recoge lo que la IA alcance a decir antes de cerrar.
    fn parar_sesion(&self, sesion: &mut dyn Sesion, curso: &mut Curso) -> Result<(), Motivo> {
        let _ = sesion.interrumpir();
        let hasta = Instant::now() + PARA_CERRAR;
        while Instant::now() < hasta {
            match sesion.siguiente(PASO) {
                Ok(Some(evento)) if evento.termina() => break,
                Ok(Some(EventoMotor::Permiso(peticion))) => {
                    let _ = sesion.responder(&peticion.id, negar("el turno se está deteniendo"));
                }
                Ok(Some(evento)) => self.anotar(evento, curso)?,
                Ok(None) => {}
                Err(_) => break,
            }
        }
        self.volcar(curso)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tope_de_turnos_sin_la_persona() {
        let cada = |minutos: i64, n: i64| (0..n).map(|i| i * minutos * 60_000).collect::<Vec<_>>();
        assert!(son_demasiados(&cada(1, 5), 5 * 60_000) && !son_demasiados(&cada(1, 4), 5 * 60_000));
        assert!(son_demasiados(&cada(20, 20), 400 * 60_000) && !son_demasiados(&cada(20, 19), 400 * 60_000));
        assert!(!son_demasiados(&cada(300, 20), 6000 * 60_000));
    }

    #[test]
    fn recortar_no_deja_media_llave() {
        // Al taparse encoge tanto que el corte queda a la vista.
        let salida = guardable(&format!("password={} ", "a1B2".repeat(75)).repeat(1000));
        assert!(!salida.contains("a1B2") && salida.len() < TEXTO_MAXIMO, "{}", salida.len());
        assert!(salida.ends_with("KB]"));
        assert_eq!(guardable("corto"), "corto");
    }

    #[test]
    fn reconoce_un_secreto_a_medias() {
        let llave = "-----BEGIN PRIVATE KEY-----\nabc\ndef";
        for abierto in ["usa password=", "DB_PASSWORD", "el token: ", "Bearer", "empieza con sk-", "AKIA", llave] {
            assert!(a_medio_secreto(abierto), "{abierto}");
        }
        for cerrado in ["", "Ya casi termino", "¿Cuál prefieres?", "-----END PRIVATE KEY-----"] {
            assert!(!a_medio_secreto(cerrado), "{cerrado}");
        }
    }
}
