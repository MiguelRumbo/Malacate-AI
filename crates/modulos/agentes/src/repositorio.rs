//! Todo el SQL del módulo.

use contratos::agentes::{Agente, Ficha};
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, Connection, OptionalExtension, Row};
use nucleo::{Base, ErrorBase};

const PASOS: &[&str] = &["CREATE TABLE agentes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    ficha TEXT NOT NULL,
    encendido INTEGER NOT NULL DEFAULT 1
);
CREATE TABLE agentes_de_fabrica (proyecto INTEGER PRIMARY KEY)"];

pub fn migrar(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("agentes", PASOS)
}

/// La primera vez pone los de fábrica. Quitarlos todos no los trae de vuelta.
pub fn todos(base: &Base, proyecto: i64, fabrica: &[Ficha]) -> Result<Vec<Agente>, ErrorBase> {
    base.con(|c| {
        let cambio = c.transaction()?;
        if cambio.execute("INSERT OR IGNORE INTO agentes_de_fabrica VALUES (?1)", [proyecto])? == 1 {
            for ficha in fabrica {
                insertar(&cambio, proyecto, ficha)?;
            }
        }
        cambio.commit()?;
        c.prepare("SELECT * FROM agentes WHERE proyecto = ?1 ORDER BY id")?.query_map([proyecto], leer)?.collect()
    })
}

pub fn uno(base: &Base, id: i64) -> Result<Option<Agente>, ErrorBase> {
    base.con(|c| c.query_row("SELECT * FROM agentes WHERE id = ?1", [id], leer).optional())
}

pub fn crear(base: &Base, proyecto: i64, ficha: &Ficha) -> Result<Agente, ErrorBase> {
    base.con(|c| insertar(c, proyecto, ficha))
}

pub fn cambiar(base: &Base, id: i64, ficha: &Ficha) -> Result<(), ErrorBase> {
    base.con(|c| c.execute("UPDATE agentes SET ficha = ?2 WHERE id = ?1", (id, texto(ficha)?)).map(drop))
}

pub fn encender(base: &Base, id: i64, encendido: bool) -> Result<(), ErrorBase> {
    base.con(|c| c.execute("UPDATE agentes SET encendido = ?2 WHERE id = ?1", (id, encendido)).map(drop))
}

pub fn quitar(base: &Base, id: i64) -> Result<(), ErrorBase> {
    base.con(|c| c.execute("DELETE FROM agentes WHERE id = ?1", [id]).map(drop))
}

fn insertar(c: &Connection, proyecto: i64, ficha: &Ficha) -> rusqlite::Result<Agente> {
    c.query_row("INSERT INTO agentes (proyecto, ficha) VALUES (?1, ?2) RETURNING *", (proyecto, texto(ficha)?), leer)
}

fn leer(f: &Row) -> rusqlite::Result<Agente> {
    let ficha = serde_json::from_str(&f.get::<_, String>(2)?)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(2, Type::Text, e.into()))?;
    Ok(Agente { id: f.get(0)?, proyecto: f.get(1)?, ficha, encendido: f.get(3)? })
}

fn texto(ficha: &Ficha) -> rusqlite::Result<String> {
    serde_json::to_string(ficha).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}
