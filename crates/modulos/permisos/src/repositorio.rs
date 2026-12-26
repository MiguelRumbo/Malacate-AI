//! El único lugar con SQL de este módulo.

use crate::reglas::permiso_de;
use contratos::permisos::{Accion, ClaseRegla, ErrorPermisos, Regla, Respuesta, Solicitud};
use nucleo::rusqlite::{self, Connection, OptionalExtension, Row};
use nucleo::{Base, ErrorBase};

// AUTOINCREMENT: un id borrado no vuelve, así una respuesta vieja no sirve para otra solicitud.
const PASOS: &[&str] = &[
    "CREATE TABLE solicitudes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hilo INTEGER NOT NULL,
    accion TEXT NOT NULL,
    motivo TEXT NOT NULL,
    creada INTEGER NOT NULL,
    respuesta TEXT,
    resuelta INTEGER
)",
    "ALTER TABLE solicitudes ADD COLUMN proyecto INTEGER NOT NULL DEFAULT 0;
ALTER TABLE solicitudes ADD COLUMN recordable INTEGER NOT NULL DEFAULT 0;
CREATE TABLE reglas_de_permiso (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    freno INTEGER NOT NULL,
    texto TEXT NOT NULL,
    creada INTEGER NOT NULL,
    UNIQUE (proyecto, freno, texto)
)",
    "ALTER TABLE solicitudes ADD COLUMN contestado TEXT",
    "ALTER TABLE solicitudes ADD COLUMN programas TEXT NOT NULL DEFAULT '[]'",
];

type R<T> = Result<T, ErrorPermisos>;

pub fn migrar(base: &Base) -> R<()> {
    base.migrar("permisos", PASOS).map_err(fallo)
}

pub fn crear(base: &Base, proyecto: i64, s: &Solicitud) -> R<i64> {
    let accion = serde_json::to_string(&s.accion).map_err(|e| ErrorPermisos::Base(e.to_string()))?;
    let programas = serde_json::to_string(&s.programas).map_err(|e| ErrorPermisos::Base(e.to_string()))?;
    base.con(|c| {
        c.execute(
            "INSERT INTO solicitudes (hilo, accion, motivo, creada, proyecto, recordable, programas)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            (s.hilo, accion, &s.motivo, s.creada, proyecto, s.recordable, programas),
        )?;
        Ok(c.last_insert_rowid())
    })
    .map_err(fallo)
}

pub fn respuesta(base: &Base, id: i64) -> R<Option<Respuesta>> {
    interpretar(base.con(|c| leer(c, id)).map_err(fallo)?)
}

/// Solo cambia una solicitud que siga esperando.
pub fn resolver(base: &Base, id: i64, respuesta: Respuesta, cuando: i64) -> R<()> {
    let previa = base
        .con(|c| {
            let cambio = c.transaction()?;
            let previa = if contestar(&cambio, id, respuesta, cuando)? { None } else { Some(leer(&cambio, id)?) };
            cambio.commit()?;
            Ok(previa)
        })
        .map_err(fallo)?;
    previa.map_or(Ok(()), |previa| Err(ya_no(previa)?))
}

pub fn accion(base: &Base, id: i64) -> R<Option<Accion>> {
    let leer = |c: &mut Connection| {
        c.query_row("SELECT accion FROM solicitudes WHERE id = ?1", [id], |f| f.get::<_, String>(0)).optional()
    };
    Ok(base.con(leer).map_err(fallo)?.and_then(|a| serde_json::from_str(&a).ok()))
}

/// Su hilo y los programas que se pueden permitir en él.
pub fn programas(base: &Base, id: i64) -> R<(i64, Vec<String>)> {
    let fila: Option<(i64, String)> = base
        .con(|c| {
            c.query_row("SELECT hilo, programas FROM solicitudes WHERE id = ?1", [id], |f| Ok((f.get(0)?, f.get(1)?)))
                .optional()
        })
        .map_err(fallo)?;
    let (hilo, programas) = fila.ok_or(ErrorPermisos::NoExiste)?;
    Ok((hilo, serde_json::from_str(&programas).map_err(|e| ErrorPermisos::Base(e.to_string()))?))
}

/// Guarda lo que contestó y da la solicitud por resuelta, las dos cosas o ninguna.
pub fn contestar_pregunta(base: &Base, id: i64, respuestas: &[Vec<String>], cuando: i64) -> R<()> {
    let todo = serde_json::to_string(respuestas).map_err(|e| ErrorPermisos::Base(e.to_string()))?;
    base.con(|c| {
        let cambio = c.transaction()?;
        if !contestar(&cambio, id, Respuesta::Permitida, cuando)? {
            return Ok(ya_no(leer(&cambio, id)?).and_then(Err));
        }
        cambio.execute("UPDATE solicitudes SET contestado = ?2 WHERE id = ?1", (id, todo))?;
        cambio.commit()?;
        Ok(Ok(()))
    })
    .map_err(fallo)?
}

/// Puede llevar algo privado: al entregarlo se borra.
pub fn contestado(base: &Base, id: i64) -> R<Vec<Vec<String>>> {
    let todo: Option<String> = base
        .con(|c| {
            let cambio = c.transaction()?;
            let hay = cambio.query_row("SELECT contestado FROM solicitudes WHERE id = ?1", [id], |f| f.get(0));
            let hay = hay.optional()?.flatten();
            cambio.execute("UPDATE solicitudes SET contestado = NULL WHERE id = ?1", [id])?;
            cambio.commit()?;
            Ok(hay)
        })
        .map_err(fallo)?;
    serde_json::from_str(todo.as_deref().unwrap_or("[]")).map_err(|e| ErrorPermisos::Base(e.to_string()))
}

/// `false`: ya no esperaba respuesta.
fn contestar(c: &Connection, id: i64, respuesta: Respuesta, cuando: i64) -> rusqlite::Result<bool> {
    let cambiadas = c.execute(
        "UPDATE solicitudes SET respuesta = ?2, resuelta = ?3 WHERE id = ?1 AND respuesta IS NULL",
        (id, texto(respuesta), cuando),
    )?;
    Ok(cambiadas == 1)
}

/// Por qué no se pudo responder.
fn ya_no(previa: Option<Option<String>>) -> R<ErrorPermisos> {
    Ok(match interpretar(previa)? {
        Some(Respuesta::Vencida) => ErrorPermisos::Vencida,
        Some(_) => ErrorPermisos::YaResuelta,
        None => ErrorPermisos::Base("no se pudo guardar la respuesta".into()),
    })
}

/// Permite la solicitud y recuerda su comando, las dos cosas o ninguna.
pub fn permitir_siempre(base: &Base, id: i64, cuando: i64) -> R<Regla> {
    base.con(|c| {
        let cambio = c.transaction()?;
        let fila: Option<(i64, String, bool)> = cambio
            .query_row("SELECT proyecto, accion, recordable FROM solicitudes WHERE id = ?1", [id], |f| {
                Ok((f.get(0)?, f.get(1)?, f.get(2)?))
            })
            .optional()?;
        let Some((proyecto, accion, recordable)) = fila else { return Ok(Err(ErrorPermisos::NoExiste)) };
        let accion = serde_json::from_str::<Accion>(&accion).ok();
        let Some((clase, texto)) = accion.as_ref().and_then(permiso_de) else {
            return Ok(Err(ErrorPermisos::NoRecordable));
        };
        if !recordable {
            return Ok(Err(ErrorPermisos::NoRecordable));
        }
        if !contestar(&cambio, id, Respuesta::Permitida, cuando)? {
            return Ok(ya_no(leer(&cambio, id)?).and_then(Err));
        }
        cambio.execute(
            "INSERT OR IGNORE INTO reglas_de_permiso (proyecto, freno, texto, creada) VALUES (?1, ?2, ?3, ?4)",
            (proyecto, numero(clase), &texto, cuando),
        )?;
        let regla = cambio.query_row(
            &format!("SELECT {REGLA} FROM reglas_de_permiso WHERE proyecto = ?1 AND freno = ?2 AND texto = ?3"),
            (proyecto, numero(clase), &texto),
            leer_regla,
        )?;
        cambio.commit()?;
        Ok(Ok(regla))
    })
    .map_err(fallo)?
}

const REGLA: &str = "id, proyecto, freno, texto, creada";

/// Lo que se guarda en la columna `freno`.
fn numero(clase: ClaseRegla) -> i64 {
    match clase {
        ClaseRegla::Permiso => 0,
        ClaseRegla::Freno => 1,
        ClaseRegla::Herramienta => 2,
        ClaseRegla::Sitio => 3,
    }
}

fn leer_regla(f: &Row) -> rusqlite::Result<Regla> {
    let clase = match f.get(2)? {
        0 => ClaseRegla::Permiso,
        2 => ClaseRegla::Herramienta,
        3 => ClaseRegla::Sitio,
        // Ante la duda, frena.
        _ => ClaseRegla::Freno,
    };
    Ok(Regla { id: f.get(0)?, proyecto: f.get(1)?, clase, texto: f.get(3)?, creada: f.get(4)? })
}

pub fn reglas(base: &Base, proyecto: i64) -> R<Vec<Regla>> {
    base.con(|c| {
        c.prepare(&format!("SELECT {REGLA} FROM reglas_de_permiso WHERE proyecto = ?1 ORDER BY id"))?
            .query_map([proyecto], leer_regla)?
            .collect()
    })
    .map_err(fallo)
}

/// `None`: ya estaba.
pub fn agregar_freno(base: &Base, proyecto: i64, texto: &str, cuando: i64) -> R<Option<Regla>> {
    base.con(|c| {
        c.query_row(
            &format!(
                "INSERT INTO reglas_de_permiso (proyecto, freno, texto, creada) VALUES (?1, 1, ?2, ?3)
                 ON CONFLICT DO NOTHING RETURNING {REGLA}"
            ),
            (proyecto, texto, cuando),
            leer_regla,
        )
        .optional()
    })
    .map_err(fallo)
}

pub fn permitir_comando(base: &Base, proyecto: i64, comando: &str, cuando: i64) -> R<Regla> {
    base.con(|c| {
        c.query_row(
            &format!(
                "INSERT INTO reglas_de_permiso (proyecto, freno, texto, creada) VALUES (?1, 0, ?2, ?3)
                 ON CONFLICT DO UPDATE SET texto = texto RETURNING {REGLA}"
            ),
            (proyecto, comando, cuando),
            leer_regla,
        )
    })
    .map_err(fallo)
}

/// `false` si no había tal regla.
pub fn quitar_regla(base: &Base, id: i64) -> R<bool> {
    base.con(|c| Ok(c.execute("DELETE FROM reglas_de_permiso WHERE id = ?1", [id])? > 0)).map_err(fallo)
}

pub fn olvidar(base: &Base, conector: &str, herramientas: Option<&[String]>) -> R<()> {
    base.con(|c| {
        let cambio = c.transaction()?;
        match herramientas {
            Some(cuales) => {
                let mut borrar = cambio.prepare("DELETE FROM reglas_de_permiso WHERE freno = 2 AND texto = ?1")?;
                cuales.iter().try_for_each(|h| borrar.execute([format!("{conector}/{h}")]).map(drop))?;
            }
            // Sin comodines: un nombre puede llevar `%` o `_`.
            None => {
                let suyo = format!("{conector}/");
                cambio.execute(
                    "DELETE FROM reglas_de_permiso WHERE freno = 2 AND substr(texto, 1, length(?1)) = ?1",
                    [suyo],
                )?;
            }
        }
        cambio.commit()
    })
    .map_err(fallo)
}

pub fn pendientes(base: &Base) -> R<Vec<Solicitud>> {
    let filas: Vec<(i64, i64, String, String, i64, bool, String)> = base
        .con(|c| {
            c.prepare("SELECT id, hilo, accion, motivo, creada, recordable, programas FROM solicitudes WHERE respuesta IS NULL ORDER BY id")?
                .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?, f.get(4)?, f.get(5)?, f.get(6)?)))?
                .collect()
        })
        .map_err(fallo)?;
    filas
        .into_iter()
        .map(|(id, hilo, accion, motivo, creada, recordable, programas)| {
            let accion = serde_json::from_str(&accion).map_err(|e| ErrorPermisos::Base(e.to_string()))?;
            let programas = serde_json::from_str(&programas).unwrap_or_default();
            Ok(Solicitud { id, hilo, accion, motivo, creada, recordable, programas })
        })
        .collect()
}

/// Devuelve las que vencieron.
pub fn vencer(base: &Base, hilo: Option<i64>, cuando: i64) -> R<Vec<i64>> {
    base.con(|c| {
        let cambio = c.transaction()?;
        let ids = cambio
            .prepare(
                "UPDATE solicitudes SET respuesta = ?1, resuelta = ?2
                 WHERE respuesta IS NULL AND (?3 IS NULL OR hilo = ?3) RETURNING id",
            )?
            .query_map((texto(Respuesta::Vencida), cuando, hilo), |f| f.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        cambio.commit()?;
        Ok(ids)
    })
    .map_err(fallo)
}

fn leer(c: &Connection, id: i64) -> rusqlite::Result<Option<Option<String>>> {
    c.query_row("SELECT respuesta FROM solicitudes WHERE id = ?1", [id], |f| f.get(0)).optional()
}

fn interpretar(fila: Option<Option<String>>) -> R<Option<Respuesta>> {
    let Some(guardada) = fila.ok_or(ErrorPermisos::NoExiste)? else { return Ok(None) };
    [Respuesta::Permitida, Respuesta::Negada, Respuesta::Vencida]
        .into_iter()
        .find(|r| texto(*r) == guardada)
        .map(Some)
        .ok_or_else(|| ErrorPermisos::Base("la respuesta guardada no se reconoce".into()))
}

fn texto(respuesta: Respuesta) -> &'static str {
    match respuesta {
        Respuesta::Permitida => "Permitida",
        Respuesta::Negada => "Negada",
        Respuesta::Vencida => "Vencida",
    }
}

fn fallo(error: ErrorBase) -> ErrorPermisos {
    ErrorPermisos::Base(error.to_string())
}
