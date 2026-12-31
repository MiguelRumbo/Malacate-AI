//! Los programas que corren modelos en este equipo: Ollama, LM Studio y llama.cpp. Se les pregunta qué tienen, y nada sale
//! de aquí.

use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

/// Un puerto de este equipo contesta de inmediato o no hay nadie.
const CONECTAR: Duration = Duration::from_millis(300);
const CONTESTAR: Duration = Duration::from_secs(3);
/// Abrir uno grande desde el disco tarda, y de todas formas hay que abrirlo para el turno.
const CARGAR: Duration = Duration::from_secs(45);
const MODELOS: usize = 60;
/// OpenCode manda la ficha de cada modelo de cada proveedor: más de 8 MB.
const TOPE: u64 = 64 * 1024 * 1024;
/// Con menos no caben ni las instrucciones de OpenCode, y el programa las recorta sin decirlo.
const MINIMO: u64 = 16_000;

/// Como los llama OpenCode, y su nombre.
pub const CONOCIDOS: [(&str, &str); 3] = [("ollama", "Ollama"), ("lmstudio", "LM Studio"), ("llama.cpp", "llama.cpp")];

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
    /// Piensa aparte de lo que contesta.
    pub piensa: bool,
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

    /// Pone cuánto le cabe de verdad a ese modelo, o dice por qué no alcanza. Ollama lo decide al abrirlo, según el equipo,
    /// y suele ser mucho menos de lo que el modelo admite.
    pub fn medir(&mut self, modelo: &str) -> Result<(), String> {
        let (puerto, nombre) = (self.puerto, self.nombre);
        let de_ollama = self.id == "ollama";
        let Some(suyo) = self.modelos.iter_mut().find(|m| m.id == modelo && !m.afuera) else { return Ok(()) };
        if de_ollama && let Some(cabe) = abierto_con(puerto, modelo) {
            suyo.contexto = Some(cabe);
        }
        match suyo.contexto {
            Some(cabe) if cabe < MINIMO => Err(format!(
                "{nombre} abrió «{modelo}» con espacio para {cabe} tokens, y para trabajar en un proyecto hacen falta \
                 {MINIMO} o más. Súbelo en los ajustes de {nombre}, en «Context length» (mejor 64000), y continúa"
            )),
            _ => Ok(()),
        }
    }

    /// Como lo espera la configuración de OpenCode.
    pub fn proveedor(&self) -> Value {
        let modelos = self.modelos.iter().map(|m| {
            let mut ficha = json!({"name": m.id, "tool_call": m.actua});
            if m.piensa {
                // Sin esto su pensamiento sale como respuesta, o se queda a medias tras usar una herramienta.
                ficha["reasoning"] = true.into();
                ficha["interleaved"] = json!({"field": "reasoning"});
            }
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
    let casos = [(ollama, de_ollama as Pregunta), (1_234, de_lm_studio), (8_080, de_llama_cpp)];
    let hallar = |((id, nombre), (puerto, preguntar)): ((_, _), (u16, Pregunta))| {
        let modelos = preguntar(puerto).filter(|m| !m.is_empty())?;
        Some(Servidor { id, nombre, puerto, modelos })
    };
    CONOCIDOS.into_iter().zip(casos).filter_map(hallar).collect()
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

/// Lo abre, si no lo estaba, y pregunta con cuánto espacio quedó.
fn abierto_con(puerto: u16, modelo: &str) -> Option<u64> {
    let abierto = || {
        let todos = pedir(puerto, "/api/ps", None)?;
        let suyo = todos["models"].as_array()?.iter().find(|m| m["name"] == modelo || m["model"] == modelo)?;
        suyo["context_length"].as_u64()
    };
    abierto().or_else(|| {
        pedir_con(CARGAR, puerto, "/api/generate", Some(json!({"model": modelo, "stream": false})))?;
        abierto()
    })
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
        piensa: sabe("thinking") == Some(true),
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
            piensa: false,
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
    pedir_con(CONTESTAR, puerto, ruta, cuerpo)
}

fn pedir_con(espera: Duration, puerto: u16, ruta: &str, cuerpo: Option<Value>) -> Option<Value> {
    pedir_como(None, espera, puerto, ruta, cuerpo).ok()
}

/// `quien`: usuario y contraseña, ya en base64. El error es para el registro, no para la persona.
pub(crate) fn pedir_como(
    quien: Option<&str>,
    espera: Duration,
    puerto: u16,
    ruta: &str,
    cuerpo: Option<Value>,
) -> Result<Value, String> {
    let donde = SocketAddr::from((Ipv4Addr::LOCALHOST, puerto));
    let falla = |e: std::io::Error| e.to_string();
    let mut tubo = TcpStream::connect_timeout(&donde, CONECTAR).map_err(falla)?;
    tubo.set_read_timeout(Some(espera)).map_err(falla)?;
    tubo.set_write_timeout(Some(CONTESTAR)).map_err(falla)?;
    let metodo = if cuerpo.is_some() { "POST" } else { "GET" };
    let cuerpo = cuerpo.map(|c| c.to_string()).unwrap_or_default();
    let quien = quien.map(|q| format!("Authorization: Basic {q}\r\n")).unwrap_or_default();
    // La versión 1.0 no contesta por pedazos.
    let mensaje = format!(
        "{metodo} {ruta} HTTP/1.0\r\nHost: 127.0.0.1:{puerto}\r\n{quien}Content-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
        cuerpo.len()
    );
    tubo.write_all(mensaje.as_bytes()).map_err(falla)?;
    let mut todo = Vec::new();
    tubo.take(TOPE).read_to_end(&mut todo).map_err(falla)?;
    let dicho = String::from_utf8_lossy(&todo);
    let (cabeza, cuerpo) = dicho.split_once("\r\n\r\n").ok_or("contestó a medias")?;
    let codigo = cabeza.lines().next().and_then(|l| l.split(' ').nth(1)).unwrap_or_default();
    if codigo != "200" {
        return Err(format!("{codigo}: {}", cuerpo.trim().chars().take(300).collect::<String>()));
    }
    serde_json::from_str(cuerpo.trim()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_96_solo_cuenta_como_de_aqui_lo_que_atiende_este_equipo() {
        let ollama = Servidor { id: "ollama", nombre: "Ollama", puerto: 11_434, modelos: Vec::new() };
        for si in ["http://127.0.0.1:11434/v1", "http://LOCALHOST:11434", "http://[::1]:11434/v1"] {
            assert!(ollama.atiende(si), "{si}");
        }
        let no = [
            "http://127.0.0.1:8080/v1",
            "http://192.168.1.20:11434/v1",
            // Lo de antes de la arroba es un usuario, no el sitio.
            &["https://localhost:11434", "ejemplo.com/v1"].join("@"),
            "https://localhost.ejemplo.com:11434",
            "http://127.0.0.1",
            "",
        ];
        for no in no {
            assert!(!ollama.atiende(no), "{no}");
        }
        assert_eq!(sitio_de("https://api.groq.com/openai/v1"), Some(("api.groq.com".into(), 443)));
    }

    #[test]
    fn rf_96_ollama_puede_estar_en_otro_puerto_pero_no_en_otro_equipo() {
        assert_eq!(puerto_de("0.0.0.0:11500"), Some(11_500));
        assert_eq!(puerto_de(":11500"), Some(11_500));
        assert_eq!(puerto_de("http://localhost:11500/"), Some(11_500));
        assert_eq!(puerto_de("192.168.1.20:11434"), None);
        assert_eq!(puerto_de("0.0.0.0"), None);
    }

    #[test]
    fn rf_96_lo_que_ollama_dice_de_cada_modelo() {
        let ficha = json!({"capabilities": ["completion", "tools", "thinking"], "model_info": {"qwen3.context_length": 40_960}});
        let suyo = |id: &str, anotado: Value, ficha: Value| de_ficha(id, &anotado, &ficha);
        let esperado =
            EnCasa { id: "qwen3:8b".into(), contexto: Some(40_960), actua: true, piensa: true, afuera: false };
        assert_eq!(suyo("qwen3:8b", json!({}), ficha.clone()), Some(esperado));
        assert_eq!(suyo("nomic", json!({}), json!({"capabilities": ["embedding"]})), None);
        assert!(!suyo("gemma:2b", json!({}), json!({"capabilities": ["completion"]})).unwrap().actua);
        // Los que Ollama ofrece desde sus servidores, como sea que lo diga.
        assert!(suyo("kimi-k2:cloud", json!({}), ficha.clone()).unwrap().afuera);
        assert!(suyo("gpt-oss:120b-cloud", json!({}), ficha.clone()).unwrap().afuera);
        assert!(suyo("raro", json!({"remote_host": "https://ollama.com"}), ficha).unwrap().afuera);
    }

    #[test]
    fn rf_96_con_poco_espacio_avisa_en_vez_de_trabajar_a_ciegas() {
        let con = |contexto| {
            let modelo = EnCasa { id: "m".into(), contexto, actua: true, piensa: false, afuera: false };
            Servidor { id: "lmstudio", nombre: "LM Studio", puerto: 1, modelos: vec![modelo] }.medir("m")
        };
        let queja = con(Some(4_096)).unwrap_err();
        assert!(queja.contains("LM Studio") && queja.contains("4096") && queja.contains("64000"), "{queja}");
        assert!(con(Some(16_000)).is_ok() && con(None).is_ok());
    }

    #[test]
    fn rf_96_la_lista_comun_de_lm_studio() {
        let lista = json!({"data": [
            {"id": "qwen3", "type": "llm", "max_context_length": 32_768, "capabilities": ["tool_use"]},
            {"id": "gemma", "type": "vlm", "capabilities": []},
            {"id": "text-embedding-nomic", "type": "embeddings"}]});
        let modelos = leer_comun(&lista).unwrap();
        let vistos: Vec<_> = modelos.iter().map(|m| (m.id.as_str(), m.contexto, m.actua)).collect();
        assert_eq!(vistos, [("qwen3", Some(32_768), true), ("gemma", None, false)]);
    }
}
