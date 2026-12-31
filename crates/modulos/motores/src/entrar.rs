//! Entrar en la cuenta de cada IA sin abrir una terminal. La página es la oficial y la sesión la guarda su programa: por
//! aquí no pasa ninguna contraseña ni llave (ADR 0070).

use crate::adaptadores::{base64, locales::pedir_como};
use crate::proceso::{Arranque, Cerrado, Llegada, Proceso};
use contratos::motores::{Entrada, ErrorMotor, PasoEntrada};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

/// Lo que tarda alguien en buscar su contraseña y su segundo paso.
const PARA_ENTRAR: Duration = Duration::from_secs(10 * 60);
const ARRANCAR: Duration = Duration::from_secs(30);

type Paso = Result<PasoEntrada, ErrorMotor>;

/// Codex y Antigravity: se les pide por el mismo canal con que trabajan.
pub struct PorRpc {
    proceso: Proceso,
    leer: fn(&Value) -> Option<Paso>,
}

impl PorRpc {
    pub fn nueva(
        arranque: &Arranque<'_>,
        preguntas: &[Value],
        leer: fn(&Value) -> Option<Paso>,
    ) -> Result<Self, ErrorMotor> {
        let proceso = Proceso::abrir(arranque)?;
        preguntas.iter().for_each(|p| proceso.enviar(p));
        Ok(Self { proceso, leer })
    }
}

impl Entrada for PorRpc {
    fn siguiente(&mut self, espera: Duration) -> Result<Option<PasoEntrada>, ErrorMotor> {
        let hasta = Instant::now() + espera;
        loop {
            match self.proceso.recibir(hasta.saturating_duration_since(Instant::now())) {
                Llegada::Mensaje(m) => {
                    if let Some(paso) = (self.leer)(&m) {
                        return paso.map(Some);
                    }
                }
                Llegada::Nada => return Ok(None),
                Llegada::Cerro => return Err(se_cerro(self.proceso.motivo())),
            }
        }
    }
}

/// Copilot: su propio comando para entrar. Abre la página él, o escribe un código si cree que no hay navegador.
pub struct PorPrograma {
    proceso: Proceso,
    aviso: bool,
    codigo: Option<String>,
}

impl PorPrograma {
    pub fn nueva(arranque: &Arranque<'_>) -> Result<Self, ErrorMotor> {
        Ok(Self { proceso: Proceso::abrir_con(arranque, true)?, aviso: false, codigo: None })
    }
}

impl Entrada for PorPrograma {
    fn siguiente(&mut self, espera: Duration) -> Result<Option<PasoEntrada>, ErrorMotor> {
        if !std::mem::replace(&mut self.aviso, true) {
            return Ok(Some(PasoEntrada::SuPagina));
        }
        let hasta = Instant::now() + espera;
        loop {
            match self.proceso.linea(hasta.saturating_duration_since(Instant::now())) {
                Ok(Some(linea)) => {
                    if self.codigo.is_none()
                        && let Some(codigo) = codigo_de(&linea)
                    {
                        self.codigo = Some(codigo.clone());
                        return Ok(Some(PasoEntrada::Pagina { url: DE_GITHUB.into(), codigo: Some(codigo) }));
                    }
                }
                Ok(None) => return Ok(None),
                Err(Cerrado) => {
                    // Cierra sus tubos un instante antes de acabar.
                    while Instant::now() < hasta && self.proceso.acabo().is_none() {
                        thread::sleep(Duration::from_millis(20));
                    }
                    return match self.proceso.acabo() {
                        None => Ok(None),
                        Some(true) => Ok(Some(PasoEntrada::Dentro)),
                        Some(false) => Err(se_cerro(self.proceso.motivo())),
                    };
                }
            }
        }
    }
}

const DE_GITHUB: &str = "https://github.com/login/device";

/// `ABCD-1234`, como los da GitHub. Puede venir pegado a los códigos de color de una terminal.
fn codigo_de(linea: &str) -> Option<String> {
    let suya = |b: &u8| b.is_ascii_uppercase() || b.is_ascii_digit();
    let sigue = |b: Option<&u8>| b.is_some_and(|b| suya(b) || *b == b'-');
    let bytes = linea.as_bytes();
    let sirve = |i: &usize| {
        let parte = &bytes[*i..i + 9];
        let bien = parte.iter().enumerate().all(|(n, b)| if n == 4 { *b == b'-' } else { suya(b) });
        bien && !sigue(i.checked_sub(1).map(|a| &bytes[a])) && !sigue(bytes.get(i + 9))
    };
    (0..bytes.len().saturating_sub(8)).find(sirve).map(|i| linea[i..i + 9].into())
}

/// El servidor de OpenCode, solo para este equipo y con una contraseña que dura lo que él.
pub struct Servicio {
    _proceso: Proceso,
    puerto: u16,
    quien: String,
}

impl Servicio {
    pub fn abrir(programa: &str, usuario: &str) -> Result<Self, ErrorMotor> {
        let mut azar = [0u8; 24];
        getrandom::fill(&mut azar).map_err(|e| ErrorMotor::Falla(e.to_string()))?;
        let clave: String = azar.iter().map(|b| format!("{b:02x}")).collect();
        let suyo = [("OPENCODE_SERVER_PASSWORD".into(), OsString::from(&clave))];
        let carpeta = std::env::temp_dir();
        let argumentos = ["serve", "--hostname", "127.0.0.1", "--port", "0"].map(String::from).to_vec();
        let arranque =
            Arranque { argumentos, agregar_entorno: &suyo, ..Arranque::nuevo(programa, Path::new(&carpeta)) };
        let mut proceso = Proceso::abrir(&arranque)?;
        let hasta = Instant::now() + ARRANCAR;
        while Instant::now() < hasta {
            match proceso.linea(hasta.saturating_duration_since(Instant::now())) {
                Ok(Some(linea)) => {
                    if let Some(puerto) = puerto_de(&linea) {
                        let quien = base64(format!("{usuario}:{clave}").as_bytes());
                        return Ok(Self { _proceso: proceso, puerto, quien });
                    }
                }
                Ok(None) => break,
                Err(Cerrado) => return Err(se_cerro(proceso.motivo())),
            }
        }
        Err(sin_respuesta())
    }

    pub fn pedir(&self, espera: Duration, ruta: &str, cuerpo: Option<Value>) -> Result<Value, ErrorMotor> {
        pedir_como(Some(&self.quien), espera, self.puerto, ruta, cuerpo).map_err(contesto_mal)
    }
}

fn puerto_de(linea: &str) -> Option<u16> {
    let resto = linea.split_once("http://127.0.0.1:")?.1;
    resto.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

/// OpenCode: primero da la página, y otra petición se queda esperando a que la persona termine.
pub struct PorServicio {
    pasos: Receiver<Paso>,
    /// Al soltarlo se cierra el servidor, y con él lo que esté esperando.
    _servicio: Servicio,
}

impl PorServicio {
    pub fn nueva(servicio: Servicio, cuenta: &'static str) -> Self {
        let (enviar, pasos) = mpsc::channel();
        let (puerto, quien) = (servicio.puerto, servicio.quien.clone());
        thread::spawn(move || {
            let pedir = |espera, ruta: &str, cuerpo| {
                pedir_como(Some(&quien), espera, puerto, ruta, cuerpo).map_err(contesto_mal)
            };
            let entrar = || {
                let formas = pedir(ARRANCAR, "/provider/auth", None)?;
                let metodo = forma_de(&formas[cuenta]).ok_or_else(|| {
                    ErrorMotor::NoDisponible("esta versión de OpenCode no deja entrar así. Actualízala".into())
                })?;
                let inicio = json!({"method": metodo, "inputs": {"deploymentType": "github.com"}});
                let ruta = format!("/provider/{cuenta}/oauth");
                let dado = pedir(ARRANCAR, &format!("{ruta}/authorize"), Some(inicio))?;
                enviar.send(leer_pagina(&dado)).ok();
                let listo = pedir(PARA_ENTRAR, &format!("{ruta}/callback"), Some(json!({"method": metodo})));
                // Lo que contesta si se canceló o venció no le dice nada a nadie.
                match listo {
                    Ok(Value::Bool(true)) => Ok(PasoEntrada::Dentro),
                    _ => Err(ErrorMotor::Falla("no se completó en la página".into())),
                }
            };
            let fin = entrar();
            enviar.send(fin).ok();
        });
        Self { pasos, _servicio: servicio }
    }
}

impl Entrada for PorServicio {
    fn siguiente(&mut self, espera: Duration) -> Result<Option<PasoEntrada>, ErrorMotor> {
        match self.pasos.recv_timeout(espera) {
            Ok(paso) => paso.map(Some),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(sin_respuesta()),
        }
    }
}

/// La primera que no pide una llave de API.
fn forma_de(formas: &Value) -> Option<usize> {
    formas.as_array()?.iter().position(|f| f["type"] == "oauth")
}

fn leer_pagina(dado: &Value) -> Paso {
    match (dado["url"].as_str(), dado["method"].as_str()) {
        (Some(url), Some("auto")) => {
            let codigo = dado["instructions"].as_str().and_then(codigo_de);
            Ok(PasoEntrada::Pagina { url: url.into(), codigo })
        }
        _ => {
            Err(ErrorMotor::NoDisponible("esta cuenta pide pegar algo a mano. Entra con «opencode auth login»".into()))
        }
    }
}

/// Lo que escribió, también si acabó mal: hay CLI que avisan así de que no hay nadie dentro.
pub fn dicho(arranque: &Arranque<'_>, limite: Duration) -> Result<String, ErrorMotor> {
    let mut proceso = Proceso::abrir(arranque)?;
    let hasta = Instant::now() + limite;
    let mut todo = String::new();
    loop {
        match proceso.linea(hasta.saturating_duration_since(Instant::now())) {
            Ok(Some(linea)) => todo.push_str(&linea),
            Ok(None) => return Err(sin_respuesta()),
            Err(Cerrado) => return Ok(todo),
        }
    }
}

/// `pro` → `Pro`.
pub fn plan(dicho: &str) -> String {
    let mut letras = dicho.chars();
    letras.next().map(|l| l.to_uppercase().chain(letras).collect()).unwrap_or_default()
}

pub fn sin_respuesta() -> ErrorMotor {
    ErrorMotor::NoDisponible("no contestó".into())
}

fn contesto_mal(que: String) -> ErrorMotor {
    ErrorMotor::NoDisponible(format!("contestó con un error ({que})"))
}

fn se_cerro(motivo: String) -> ErrorMotor {
    ErrorMotor::Falla(if motivo.is_empty() { "su programa se cerró antes de terminar".into() } else { motivo })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::{MotorAntigravity, MotorClaude, MotorCodex, MotorCopilot, MotorOpenCode};
    use contratos::motores::{ComoEntrar, Motor};
    use std::sync::Arc;

    #[test]
    fn rf_120_el_codigo_se_reconoce_entre_lo_que_escribe_su_programa() {
        for linea in [
            "First copy your one-time code: AB12-CD34\n",
            "{\"malacate_aviso\":\"Enter code \\u001b[1mAB12-CD34\\u001b[0m at https://github.com/login/device\"}",
            "Enter code: AB12-CD34",
        ] {
            assert_eq!(codigo_de(linea).as_deref(), Some("AB12-CD34"), "{linea}");
        }
        for nada in ["Waiting for authorization...", "copilot-cli 1.0-129", "version ABCD-12345", ""] {
            assert_eq!(codigo_de(nada), None, "{nada}");
        }
    }

    #[test]
    fn rf_120_opencode_solo_ofrece_lo_que_no_pide_llave_ni_pegar_nada() {
        assert_eq!(forma_de(&json!([{"type": "api"}, {"type": "oauth"}])), Some(1));
        assert_eq!(forma_de(&json!([{"type": "api"}])), None);
        let pagina = |metodo: &str| {
            leer_pagina(&json!({"url": DE_GITHUB, "method": metodo, "instructions": "Enter code: AB12-CD34"}))
        };
        let esperada = PasoEntrada::Pagina { url: DE_GITHUB.into(), codigo: Some("AB12-CD34".into()) };
        assert_eq!(pagina("auto"), Ok(esperada));
        assert!(pagina("code").is_err() && leer_pagina(&json!({})).is_err());
        assert_eq!(puerto_de("opencode server listening on http://127.0.0.1:4096\n"), Some(4096));
        assert_eq!(puerto_de("listening on http://10.0.0.2:4096"), None);
    }

    #[cfg(unix)]
    #[test]
    fn rf_120_opencode_da_la_pagina_y_avisa_al_terminar() {
        use std::io::{Read, Write};
        let escucha = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let puerto = escucha.local_addr().unwrap().port();
        let servidor = thread::spawn(move || {
            let contesta = [
                r#"{"github-copilot":[{"type":"oauth"}]}"#,
                r#"{"url":"https://github.com/login/device","method":"auto","instructions":"Enter code: AB12-CD34"}"#,
                "true",
            ];
            contesta.map(|dice| {
                let (mut tubo, _) = escucha.accept().unwrap();
                let mut pedido = [0u8; 2048];
                let n = tubo.read(&mut pedido).unwrap();
                write!(tubo, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{dice}", dice.len()).unwrap();
                String::from_utf8_lossy(&pedido[..n]).into_owned()
            })
        });
        let t = tempfile::tempdir().unwrap();
        let _proceso = Proceso::abrir(&Arranque::nuevo("cat", t.path())).unwrap();
        let mut entrada = PorServicio::nueva(Servicio { _proceso, puerto, quien: "eDp5".into() }, "github-copilot");
        let codigo = Some("AB12-CD34".into());
        assert_eq!(hasta(&mut entrada, 5), Ok(PasoEntrada::Pagina { url: DE_GITHUB.into(), codigo }));
        assert_eq!(hasta(&mut entrada, 5), Ok(PasoEntrada::Dentro));
        let pedidos = servidor.join().unwrap();
        for (pedido, ruta) in pedidos.iter().zip(["GET /provider/auth", "/oauth/authorize", "/oauth/callback"]) {
            assert!(pedido.contains(ruta) && pedido.contains("Authorization: Basic eDp5"), "{pedido}");
        }
    }

    fn hasta(entrada: &mut dyn Entrada, limite: u64) -> Result<PasoEntrada, ErrorMotor> {
        entrada.siguiente(Duration::from_secs(limite))?.ok_or_else(sin_respuesta)
    }

    #[cfg(unix)]
    fn guion(carpeta: &Path, dice: &str) -> String {
        use std::os::unix::fs::PermissionsExt;
        let ruta = carpeta.join("programa");
        std::fs::write(&ruta, format!("#!/bin/sh\n{dice}\n")).unwrap();
        std::fs::set_permissions(&ruta, std::fs::Permissions::from_mode(0o755)).unwrap();
        ruta.to_string_lossy().into_owned()
    }

    #[cfg(unix)]
    #[test]
    fn rf_120_el_programa_da_su_codigo_y_al_acabar_bien_ya_hay_sesion() {
        let t = tempfile::tempdir().unwrap();
        let bien = guion(t.path(), "echo 'Enter code AB12-CD34' >&2; sleep 0.3");
        let mut entrada = PorPrograma::nueva(&Arranque::nuevo(&bien, t.path())).unwrap();
        assert_eq!(hasta(&mut entrada, 5), Ok(PasoEntrada::SuPagina));
        let codigo = Some("AB12-CD34".into());
        assert_eq!(hasta(&mut entrada, 5), Ok(PasoEntrada::Pagina { url: DE_GITHUB.into(), codigo }));
        assert_eq!(hasta(&mut entrada, 5), Ok(PasoEntrada::Dentro));

        let mal = guion(t.path(), "echo 'Login failed: sin llavero' >&2; exit 1");
        let mut entrada = PorPrograma::nueva(&Arranque::nuevo(&mal, t.path())).unwrap();
        assert_eq!(hasta(&mut entrada, 5), Ok(PasoEntrada::SuPagina));
        assert!(matches!(hasta(&mut entrada, 5), Err(ErrorMotor::Falla(que)) if que.contains("sin llavero")));
    }

    #[cfg(unix)]
    #[test]
    fn rf_120_cancelar_cierra_el_programa() {
        let t = tempfile::tempdir().unwrap();
        let espera = guion(t.path(), "echo $$ > id; exec sleep 60");
        let mut entrada = PorPrograma::nueva(&Arranque::nuevo(&espera, t.path())).unwrap();
        assert_eq!(hasta(&mut entrada, 5), Ok(PasoEntrada::SuPagina));
        assert_eq!(entrada.siguiente(Duration::from_millis(500)), Ok(None));
        let id = std::fs::read_to_string(t.path().join("id")).unwrap();
        drop(entrada);
        assert!(!Path::new("/proc").join(id.trim()).exists() || cfg!(not(target_os = "linux")));
    }

    /// Los programas de verdad, sin cuenta: hasta donde le tocaría a la persona. No abre el navegador ni gasta.
    fn sin_cuenta(motor: &dyn Motor, cuenta: &str) -> PasoEntrada {
        let cuentas = motor.cuentas().unwrap();
        println!("{}: {cuentas:?}", motor.ia());
        let suya = cuentas.iter().find(|c| c.id == cuenta).unwrap();
        assert_ne!(suya.dentro, Some(true), "esta prueba es para un equipo sin cuentas");
        assert_eq!(suya.como, ComoEntrar::Boton);
        let mut entrada = motor.entrar(cuenta).unwrap();
        hasta(&mut *entrada, 60).unwrap()
    }

    fn nada() -> Arc<dyn contratos::aislamiento::Aislamiento> {
        Arc::new(crate::encerrada::pruebas::Nada)
    }

    #[test]
    #[ignore = "pide los programas instalados y sin sesión"]
    fn entrar_de_verdad_codex() {
        let motor = MotorCodex { aislamiento: nada() };
        let PasoEntrada::Pagina { url, codigo: None } = sin_cuenta(&motor, "chatgpt") else { panic!() };
        assert!(nucleo::se_puede_abrir(&url), "{}", url.split('?').next().unwrap());
    }

    #[test]
    #[ignore = "pide los programas instalados y sin sesión"]
    fn entrar_de_verdad_opencode() {
        let motor = MotorOpenCode::nuevo(nada());
        for (cuenta, con_codigo) in [("openai", false), ("github-copilot", true)] {
            let PasoEntrada::Pagina { url, codigo } = sin_cuenta(&motor, cuenta) else { panic!() };
            assert!(nucleo::se_puede_abrir(&url), "{}", url.split('?').next().unwrap());
            assert_eq!(codigo.is_some(), con_codigo, "{cuenta}");
        }
    }

    #[test]
    #[ignore = "pide los programas instalados y sin sesión"]
    fn entrar_de_verdad_copilot() {
        let motor = MotorCopilot { aislamiento: nada() };
        assert_eq!(sin_cuenta(&motor, "copilot"), PasoEntrada::SuPagina);
        // En GitHub no hay navegador que valga: da su código.
        let mut entrada = motor.entrar("copilot").unwrap();
        hasta(&mut *entrada, 5).unwrap();
        println!("después: {:?}", entrada.siguiente(Duration::from_secs(30)).map(|p| p.is_some()));
    }

    #[test]
    #[ignore = "pide los programas instalados y sin sesión"]
    fn entrar_de_verdad_claude() {
        let motor = MotorClaude { aislamiento: nada() };
        let cuentas = motor.cuentas().unwrap();
        assert_eq!(cuentas[0].dentro, Some(false));
        assert!(matches!(cuentas[0].como, ComoEntrar::Comando(_)) && motor.entrar("claude").is_err());
    }

    #[test]
    #[ignore = "pide los programas instalados y sin sesión"]
    fn entrar_de_verdad_antigravity() {
        let t = tempfile::tempdir().unwrap();
        let motor = MotorAntigravity { aislamiento: nada(), datos: t.path().into() };
        assert_eq!(sin_cuenta(&motor, "google"), PasoEntrada::SuPagina);
    }
}
