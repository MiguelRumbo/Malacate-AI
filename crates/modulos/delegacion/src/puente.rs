//! Lo que corre la CLI: pasa cada mensaje a la app y devuelve su respuesta. No decide nada.

use crate::{MAXIMO, linea};
use contratos::delegacion::ESPERA_MAXIMA;
use serde_json::{Value, json};
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

const ESPERA: Duration = Duration::from_secs(60);
/// Lo que la app se da para contestar una herramienta, y un margen.
const DE_HERRAMIENTA: Duration = Duration::from_secs(ESPERA_MAXIMA.as_secs() + 30);

pub fn puente(archivo: &Path, mut entrada: impl BufRead, salida: impl Write + Send) -> io::Result<()> {
    let (app, llave) = leer_llave(archivo)?;
    let llave = llave.as_str();
    let salida = Mutex::new(salida);
    let escribir = |respuesta: String| {
        let mut salida = salida.lock().unwrap_or_else(PoisonError::into_inner);
        writeln!(salida, "{respuesta}").and_then(|()| salida.flush())
    };
    // Las herramientas, cada una por su lado: una puede esperar minutos a la persona y la IA pide varias a la vez.
    thread::scope(|vuelo| {
        loop {
            let mut mensaje = Vec::new();
            if (&mut entrada).take(MAXIMO as u64 + 1).read_until(b'\n', &mut mensaje)? == 0 {
                return Ok(());
            }
            let cortado = mensaje.last() != Some(&b'\n');
            if !cortado {
                mensaje.pop();
            }
            if cortado && mensaje.len() > MAXIMO {
                saltar_linea(&mut entrada)?;
                escribir(error(Value::Null, -32600, "El mensaje pasa de 1 MB"))?;
            } else if !mensaje.iter().all(u8::is_ascii_whitespace) {
                let entendido = serde_json::from_slice::<Value>(&mensaje).unwrap_or_default();
                let de_herramienta = entendido["method"] == "tools/call";
                let escribir = &escribir;
                let llevar = move || {
                    let espera = if de_herramienta { DE_HERRAMIENTA } else { ESPERA };
                    let respuesta = enviar(&app, llave, &mensaje, espera).or_else(|| {
                        let id = entendido.get("id")?.clone();
                        Some(error(id, -32000, "Malacate no contesta. Sigue sin esta herramienta."))
                    });
                    respuesta.map_or(Ok(()), escribir)
                };
                if de_herramienta {
                    vuelo.spawn(llevar);
                } else {
                    llevar()?;
                }
            }
        }
    })
}

/// Dónde está la app y con qué se presenta quien le habla.
pub(crate) fn leer_llave(archivo: &Path) -> io::Result<(SocketAddr, String)> {
    let secreto = fs::read_to_string(archivo)?;
    let (puerto, llave) = secreto
        .split_once('\n')
        .and_then(|(puerto, llave)| Some((puerto.parse::<u16>().ok()?, llave.trim_end())))
        .ok_or_else(|| io::Error::other("el archivo de los ayudantes no sirve"))?;
    Ok((SocketAddr::from(([127, 0, 0, 1], puerto)), llave.into()))
}

/// Puede tardar lo que la persona.
pub(crate) fn preguntar(app: &SocketAddr, llave: &str, mensaje: &[u8]) -> Option<String> {
    enviar(app, llave, mensaje, DE_HERRAMIENTA)
}

fn error(id: Value, codigo: i32, mensaje: &str) -> String {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": codigo, "message": mensaje}}).to_string()
}

fn saltar_linea(entrada: &mut impl BufRead) -> io::Result<()> {
    let mut trozo = Vec::new();
    while (&mut *entrada).take(65_536).read_until(b'\n', &mut trozo)? > 0 && trozo.last() != Some(&b'\n') {
        trozo.clear();
    }
    Ok(())
}

/// Encerrada en Windows, la IA solo alcanza la salida de Malacate: por ahí se llega a la app (ADR 0042).
pub(crate) fn conectar(app: &SocketAddr, salida: Option<SocketAddr>) -> Option<TcpStream> {
    const LIMITE: Duration = Duration::from_secs(10);
    let Some(salida) = salida else {
        return TcpStream::connect_timeout(app, LIMITE).ok();
    };
    let mut conexion = TcpStream::connect_timeout(&salida, LIMITE).ok()?;
    conexion.set_read_timeout(Some(LIMITE)).ok()?;
    write!(conexion, "CONNECT {app} HTTP/1.1\r\n\r\n").ok()?;
    let (mut dicho, mut letra) = (Vec::new(), [0; 1]);
    while !dicho.ends_with(b"\r\n\r\n") {
        if dicho.len() > 1024 || conexion.read(&mut letra).ok()? == 0 {
            return None;
        }
        dicho.push(letra[0]);
    }
    dicho.starts_with(b"HTTP/1.1 200").then_some(conexion)
}

/// `None`: no contestó, sea porque era una notificación o porque no se pudo.
fn enviar(app: &SocketAddr, llave: &str, mensaje: &[u8], espera: Duration) -> Option<String> {
    let salida = std::env::var("MALACATE_SALIDA").ok().and_then(|s| s.parse().ok());
    let mut conexion = conectar(app, salida)?;
    conexion.set_read_timeout(Some(espera)).ok()?;
    conexion.set_write_timeout(Some(ESPERA)).ok()?;
    conexion.write_all(&[llave.as_bytes(), b"\n", mensaje, b"\n"].concat()).ok()?;
    String::from_utf8(linea(&mut BufReader::new(conexion), 5 * MAXIMO)?).ok()
}
