//! Su base de datos, abierta solo para leer. Su comando no sirve: lista solo las de la carpeta en que se corre.

use super::{Conversacion, no_esta, no_se_leyo, por_fecha, su_lugar, titulo, una_vez};
use contratos::motores::{ErrorMotor, Intercambio, Previa};
use nucleo::rusqlite::{self, Connection, OpenFlags, OptionalExtension};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub(crate) fn base() -> Option<PathBuf> {
    su_lugar("XDG_DATA_HOME", ".local/share").map(|c| c.join("opencode/opencode.db"))
}

fn abrir(base: &Path) -> Result<Connection, ErrorMotor> {
    let conexion =
        Connection::open_with_flags(base, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX);
    let conexion = conexion.map_err(|e| no_se_leyo(base, e))?;
    // Puede estar abierta y escribiendo.
    conexion.busy_timeout(Duration::from_secs(3)).map_err(|e| no_se_leyo(base, e))?;
    Ok(conexion)
}

/// Sin las de sus subagentes ni las que la persona guardó.
const SUYAS: &str = "SELECT id, title, directory, time_updated, revert FROM session WHERE parent_id IS NULL";

type Fila = (Previa, Option<String>);

fn fila(f: &rusqlite::Row<'_>) -> rusqlite::Result<Fila> {
    let carpetas = vec![PathBuf::from(f.get::<_, String>(2)?)];
    let titulo = titulo(None, &f.get::<_, String>(1)?);
    Ok((Previa { id: f.get(0)?, titulo, carpetas, movida: f.get(3)? }, f.get(4)?))
}

fn por_donde_anduvo(c: &Connection, previa: &mut Previa) -> rusqlite::Result<()> {
    let mut carpetas =
        c.prepare_cached("SELECT DISTINCT json_extract(data, '$.path.cwd') FROM message WHERE session_id = ?1")?;
    for carpeta in carpetas.query_map([&previa.id], |f| f.get::<_, Option<String>>(0))? {
        una_vez(&mut previa.carpetas, &carpeta?.unwrap_or_default());
    }
    Ok(())
}

pub(crate) fn todas(base: &Path) -> Result<Vec<Previa>, ErrorMotor> {
    if !base.exists() {
        return Ok(Vec::new());
    }
    let c = abrir(base)?;
    let leer = || -> rusqlite::Result<Vec<Previa>> {
        let con_mensajes = format!("{SUYAS} AND EXISTS (SELECT 1 FROM message WHERE session_id = session.id)");
        let filas: Vec<Fila> = c.prepare(&con_mensajes)?.query_map([], fila)?.collect::<Result<_, _>>()?;
        let mut previas = Vec::new();
        for (mut previa, _) in filas {
            por_donde_anduvo(&c, &mut previa)?;
            previas.push(previa);
        }
        Ok(previas)
    };
    leer().map(por_fecha).map_err(|e| no_se_leyo(base, e))
}

pub(crate) fn una(base: &Path, id: &str) -> Result<(Previa, Vec<Intercambio>), ErrorMotor> {
    let c = abrir(base)?;
    let leer = || -> rusqlite::Result<Option<(Previa, Vec<Intercambio>)>> {
        let suya = c.query_row(&format!("{SUYAS} AND id = ?1"), [id], fila).optional()?;
        let Some((mut previa, vuelta)) = suya else { return Ok(None) };
        por_donde_anduvo(&c, &mut previa)?;
        // La persona regresó hasta ese mensaje: lo de ahí en adelante ya no cuenta.
        let vuelta = vuelta.and_then(|v| serde_json::from_str::<Value>(&v).ok());
        let hasta = vuelta.and_then(|v| v["messageID"].as_str().map(str::to_string));
        let mut conversacion = Conversacion::default();
        let mut mensajes = c.prepare("SELECT id, time_created, data FROM message WHERE session_id = ?1 ORDER BY id")?;
        let mut partes = c.prepare("SELECT data FROM part WHERE message_id = ?1 ORDER BY id")?;
        let dato =
            |f: &rusqlite::Row<'_>, i| f.get::<_, String>(i).map(|d| serde_json::from_str(&d).unwrap_or(Value::Null));
        for mensaje in mensajes.query_map([id], |f| Ok((f.get::<_, String>(0)?, f.get::<_, i64>(1)?, dato(f, 2)?)))? {
            let (mensaje, cuando, datos) = mensaje?;
            if hasta.as_ref() == Some(&mensaje) {
                break;
            }
            let modelo = datos["modelID"].as_str();
            let suyas: Vec<Value> = partes.query_map([&mensaje], |f| dato(f, 0))?.collect::<Result<_, _>>()?;
            // `synthetic`: lo puso el programa.
            let textos =
                || suyas.iter().filter(|p| p["type"] == "text" && p["synthetic"] != true && p["ignored"] != true);
            if datos["role"] == "user" {
                let texto = textos().filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join("\n");
                conversacion.persona(cuando, &texto);
                continue;
            }
            for parte in &suyas {
                match parte["type"].as_str() {
                    Some("text") => conversacion.dijo(modelo, parte["text"].as_str().unwrap_or_default()),
                    Some("tool") => {
                        let nombre = parte["tool"].as_str().unwrap_or("herramienta");
                        let estado = &parte["state"];
                        let que = [&estado["input"]["command"], &estado["title"], &estado["input"]["filePath"]];
                        let que = que.iter().find_map(|q| q.as_str().filter(|q| !q.is_empty()));
                        let linea = |q: &str| format!("{nombre}: {}", q.lines().next().unwrap_or_default());
                        conversacion.hizo(modelo, que.map_or(nombre.into(), linea));
                    }
                    _ => {}
                }
            }
        }
        Ok(Some((previa, conversacion.0)))
    };
    leer().map_err(|e| no_se_leyo(base, e))?.ok_or_else(|| no_esta(id))
}
