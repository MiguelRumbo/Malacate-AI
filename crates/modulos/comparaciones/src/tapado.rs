//! Quita de un texto los nombres que dirían quién lo escribió.

const NOMBRES: [&str; 14] = [
    "claude",
    "anthropic",
    "opus",
    "sonnet",
    "haiku",
    "fable",
    "codex",
    "openai",
    "chatgpt",
    "gpt",
    "antigravity",
    "gemini",
    "opencode",
    "copilot",
];
const TAPA: &str = "▒▒▒";

/// Palabras completas, sin distinguir mayúsculas, con la versión que las siga: `gpt-5.2`, `CLAUDE.md`.
pub fn sin_nombres(texto: &str) -> String {
    let mut limpio = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(inicio) = resto.find(char::is_alphanumeric) {
        limpio.push_str(&resto[..inicio]);
        resto = &resto[inicio..];
        let fin = resto.find(|c: char| !c.is_alphanumeric()).unwrap_or(resto.len());
        let (palabra, sigue) = resto.split_at(fin);
        resto = sigue;
        let menor = palabra.to_lowercase();
        // `gpt5` y `opus4` van pegados a su número.
        if !NOMBRES.contains(&menor.trim_end_matches(|c: char| c.is_ascii_digit())) {
            limpio.push_str(palabra);
            continue;
        }
        limpio.push_str(TAPA);
        while let Some(version) = resto.strip_prefix(['-', '.', ' ']) {
            let fin = version.find(|c: char| !c.is_ascii_digit()).unwrap_or(version.len());
            if fin == 0 {
                break;
            }
            resto = &version[fin..];
        }
    }
    limpio + resto
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_61_tapa_nombres_y_versiones_sin_tocar_lo_demas() {
        for (texto, limpio) in [
            ("Soy Claude, de Anthropic.", "Soy ▒▒▒, de ▒▒▒."),
            ("Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>", "Co-Authored-By: ▒▒▒ ▒▒▒ <noreply@▒▒▒.com>"),
            ("usé gpt-5.2-codex y GPT5", "usé ▒▒▒-▒▒▒ y ▒▒▒"),
            ("CLAUDE.md y .codex/reglas", "▒▒▒.md y .▒▒▒/reglas"),
            ("Claudette abrió el códice con 3 opciones.", "Claudette abrió el códice con 3 opciones."),
            ("", ""),
        ] {
            assert_eq!(sin_nombres(texto), limpio);
        }
    }
}
