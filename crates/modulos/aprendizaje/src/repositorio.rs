//! Todo el SQL del módulo.

use contratos::aprendizaje::{Comparado, Final, Hecho, Que};
use contratos::motores::Ia;
use contratos::reparto::{Preferencia, Tarea};
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, OptionalExtension, Row};
use nucleo::{Base, ErrorBase};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

const PASOS: &[&str] = &[
    "CREATE TABLE aprendizaje_hechos (
    turno INTEGER PRIMARY KEY,
    proyecto INTEGER NOT NULL,
    cuando INTEGER NOT NULL,
    datos TEXT NOT NULL
);
CREATE INDEX aprendizaje_hechos_proyecto ON aprendizaje_hechos (proyecto, cuando, turno);
CREATE TABLE aprendizaje_ajustes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    que TEXT NOT NULL,
    estado TEXT NOT NULL,
    casos INTEGER NOT NULL,
    desde INTEGER NOT NULL,
    regla INTEGER,
    visto INTEGER NOT NULL
);
CREATE TABLE aprendizaje_pausas (proyecto INTEGER PRIMARY KEY)",
    "CREATE TABLE aprendizaje_comparado (
    comparacion INTEGER PRIMARY KEY,
    proyecto INTEGER NOT NULL,
    cuando INTEGER NOT NULL,
    elegida TEXT NOT NULL,
    otra TEXT NOT NULL
)",
];

/// `Aplicando`: la regla se está guardando. `Deshecho` y `Rechazado` no se muestran; quedan para no insistir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Estado {
    Aplicando,
    Pregunta,
    Activo,
    Apagado,
    Deshecho,
    Rechazado,
}

#[derive(Debug, Clone)]
pub struct Fila {
    /// 0: todavía no se guarda.
    pub id: i64,
    pub proyecto: i64,
    pub que: Que,
    pub estado: Estado,
    pub casos: u32,
    pub desde: i64,
    /// El id de su regla en el proyecto.
    pub regla: Option<i64>,
    /// El `cuando` del hecho más nuevo al cambiar de estado: lo anterior ya no cuenta.
    pub visto: i64,
}

type Datos = (Ia, Option<String>, Option<String>, Option<Tarea>, Option<Preferencia>, Option<String>, Final);

pub fn migrar(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("aprendizaje", PASOS)
}

pub fn guardar_hecho(base: &Base, h: &Hecho) -> Result<(), ErrorBase> {
    let datos = (h.ia, &h.modelo, &h.esfuerzo, h.tarea, &h.a_mano, &h.regla, h.resultado);
    base.con(|c| {
        c.execute(
            "INSERT OR IGNORE INTO aprendizaje_hechos VALUES (?1, ?2, ?3, ?4)",
            (h.turno, h.proyecto, h.cuando, texto(&datos)?),
        )
        .map(drop)
    })
}

pub fn guardar_comparado(base: &Base, m: &Comparado) -> Result<(), ErrorBase> {
    base.con(|c| {
        c.execute(
            "INSERT OR IGNORE INTO aprendizaje_comparado VALUES (?1, ?2, ?3, ?4, ?5)",
            (m.comparacion, m.proyecto, m.cuando, texto(&m.elegida)?, texto(&m.otra)?),
        )
        .map(drop)
    })
}

/// La elegida y la otra de cada comparación.
pub fn comparados(base: &Base, proyecto: i64) -> Result<Vec<(Ia, Ia)>, ErrorBase> {
    base.con(|c| {
        c.prepare("SELECT elegida, otra FROM aprendizaje_comparado WHERE proyecto = ?1")?
            .query_map([proyecto], |f| Ok((de_texto(f, 0)?, de_texto(f, 1)?)))?
            .collect()
    })
}

/// Del más viejo al más nuevo.
// shortcut: se leen todos los del proyecto en cada turno; recortar por fecha si llegan a ser decenas de miles.
pub fn hechos(base: &Base, proyecto: i64) -> Result<Vec<Hecho>, ErrorBase> {
    let leer = |fila: &Row| {
        let (ia, modelo, esfuerzo, tarea, a_mano, regla, resultado): Datos = de_texto(fila, 3)?;
        let (turno, proyecto, cuando) = (fila.get(0)?, fila.get(1)?, fila.get(2)?);
        Ok(Hecho { turno, proyecto, cuando, ia, modelo, esfuerzo, tarea, a_mano, regla, resultado })
    };
    base.con(|c| {
        c.prepare("SELECT * FROM aprendizaje_hechos WHERE proyecto = ?1 ORDER BY cuando, turno")?
            .query_map([proyecto], leer)?
            .collect()
    })
}

pub fn ajustes(base: &Base, proyecto: i64) -> Result<Vec<Fila>, ErrorBase> {
    base.con(|c| {
        c.prepare("SELECT * FROM aprendizaje_ajustes WHERE proyecto = ?1 ORDER BY id")?
            .query_map([proyecto], leer_fila)?
            .collect()
    })
}

pub fn ajuste(base: &Base, id: i64) -> Result<Option<Fila>, ErrorBase> {
    base.con(|c| c.query_row("SELECT * FROM aprendizaje_ajustes WHERE id = ?1", [id], leer_fila).optional())
}

/// Con `id` 0 la agrega y le pone el suyo.
pub fn guardar(base: &Base, fila: &mut Fila) -> Result<(), ErrorBase> {
    let id = (fila.id != 0).then_some(fila.id);
    fila.id = base.con(|c| {
        c.query_row(
            "INSERT OR REPLACE INTO aprendizaje_ajustes VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) RETURNING id",
            (
                id,
                fila.proyecto,
                texto(&fila.que)?,
                texto(&fila.estado)?,
                fila.casos,
                fila.desde,
                fila.regla,
                fila.visto,
            ),
            |f| f.get(0),
        )
    })?;
    Ok(())
}

pub fn quitar(base: &Base, id: i64) -> Result<(), ErrorBase> {
    base.con(|c| c.execute("DELETE FROM aprendizaje_ajustes WHERE id = ?1", [id]).map(drop))
}

pub fn en_pausa(base: &Base, proyecto: i64) -> Result<bool, ErrorBase> {
    base.con(|c| {
        c.query_row("SELECT count(*) FROM aprendizaje_pausas WHERE proyecto = ?1", [proyecto], |f| f.get::<_, i64>(0))
            .map(|n| n > 0)
    })
}

pub fn pausar(base: &Base, proyecto: i64, pausa: bool) -> Result<(), ErrorBase> {
    let sql = if pausa {
        "INSERT OR IGNORE INTO aprendizaje_pausas VALUES (?1)"
    } else {
        "DELETE FROM aprendizaje_pausas WHERE proyecto = ?1"
    };
    base.con(|c| c.execute(sql, [proyecto]).map(drop))
}

pub fn borrar(base: &Base, proyecto: i64) -> Result<(), ErrorBase> {
    base.con(|c| {
        let cambio = c.transaction()?;
        cambio.execute("DELETE FROM aprendizaje_hechos WHERE proyecto = ?1", [proyecto])?;
        cambio.execute("DELETE FROM aprendizaje_ajustes WHERE proyecto = ?1", [proyecto])?;
        cambio.execute("DELETE FROM aprendizaje_comparado WHERE proyecto = ?1", [proyecto])?;
        cambio.commit()
    })?;
    base.limpiar()
}

fn leer_fila(f: &Row) -> rusqlite::Result<Fila> {
    Ok(Fila {
        id: f.get(0)?,
        proyecto: f.get(1)?,
        que: de_texto(f, 2)?,
        estado: de_texto(f, 3)?,
        casos: f.get(4)?,
        desde: f.get(5)?,
        regla: f.get(6)?,
        visto: f.get(7)?,
    })
}

fn texto<T: Serialize>(valor: &T) -> rusqlite::Result<String> {
    serde_json::to_string(valor).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}

fn de_texto<T: DeserializeOwned>(fila: &Row, columna: usize) -> rusqlite::Result<T> {
    serde_json::from_str(&fila.get::<_, String>(columna)?)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(columna, Type::Text, e.into()))
}
