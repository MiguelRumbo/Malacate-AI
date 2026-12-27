//! Lo que habría costado por API, con la lista vigente en la fecha del turno. Precios en millonésimas de dólar por
//! millón de tokens; las filas no se editan, se agregan.

use contratos::motores::{Consumo, Ia};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Debug, Deserialize)]
struct Precio {
    modelo: String,
    vigente_desde: String,
    /// Hasta cuántos tokens por petición vale. `None`: sin tope.
    hasta_tokens: Option<u64>,
    entrada: i64,
    lectura: i64,
    /// `None`: no se publicó.
    escritura_corta: Option<i64>,
    escritura_larga: Option<i64>,
    salida: i64,
    consultado: String,
}

static PRECIOS: LazyLock<Vec<Precio>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../precios.json")).expect("precios.json"));

#[derive(Debug, Default)]
pub struct Valor {
    pub equivalente: i64,
    pub ahorro_cache: i64,
    /// Quedaron tokens fuera por no tener precio.
    pub sin_precio: bool,
    pub estimado: bool,
    /// Cuándo se consultó el precio usado.
    pub consultado: Option<&'static str>,
}

/// `dia` es la fecha local del turno.
pub fn valorar(ia: Ia, modelo: Option<&str>, dia: &str, c: &Consumo) -> Valor {
    let [nueva, leida, escrita, salida] =
        [c.entrada_nueva, c.cache_leida, c.cache_escrita, c.salida].map(|n| i128::from(n.unwrap_or(0)));
    if [nueva, leida, escrita, salida] == [0; 4] {
        return Valor::default();
    }
    // Lo que corre en este equipo no tiene precio, y no es que falte.
    if ia == Ia::OpenCode && modelo.is_some_and(en_casa) {
        return Valor::default();
    }
    let modelo = modelo.map(|m| en_la_lista(ia, m));
    let filas = || PRECIOS.iter().filter(|p| Some(p.modelo.as_str()) == modelo.as_deref());
    let vigente = filas().map(|p| p.vigente_desde.as_str()).filter(|desde| *desde <= dia).max();
    let Some(desde) = vigente.or_else(|| filas().map(|p| p.vigente_desde.as_str()).min()) else {
        return Valor { sin_precio: true, ..Valor::default() };
    };
    let tramos = || filas().filter(|p| p.vigente_desde == desde);
    let Some(precio) = tramos().min_by_key(|p| p.hasta_tokens.unwrap_or(u64::MAX)) else {
        return Valor { sin_precio: true, ..Valor::default() };
    };
    let (escrita, sin_precio) = match precio.escritura_corta {
        Some(_) => (escrita, false),
        None => (0, escrita > 0),
    };
    let costo = nueva * i128::from(precio.entrada)
        + leida * i128::from(precio.lectura)
        + escrita * i128::from(precio.escritura_corta.unwrap_or(0))
        + salida * i128::from(precio.salida);
    let sin_cache = (nueva + leida + escrita) * i128::from(precio.entrada) + salida * i128::from(precio.salida);
    // Antigravity no publica precio por token: lo de Anthropic es una lista de referencia.
    let prestado = match ia {
        Ia::Antigravity => precio.modelo.starts_with("claude-"),
        // Copilot cobra por créditos, y con OpenCode depende de cada proveedor.
        Ia::OpenCode | Ia::Copilot => true,
        Ia::Claude | Ia::Codex => false,
    };
    let otra_escritura = escrita > 0 && precio.escritura_larga.is_some();
    Valor {
        equivalente: redondear(costo),
        ahorro_cache: redondear(sin_cache - costo),
        sin_precio,
        estimado: vigente.is_none() || tramos().count() > 1 || otra_escritura || prestado,
        consultado: Some(&precio.consultado),
    }
}

fn en_la_lista(ia: Ia, modelo: &str) -> String {
    // «openrouter/anthropic/claude-x»: de quien lo ofrece solo importa el modelo. Copilot escribe «claude-x-4.5».
    let suyo = match ia {
        Ia::OpenCode => modelo.rsplit('/').next().unwrap_or(modelo),
        _ => modelo,
    };
    if ia == Ia::Copilot && suyo.starts_with("claude-") {
        return sin_adornos(ia, &suyo.replace('.', "-")).to_string();
    }
    sin_adornos(ia, suyo).to_string()
}

/// Con estos programas OpenCode usa los modelos de este equipo. Los de Ollama que terminan en `cloud` corren en internet.
fn en_casa(modelo: &str) -> bool {
    ["ollama/", "lmstudio/", "llama.cpp/"].iter().any(|p| modelo.starts_with(p)) && !modelo.ends_with("cloud")
}

/// Solo quita lo que no cambia el precio; cualquier otra diferencia deja al modelo sin precio.
fn sin_adornos(ia: Ia, modelo: &str) -> &str {
    if modelo.starts_with("claude-") {
        let modelo = modelo.strip_suffix("[1m]").unwrap_or(modelo);
        let fecha = |f: &str| f.len() == 8 && f.bytes().all(|b| b.is_ascii_digit());
        return modelo.rsplit_once('-').filter(|(_, f)| fecha(f)).map_or(modelo, |(base, _)| base);
    }
    let esfuerzo = |e: &str| ["none", "low", "medium", "high", "xhigh", "max"].contains(&e);
    match modelo.rsplit_once('-') {
        Some((base, e)) if ia == Ia::Antigravity && esfuerzo(e) => base,
        _ => modelo,
    }
}

/// El único redondeo: por turno y modelo, a la millonésima más cercana. De ahí en adelante solo se suman enteros.
fn redondear(por_millon: i128) -> i64 {
    let redondo = (por_millon + por_millon.signum() * 500_000) / 1_000_000;
    i64::try_from(redondo).unwrap_or(if redondo < 0 { i64::MIN } else { i64::MAX })
}
