//! Todo el SQL del módulo.

use contratos::comparaciones::*;
use contratos::reparto::Preferencia;
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, OptionalExtension, Row};
use nucleo::{Base, ErrorBase, ahora, tapar};
use serde::Serialize;
use serde::de::DeserializeOwned;

const PASOS: &[&str] = &[
    "CREATE TABLE comparaciones (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    titulo TEXT NOT NULL,
    objetivo TEXT NOT NULL,
    creada INTEGER NOT NULL,
    sin_guardar INTEGER NOT NULL DEFAULT 0,
    eleccion TEXT
);
CREATE TABLE comparaciones_partes (
    comparacion INTEGER NOT NULL REFERENCES comparaciones (id),
    letra TEXT NOT NULL,
    quien TEXT NOT NULL,
    hilo INTEGER,
    PRIMARY KEY (comparacion, letra)
)",
    "ALTER TABLE comparaciones ADD COLUMN ensaya TEXT;
ALTER TABLE comparaciones_partes ADD COLUMN con_regla INTEGER",
];

pub struct Fila {
    pub id: i64,
    pub proyecto: i64,
    pub titulo: String,
    pub objetivo: String,
    pub creada: i64,
    pub sin_guardar: u32,
    pub eleccion: Option<Quedo>,
    pub ensaya: Option<Ensayo>,
    /// Primero la A.
    pub partes: Vec<Guardada>,
}

#[derive(Clone)]
pub struct Guardada {
    pub letra: Letra,
    pub quien: Preferencia,
    /// `None`: no se llegó a abrir.
    pub hilo: Option<i64>,
    /// Solo en un ensayo.
    pub con_regla: Option<bool>,
}

pub fn migrar(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("comparaciones", PASOS)
}

/// Queda antes de abrir los hilos, con las letras sorteadas.
pub fn crear(base: &Base, proyecto: i64, que: &AComparar) -> Result<i64, ErrorBase> {
    base.con(|c| {
        let cambio = c.transaction()?;
        cambio.execute(
            "INSERT INTO comparaciones (proyecto, titulo, objetivo, creada, ensaya) VALUES (?1, ?2, ?3, ?4, ?5)",
            (
                proyecto,
                tapar(que.titulo.trim()),
                tapar(que.objetivo.trim()),
                ahora(),
                que.ensaya.as_ref().map(texto).transpose()?,
            ),
        )?;
        let id = cambio.last_insert_rowid();
        let al_reves: bool = cambio.query_row("SELECT random() & 1", [], |f| f.get(0))?;
        let [una, otra] = &que.ias;
        let ias = if al_reves { [otra, una] } else { [una, otra] };
        for (n, (letra, quien)) in [Letra::A, Letra::B].into_iter().zip(ias).enumerate() {
            let quien = if que.ensaya.is_some() { una } else { quien };
            let con_regla = que.ensaya.as_ref().map(|_| (n == 0) == al_reves);
            cambio.execute(
                "INSERT INTO comparaciones_partes (comparacion, letra, quien, con_regla) VALUES (?1, ?2, ?3, ?4)",
                (id, texto(&letra)?, texto(quien)?, con_regla),
            )?;
        }
        cambio.commit()?;
        Ok(id)
    })
}

pub fn abierto(base: &Base, id: i64, letra: Letra, hilo: i64, sin_guardar: u32) -> Result<(), ErrorBase> {
    base.con(|c| {
        c.execute(
            "UPDATE comparaciones_partes SET hilo = ?3 WHERE comparacion = ?1 AND letra = ?2",
            (id, texto(&letra)?, hilo),
        )?;
        c.execute("UPDATE comparaciones SET sin_guardar = ?2 WHERE id = ?1", (id, sin_guardar)).map(drop)
    })
}

/// La que no llegó a empezar.
pub fn olvidar(base: &Base, id: i64) -> Result<(), ErrorBase> {
    base.con(|c| {
        c.execute("DELETE FROM comparaciones_partes WHERE comparacion = ?1", [id])?;
        c.execute("DELETE FROM comparaciones WHERE id = ?1", [id]).map(drop)
    })
}

pub fn elegir(base: &Base, id: i64, eleccion: Quedo) -> Result<(), ErrorBase> {
    base.con(|c| c.execute("UPDATE comparaciones SET eleccion = ?2 WHERE id = ?1", (id, texto(&eleccion)?)).map(drop))
}

pub fn una(base: &Base, id: i64) -> Result<Option<Fila>, ErrorBase> {
    base.con(|c| {
        let fila = c.query_row("SELECT * FROM comparaciones WHERE id = ?1", [id], leer).optional()?;
        fila.map(|f| con_partes(c, f)).transpose()
    })
}

pub fn de_proyecto(base: &Base, proyecto: i64) -> Result<Vec<Fila>, ErrorBase> {
    base.con(|c| {
        let filas: Vec<Fila> = c
            .prepare("SELECT * FROM comparaciones WHERE proyecto = ?1 ORDER BY id")?
            .query_map([proyecto], leer)?
            .collect::<rusqlite::Result<_>>()?;
        filas.into_iter().map(|f| con_partes(c, f)).collect()
    })
}

fn leer(f: &Row) -> rusqlite::Result<Fila> {
    Ok(Fila {
        id: f.get(0)?,
        proyecto: f.get(1)?,
        titulo: f.get(2)?,
        objetivo: f.get(3)?,
        creada: f.get(4)?,
        sin_guardar: f.get(5)?,
        eleccion: f.get::<_, Option<String>>(6)?.map(|t| de_texto(&t, 6)).transpose()?,
        ensaya: f.get::<_, Option<String>>(7)?.map(|t| de_texto(&t, 7)).transpose()?,
        partes: Vec::new(),
    })
}

fn con_partes(c: &rusqlite::Connection, fila: Fila) -> rusqlite::Result<Fila> {
    let partes = c
        .prepare(
            "SELECT letra, quien, hilo, con_regla FROM comparaciones_partes WHERE comparacion = ?1 ORDER BY letra",
        )?
        .query_map([fila.id], |f| {
            Ok(Guardada {
                letra: de_texto(&f.get::<_, String>(0)?, 0)?,
                quien: de_texto(&f.get::<_, String>(1)?, 1)?,
                hilo: f.get(2)?,
                con_regla: f.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Fila { partes, ..fila })
}

fn texto<T: Serialize>(valor: &T) -> rusqlite::Result<String> {
    serde_json::to_string(valor).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}

fn de_texto<T: DeserializeOwned>(texto: &str, columna: usize) -> rusqlite::Result<T> {
    serde_json::from_str(texto).map_err(|e| rusqlite::Error::FromSqlConversionFailure(columna, Type::Text, e.into()))
}
