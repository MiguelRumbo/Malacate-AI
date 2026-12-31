//! Un archivo por IA. Ningún tipo de aquí sale del módulo.

pub(crate) mod acp;
pub mod antigravity;
pub mod claude;
pub mod codex;
pub mod copilot;
#[cfg(test)]
mod de_mentira;
pub(crate) mod locales;
pub mod opencode;
pub mod simulado;
mod usos;

use contratos::motores::{ErrorMotor, EventoMotor, Pedido};
use contratos::permisos::{Modo, Opcion, Pregunta};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Lo que la CLI espera al filtro, en segundos. Más que lo que Malacate se da para contestar: al agotarse, Codex deja
/// pasar la acción.
pub(crate) const PARA_EL_FILTRO: u64 = contratos::delegacion::ESPERA_MAXIMA.as_secs() + 5 * 60;

/// Sin filtro, el modo propio de la IA no basta: Auto consulta todo a Malacate, y Sin freno no se abre (ADR 0045).
pub(crate) fn con_o_sin_filtro(pedido: &mut Pedido) -> Result<(), ErrorMotor> {
    match pedido.modo {
        _ if pedido.filtro.is_some() => {}
        Modo::Auto => pedido.modo = Modo::Preguntar,
        Modo::SinFreno => {
            return Err(ErrorMotor::Falla(
                "No pude poner el filtro de Malacate, y sin él no se abre en Acceso completo. Cierra y vuelve a abrir la \
                 app"
                    .into(),
            ));
        }
        _ => {}
    }
    Ok(())
}

/// Una versión que no se entiende se acepta: será más nueva que este código.
pub(crate) fn exigir_version(cual: &str, dicha: &str, minima: [u32; 3]) -> Result<(), ErrorMotor> {
    let numero = dicha.split_whitespace().find(|p| p.starts_with(|c: char| c.is_ascii_digit())).unwrap_or_default();
    let partes: Vec<u32> = numero.split(['.', '-']).take(3).map_while(|p| p.parse().ok()).collect();
    if partes.len() < 2 || partes >= minima[..].to_vec() {
        return Ok(());
    }
    let [a, b, c] = minima;
    Err(ErrorMotor::Falla(format!(
        "Actualiza {cual}: tienes la {numero} y hace falta la {a}.{b}.{c} o una posterior. En las anteriores Malacate no \
         puede revisar lo que hace. Se actualiza con «{} {}»",
        cual.to_lowercase(),
        if cual == "OpenCode" { "upgrade" } else { "update" }
    )))
}

/// Señales de cuota agotada. Solo se busca en mensajes de error de la CLI.
pub(crate) fn es_limite(error: &str) -> bool {
    let error = error.to_lowercase();
    ["usage limit", "rate limit", "session limit", "weekly limit", "quota", "resource_exhausted", "usage_limit"]
        .into_iter()
        .chain(["monthly limit", "premium request", "ai credits", "insufficient credits", "insufficient balance"])
        .any(|senal| error.contains(senal))
}

/// Texto corto y en una línea de un valor cualquiera.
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

/// Su tipo y su contenido en base64. La que no se pueda leer se queda fuera.
pub(crate) fn imagenes(rutas: &[PathBuf]) -> Vec<(&'static str, String)> {
    let tipo = |ruta: &Path| match ruta.extension()?.to_str()? {
        "png" => Some("image/png"),
        "jpg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        _ => None,
    };
    rutas.iter().filter_map(|r| Some((tipo(r)?, base64(&std::fs::read(r).ok()?)))).collect()
}

pub(crate) fn base64(datos: &[u8]) -> String {
    const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut salida = String::with_capacity(datos.len().div_ceil(3) * 4);
    for trio in datos.chunks(3) {
        let n = trio.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - trio.len()));
        for i in 0..4 {
            let letra = LETRAS[(n >> (18 - 6 * i) & 63) as usize] as char;
            salida.push(if i <= trio.len() { letra } else { '=' });
        }
    }
    salida
}

/// Los archivos que enseña un comando, si es de los que solo enseñan: `cat CLAUDE.md`. Lo demás no se adivina.
pub(crate) fn leidos_por(comando: &str) -> Vec<PathBuf> {
    let palabras = comando.split_whitespace().map(|p| p.trim_matches(['"', '\'']));
    let mut palabras = palabras.take_while(|p| !p.contains(['|', ';', '&', '>', '<']));
    if !palabras.next().is_some_and(|p| ["cat", "head", "tail", "less", "nl", "bat"].contains(&p)) {
        return Vec::new();
    }
    palabras.filter(|p| !p.starts_with('-')).map(PathBuf::from).collect()
}

/// La CLI manda el texto a pedazos y después entero: se entrega una sola vez.
#[derive(Default)]
pub(crate) struct EnVivo(String);

impl EnVivo {
    pub fn pedazo(&mut self, texto: &str) -> Option<EventoMotor> {
        self.0.push_str(texto);
        (!texto.is_empty()).then(|| EventoMotor::Texto(texto.into()))
    }

    /// Lo que faltaba. Si no coincide con lo que ya se vio, vale el entero: repetir es mejor que perder.
    pub fn entero(&mut self, texto: &str) -> Option<EventoMotor> {
        if texto.is_empty() {
            return None;
        }
        let dicho = std::mem::take(&mut self.0);
        if let Some(resto) = dicho.strip_prefix(texto) {
            self.0 = resto.into();
            return None;
        }
        let falta = texto.strip_prefix(dicho.as_str()).unwrap_or(texto);
        (!falta.trim().is_empty()).then(|| EventoMotor::Texto(falta.into()))
    }
}

/// Las que la IA hace a la persona. `None` si no se entienden todas: contestar a medias la confundiría.
pub(crate) fn preguntas(lista: &Value, varias: impl Fn(&Value) -> bool) -> Option<Vec<Pregunta>> {
    let corto = |v: &Value, tope: usize| v.as_str().unwrap_or_default().chars().take(tope).collect::<String>();
    let lista = lista.as_array().filter(|l| (1..=6).contains(&l.len()))?;
    lista
        .iter()
        .map(|p| {
            // El texto y los nombres vuelven a la CLI tal cual: si no caben, no se recortan.
            let texto = p["question"].as_str().filter(|t| !t.trim().is_empty() && t.len() <= 4_000)?;
            let opciones = p["options"].as_array().into_iter().flatten();
            let opciones = opciones.map(|o| {
                let nombre = o["label"].as_str().filter(|n| !n.trim().is_empty() && n.len() <= 400)?;
                Some(Opcion { nombre: nombre.into(), detalle: corto(&o["description"], 600) })
            });
            let opciones: Vec<Opcion> = opciones.collect::<Option<_>>()?;
            let bien = opciones.len() <= 12;
            bien.then(|| Pregunta { titulo: corto(&p["header"], 80), texto: texto.into(), opciones, varias: varias(p) })
        })
        .collect()
}

/// `2030-01-01T10:00:00Z` o con desfase, a segundos Unix.
pub(crate) fn segundos_unix(fecha: &str) -> Option<i64> {
    let n = |desde: usize, hasta: usize| fecha.get(desde..hasta)?.parse::<i64>().ok();
    let (anio, mes, dia) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (hora, minuto, segundo) = (n(11, 13)?, n(14, 16)?, n(17, 19)?);
    let zona = fecha.get(19..)?.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let desfase = match zona.as_bytes().first()? {
        b'Z' | b'z' => 0,
        signo @ (b'+' | b'-') => {
            let minutos =
                zona.get(1..3)?.parse::<i64>().ok()? * 60 + zona.get(zona.len() - 2..)?.parse::<i64>().ok()?;
            if *signo == b'+' { minutos } else { -minutos }
        }
        _ => return None,
    };
    // Días desde 1970 en el calendario gregoriano, contando el año desde marzo.
    let a = if mes <= 2 { anio - 1 } else { anio };
    let dias = 365 * a + a / 4 - a / 100 + a / 400 + (153 * ((mes + 9) % 12) + 2) / 5 + dia - 1 - 719_468;
    Some(dias * 86_400 + hora * 3_600 + (minuto - desfase) * 60 + segundo)
}

/// Mensajes rotos, repetidos y en desorden: ninguno debe tumbar el turno. Siempre los mismos, para poder repetir un
/// fallo.
#[cfg(test)]
pub(crate) fn tortura<T: crate::sesion::Traductor>(nuevo: impl Fn() -> T, muestras: &[Value]) {
    use contratos::motores::Decision;
    let mut semilla = 7u64;
    let mut azar = |n: usize| {
        semilla = semilla.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (semilla >> 33) as usize % n.max(1)
    };
    fn romper(v: &mut Value, azar: &mut impl FnMut(usize) -> usize) {
        let hijos = match v {
            Value::Object(o) if !o.is_empty() && azar(5) > 0 => {
                let clave = o.keys().nth(azar(o.len())).cloned().unwrap_or_default();
                if azar(8) == 0 {
                    o.remove(&clave);
                    return;
                }
                o.get_mut(&clave)
            }
            Value::Array(a) if !a.is_empty() && azar(5) > 0 => {
                let n = azar(a.len());
                if azar(8) == 0 {
                    a.push(a[n].clone());
                    return;
                }
                a.get_mut(n)
            }
            _ => None,
        };
        match hijos {
            Some(hijo) => romper(hijo, azar),
            None => {
                *v = match azar(9) {
                    0 => Value::Null,
                    1 => (-1).into(),
                    2 => u64::MAX.into(),
                    3 => f64::MAX.into(),
                    4 => "ñ🦊\u{0}\u{202e}".repeat(50).into(),
                    5 => "".into(),
                    6 => serde_json::json!([[], {}, [null]]),
                    7 => serde_json::json!({"type": "result", "id": {"a": 1}, "text": 3}),
                    _ => true.into(),
                }
            }
        }
    }
    for _ in 0..400 {
        let mut t = nuevo();
        t.abrir();
        for _ in 0..30 {
            let mut m = muestras[azar(muestras.len())].clone();
            for _ in 0..azar(4) {
                romper(&mut m, &mut azar);
            }
            for evento in t.leer(&m).eventos {
                if let EventoMotor::Permiso(p) = evento {
                    let decide = [
                        Decision::Permitir,
                        Decision::Negar { motivo: "no".into() },
                        Decision::Contestar(vec![vec![], vec!["x".into()]]),
                    ];
                    t.responder(&p.id, &decide[azar(3)]);
                }
            }
            if azar(20) == 0 {
                t.interrumpir();
            }
        }
        t.al_cerrar();
    }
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
    fn rf_78_lo_que_llego_a_pedazos_no_se_repite() {
        let texto = |t: &str| Some(EventoMotor::Texto(t.into()));
        let mut vivo = EnVivo::default();
        assert_eq!((vivo.pedazo("Ho"), vivo.pedazo("la"), vivo.pedazo("")), (texto("Ho"), texto("la"), None));
        assert_eq!(vivo.entero("Hola"), None);
        // Sin pedazos, o si faltó el último.
        assert_eq!(vivo.entero("Listo"), texto("Listo"));
        vivo.pedazo("Lis");
        assert_eq!(vivo.entero("Listo"), texto("to"));
        // Dos bloques seguidos, y después cada uno.
        vivo.pedazo("AB");
        assert_eq!((vivo.entero("A"), vivo.entero("B"), vivo.entero("  ")), (None, None, None));
        vivo.pedazo("otra cosa");
        assert_eq!(vivo.entero("Esto"), texto("Esto"));
    }

    #[test]
    fn rf_87_solo_cuenta_lo_que_un_comando_ensena() {
        let lee = |c: &str| leidos_por(c).iter().map(|r| r.display().to_string()).collect::<Vec<_>>();
        assert_eq!(lee("cat CLAUDE.md 'docs/x.md' | head"), ["CLAUDE.md", "docs/x.md"]);
        assert_eq!(lee("head -n20 AGENTS.md"), ["AGENTS.md"]);
        for nada in ["rm CLAUDE.md", "echo cat CLAUDE.md", "", "git add AGENTS.md", "cat"] {
            assert!(lee(nada).is_empty(), "{nada}");
        }
    }

    #[test]
    fn base64_como_todos() {
        let casos = [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")];
        casos.iter().for_each(|(dato, sale)| assert_eq!(base64(dato.as_bytes()), *sale));
        assert_eq!(base64(&[0xFB, 0xFF, 0xBF]), "+/+/");
    }

    #[test]
    fn reconoce_un_limite() {
        assert!(es_limite("You've hit your session limit"));
        assert!(es_limite("You have exhausted your quota on this model."));
        assert!(!es_limite("Not logged in"));
    }
}
