//! Todo el SQL del módulo.

use crate::Definicion;
use contratos::capacidades::{DeCuenta, FichaConector};
use contratos::motores::Ia;
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, Connection, OptionalExtension, Row};
use nucleo::{Base, ErrorBase};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// `aprobada` es lo que la persona vio al encender: si no es lo que se abriría hoy, está apagado.
const PASOS: &[&str] = &[
    "CREATE TABLE conectores (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ficha TEXT NOT NULL,
    aprobada TEXT,
    herramientas TEXT NOT NULL DEFAULT '[]',
    fallo TEXT
);
CREATE TABLE skills (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    nombre TEXT NOT NULL,
    detalle TEXT NOT NULL,
    programas INTEGER NOT NULL
);
CREATE TABLE capacidades_en_uso (
    proyecto INTEGER NOT NULL,
    skill INTEGER NOT NULL,
    id INTEGER NOT NULL,
    ia TEXT NOT NULL,
    PRIMARY KEY (proyecto, skill, id, ia)
)",
    "CREATE TABLE de_cuenta (
    ia TEXT NOT NULL,
    id TEXT NOT NULL,
    nombre TEXT NOT NULL,
    direccion TEXT NOT NULL,
    listo INTEGER NOT NULL,
    PRIMARY KEY (ia, id)
);
CREATE TABLE de_cuenta_en_uso (
    proyecto INTEGER NOT NULL,
    ia TEXT NOT NULL,
    id TEXT NOT NULL,
    PRIMARY KEY (proyecto, ia, id)
)",
];

pub struct Fila {
    pub id: i64,
    pub ficha: FichaConector,
    pub aprobada: Option<String>,
    pub herramientas: Vec<Definicion>,
    pub fallo: Option<String>,
}

pub struct FilaSkill {
    pub id: i64,
    pub nombre: String,
    pub detalle: String,
    pub programas: bool,
}

type R<T> = Result<T, ErrorBase>;

pub fn migrar(base: &Base) -> R<()> {
    base.migrar("capacidades", PASOS)
}

fn texto<T: Serialize>(valor: &T) -> rusqlite::Result<String> {
    serde_json::to_string(valor).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}

fn de_texto<T: DeserializeOwned>(f: &Row, columna: usize) -> rusqlite::Result<T> {
    serde_json::from_str(&f.get::<_, String>(columna)?)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(columna, Type::Text, e.into()))
}

fn leer(f: &Row) -> rusqlite::Result<Fila> {
    Ok(Fila {
        id: f.get(0)?,
        ficha: de_texto(f, 1)?,
        aprobada: f.get(2)?,
        herramientas: de_texto(f, 3)?,
        fallo: f.get(4)?,
    })
}

pub fn conectores(base: &Base) -> R<Vec<Fila>> {
    base.con(|c| c.prepare("SELECT * FROM conectores ORDER BY id")?.query_map([], leer)?.collect())
}

pub fn conector(base: &Base, id: i64) -> R<Option<Fila>> {
    base.con(|c| c.query_row("SELECT * FROM conectores WHERE id = ?1", [id], leer).optional())
}

pub fn crear(base: &Base, proyecto: i64, ficha: &FichaConector, ias: &[Ia]) -> R<i64> {
    base.con(|c| {
        let cambio = c.transaction()?;
        cambio.execute("INSERT INTO conectores (ficha) VALUES (?1)", [texto(ficha)?])?;
        let id = cambio.last_insert_rowid();
        poner(&cambio, proyecto, false, id, ias)?;
        cambio.commit()?;
        Ok(id)
    })
}

pub fn cambiar(base: &Base, id: i64, ficha: &FichaConector) -> R<()> {
    base.con(|c| c.execute("UPDATE conectores SET ficha = ?2 WHERE id = ?1", (id, texto(ficha)?)).map(drop))
}

pub fn aprobar(base: &Base, id: i64, aprobada: Option<&str>) -> R<()> {
    base.con(|c| c.execute("UPDATE conectores SET aprobada = ?2, fallo = NULL WHERE id = ?1", (id, aprobada)).map(drop))
}

pub fn abrio(base: &Base, id: i64, herramientas: &[Definicion]) -> R<()> {
    base.con(|c| {
        c.execute("UPDATE conectores SET herramientas = ?2, fallo = NULL WHERE id = ?1", (id, texto(&herramientas)?))
            .map(drop)
    })
}

pub fn fallo(base: &Base, id: i64, por: &str) -> R<()> {
    base.con(|c| c.execute("UPDATE conectores SET fallo = ?2 WHERE id = ?1", (id, por)).map(drop))
}

pub fn skills(base: &Base) -> R<Vec<FilaSkill>> {
    base.con(|c| {
        c.prepare("SELECT id, nombre, detalle, programas FROM skills ORDER BY id")?
            .query_map([], |f| {
                Ok(FilaSkill { id: f.get(0)?, nombre: f.get(1)?, detalle: f.get(2)?, programas: f.get(3)? })
            })?
            .collect()
    })
}

pub fn crear_skill(base: &Base, proyecto: i64, s: &FilaSkill, ias: &[Ia]) -> R<i64> {
    base.con(|c| {
        let cambio = c.transaction()?;
        cambio.execute(
            "INSERT INTO skills (nombre, detalle, programas) VALUES (?1, ?2, ?3)",
            (&s.nombre, &s.detalle, s.programas),
        )?;
        let id = cambio.last_insert_rowid();
        poner(&cambio, proyecto, true, id, ias)?;
        cambio.commit()?;
        Ok(id)
    })
}

/// `false`: no estaba.
pub fn quitar(base: &Base, skill: bool, id: i64) -> R<bool> {
    base.con(|c| {
        let cambio = c.transaction()?;
        let tabla = if skill { "skills" } else { "conectores" };
        let habia = cambio.execute(&format!("DELETE FROM {tabla} WHERE id = ?1"), [id])? > 0;
        cambio.execute("DELETE FROM capacidades_en_uso WHERE skill = ?1 AND id = ?2", (skill, id))?;
        cambio.commit()?;
        Ok(habia)
    })
}

fn poner(c: &Connection, proyecto: i64, skill: bool, id: i64, ias: &[Ia]) -> rusqlite::Result<()> {
    c.execute("DELETE FROM capacidades_en_uso WHERE proyecto = ?1 AND skill = ?2 AND id = ?3", (proyecto, skill, id))?;
    let mut una = c.prepare("INSERT OR IGNORE INTO capacidades_en_uso VALUES (?1, ?2, ?3, ?4)")?;
    ias.iter().try_for_each(|ia| una.execute((proyecto, skill, id, texto(ia)?)).map(drop))
}

pub fn repartir(base: &Base, proyecto: i64, skill: bool, id: i64, ias: &[Ia]) -> R<()> {
    base.con(|c| {
        let cambio = c.transaction()?;
        poner(&cambio, proyecto, skill, id, ias)?;
        cambio.commit()
    })
}

/// De cada una, quién la usa en ese proyecto.
pub fn en_uso(base: &Base, proyecto: i64, skill: bool) -> R<Vec<(i64, Ia)>> {
    base.con(|c| {
        c.prepare("SELECT id, ia FROM capacidades_en_uso WHERE proyecto = ?1 AND skill = ?2 ORDER BY ia")?
            .query_map((proyecto, skill), |f| Ok((f.get(0)?, de_texto(f, 1)?)))?
            .collect()
    })
}

/// El que cambió de dirección ya no es el que la persona eligió.
pub fn anotar_cuenta(base: &Base, ia: Ia, hay: &[DeCuenta]) -> R<()> {
    base.con(|c| {
        let (cambio, ia) = (c.transaction()?, texto(&ia)?);
        for (id, direccion) in cambio
            .prepare("SELECT id, direccion FROM de_cuenta WHERE ia = ?1")?
            .query_map([&ia], |f| Ok((f.get::<_, String>(0)?, f.get::<_, String>(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?
        {
            if !hay.iter().any(|d| (&d.id, &d.direccion) == (&id, &direccion)) {
                cambio.execute("DELETE FROM de_cuenta_en_uso WHERE ia = ?1 AND id = ?2", (&ia, id))?;
            }
        }
        cambio.execute("DELETE FROM de_cuenta WHERE ia = ?1", [&ia])?;
        for d in hay {
            cambio.execute(
                "INSERT OR IGNORE INTO de_cuenta VALUES (?1, ?2, ?3, ?4, ?5)",
                (&ia, &d.id, &d.nombre, &d.direccion, d.listo),
            )?;
        }
        cambio.commit()
    })
}

/// Con si ese proyecto los usa.
pub fn de_cuenta(base: &Base, proyecto: i64) -> R<Vec<(Ia, DeCuenta, bool)>> {
    base.con(|c| {
        c.prepare(
            "SELECT d.ia, d.id, d.nombre, d.direccion, d.listo, u.id IS NOT NULL FROM de_cuenta d \
             LEFT JOIN de_cuenta_en_uso u ON u.proyecto = ?1 AND u.ia = d.ia AND u.id = d.id ORDER BY d.ia, d.nombre",
        )?
        .query_map([proyecto], |f| {
            let suyo = DeCuenta { id: f.get(1)?, nombre: f.get(2)?, direccion: f.get(3)?, listo: f.get(4)? };
            Ok((de_texto(f, 0)?, suyo, f.get(5)?))
        })?
        .collect()
    })
}

/// `false`: no se conoce.
pub fn usar_de_cuenta(base: &Base, proyecto: i64, ia: Ia, id: &str, si: bool) -> R<bool> {
    base.con(|c| {
        let ia = texto(&ia)?;
        let hay = c.query_row("SELECT 1 FROM de_cuenta WHERE ia = ?1 AND id = ?2", (&ia, id), |_| Ok(())).optional()?;
        let orden = if si {
            "INSERT OR IGNORE INTO de_cuenta_en_uso VALUES (?1, ?2, ?3)"
        } else {
            "DELETE FROM de_cuenta_en_uso WHERE proyecto = ?1 AND ia = ?2 AND id = ?3"
        };
        if hay.is_some() {
            c.execute(orden, (proyecto, &ia, id))?;
        }
        Ok(hay.is_some())
    })
}
