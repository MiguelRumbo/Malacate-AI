//! Todo el SQL del módulo.

use contratos::contexto::{Decision, Paquete};
use nucleo::rusqlite::{self, OptionalExtension, Row};
use nucleo::{Base, ErrorBase};

const PASOS: &[&str] = &["CREATE TABLE decisiones (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    texto TEXT NOT NULL
);
CREATE TABLE paquetes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    texto TEXT NOT NULL,
    objetivo TEXT,
    decisiones INTEGER NOT NULL,
    archivos INTEGER,
    turnos INTEGER NOT NULL,
    omitidos INTEGER NOT NULL
)"];

const COLUMNAS: &str = "id, proyecto, texto";

pub fn migrar(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("contexto", PASOS)
}

pub fn decisiones(base: &Base, proyecto: i64) -> Result<Vec<Decision>, ErrorBase> {
    base.con(|conexion| {
        conexion
            .prepare(&format!("SELECT {COLUMNAS} FROM decisiones WHERE proyecto = ?1 ORDER BY id"))?
            .query_map([proyecto], leer)?
            .collect()
    })
}

pub fn insertar_decision(base: &Base, proyecto: i64, texto: &str) -> Result<Decision, ErrorBase> {
    base.con(|conexion| {
        conexion.query_row(
            &format!("INSERT INTO decisiones (proyecto, texto) VALUES (?1, ?2) RETURNING {COLUMNAS}"),
            (proyecto, texto),
            leer,
        )
    })
}

pub fn cambiar_decision(base: &Base, id: i64, texto: &str) -> Result<Option<Decision>, ErrorBase> {
    base.con(|conexion| {
        conexion
            .query_row(
                &format!("UPDATE decisiones SET texto = ?2 WHERE id = ?1 RETURNING {COLUMNAS}"),
                (id, texto),
                leer,
            )
            .optional()
    })
}

/// `false` si no había tal decisión.
pub fn quitar_decision(base: &Base, id: i64) -> Result<bool, ErrorBase> {
    base.con(|conexion| Ok(conexion.execute("DELETE FROM decisiones WHERE id = ?1", [id])? > 0))
}

pub fn guardar_paquete(base: &Base, proyecto: i64, mut paquete: Paquete) -> Result<Paquete, ErrorBase> {
    paquete.id = base.con(|conexion| {
        conexion.query_row(
            "INSERT INTO paquetes (proyecto, texto, objetivo, decisiones, archivos, turnos, omitidos)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) RETURNING id",
            (
                proyecto,
                &paquete.texto,
                &paquete.objetivo,
                paquete.decisiones,
                paquete.archivos,
                paquete.turnos,
                paquete.omitidos,
            ),
            |fila| fila.get(0),
        )
    })?;
    Ok(paquete)
}

pub fn paquete(base: &Base, id: i64) -> Result<Option<Paquete>, ErrorBase> {
    base.con(|conexion| {
        conexion
            .query_row(
                "SELECT id, texto, objetivo, decisiones, archivos, turnos, omitidos FROM paquetes WHERE id = ?1",
                [id],
                |fila| {
                    Ok(Paquete {
                        id: fila.get(0)?,
                        texto: fila.get(1)?,
                        objetivo: fila.get(2)?,
                        decisiones: fila.get(3)?,
                        archivos: fila.get(4)?,
                        turnos: fila.get(5)?,
                        omitidos: fila.get(6)?,
                    })
                },
            )
            .optional()
    })
}

fn leer(fila: &Row) -> rusqlite::Result<Decision> {
    Ok(Decision { id: fila.get(0)?, proyecto: fila.get(1)?, texto: fila.get(2)? })
}
