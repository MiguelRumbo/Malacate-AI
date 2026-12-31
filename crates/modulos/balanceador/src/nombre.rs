//! Reconoce el mismo modelo aunque cada programa lo escriba distinto. Igual que `leerNombre` en `catalogo/armar.mjs`.

/// `claude-opus-5-6`, `anthropic/claude-opus-5.6` y «Claude Opus 5.6» son familia `claude-opus`, versión [5, 6].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nombre {
    pub familia: String,
    pub version: Vec<u32>,
}

pub fn leer(texto: &str) -> Nombre {
    let sin_proveedor = texto.rsplit('/').next().unwrap_or(texto);
    // `opus[1m]` y «GPT-6 (Codex)» llevan una nota al final que no es del nombre.
    let base = sin_proveedor.split(['[', '(', '·', ':']).next().unwrap_or(sin_proveedor).to_lowercase();
    let mut trozos: Vec<String> = Vec::new();
    let mut antes = None;
    for letra in base.chars() {
        let clase = if letra.is_ascii_digit() {
            Some(true)
        } else if letra.is_alphabetic() {
            Some(false)
        } else {
            None
        };
        match (clase, trozos.last_mut()) {
            (Some(_), Some(ultimo)) if clase == antes => ultimo.push(letra),
            (Some(_), _) => trozos.push(letra.into()),
            (None, _) => {}
        }
        antes = clase;
    }
    let numero = |t: &String| t.starts_with(|c: char| c.is_ascii_digit());
    let familia: Vec<&str> = trozos.iter().filter(|t| !numero(t) && *t != "v").map(String::as_str).collect();
    // Seis cifras o más son una fecha.
    let version = trozos.iter().filter(|t| numero(t) && t.len() < 6).filter_map(|t| t.parse().ok()).collect();
    Nombre { familia: familia.join("-"), version }
}

/// Los esfuerzos que se comparan, del menor al mayor.
pub const ESFUERZOS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

pub fn puesto(esfuerzo: &str) -> Option<usize> {
    ESFUERZOS.iter().position(|e| *e == esfuerzo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_128_el_mismo_modelo_con_cualquier_nombre() {
        let caso = |texto: &str, familia: &str, version: &[u32]| {
            assert_eq!(leer(texto), Nombre { familia: familia.into(), version: version.into() }, "{texto}");
        };
        for texto in [
            "claude-opus-5-6",
            "anthropic/claude-opus-5.6",
            "Claude Opus 5.6",
            "claude-opus-5-6-20261221",
            "claude-opus-5-6[1m]",
        ] {
            caso(texto, "claude-opus", &[5, 6]);
        }
        caso("gpt-6.3-astra", "gpt-astra", &[6, 3]);
        caso("Gemini Helium", "gemini-helium", &[]);
        caso("DeepSeek-V4.1-Flash-20261214", "deepseek-flash", &[4, 1]);
        caso("Kimi K3.1 Pro", "kimi-k-pro", &[3, 1]);
        caso("Qwen3.8-27B", "qwen-b", &[3, 8, 27]);
        caso("opus", "opus", &[]);
        caso("Claude Opus 5.6 · OpenRouter · solo conversa", "claude-opus", &[5, 6]);
        caso("", "", &[]);
    }
}
