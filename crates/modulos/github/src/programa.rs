//! Abre `gh` con hora límite. Nunca pregunta, nunca pagina y no conoce el proyecto: siempre se le dice cuál.

use contratos::github::ErrorGitHub;
use serde_json::Value;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

const LIMITE: Duration = Duration::from_secs(45);
const TOPE: u64 = 16 * 1024 * 1024;
const LARGO_ERROR: usize = 300;
/// Así avisa `gh` de que falta iniciar sesión.
const SIN_SESION: i32 = 4;

/// Solo carpetas absolutas del PATH: un `gh` puesto en el proyecto no se ejecuta.
pub fn buscar() -> Option<PathBuf> {
    let nombre = if cfg!(windows) { "gh.exe" } else { "gh" };
    let rutas = std::env::var_os("PATH")?;
    std::env::split_paths(&rutas).filter(|c| c.is_absolute()).map(|c| c.join(nombre)).find(|c| c.is_file())
}

pub fn json(gh: &Path, argumentos: &[&str]) -> Result<Value, ErrorGitHub> {
    let salida = correr(gh, argumentos, "")?;
    serde_json::from_slice(&salida).map_err(|_| ErrorGitHub::Fallo("GitHub contestó algo que no se entiende.".into()))
}

pub fn correr(gh: &Path, argumentos: &[&str], entrada: &str) -> Result<Vec<u8>, ErrorGitHub> {
    correr_hasta(gh, argumentos, entrada, LIMITE, TOPE)
}

/// Como `correr`, para lo que tarda o pesa más.
pub fn correr_hasta(
    gh: &Path,
    argumentos: &[&str],
    entrada: &str,
    limite: Duration,
    tope: u64,
) -> Result<Vec<u8>, ErrorGitHub> {
    let mut orden = Command::new(gh);
    orden
        .args(argumentos)
        // Fuera del proyecto: así no lee su configuración de Git.
        .current_dir(std::env::temp_dir())
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .env("GH_NO_EXTENSION_UPDATE_NOTIFIER", "1")
        .env("GH_PAGER", "")
        .env("NO_COLOR", "1")
        .env_remove("GH_REPO")
        .env_remove("GH_HOST")
        .env_remove("GH_DEBUG")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut orden, 0x0800_0000);
    let mut hijo = orden.spawn().map_err(|_| ErrorGitHub::SinPrograma)?;
    let entrada = entrada.to_string();
    let mut tubo = hijo.stdin.take();
    // Al soltarlo se cierra: `gh` no se queda esperando más.
    thread::spawn(move || tubo.take().map(|mut t| t.write_all(entrada.as_bytes())));
    let leer = move |tubo: Option<Box<dyn Read + Send>>| {
        let (enviar, recibir) = mpsc::channel();
        thread::spawn(move || {
            let mut todo = Vec::new();
            let _ = tubo.map(|t| t.take(tope + 1).read_to_end(&mut todo));
            let _ = enviar.send(todo);
        });
        recibir
    };
    let salida = leer(hijo.stdout.take().map(|t| Box::new(t) as _));
    let errores = leer(hijo.stderr.take().map(|t| Box::new(t) as _));
    let hasta = Instant::now() + limite;
    let queda = || hasta.saturating_duration_since(Instant::now());
    let todo = salida.recv_timeout(queda()).ok().and_then(|s| Some((s, errores.recv_timeout(queda()).ok()?)));
    let codigo = todo.is_some().then(|| esperar(&mut hijo, hasta)).flatten();
    let (Some((salida, errores)), Some(codigo)) = (todo, codigo) else {
        let _ = hijo.kill();
        let _ = hijo.wait();
        return Err(ErrorGitHub::Tarde);
    };
    if salida.len() as u64 > tope {
        return Err(ErrorGitHub::Fallo("GitHub contestó demasiado.".into()));
    }
    if codigo == 0 { Ok(salida) } else { Err(entender(codigo, &String::from_utf8_lossy(&errores))) }
}

fn esperar(hijo: &mut std::process::Child, hasta: Instant) -> Option<i32> {
    loop {
        match hijo.try_wait() {
            Ok(Some(fin)) => return Some(fin.code().unwrap_or(-1)),
            Ok(None) if Instant::now() < hasta => thread::sleep(Duration::from_millis(10)),
            _ => return None,
        }
    }
}

fn entender(codigo: i32, errores: &str) -> ErrorGitHub {
    let hay = |partes: &[&str]| partes.iter().any(|p| errores.contains(p));
    if codigo == SIN_SESION || hay(&["HTTP 401", "gh auth login"]) {
        ErrorGitHub::SinSesion
    } else if hay(&["Head branch was modified", "head commit", "expected head sha", "Head sha didn't match"]) {
        ErrorGitHub::Cambio
    } else if hay(&["HTTP 403", "must have", "Must have", "does not have the correct permissions"]) {
        ErrorGitHub::SinPermiso
    } else if hay(&["HTTP 404", "Could not resolve to a"]) {
        ErrorGitHub::NoExiste
    } else {
        let linea = errores.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("gh falló sin decir por qué.");
        ErrorGitHub::Fallo(nucleo::tapar(linea).chars().take(LARGO_ERROR).collect())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_41_los_errores_dicen_que_hacer() {
        use ErrorGitHub::*;
        for (codigo, texto, esperado) in [
            (4, "To get started with GitHub CLI, please run: gh auth login", SinSesion),
            (1, "HTTP 401: Bad credentials", SinSesion),
            (1, "GraphQL: Could not resolve to a Repository with the name 'a/b'.", NoExiste),
            (1, "HTTP 403: Must have admin rights", SinPermiso),
            (1, "GraphQL: Head branch was modified. Review and try the merge again.", Cambio),
            (1, "\n error connecting to api.github.com\ncheck", Fallo("error connecting to api.github.com".into())),
        ] {
            assert_eq!(entender(codigo, texto), esperado, "{texto}");
        }
        let Fallo(texto) = entender(1, &format!("token ghp_{}", "a1B2".repeat(9))) else { panic!() };
        assert!(!texto.contains("a1B2a1B2"), "{texto}");
    }
}
