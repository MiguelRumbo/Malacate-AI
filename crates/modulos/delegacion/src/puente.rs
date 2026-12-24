//! Lo que corre la CLI: pasa cada mensaje a la app y devuelve su respuesta. No decide nada.

use crate::{MAXIMO, linea};
use serde_json::{Value, json};
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

/// Codex deja de esperar a los 60 segundos.
const ESPERA: Duration = Duration::from_secs(60);

pub fn puente(archivo: &Path, mut entrada: impl BufRead, mut salida: impl Write) -> io::Result<()> {
    let secreto = fs::read_to_string(archivo)?;
    let (puerto, llave) = secreto
        .split_once('\n')
        .and_then(|(puerto, llave)| Some((puerto.parse::<u16>().ok()?, llave.trim_end())))
        .ok_or_else(|| io::Error::other("el archivo de los ayudantes no sirve"))?;
    let app = SocketAddr::from(([127, 0, 0, 1], puerto));
    loop {
        let mut mensaje = Vec::new();
        if (&mut entrada).take(MAXIMO as u64 + 1).read_until(b'\n', &mut mensaje)? == 0 {
            return Ok(());
        }
        let cortado = mensaje.last() != Some(&b'\n');
        if !cortado {
            mensaje.pop();
        }
        let respuesta = if cortado && mensaje.len() > MAXIMO {
            saltar_linea(&mut entrada)?;
            Some(error(Value::Null, -32600, "El mensaje pasa de 1 MB"))
        } else if mensaje.iter().all(u8::is_ascii_whitespace) {
            None
        } else {
            enviar(&app, llave, &mensaje).or_else(|| {
                let id = serde_json::from_slice::<Value>(&mensaje).ok()?.get("id")?.clone();
                Some(error(id, -32000, "Malacate no contesta. Sigue sin esta herramienta."))
            })
        };
        if let Some(respuesta) = respuesta {
            writeln!(salida, "{respuesta}")?;
            salida.flush()?;
        }
    }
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

/// `None`: no contestó, sea porque era una notificación o porque no se pudo.
fn enviar(app: &SocketAddr, llave: &str, mensaje: &[u8]) -> Option<String> {
    let mut conexion = TcpStream::connect_timeout(app, Duration::from_secs(10)).ok()?;
    conexion.set_read_timeout(Some(ESPERA)).ok()?;
    conexion.set_write_timeout(Some(ESPERA)).ok()?;
    conexion.write_all(&[llave.as_bytes(), b"\n", mensaje, b"\n"].concat()).ok()?;
    String::from_utf8(linea(&mut BufReader::new(conexion), 4 * MAXIMO)?).ok()
}
