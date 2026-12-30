//! Corre el comando que escribió la persona, con hora límite, y corta todo lo que abrió.

use crate::{cortar, en_su_grupo, tapar};
use contratos::aislamiento::{Aislamiento, Encerrado, PorAbrir, Quien};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

const LIMITE: Duration = Duration::from_secs(15 * 60);
const RESPIRO: Duration = Duration::from_millis(50);
/// Lo que se enseña y recibe la IA: el final, donde está el error.
const COLA: u64 = 6 * 1024;
/// Un comando que escribe sin parar llenaría el disco.
const TOPE: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FalloComando {
    /// Lo último que escribió, sin secretos.
    Salida(String),
    /// No acabó en 15 minutos.
    Tarde,
    Cortado,
}

/// Corre lo que la persona escribió, pero sobre código que una IA cambió: alcanza lo mismo que ella.
pub fn correr_comando(
    aislamiento: &dyn Aislamiento,
    proyecto: i64,
    orden: &str,
    carpeta: &Path,
    corta: &dyn Fn() -> bool,
) -> Result<(), FalloComando> {
    let (programa, argumentos) =
        if cfg!(windows) { ("cmd", vec!["/D", "/S", "/C", orden]) } else { ("/bin/sh", vec!["-c", orden]) };
    let que = PorAbrir {
        proyecto: Some(proyecto),
        quien: Quien::Comando,
        programa: programa.into(),
        argumentos: argumentos.into_iter().map(String::from).collect(),
        carpeta: carpeta.into(),
        escribe: true,
        lecturas: Vec::new(),
        ayudantes: None,

        filtro: None,
        sesion_previa: None,
        entorno: Vec::new(),
        servicios: Vec::new(),
        pasajeras: Vec::new(),
    };
    let encerrado = aislamiento.encerrar(que).map_err(|e| FalloComando::Salida(e.to_string()))?;
    correr_hasta(orden, encerrado.as_ref(), carpeta, corta, LIMITE)
}

fn correr_hasta(
    orden: &str,
    encerrado: Option<&Encerrado>,
    carpeta: &Path,
    corta: &dyn Fn() -> bool,
    limite: Duration,
) -> Result<(), FalloComando> {
    let falla = |e: std::io::Error| FalloComando::Salida(format!("No se pudo abrir: {e}"));
    let salida = Salida::nueva().map_err(falla)?;
    let mut hijo = abrir(orden, encerrado, carpeta, &salida.archivo).map_err(falla)?;
    let inicio = Instant::now();
    let fin = loop {
        match hijo.try_wait() {
            Ok(Some(fin)) => break Ok(fin.success()),
            Ok(None) if corta() => break Err(FalloComando::Cortado),
            Ok(None) if inicio.elapsed() > limite => break Err(FalloComando::Tarde),
            Ok(None) if salida.archivo.metadata().is_ok_and(|m| m.len() > TOPE) => {
                break Err(FalloComando::Salida("Escribió demasiado y se cortó.".into()));
            }
            Ok(None) => sleep(RESPIRO),
            Err(e) => break Err(falla(e)),
        }
    };
    // También lo que dejó abierto un comando que ya acabó.
    cortar(&mut hijo);
    if fin? { Ok(()) } else { Err(FalloComando::Salida(salida.cola())) }
}

fn abrir(orden: &str, encerrado: Option<&Encerrado>, carpeta: &Path, salida: &File) -> std::io::Result<Child> {
    let mut programa = match encerrado {
        Some(encerrado) => {
            let mut programa = Command::new(&encerrado.programa);
            programa.args(&encerrado.argumentos).env_clear().envs(encerrado.entorno.iter().cloned());
            programa
        }
        None => suelta(orden),
    };
    en_su_grupo(&mut programa)
        .current_dir(carpeta)
        // Casi todas las herramientas dejan de preguntar y de dibujar con esto.
        .env("CI", "1")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(salida.try_clone()?)
        .stderr(salida.try_clone()?)
        .spawn()
}

#[cfg(unix)]
fn suelta(orden: &str) -> Command {
    let mut programa = Command::new("/bin/sh");
    programa.args(["-c", orden]);
    programa
}

#[cfg(windows)]
fn suelta(orden: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut programa = Command::new("cmd");
    programa.raw_arg("/D /S /C ").raw_arg(format!("\"{orden}\""));
    programa
}

/// Un archivo pasajero: así un tubo lleno no congela el comando.
struct Salida {
    ruta: PathBuf,
    archivo: File,
}

impl Salida {
    fn nueva() -> std::io::Result<Self> {
        static VEZ: AtomicU64 = AtomicU64::new(0);
        let vez = VEZ.fetch_add(1, Ordering::SeqCst);
        let ruta = std::env::temp_dir().join(format!("malacate-{}-{}-{vez}", std::process::id(), crate::ahora()));
        // Si ya hay algo con ese nombre, no lo sigue ni lo pisa.
        let mut opciones = File::options();
        opciones.create_new(true).read(true).append(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut opciones, 0o600);
        Ok(Self { archivo: opciones.open(&ruta)?, ruta })
    }

    fn cola(&self) -> String {
        let mut bytes = Vec::new();
        let mut archivo = &self.archivo;
        let largo = archivo.metadata().map_or(0, |m| m.len());
        let _ = archivo.seek(SeekFrom::Start(largo.saturating_sub(COLA)));
        let _ = archivo.take(COLA).read_to_end(&mut bytes);
        tapar(String::from_utf8_lossy(&bytes).trim())
    }
}

impl Drop for Salida {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.ruta);
    }
}

#[cfg(all(test, unix))]
mod pruebas {
    use super::*;

    #[test]
    fn rf_60_un_comando_que_falla_dice_por_que_y_no_deja_nada_corriendo() {
        let carpeta = tempfile::tempdir().unwrap();
        let corre = |orden: &str, corta: bool, ms| {
            correr_hasta(orden, None, carpeta.path(), &|| corta, Duration::from_millis(ms))
        };
        assert_eq!(corre("test \"$CI\" = 1 && echo hola > uno.txt", false, 9_000), Ok(()));
        assert!(carpeta.path().join("uno.txt").exists());
        let Err(FalloComando::Salida(salida)) =
            corre("echo antes; echo password=Xk39dkLmmq2 >&2; exit 3", false, 9_000)
        else {
            panic!()
        };
        assert!(salida.starts_with("antes") && !salida.contains("Xk39dkLmmq2"), "{salida}");
        // Lo que abrió también se corta.
        assert_eq!(corre("(sleep 1; touch tarde.txt) & sleep 9", false, 100), Err(FalloComando::Tarde));
        assert_eq!(corre("sleep 9", true, 9_000), Err(FalloComando::Cortado));
        sleep(Duration::from_millis(1_200));
        assert!(!carpeta.path().join("tarde.txt").exists());
    }
}
