//! Los programas que corren modelos en este equipo: Ollama, LM Studio y llama.cpp. Se les pregunta qué tienen, y nada sale
//! de aquí.

use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

/// Un puerto de este equipo contesta de inmediato o no hay nadie.
const CONECTAR: Duration = Duration::from_millis(300);
const CONTESTAR: Duration = Duration::from_secs(3);
const MODELOS: usize = 60;

pub struct Servidor {
    /// Como lo llama OpenCode.
    pub id: &'static str,
    pub nombre: &'static str,
    pub puerto: u16,
    pub modelos: Vec<EnCasa>,
}

#[derive(Debug, PartialEq)]
pub struct EnCasa {
    pub id: String,
    pub contexto: Option<u64>,
    /// Puede usar herramientas. Sin eso solo conversa.
    pub actua: bool,
    /// Lo ofrece un programa de este equipo, pero corre en internet.
    pub afuera: bool,
}

impl Servidor {
    pub fn atiende(&self, url: &str) -> bool {
        sitio_de(url).is_some_and(|(sitio, puerto)| {
            puerto == self.puerto && ["localhost", "127.0.0.1", "0.0.0.0", "[::1]"].contains(&sitio.as_str())
        })
    }

    pub fn afuera(&self, modelo: &str) -> bool {
        self.modelos.iter().find(|m| m.id == modelo).map_or_else(|| de_nube(modelo), |m| m.afuera)
    }

    /// Como lo espera la configuración de OpenCode.
    pub fn proveedor(&self) -> Value {
        let modelos = self.modelos.iter().map(|m| {
            let mut ficha = json!({"name": m.id, "tool_call": m.actua});
            if let Some(contexto) = m.contexto {
                ficha["limit"] = json!({"context": contexto, "output": (contexto / 4).clamp(1_024, 32_768)});
            }
            (m.id.clone(), ficha)
        });
        let ids: Vec<&str> = self.modelos.iter().map(|m| m.id.as_str()).collect();
        json!({
            "npm": "@ai-sdk/openai-compatible",
            "name": self.nombre,
            "options": {"baseURL": format!("http://127.0.0.1:{}/v1", self.puerto)},
            "models": modelos.collect::<serde_json::Map<_, _>>(),
            // OpenCode trae anotados otros que aquí no están.
            "whitelist": ids,
        })
    }
}

/// El nombre y el puerto de una dirección.
pub fn sitio_de(url: &str) -> Option<(String, u16)> {
    let (seguro, resto) = url.split_once("://")?;
    let sitio = resto.split(['/', '?', '#']).next()?.rsplit('@').next()?;
    let comun = if seguro == "https" { 443 } else { 80 };
    let (nombre, puerto) = match sitio.rsplit_once(':') {
        Some((nombre, puerto)) if !puerto.ends_with(']') => (nombre, puerto.parse().ok()?),
        _ => (sitio, comun),
    };
    (!nombre.is_empty()).then(|| (nombre.to_lowercase(), puerto))
}

/// Los de Ollama que corren en sus servidores se llaman así.
fn de_nube(modelo: &str) -> bool {
    modelo.ends_with("-cloud") || modelo.ends_with(":cloud")
}

type Pregunta = fn(u16) -> Option<Vec<EnCasa>>;

pub fn buscar() -> Vec<Servidor> {
    let ollama = std::env::var("OLLAMA_HOST").ok().and_then(|d| puerto_de(&d)).unwrap_or(11_434);
    let casos = [
        ("ollama", "Ollama", ollama, de_ollama as Pregunta),
        ("lmstudio", "LM Studio", 1_234, de_lm_studio),
        ("llama.cpp", "llama.cpp", 8_080, de_llama_cpp),
    ];
    let hallar = |(id, nombre, puerto, preguntar): (_, _, u16, Pregunta)| {
        let modelos = preguntar(puerto).filter(|m| !m.is_empty())?;
        Some(Servidor { id, nombre, puerto, modelos })
    };
    casos.into_iter().filter_map(hallar).collect()
}

/// De `OLLAMA_HOST`, si es este equipo: puede ser `0.0.0.0`, `:11500` o una dirección entera.
fn puerto_de(dicho: &str) -> Option<u16> {
    let sin = dicho.trim().rsplit("://").next()?.split('/').next()?;
    let (sitio, puerto) = sin.rsplit_once(':')?;
    ["", "localhost", "127.0.0.1", "0.0.0.0"].contains(&sitio).then(|| puerto.parse().ok())?
}

fn de_ollama(puerto: u16) -> Option<Vec<EnCasa>> {
    let lista = pedir(puerto, "/api/tags", None)?;
    let modelos = lista["models"].as_array()?.iter().take(MODELOS).filter_map(|m| {
        let id = m["name"].as_str()?;
        let ficha = pedir(puerto, "/api/show", Some(json!({"model": id}))).unwrap_or_default();
        de_ficha(id, m, &ficha)
    });
    Some(modelos.collect())
}

fn de_ficha(id: &str, anotado: &Value, ficha: &Value) -> Option<EnCasa> {
    let sabe = |que: &str| ficha["capabilities"].as_array().map(|c| c.iter().any(|x| x == que));
    // El que solo convierte textos en números no conversa.
    if sabe("completion") == Some(false) {
        return None;
    }
    let datos = ficha["model_info"].as_object().into_iter().flatten();
    let contexto = datos.filter(|(c, _)| c.ends_with(".context_length")).find_map(|(_, v)| v.as_u64());
    Some(EnCasa {
        id: id.into(),
        contexto,
        actua: sabe("tools").unwrap_or(true),
        afuera: de_nube(id) || anotado["remote_host"].is_string() || ficha["remote_host"].is_string(),
    })
}

fn de_lm_studio(puerto: u16) -> Option<Vec<EnCasa>> {
    // Su propia lista dice más que la común.
    let lista = pedir(puerto, "/api/v0/models", None).filter(|l| l["data"].is_array());
    leer_comun(&lista.or_else(|| pedir(puerto, "/v1/models", None))?)
}

fn de_llama_cpp(puerto: u16) -> Option<Vec<EnCasa>> {
    let lista = pedir(puerto, "/v1/models", None)?;
    // En ese puerto suele haber otras cosas: solo cuenta si es él.
    let es = lista["data"].as_array()?.iter().any(|m| m["owned_by"] == "llamacpp");
    if es { leer_comun(&lista) } else { None }
}

fn leer_comun(lista: &Value) -> Option<Vec<EnCasa>> {
    let conversa = |m: &&Value| m["type"] != "embeddings" && !texto(&m["id"]).contains("embed");
    let modelos = lista["data"].as_array()?.iter().filter(conversa).take(MODELOS).filter_map(|m| {
        let sabe = m["capabilities"].as_array();
        Some(EnCasa {
            id: m["id"].as_str()?.into(),
            contexto: [&m["loaded_context_length"], &m["max_context_length"], &m["meta"]["n_ctx_train"]]
                .iter()
                .find_map(|v| v.as_u64()),
            actua: sabe.is_none_or(|c| c.iter().any(|x| x == "tool_use")),
            afuera: false,
        })
    });
    Some(modelos.collect())
}

fn texto(valor: &Value) -> &str {
    valor.as_str().unwrap_or_default()
}

/// Una pregunta corta a este equipo, con lo mínimo de HTTP.
fn pedir(puerto: u16, ruta: &str, cuerpo: Option<Value>) -> Option<Value> {
    let donde = SocketAddr::from((Ipv4Addr::LOCALHOST, puerto));
    let mut tubo = TcpStream::connect_timeout(&donde, CONECTAR).ok()?;
    tubo.set_read_timeout(Some(CONTESTAR)).ok()?;
    tubo.set_write_timeout(Some(CONTESTAR)).ok()?;
    let metodo = if cuerpo.is_some() { "POST" } else { "GET" };
    let cuerpo = cuerpo.map(|c| c.to_string()).unwrap_or_default();
    // La versión 1.0 no contesta por pedazos.
    let mensaje = format!(
        "{metodo} {ruta} HTTP/1.0\r\nHost: 127.0.0.1:{puerto}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
        cuerpo.len()
    );
    tubo.write_all(mensaje.as_bytes()).ok()?;
    let mut todo = Vec::new();
    tubo.take(8 * 1024 * 1024).read_to_end(&mut todo).ok()?;
    let dicho = String::from_utf8_lossy(&todo);
    let (cabeza, cuerpo) = dicho.split_once("\r\n\r\n")?;
    let bien = cabeza.lines().next()?.split(' ').nth(1)? == "200";
    bien.then(|| serde_json::from_str(cuerpo.trim()).ok())?
}
