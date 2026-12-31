//! Une el proceso de una CLI con el traductor de su formato.

use crate::proceso::{Arranque, Llegada, Proceso};
use contratos::motores::{Decision, ErrorMotor, EventoMotor, Sesion};
use serde_json::Value;
use std::collections::VecDeque;
#[cfg(all(test, unix))]
use std::path::Path;
use std::time::{Duration, Instant};

/// Lo que resulta de leer un mensaje: novedades para la app y respuestas para la CLI.
#[derive(Debug, Default, PartialEq)]
pub struct Paso {
    pub eventos: Vec<EventoMotor>,
    pub enviar: Vec<Value>,
}

/// Lo único que cambia entre una IA y otra. No toca procesos, archivos ni reloj.
pub trait Traductor: Send {
    fn argumentos(&self) -> Vec<String>;
    /// Primeros mensajes, en cuanto abre la CLI.
    fn abrir(&mut self) -> Vec<Value>;
    fn leer(&mut self, mensaje: &Value) -> Paso;
    /// Vacío si ese permiso no está pendiente.
    fn responder(&mut self, permiso: &str, decision: &Decision) -> Vec<Value>;
    fn interrumpir(&mut self) -> Vec<Value>;
    /// Vacío si no recibe nada a media tarea, o ahora no.
    fn agregar(&mut self, _id: &str, _texto: &str) -> Vec<Value> {
        Vec::new()
    }
    /// Si lee también lo que la CLI escribe como error: cada línea le llega como `{AVISO: "…"}`.
    fn quiere_avisos(&self) -> bool {
        false
    }
    /// Si el error con que acabó es que falta iniciar sesión.
    fn falta_sesion(&self) -> bool {
        false
    }
    /// La CLI lleva ese tiempo sin decir nada.
    fn en_silencio(&mut self, _callada: Duration) -> Vec<EventoMotor> {
        Vec::new()
    }
    /// Lo que quedaba a medias cuando la CLI cerró.
    fn al_cerrar(&mut self) -> Vec<EventoMotor> {
        Vec::new()
    }
}

pub struct SesionCli<T: Traductor> {
    traductor: T,
    proceso: Option<Proceso>,
    pendientes: VecDeque<EventoMotor>,
    terminada: bool,
    /// Cuándo dijo algo por última vez.
    oido: Instant,
}

impl<T: Traductor> SesionCli<T> {
    #[cfg(all(test, unix))]
    pub fn abrir(programa: &str, carpeta: &Path, quitar_entorno: &[&str], traductor: T) -> Result<Self, ErrorMotor> {
        let argumentos = traductor.argumentos();
        let arranque = Arranque { argumentos, quitar_entorno, ..Arranque::nuevo(programa, carpeta) };
        Self::abrir_con(&arranque, traductor)
    }

    /// Con argumentos propios, para abrir la CLI a través de otro programa.
    pub fn abrir_con(arranque: &Arranque<'_>, mut traductor: T) -> Result<Self, ErrorMotor> {
        let proceso = Proceso::abrir_con(arranque, traductor.quiere_avisos())?;
        for mensaje in traductor.abrir() {
            proceso.enviar(&mensaje);
        }
        Ok(Self {
            traductor,
            proceso: Some(proceso),
            pendientes: VecDeque::new(),
            terminada: false,
            oido: Instant::now(),
        })
    }

    fn cerrar(&mut self) {
        if let Some(mut proceso) = self.proceso.take() {
            proceso.despedir();
        }
    }

    fn enviar(&self, mensajes: Vec<Value>) -> Result<(), ErrorMotor> {
        let proceso = self.proceso.as_ref().ok_or(ErrorMotor::SesionCerrada)?;
        mensajes.iter().for_each(|m| proceso.enviar(m));
        Ok(())
    }
}

impl<T: Traductor> Drop for SesionCli<T> {
    fn drop(&mut self) {
        // A medias se corta de inmediato; si ya terminó, se le da tiempo de guardar.
        if self.terminada {
            self.cerrar();
        }
    }
}

impl<T: Traductor> Sesion for SesionCli<T> {
    fn siguiente(&mut self, espera: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
        if self.terminada {
            self.cerrar();
            return Err(ErrorMotor::SesionCerrada);
        }
        let hasta = Instant::now() + espera;
        loop {
            if let Some(evento) = self.pendientes.pop_front() {
                if evento.termina() {
                    self.pendientes.clear();
                    self.terminada = true;
                }
                if matches!(evento, EventoMotor::Error(_)) && self.traductor.falta_sesion() {
                    return Err(ErrorMotor::SinSesion);
                }
                return Ok(Some(evento));
            }
            let proceso = self.proceso.as_mut().ok_or(ErrorMotor::SesionCerrada)?;
            match proceso.recibir(hasta.saturating_duration_since(Instant::now())) {
                Llegada::Mensaje(mensaje) => {
                    self.oido = Instant::now();
                    let paso = self.traductor.leer(&mensaje);
                    paso.enviar.iter().for_each(|m| proceso.enviar(m));
                    self.pendientes.extend(paso.eventos);
                    if self.pendientes.is_empty() && Instant::now() >= hasta {
                        return Ok(None);
                    }
                }
                Llegada::Nada => {
                    self.pendientes.extend(self.traductor.en_silencio(self.oido.elapsed()));
                    if self.pendientes.is_empty() {
                        return Ok(None);
                    }
                }
                Llegada::Cerro => {
                    let motivo = proceso.motivo();
                    self.pendientes.extend(self.traductor.al_cerrar());
                    if !self.pendientes.iter().any(EventoMotor::termina) {
                        self.pendientes.push_back(EventoMotor::Error(format!("La IA se cerró sin terminar. {motivo}")));
                    }
                }
            }
        }
    }

    fn responder(&mut self, permiso: &str, decision: Decision) -> Result<(), ErrorMotor> {
        if self.terminada {
            return Err(ErrorMotor::SesionCerrada);
        }
        let mensajes = self.traductor.responder(permiso, &decision);
        if mensajes.is_empty() {
            return Err(ErrorMotor::PermisoVencido);
        }
        self.enviar(mensajes)
    }

    fn interrumpir(&mut self) -> Result<(), ErrorMotor> {
        if self.terminada {
            return Err(ErrorMotor::SesionCerrada);
        }
        let mensajes = self.traductor.interrumpir();
        self.enviar(mensajes)
    }

    fn agregar(&mut self, id: &str, texto: &str) -> Result<bool, ErrorMotor> {
        // Si ya hay un final por leer, no se le alcanza a decir nada.
        if self.terminada || self.pendientes.iter().any(EventoMotor::termina) {
            return Ok(false);
        }
        let mensajes = self.traductor.agregar(id, texto);
        let va = !mensajes.is_empty();
        self.enviar(mensajes)?;
        Ok(va)
    }
}

#[cfg(all(test, unix))]
mod pruebas {
    use super::*;
    use contratos::motores::SolicitudPermiso;
    use contratos::permisos::Accion;
    use serde_json::json;
    use std::process::Command;

    struct Eco(&'static str);

    impl Traductor for Eco {
        fn argumentos(&self) -> Vec<String> {
            vec!["-c".into(), self.0.into()]
        }
        fn abrir(&mut self) -> Vec<Value> {
            vec![json!({"hola": 1})]
        }
        fn leer(&mut self, m: &Value) -> Paso {
            let evento = match m["t"].as_str() {
                Some("texto") => EventoMotor::Texto(m["v"].to_string()),
                Some("permiso") => EventoMotor::Permiso(SolicitudPermiso {
                    id: "p".into(),
                    accion: Accion::Desconocida { que: "x".into() },
                }),
                Some("fin") => EventoMotor::Fin,
                _ => return Paso::default(),
            };
            Paso { eventos: vec![evento], enviar: vec![] }
        }
        fn responder(&mut self, permiso: &str, decision: &Decision) -> Vec<Value> {
            if permiso == "p" { vec![json!({"si": *decision == Decision::Permitir})] } else { vec![] }
        }
        fn interrumpir(&mut self) -> Vec<Value> {
            vec![json!({"alto": true})]
        }
        fn falta_sesion(&self) -> bool {
            self.0.contains("sin sesión")
        }
    }

    fn sesion(guion: &'static str) -> SesionCli<Eco> {
        SesionCli::abrir("sh", Path::new("/"), &[], Eco(guion)).unwrap()
    }

    fn todo(sesion: &mut SesionCli<Eco>) -> Vec<EventoMotor> {
        std::iter::from_fn(|| sesion.siguiente(Duration::from_secs(10)).ok().flatten()).collect()
    }

    #[test]
    fn ignora_lo_que_no_es_json() {
        let mut s = sesion(r#"echo aviso; echo '{"t":"nuevo"}'; echo '{"t":"texto","v":1}'; echo '{"t":"fin"}'"#);
        assert_eq!(todo(&mut s), vec![EventoMotor::Texto("1".into()), EventoMotor::Fin]);
        assert_eq!(s.siguiente(Duration::ZERO), Err(ErrorMotor::SesionCerrada));
    }

    #[test]
    fn cerrarse_sin_terminar_es_un_error_con_motivo() {
        let mut s = sesion("echo se rompió >&2; exit 3");
        let eventos = todo(&mut s);
        assert!(matches!(&eventos[..], [EventoMotor::Error(d)] if d.contains("se rompió")), "{eventos:?}");
    }

    #[test]
    fn dice_que_falta_iniciar_sesion() {
        assert_eq!(sesion("echo sin sesión >&2").siguiente(Duration::from_secs(10)), Err(ErrorMotor::SinSesion));
    }

    /// El aviso de Linux va atado al hilo que abrió la CLI: acabarlo equivale a que muera la app.
    #[cfg(target_os = "linux")]
    #[test]
    fn si_la_app_muere_la_cli_tambien() {
        let id = std::thread::spawn(|| {
            let mut s = sesion(r#"echo "{\"t\":\"texto\",\"v\":$$}"; sleep 300"#);
            let Ok(Some(EventoMotor::Texto(id))) = s.siguiente(Duration::from_secs(10)) else { panic!() };
            assert!(vive(&id));
            std::mem::forget(s);
            id
        });
        assert!(espera_que_muera(&id.join().unwrap()));
    }

    #[test]
    fn el_permiso_va_y_viene() {
        let guion = r#"read a; echo '{"t":"permiso"}'; read r; case "$r" in *true*) echo '{"t":"texto","v":"dejaron"}';; esac; echo '{"t":"fin"}'"#;
        let mut s = sesion(guion);
        assert!(matches!(s.siguiente(Duration::from_secs(10)), Ok(Some(EventoMotor::Permiso(_)))));
        assert_eq!(s.responder("otro", Decision::Permitir), Err(ErrorMotor::PermisoVencido));
        s.responder("p", Decision::Permitir).unwrap();
        assert_eq!(todo(&mut s).len(), 2);
    }

    #[test]
    fn sin_novedades_no_es_un_error() {
        assert_eq!(sesion("sleep 30").siguiente(Duration::from_millis(50)), Ok(None));
    }

    fn vive(id: &str) -> bool {
        let salida = Command::new("ps").args(["-o", "stat=", "-p", id]).output().unwrap().stdout;
        !salida.is_empty() && !salida.starts_with(b"Z")
    }

    fn espera_que_muera(id: &str) -> bool {
        (0..100).any(|_| {
            std::thread::sleep(Duration::from_millis(20));
            !vive(id)
        })
    }

    #[test]
    fn al_soltarla_no_queda_nada_abierto() {
        let mut s = sesion(r#"sleep 300 & echo "{\"t\":\"texto\",\"v\":$!}"; wait"#);
        let Ok(Some(EventoMotor::Texto(id))) = s.siguiente(Duration::from_secs(10)) else { panic!() };
        assert!(vive(&id));
        drop(s);
        assert!(espera_que_muera(&id));
    }

    #[test]
    fn cierra_tambien_lo_que_se_fue_a_otra_sesion() {
        let guion = r#"setsid sleep 300 & sleep 0.2; echo "{\"t\":\"texto\",\"v\":$!}"; "#;
        let mut a_medias = sesion(Box::leak(format!("{guion} wait").into_boxed_str()));
        let Ok(Some(EventoMotor::Texto(id))) = a_medias.siguiente(Duration::from_secs(10)) else { panic!() };
        assert!(vive(&id));
        drop(a_medias);
        assert!(espera_que_muera(&id));

        let mut completa =
            sesion(Box::leak(format!(r#"{guion} echo '{{"t":"fin"}}'; read a; read b"#).into_boxed_str()));
        let eventos = todo(&mut completa);
        let EventoMotor::Texto(id) = &eventos[0] else { panic!() };
        assert!(espera_que_muera(id));
    }

    #[test]
    fn respeta_la_espera_aunque_lleguen_mensajes_sin_novedades() {
        let mut s = sesion(r#"while :; do echo '{"t":"nada"}'; done"#);
        let inicio = Instant::now();
        assert_eq!(s.siguiente(Duration::from_millis(300)), Ok(None));
        assert!(inicio.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn una_linea_sin_fin_acaba_el_turno() {
        let mut s = sesion("head -c 40000000 /dev/zero | tr '\\0' x; sleep 300");
        let inicio = Instant::now();
        assert!(matches!(s.siguiente(Duration::from_secs(20)), Ok(Some(EventoMotor::Error(_)))));
        assert!(inicio.elapsed() < Duration::from_secs(15));
    }

    #[test]
    fn terminar_tambien_cierra_lo_que_quedo_de_fondo() {
        let mut s = sesion(r#"sleep 300 & echo "{\"t\":\"texto\",\"v\":$!}"; echo '{"t":"fin"}'"#);
        let eventos = todo(&mut s);
        let EventoMotor::Texto(id) = &eventos[0] else { panic!() };
        assert!(espera_que_muera(id));
    }
}
