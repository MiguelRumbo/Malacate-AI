//! Un archivo por IA. Ningún tipo de aquí sale del módulo.

pub mod antigravity;
pub mod claude;
pub mod codex;
pub mod simulado;

use serde_json::Value;

/// Señales de cuota agotada. Solo se busca en mensajes de error de la CLI.
#[allow(dead_code)]
pub(crate) fn es_limite(error: &str) -> bool {
    let error = error.to_lowercase();
    ["usage limit", "rate limit", "session limit", "weekly limit", "quota", "resource_exhausted", "usage_limit"]
        .iter()
        .any(|senal| error.contains(senal))
}

/// Texto corto y en una línea de un valor cualquiera.
#[allow(dead_code)]
pub(crate) fn texto_de(valor: &Value) -> String {
    match valor {
        Value::Null => String::new(),
        Value::String(texto) => texto.clone(),
        Value::Array(partes) => partes
            .iter()
            .map(|p| p["text"].as_str().map_or_else(|| texto_de(p), str::to_string))
            .collect::<Vec<_>>()
            .join("\n"),
        otro => otro.to_string(),
    }
}

/// `2030-01-01T10:00:00Z` o con desfase, a segundos Unix.
#[allow(dead_code)]
pub(crate) fn segundos_unix(fecha: &str) -> Option<i64> {
    let n = |desde: usize, hasta: usize| fecha.get(desde..hasta)?.parse::<i64>().ok();
    let (anio, mes, dia) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (hora, minuto, segundo) = (n(11, 13)?, n(14, 16)?, n(17, 19)?);
    let zona = fecha.get(19..)?.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let desfase = match zona.as_bytes().first()? {
        b'Z' | b'z' => 0,
        signo @ (b'+' | b'-') => {
            let minutos = zona.get(1..3)?.parse::<i64>().ok()? * 60 + zona.get(zona.len() - 2..)?.parse::<i64>().ok()?;
            if *signo == b'+' { minutos } else { -minutos }
        }
        _ => return None,
    };
    // Días desde 1970 en el calendario gregoriano, contando el año desde marzo.
    let a = if mes <= 2 { anio - 1 } else { anio };
    let dias = 365 * a + a / 4 - a / 100 + a / 400 + (153 * ((mes + 9) % 12) + 2) / 5 + dia - 1 - 719_468;
    Some(dias * 86_400 + hora * 3_600 + (minuto - desfase) * 60 + segundo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn convierte_fechas() {
        assert_eq!(segundos_unix("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(segundos_unix("2030-01-01T10:00:00Z"), Some(1_893_492_000));
        assert_eq!(segundos_unix("2030-01-01T04:00:00.123456-06:00"), Some(1_893_492_000));
        assert_eq!(segundos_unix("2024-02-29T00:00:00+00:00"), Some(1_709_164_800));
        assert_eq!(segundos_unix("mañana"), None);
    }

    #[test]
    fn reconoce_un_limite() {
        assert!(es_limite("You've hit your session limit"));
        assert!(es_limite("You have exhausted your quota on this model."));
        assert!(!es_limite("Not logged in"));
    }
}
