//! Qué CLI manda un trabajo a la nube. Con MALACATE_SIMULADO=1 es este mismo programa, y no sale nada.

use contratos::motores::Ia;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

pub const ARGUMENTO: &str = "nube-de-prueba";

pub fn programa(ia: Ia) -> Option<(PathBuf, Vec<String>)> {
    if std::env::var_os("MALACATE_SIMULADO").is_some_and(|v| v == "1") {
        return Some((std::env::current_exe().ok()?, vec![ARGUMENTO.into()]));
    }
    let nombre = match ia {
        Ia::Claude => "claude",
        Ia::Codex => "codex",
        Ia::Antigravity => "agy",
        Ia::OpenCode => "opencode",
        Ia::Copilot => "copilot",
    };
    Some((motores::buscar(nombre).ok()?, Vec::new()))
}

/// Contesta como lo haría una CLI, con una sesión inventada.
pub fn atender(argumentos: impl Iterator<Item = std::ffi::OsString>) {
    let encargo = argumentos.last().unwrap_or_default();
    let carpeta = std::env::current_dir().unwrap_or_default();
    let mut salida = std::io::stdout();
    let mut di = |texto: String| writeln!(salida, "{texto}").and_then(|()| salida.flush());
    let _ = di(format!("\u{1b}[2mCarpeta: {}\u{1b}[0m", carpeta.display()));
    let _ = di(format!("Encargo: {}", encargo.to_string_lossy()));
    std::thread::sleep(Duration::from_millis(600));
    let _ = di("Es una prueba: nada salió de este equipo.".into());
    let _ = di("\u{1b}[1mVer:\u{1b}[0m https://claude.ai/code/session_DePruebaNoExiste".into());
}
