//! Todo el SQL del módulo.

use contratos::proyectos::{Proyecto, Reglas};
use contratos::reparto::Regla;
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, Connection, OptionalExtension, Row, TransactionBehavior};
use nucleo::{Base, ErrorBase};
use std::path::{Path, PathBuf};

const PASOS: &[&str] = &[
    "CREATE TABLE proyectos (
    id INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL,
    carpeta TEXT NOT NULL UNIQUE,
    reglas TEXT NOT NULL
)",
    "CREATE TABLE proyectos_repositorios (
    carpeta TEXT PRIMARY KEY,
    proyecto INTEGER NOT NULL REFERENCES proyectos (id)
)",
    // La 0.1.0 guardaba en Windows `\\?\C:\…`, que Git no abre.
    r"UPDATE proyectos SET carpeta = substr(carpeta, 5) WHERE carpeta LIKE '\\?\_:\%';
UPDATE proyectos_repositorios SET carpeta = substr(carpeta, 5) WHERE carpeta LIKE '\\?\_:\%';
UPDATE proyectos SET carpeta = '\\' || substr(carpeta, 9) WHERE carpeta LIKE '\\?\UNC\%';
UPDATE proyectos_repositorios SET carpeta = '\\' || substr(carpeta, 9) WHERE carpeta LIKE '\\?\UNC\%';",
];

const COLUMNAS: &str = "id, nombre, carpeta, reglas,
    (SELECT json_group_array(r.carpeta ORDER BY r.rowid) FROM proyectos_repositorios r WHERE r.proyecto = proyectos.id)";

pub fn migrar(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("proyectos", PASOS)
}

/// El `Err` de dentro es el nombre del proyecto que ya ocupa la carpeta.
pub fn insertar(
    base: &Base,
    nombre: &str,
    carpeta: &str,
    reglas: &Reglas,
) -> Result<Result<Proyecto, String>, ErrorBase> {
    base.con(|conexion| {
        // IMMEDIATE: nadie más escribe entre la comprobación y la inserción.
        let cambio = conexion.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(otro) = ocupada(&cambio, carpeta)? {
            return Ok(Err(otro));
        }
        let proyecto = cambio.query_row(
            &format!("INSERT INTO proyectos (nombre, carpeta, reglas) VALUES (?1, ?2, ?3) RETURNING {COLUMNAS}"),
            (nombre, carpeta, texto(reglas)?),
            leer,
        )?;
        cambio.commit()?;
        Ok(Ok(proyecto))
    })
}

/// Quién usa ya esa carpeta, una de adentro o la que la contiene.
fn ocupada(conexion: &Connection, carpeta: &str) -> rusqlite::Result<Option<String>> {
    let choca = |r: &Path| r.starts_with(carpeta) || Path::new(carpeta).starts_with(r);
    Ok(todos(conexion)?.into_iter().find(|p| p.repositorios().any(choca)).map(|p| p.nombre))
}

/// El `Err` de dentro es el proyecto que ya la usa, que puede ser el mismo.
pub fn agregar(base: &Base, id: i64, carpeta: &str) -> Result<Option<Result<Proyecto, String>>, ErrorBase> {
    base.con(|conexion| {
        let cambio = conexion.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(otro) = ocupada(&cambio, carpeta)? {
            return Ok(Some(Err(otro)));
        }
        if uno(&cambio, id)?.is_none() {
            return Ok(None);
        }
        cambio.execute("INSERT INTO proyectos_repositorios (carpeta, proyecto) VALUES (?1, ?2)", (carpeta, id))?;
        let proyecto = uno(&cambio, id)?;
        cambio.commit()?;
        Ok(proyecto.map(Ok))
    })
}

pub fn quitar(base: &Base, id: i64, carpeta: &str) -> Result<Option<Proyecto>, ErrorBase> {
    base.con(|conexion| {
        conexion.execute("DELETE FROM proyectos_repositorios WHERE proyecto = ?1 AND carpeta = ?2", (id, carpeta))?;
        uno(conexion, id)
    })
}

fn uno(conexion: &Connection, id: i64) -> rusqlite::Result<Option<Proyecto>> {
    conexion.query_row(&format!("SELECT {COLUMNAS} FROM proyectos WHERE id = ?1"), [id], leer).optional()
}

pub fn listar(base: &Base) -> Result<Vec<Proyecto>, ErrorBase> {
    base.con(|conexion| todos(conexion))
}

pub fn obtener(base: &Base, id: i64) -> Result<Option<Proyecto>, ErrorBase> {
    base.con(|conexion| uno(conexion, id))
}

pub fn guardar_reglas(base: &Base, id: i64, reglas: &Reglas) -> Result<Option<Proyecto>, ErrorBase> {
    base.con(|conexion| {
        conexion
            .query_row(
                &format!("UPDATE proyectos SET reglas = ?2 WHERE id = ?1 RETURNING {COLUMNAS}"),
                (id, texto(reglas)?),
                leer,
            )
            .optional()
    })
}

/// `None`: no existe. El `Err` de dentro es por qué no vale; el `Ok(None)`, que nada cambió.
pub fn cambiar_reparto(
    base: &Base,
    id: i64,
    cambio: &mut dyn FnMut(&mut Vec<Regla>) -> Result<(), String>,
) -> Result<Option<Result<Option<Proyecto>, String>>, ErrorBase> {
    base.con(|conexion| {
        // IMMEDIATE: nadie más escribe entre la lectura y la escritura.
        let paso = conexion.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let Some(mut proyecto) = uno(&paso, id)? else { return Ok(None) };
        let antes = proyecto.reglas.reparto.clone();
        if let Err(motivo) = cambio(&mut proyecto.reglas.reparto) {
            return Ok(Some(Err(motivo)));
        }
        if proyecto.reglas.reparto == antes {
            return Ok(Some(Ok(None)));
        }
        paso.execute("UPDATE proyectos SET reglas = ?2 WHERE id = ?1", (id, texto(&proyecto.reglas)?))?;
        paso.commit()?;
        Ok(Some(Ok(Some(proyecto))))
    })
}

fn todos(conexion: &Connection) -> rusqlite::Result<Vec<Proyecto>> {
    conexion.prepare(&format!("SELECT {COLUMNAS} FROM proyectos ORDER BY id"))?.query_map([], leer)?.collect()
}

fn texto(reglas: &Reglas) -> rusqlite::Result<String> {
    serde_json::to_string(reglas).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}

fn leer(fila: &Row) -> rusqlite::Result<Proyecto> {
    let (reglas, otros): (String, String) = (fila.get(3)?, fila.get(4)?);
    let de_texto =
        |columna, e: serde_json::Error| rusqlite::Error::FromSqlConversionFailure(columna, Type::Text, e.into());
    Ok(Proyecto {
        id: fila.get(0)?,
        nombre: fila.get(1)?,
        carpeta: PathBuf::from(fila.get::<_, String>(2)?),
        otros: serde_json::from_str(&otros).map_err(|e| de_texto(4, e))?,
        reglas: serde_json::from_str(&reglas).map_err(|e| de_texto(3, e))?,
    })
}
