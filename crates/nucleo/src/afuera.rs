//! Abre una dirección en el navegador de la persona.

use std::io;
use std::process::{Command, Stdio};

/// Nada más estas: una dirección que escribió otro no se abre sola.
const PERMITIDAS: [&str; 6] = [
    "https://github.com/",
    "http://localhost:",
    "http://127.0.0.1:",
    // Las sesiones de nube.
    "https://claude.ai/code/",
    "https://chatgpt.com/codex/",
    // La página oficial para entrar con ChatGPT.
    "https://auth.openai.com/oauth/authorize?",
];

pub fn se_puede_abrir(url: &str) -> bool {
    PERMITIDAS.iter().any(|p| url.starts_with(p))
        && url.chars().all(|c| c.is_ascii_graphic() && !"\"'`<>\\^|".contains(c))
}

pub fn abrir_afuera(url: &str) -> io::Result<()> {
    if !se_puede_abrir(url) {
        return Err(io::Error::other("Esa dirección no se abre desde aquí"));
    }
    let mut orden = if cfg!(windows) {
        let mut orden = Command::new("rundll32");
        orden.arg("url.dll,FileProtocolHandler");
        orden
    } else {
        Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" })
    };
    let mut hijo = orden.arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    // Que no quede como proceso sin recoger.
    std::thread::spawn(move || hijo.wait());
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_se_abre_github_y_este_equipo() {
        for url in [
            "https://github.com/ana/tienda/pull/3",
            "http://localhost:5173/",
            "http://127.0.0.1:3000/a?b=1&c",
            "https://auth.openai.com/oauth/authorize?a=1&b=http%3A%2F%2F127.0.0.1",
        ] {
            assert!(se_puede_abrir(url), "{url}");
        }
        for url in [
            "https://github.com.malo.test/",
            "https://auth.openai.com/otra",
            "https://auth.openai.com.malo.test/oauth/authorize?",
            "http://localhost@malo.test/",
            "file:///etc/passwd",
            "https://github.com/a b",
            "https://github.com/\"&calc",
            "--help",
        ] {
            assert!(!se_puede_abrir(url), "{url}");
        }
    }
}
