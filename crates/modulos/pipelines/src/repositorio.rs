//! Todo el SQL del módulo.

use crate::VUELTAS;
use crate::recetas::sin_parar;
use contratos::permisos::Modo;
use contratos::pipelines::*;
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, Connection, OptionalExtension, Row};
use nucleo::{Base, ErrorBase, ahora, tapar};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const PASOS: &[&str] = &["CREATE TABLE pipelines (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    receta TEXT NOT NULL
);
CREATE TABLE pipelines_de_fabrica (proyecto INTEGER PRIMARY KEY);
CREATE TABLE corridas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    hilo INTEGER,
    creada INTEGER NOT NULL,
    movida INTEGER NOT NULL,
    acabo INTEGER NOT NULL DEFAULT 0,
    datos TEXT NOT NULL
)"];

/// Las acabadas que se siguen enseñando.
const ACABADAS: u32 = 30;

/// Lo que se guarda de una corrida, además de sus columnas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Datos {
    pub pipeline: String,
    pub titulo: String,
    pub objetivo: String,
    pub repositorio: Option<PathBuf>,
    pub modo: Modo,
    pub pasos: Vec<Paso>,
    pub va: u32,
    /// Cuántas veces volvió atrás la revisión desde la última parada.
    pub vueltas: u32,
    pub fase: Fase,
    pub hechos: Vec<Hecho>,
    pub sin_guardar: u32,
    /// El plan al que la persona dio su visto bueno, palabra por palabra.
    pub aprobado: Option<String>,
    pub nota: Option<Nota>,
}

/// Lo que el paso debe corregir.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Nota {
    pub persona: Option<String>,
    /// Lo que dijo una revisión o un comando: se entrega como dato.
    pub dato: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Fase {
    /// El paso `va` no ha empezado.
    PorEmpezar,
    /// Se guarda antes de enviarlo: si la app se corta aquí, se busca en el hilo antes de enviarlo otra vez.
    Enviando {
        texto: String,
        desde: i64,
    },
    /// El hilo lo tiene, después de ese evento.
    Trabaja {
        desde: i64,
    },
    /// Corre el comando.
    Comprueba,
    Espera(Falta),
    Detenida(Causa),
    Terminada,
    Dejada,
}

#[derive(Debug, Clone)]
pub struct Fila {
    pub id: i64,
    pub proyecto: i64,
    pub hilo: Option<i64>,
    pub creada: i64,
    pub movida: i64,
    pub datos: Datos,
}

pub fn migrar(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("pipelines", PASOS)
}

/// La primera vez pone los de fábrica. Quitarlos todos no los trae de vuelta.
pub fn todos(base: &Base, proyecto: i64, fabrica: &[Receta]) -> Result<Vec<Pipeline>, ErrorBase> {
    base.con(|c| {
        let cambio = c.transaction()?;
        if cambio.execute("INSERT OR IGNORE INTO pipelines_de_fabrica VALUES (?1)", [proyecto])? == 1 {
            for receta in fabrica {
                insertar(&cambio, proyecto, receta)?;
            }
        }
        cambio.commit()?;
        c.prepare("SELECT * FROM pipelines WHERE proyecto = ?1 ORDER BY id")?
            .query_map([proyecto], leer_pipeline)?
            .collect()
    })
}

pub fn uno(base: &Base, id: i64) -> Result<Option<Pipeline>, ErrorBase> {
    base.con(|c| c.query_row("SELECT * FROM pipelines WHERE id = ?1", [id], leer_pipeline).optional())
}

pub fn crear(base: &Base, proyecto: i64, receta: &Receta) -> Result<Pipeline, ErrorBase> {
    base.con(|c| insertar(c, proyecto, receta))
}

pub fn cambiar(base: &Base, id: i64, receta: &Receta) -> Result<(), ErrorBase> {
    base.con(|c| c.execute("UPDATE pipelines SET receta = ?2 WHERE id = ?1", (id, texto(receta)?)).map(drop))
}

pub fn quitar(base: &Base, id: i64) -> Result<(), ErrorBase> {
    base.con(|c| c.execute("DELETE FROM pipelines WHERE id = ?1", [id]).map(drop))
}

fn insertar(c: &Connection, proyecto: i64, receta: &Receta) -> rusqlite::Result<Pipeline> {
    let sql = "INSERT INTO pipelines (proyecto, receta) VALUES (?1, ?2) RETURNING *";
    c.query_row(sql, (proyecto, texto(receta)?), leer_pipeline)
}

pub fn empezar(base: &Base, proyecto: i64, pipeline: String, pasos: Vec<Paso>, que: Encargo) -> Result<i64, ErrorBase> {
    let datos = Datos {
        pipeline,
        titulo: tapar(que.titulo.trim()),
        objetivo: tapar(que.objetivo.trim()),
        repositorio: que.repositorio,
        modo: que.modo,
        pasos,
        va: 0,
        vueltas: 0,
        fase: Fase::PorEmpezar,
        hechos: Vec::new(),
        sin_guardar: 0,
        aprobado: None,
        nota: None,
    };
    base.con(|c| {
        c.execute(
            "INSERT INTO corridas (proyecto, creada, movida, datos) VALUES (?1, ?2, ?2, ?3)",
            (proyecto, ahora(), texto(&datos)?),
        )?;
        Ok(c.last_insert_rowid())
    })
}

pub fn guardar(base: &Base, fila: &Fila) -> Result<(), ErrorBase> {
    let acabo = matches!(fila.datos.fase, Fase::Terminada | Fase::Dejada);
    base.con(|c| {
        c.execute(
            "UPDATE corridas SET hilo = ?2, movida = ?3, acabo = ?4, datos = ?5 WHERE id = ?1",
            (fila.id, fila.hilo, ahora(), acabo, texto(&fila.datos)?),
        )
        .map(drop)
    })
}

/// La que no llegó a abrir su hilo.
pub fn olvidar(base: &Base, id: i64) -> Result<(), ErrorBase> {
    base.con(|c| c.execute("DELETE FROM corridas WHERE id = ?1", [id]).map(drop))
}

pub fn corrida(base: &Base, id: i64) -> Result<Option<Fila>, ErrorBase> {
    base.con(|c| c.query_row("SELECT * FROM corridas WHERE id = ?1", [id], leer).optional())
}

pub fn corridas(base: &Base, proyecto: i64) -> Result<Vec<Fila>, ErrorBase> {
    base.con(|c| {
        c.prepare(
            "SELECT * FROM corridas WHERE proyecto = ?1 AND (acabo = 0 OR id IN
                (SELECT id FROM corridas WHERE proyecto = ?1 AND acabo = 1 ORDER BY id DESC LIMIT ?2))
             ORDER BY id DESC",
        )?
        .query_map((proyecto, ACABADAS), leer)?
        .collect()
    })
}

/// Las que no han acabado, de todos los proyectos.
pub fn abiertas(base: &Base) -> Result<Vec<Fila>, ErrorBase> {
    base.con(|c| c.prepare("SELECT * FROM corridas WHERE acabo = 0 ORDER BY id")?.query_map([], leer)?.collect())
}

pub fn de_hilo(base: &Base, hilo: i64) -> Result<Option<i64>, ErrorBase> {
    base.con(|c| c.query_row("SELECT id FROM corridas WHERE hilo = ?1 AND acabo = 0", [hilo], |f| f.get(0)).optional())
}

fn leer(f: &Row) -> rusqlite::Result<Fila> {
    Ok(Fila {
        id: f.get(0)?,
        proyecto: f.get(1)?,
        hilo: f.get(2)?,
        creada: f.get(3)?,
        movida: f.get(4)?,
        datos: de_texto(&f.get::<_, String>(6)?, 6)?,
    })
}

fn leer_pipeline(f: &Row) -> rusqlite::Result<Pipeline> {
    let receta: Receta = de_texto(&f.get::<_, String>(2)?, 2)?;
    let sin_parar = sin_parar(&receta.pasos, VUELTAS);
    Ok(Pipeline { id: f.get(0)?, proyecto: f.get(1)?, receta, sin_parar })
}

fn texto<T: Serialize>(valor: &T) -> rusqlite::Result<String> {
    serde_json::to_string(valor).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}

fn de_texto<T: DeserializeOwned>(texto: &str, columna: usize) -> rusqlite::Result<T> {
    serde_json::from_str(texto).map_err(|e| rusqlite::Error::FromSqlConversionFailure(columna, Type::Text, e.into()))
}
