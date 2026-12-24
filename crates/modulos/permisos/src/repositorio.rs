//! El único lugar con SQL de este módulo.

use contratos::permisos::{Accion, ErrorPermisos, Respuesta, Solicitud};
use nucleo::rusqlite::{self, Connection, OptionalExtension};
use nucleo::{Base, ErrorBase};

// AUTOINCREMENT: un id borrado no vuelve, así una respuesta vieja no sirve para otra solicitud.
const PASOS: &[&str] = &["CREATE TABLE solicitudes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hilo INTEGER NOT NULL,
    accion TEXT NOT NULL,
    motivo TEXT NOT NULL,
    creada INTEGER NOT NULL,
    respuesta TEXT,
    resuelta INTEGER
)"];

type R<T> = Result<T, ErrorPermisos>;

pub fn migrar(base: &Base) -> R<()> {
    base.migrar("permisos", PASOS).map_err(fallo)
}

pub fn crear(base: &Base, hilo: i64, accion: &Accion, motivo: &str, creada: i64) -> R<i64> {
    let accion = serde_json::to_string(accion).map_err(|e| ErrorPermisos::Base(e.to_string()))?;
    base.con(|c| {
        c.execute(
            "INSERT INTO solicitudes (hilo, accion, motivo, creada) VALUES (?1, ?2, ?3, ?4)",
            (hilo, accion, motivo, creada),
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
            let cambiadas = cambio.execute(
                "UPDATE solicitudes SET respuesta = ?2, resuelta = ?3 WHERE id = ?1 AND respuesta IS NULL",
                (id, texto(respuesta), cuando),
            )?;
            let previa = if cambiadas == 1 { None } else { Some(leer(&cambio, id)?) };
            cambio.commit()?;
            Ok(previa)
        })
        .map_err(fallo)?;
    let Some(previa) = previa else { return Ok(()) };
    Err(match interpretar(previa)? {
        Some(Respuesta::Vencida) => ErrorPermisos::Vencida,
        Some(_) => ErrorPermisos::YaResuelta,
        None => ErrorPermisos::Base("no se pudo guardar la respuesta".into()),
    })
}

pub fn pendientes(base: &Base) -> R<Vec<Solicitud>> {
    let filas: Vec<(i64, i64, String, String, i64)> = base
        .con(|c| {
            c.prepare("SELECT id, hilo, accion, motivo, creada FROM solicitudes WHERE respuesta IS NULL ORDER BY id")?
                .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?, f.get(4)?)))?
                .collect()
        })
        .map_err(fallo)?;
    filas
        .into_iter()
        .map(|(id, hilo, accion, motivo, creada)| {
            let accion = serde_json::from_str(&accion).map_err(|e| ErrorPermisos::Base(e.to_string()))?;
            Ok(Solicitud { id, hilo, accion, motivo, creada })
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
