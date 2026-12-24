//! Todo el SQL del módulo.

use contratos::proyectos::{Proyecto, Reglas};
use contratos::reparto::Regla;
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, Connection, OptionalExtension, Row, TransactionBehavior};
use nucleo::{Base, ErrorBase};
use std::path::{Path, PathBuf};

const PASOS: &[&str] = &["CREATE TABLE proyectos (
    id INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL,
    carpeta TEXT NOT NULL UNIQUE,
    reglas TEXT NOT NULL
)"];

const COLUMNAS: &str = "id, nombre, carpeta, reglas";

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
        if let Some(otro) = todos(&cambio)?
            .into_iter()
            .find(|p| p.carpeta.starts_with(carpeta) || Path::new(carpeta).starts_with(&p.carpeta))
        {
            return Ok(Err(otro.nombre));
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

pub fn listar(base: &Base) -> Result<Vec<Proyecto>, ErrorBase> {
    base.con(|conexion| todos(conexion))
}

pub fn obtener(base: &Base, id: i64) -> Result<Option<Proyecto>, ErrorBase> {
    base.con(|conexion| {
        conexion.query_row(&format!("SELECT {COLUMNAS} FROM proyectos WHERE id = ?1"), [id], leer).optional()
    })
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
        let consulta = format!("SELECT {COLUMNAS} FROM proyectos WHERE id = ?1");
        let Some(mut proyecto) = paso.query_row(&consulta, [id], leer).optional()? else { return Ok(None) };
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
    let reglas: String = fila.get(3)?;
    Ok(Proyecto {
        id: fila.get(0)?,
        nombre: fila.get(1)?,
        carpeta: PathBuf::from(fila.get::<_, String>(2)?),
        reglas: serde_json::from_str(&reglas)
            .map_err(|e| rusqlite::Error::FromSqlConversionFailure(3, Type::Text, e.into()))?,
    })
}
