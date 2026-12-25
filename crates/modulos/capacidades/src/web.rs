//! Un conector que vive en internet (MCP por HTTP). La conexión la hace el `curl` del equipo: ya trae sus certificados y
//! su proxy, y así la app no suma una librería de red.

use crate::cliente::{LINEA, abrir_candado, buscar, comunes, pedido, resultado};
use nucleo::{cortar, en_su_grupo};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

const PARA_CONECTAR: u64 = 20;
const PARA_DESPEDIRSE: Duration = Duration::from_secs(5);
/// Las versiones viejas de `curl` no leen una línea de configuración de más de 100 KB.
const PEDIDO: usize = 90_000;
const CABECERAS: usize = 200;

/// Va a una dirección y no a un programa.
pub fn es_direccion(programa: &str) -> bool {
    let programa = programa.trim_start().to_ascii_lowercase();
    ["https:", "http:"].iter().any(|e| programa.starts_with(e))
}

/// Cifrada, o de este equipo. Sin usuario ni nada que haga parecer que va a otro lugar.
pub fn se_puede(direccion: &str) -> bool {
    if !direccion.chars().all(|c| c.is_ascii_graphic() && !matches!(c, '\\' | '"' | '#' | '<' | '>')) {
        return false;
    }
    let (cifrada, resto) = match (direccion.strip_prefix("https://"), direccion.strip_prefix("http://")) {
        (Some(resto), _) => (true, resto),
        (_, Some(resto)) => (false, resto),
        _ => return false,
    };
    let lugar = resto.split(['/', '?']).next().unwrap_or_default();
    let (nombre, puerto) = match lugar.strip_prefix('[').and_then(|l| l.split_once(']')) {
        Some((dentro, fuera)) => (dentro, fuera.strip_prefix(':')),
        None => lugar.split_once(':').map_or((lugar, None), |(n, p)| (n, Some(p))),
    };
    let de_aqui = ["localhost", "127.0.0.1", "::1"].contains(&nombre);
    let nombra =
        de_aqui || (!nombre.is_empty() && nombre.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-')));
    nombra && (cifrada || de_aqui) && puerto.is_none_or(|p| p.parse::<u16>().is_ok_and(|p| p > 0))
}

/// Los nombres de los datos que lleva la dirección, para buscar claves entre ellos.
pub fn datos(direccion: &str) -> impl Iterator<Item = &str> {
    let tras = direccion.split_once('?').map_or("", |(_, d)| d);
    tras.split('&').filter_map(|d| d.split('=').next())
}

pub struct Web {
    curl: PathBuf,
    direccion: String,
    clave: Option<String>,
    carpeta: PathBuf,
    siguiente: AtomicU64,
    /// Lo que el servidor pidió repetir en cada mensaje.
    sesion: Mutex<Option<String>>,
    version: Mutex<Option<String>>,
    /// Los que están contestando. `None` cuando ya se cerró.
    abiertos: Mutex<Option<HashMap<u64, Child>>>,
}

struct Respuesta {
    estado: u16,
    sesion: Option<String>,
    por_partes: bool,
}

impl Web {
    pub fn nuevo(direccion: &str, clave: Option<String>, carpeta: &Path) -> Result<Self, String> {
        let curl = buscar("curl").ok_or("Falta «curl» en tu equipo: con él se conecta a internet")?;
        let clave = clave.map(|c| c.trim().to_string());
        // Un salto de línea agregaría otra cabecera.
        if clave.as_ref().is_some_and(|c| !c.chars().all(|c| c.is_ascii_graphic() || c == ' ')) {
            return Err("La clave lleva letras que no se pueden mandar".into());
        }
        nucleo::crear_carpeta(carpeta).map_err(|e| e.to_string())?;
        Ok(Self {
            curl,
            direccion: direccion.into(),
            clave,
            carpeta: carpeta.into(),
            siguiente: AtomicU64::new(1),
            sesion: Mutex::default(),
            version: Mutex::default(),
            abiertos: Mutex::new(Some(HashMap::new())),
        })
    }

    pub fn vive(&self) -> bool {
        abrir_candado(&self.abiertos).is_some()
    }

    pub fn cerrar(&self) {
        let Some(abiertos) = abrir_candado(&self.abiertos).take() else { return };
        abiertos.into_values().for_each(|mut hijo| cortar(&mut hijo));
        if abrir_candado(&self.sesion).is_some()
            && let Ok(mut hijo) = self.lanzar(None, PARA_DESPEDIRSE)
        {
            // Avisar que ya no se usa es una cortesía: nadie la espera.
            thread::spawn(move || hijo.wait());
        }
    }

    /// La clave y lo que se manda van por su entrada: en sus argumentos los vería cualquier programa del equipo.
    fn lanzar(&self, cuerpo: Option<&str>, limite: Duration) -> Result<Child, String> {
        let entre_comillas = |t: &str| format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""));
        let mut ajustes = vec![
            format!("url = {}", entre_comillas(&self.direccion)),
            // No sigue a otra dirección: la clave es para esta.
            format!("proto = {}", if self.direccion.starts_with("https:") { "=https" } else { "=http" }),
            format!("connect-timeout = {PARA_CONECTAR}"),
            format!("max-time = {}", limite.as_secs()),
            "silent\nshow-error\nno-buffer\ngloboff\ninclude\nsuppress-connect-headers".into(),
        ];
        if !self.direccion.starts_with("https:") {
            // Lo de este equipo no pasa por un intermediario.
            ajustes.push("noproxy = \"*\"".into());
        }
        let mut cabeceras = vec![
            "Accept: application/json, text/event-stream".to_string(),
            "Content-Type: application/json".into(),
            "Expect:".into(),
            format!("User-Agent: malacate/{}", env!("CARGO_PKG_VERSION")),
        ];
        cabeceras.extend(self.clave.as_ref().map(|c| format!("Authorization: Bearer {c}")));
        cabeceras.extend(abrir_candado(&self.sesion).as_ref().map(|s| format!("Mcp-Session-Id: {s}")));
        cabeceras.extend(abrir_candado(&self.version).as_ref().map(|v| format!("MCP-Protocol-Version: {v}")));
        ajustes.extend(cabeceras.iter().map(|c| format!("header = {}", entre_comillas(c))));
        ajustes.push(match cuerpo {
            Some(cuerpo) => format!("data-raw = {}", entre_comillas(cuerpo)),
            None => "request = DELETE".into(),
        });
        let mut orden = Command::new(&self.curl);
        // `-q`: sin la configuración de la persona, que podría mandar todo a otro lado.
        orden.args(["-q", "--config", "-"]).current_dir(&self.carpeta).env_clear().envs(comunes());
        orden.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut hijo = en_su_grupo(&mut orden).spawn().map_err(|e| e.to_string())?;
        let escrito = hijo.stdin.take().map(|mut e| e.write_all((ajustes.join("\n") + "\n").as_bytes()));
        if let Some(Err(error)) = escrito {
            cortar(&mut hijo);
            return Err(error.to_string());
        }
        Ok(hijo)
    }

    /// Manda un mensaje y devuelve la respuesta con ese número. Sin número, basta con que lo acepte.
    fn mandar(&self, mensaje: &Value, id: Option<u64>, limite: Duration) -> Result<Option<Value>, String> {
        let cuerpo = mensaje.to_string();
        if cuerpo.len() > PEDIDO {
            return Err("Es demasiado largo para un conector de internet".into());
        }
        let mut hijo = self.lanzar(Some(&cuerpo), limite)?;
        let (salida, mut error) = (hijo.stdout.take(), hijo.stderr.take());
        let suyo = self.siguiente.fetch_add(1, Ordering::Relaxed);
        {
            let mut abiertos = self.abiertos.lock().unwrap_or_else(PoisonError::into_inner);
            match abiertos.as_mut() {
                Some(abiertos) => drop(abiertos.insert(suyo, hijo)),
                None => {
                    cortar(&mut hijo);
                    return Err("Se cerró".into());
                }
            }
        }
        let leida = salida.map(|s| self.leer(BufReader::new(s.take(LINEA)), id)).unwrap_or(Ok(None));
        let hijo = abrir_candado(&self.abiertos).as_mut().and_then(|a| a.remove(&suyo));
        let Some(mut hijo) = hijo else { return Err("Se cerró".into()) };
        // Una respuesta por partes puede seguir abierta sin nada más que decir.
        cortar(&mut hijo);
        if let Ok(None) = leida {
            let mut dicho = String::new();
            let _ = error.as_mut().map(|e| e.take(2_000).read_to_string(&mut dicho));
            let dicho = dicho.trim();
            return Err(match dicho.is_empty() {
                true => "No contestó lo que se le pidió".into(),
                false => format!("No se pudo conectar: {dicho}"),
            });
        }
        leida
    }

    fn leer(&self, mut salida: impl BufRead, id: Option<u64>) -> Result<Option<Value>, String> {
        let Some(respuesta) = cabeceras(&mut salida) else { return Ok(None) };
        match respuesta.estado {
            200..=299 => {}
            estado => return Err(self.por_que(estado, &mut salida)),
        }
        if let Some(sesion) = respuesta.sesion {
            *abrir_candado(&self.sesion) = Some(sesion);
        }
        let Some(id) = id else { return Ok(Some(Value::Null)) };
        let mia = |m: &Value| m["id"].as_u64() == Some(id) && m["method"].is_null();
        if !respuesta.por_partes {
            let mut todo = Vec::new();
            salida.read_to_end(&mut todo).map_err(|e| e.to_string())?;
            return Ok(serde_json::from_slice::<Value>(&todo).ok().filter(mia));
        }
        // Eventos: cada uno son líneas «data:» y termina en una vacía. Lo que no es la respuesta se deja pasar.
        let (mut dato, mut linea) = (String::new(), String::new());
        while salida.read_line(&mut linea).is_ok_and(|n| n > 0) {
            let suya = linea.trim_end_matches(['\r', '\n']);
            if let Some(parte) = suya.strip_prefix("data:") {
                dato.push_str(parte.strip_prefix(' ').unwrap_or(parte));
                dato.push('\n');
            } else if suya.is_empty() {
                if let Some(mensaje) = serde_json::from_str::<Value>(&dato).ok().filter(mia) {
                    return Ok(Some(mensaje));
                }
                dato.clear();
            }
            linea.clear();
        }
        Ok(None)
    }

    fn por_que(&self, estado: u16, salida: &mut impl Read) -> String {
        match estado {
            300..=399 => "Esa dirección manda a otra. Pon la definitiva: Malacate no la sigue, por tu clave".into(),
            401 | 403 if self.clave.is_none() => {
                "Pide una clave. Si solo deja entrar iniciando sesión en una página, Malacate todavía no puede".into()
            }
            401 | 403 => "No aceptó la clave".into(),
            404 if abrir_candado(&self.sesion).is_some() => "Terminó la sesión. Prueba otra vez".into(),
            404 | 405 => format!("Ahí no hay un conector ({estado})"),
            _ => {
                let mut dicho = Vec::new();
                let _ = salida.take(500).read_to_end(&mut dicho);
                let dicho = String::from_utf8_lossy(&dicho).split_whitespace().collect::<Vec<_>>().join(" ");
                format!("Contestó {estado}. {dicho}").trim_end().to_string()
            }
        }
    }

    pub fn avisar(&self, mensaje: &Value) -> Result<(), String> {
        self.mandar(mensaje, None, Duration::from_secs(PARA_CONECTAR)).map(drop)
    }

    pub fn pedir(&self, metodo: &str, parametros: &Value, limite: Duration) -> Result<Value, String> {
        let id = self.siguiente.fetch_add(1, Ordering::Relaxed);
        let respuesta = self.mandar(&pedido(id, metodo, parametros), Some(id), limite)?.unwrap_or_default();
        let resultado = resultado(&respuesta)?;
        if metodo == "initialize" {
            let version = resultado["protocolVersion"].as_str().filter(|v| se_repite(v));
            *abrir_candado(&self.version) = version.map(String::from);
        }
        Ok(resultado)
    }
}

/// Lo que manda el servidor y hay que devolverle en una cabecera.
fn se_repite(valor: &str) -> bool {
    (1..=500).contains(&valor.len()) && valor.chars().all(|c| c.is_ascii_graphic())
}

fn cabeceras(salida: &mut impl BufRead) -> Option<Respuesta> {
    let mut respuesta = Respuesta { estado: 0, sesion: None, por_partes: false };
    for _ in 0..CABECERAS {
        let mut linea = Vec::new();
        salida.read_until(b'\n', &mut linea).ok().filter(|n| *n > 0)?;
        let linea = String::from_utf8_lossy(&linea);
        let linea = linea.trim_end();
        if linea.starts_with("HTTP/") {
            respuesta.estado = linea.split(' ').nth(1)?.parse().ok()?;
        } else if linea.is_empty() && respuesta.estado >= 200 {
            return Some(respuesta);
        } else if let Some((nombre, valor)) = linea.split_once(':') {
            let valor = valor.trim();
            match nombre.to_ascii_lowercase().as_str() {
                "mcp-session-id" => respuesta.sesion = Some(valor.to_string()).filter(|v| se_repite(v)),
                "content-type" => respuesta.por_partes = valor.to_ascii_lowercase().starts_with("text/event-stream"),
                _ => {}
            }
        }
    }
    None
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_50_solo_direcciones_cifradas_o_de_este_equipo() {
        for buena in [
            "https://mcp.ejemplo.com/mcp",
            "https://ejemplo.com:8443/a?b=c",
            "http://localhost:3000/mcp",
            "http://127.0.0.1/",
            "http://[::1]:8080/mcp",
            "https://interno/mcp",
        ] {
            assert!(se_puede(buena), "{buena}");
        }
        for mala in [
            "http://ejemplo.com/mcp",
            "http://localhost.malo.test/",
            "http://localhost@malo.test/",
            "https://yo:clave@ejemplo.com/",
            "https://ejemplo.com\\@malo.test/",
            "https://",
            "https:///mcp",
            "https://ejemplo.com:0/",
            "https://ejemplo.com:x/",
            "https://ejemplo.com/ con espacio",
            "https://ejemplo.com/\nheader = x",
            "https://ejemplo.com/\"x",
            "HTTPS://ejemplo.com/",
            "file:///etc/passwd",
        ] {
            assert!(!se_puede(mala), "{mala}");
        }
    }
}
