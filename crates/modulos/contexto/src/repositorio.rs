//! Todo el SQL del módulo.

use contratos::contexto::{Adjunto, Decision, Paquete};
use contratos::motores::Ia;
use nucleo::rusqlite::{self, OptionalExtension, Row};
use nucleo::{Base, ErrorBase, ahora};

const PASOS: &[&str] = &[
    "CREATE TABLE decisiones (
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
)",
    "CREATE TABLE adjuntos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    nombre TEXT NOT NULL,
    origen TEXT NOT NULL,
    fijado INTEGER NOT NULL DEFAULT 0,
    apagadas TEXT NOT NULL,
    tokens INTEGER,
    creado INTEGER NOT NULL
);
ALTER TABLE paquetes ADD COLUMN adjuntos INTEGER NOT NULL DEFAULT 0",
];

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
            "INSERT INTO paquetes (proyecto, texto, objetivo, decisiones, archivos, turnos, omitidos, adjuntos)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) RETURNING id",
            (
                proyecto,
                &paquete.texto,
                &paquete.objetivo,
                paquete.decisiones,
                paquete.archivos,
                paquete.turnos,
                paquete.omitidos,
                paquete.adjuntos,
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
                "SELECT id, texto, objetivo, decisiones, archivos, turnos, omitidos, adjuntos FROM paquetes WHERE id = ?1",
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
                        adjuntos: fila.get(7)?,
                    })
                },
            )
            .optional()
    })
}

fn leer(fila: &Row) -> rusqlite::Result<Decision> {
    Ok(Decision { id: fila.get(0)?, proyecto: fila.get(1)?, texto: fila.get(2)? })
}

const DE_ADJUNTO: &str = "id, proyecto, nombre, origen, fijado, apagadas, tokens, creado";

pub fn adjuntos(base: &Base, proyecto: i64) -> Result<Vec<Adjunto>, ErrorBase> {
    base.con(|conexion| {
        conexion
            .prepare(&format!("SELECT {DE_ADJUNTO} FROM adjuntos WHERE proyecto = ?1 ORDER BY id"))?
            .query_map([proyecto], leer_adjunto)?
            .collect()
    })
}

pub fn adjunto(base: &Base, id: i64) -> Result<Option<Adjunto>, ErrorBase> {
    base.con(|conexion| {
        conexion.query_row(&format!("SELECT {DE_ADJUNTO} FROM adjuntos WHERE id = ?1"), [id], leer_adjunto).optional()
    })
}

pub fn insertar_adjunto(base: &Base, a: &Adjunto) -> Result<Adjunto, ErrorBase> {
    base.con(|conexion| {
        conexion.query_row(
            &format!(
                "INSERT INTO adjuntos (proyecto, nombre, origen, apagadas, tokens, creado)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6) RETURNING {DE_ADJUNTO}"
            ),
            (a.proyecto, &a.nombre, escrito(&a.origen)?, escrito(&a.apagadas)?, a.tokens, ahora()),
            leer_adjunto,
        )
    })
}

pub fn cambiar_adjunto(base: &Base, id: i64, fijado: bool, apagadas: &[Ia]) -> Result<Option<Adjunto>, ErrorBase> {
    base.con(|conexion| {
        conexion
            .query_row(
                &format!("UPDATE adjuntos SET fijado = ?2, apagadas = ?3 WHERE id = ?1 RETURNING {DE_ADJUNTO}"),
                (id, fijado, escrito(&apagadas)?),
                leer_adjunto,
            )
            .optional()
    })
}

pub fn quitar_adjunto(base: &Base, id: i64) -> Result<(), ErrorBase> {
    base.con(|conexion| conexion.execute("DELETE FROM adjuntos WHERE id = ?1", [id]).map(drop))
}

fn escrito(valor: &impl serde::Serialize) -> rusqlite::Result<String> {
    serde_json::to_string(valor).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}

fn leer_adjunto(fila: &Row) -> rusqlite::Result<Adjunto> {
    let mal = |columna| {
        move |e: serde_json::Error| {
            rusqlite::Error::FromSqlConversionFailure(columna, rusqlite::types::Type::Text, e.into())
        }
    };
    Ok(Adjunto {
        id: fila.get(0)?,
        proyecto: fila.get(1)?,
        nombre: fila.get(2)?,
        origen: serde_json::from_str(&fila.get::<_, String>(3)?).map_err(mal(3))?,
        fijado: fila.get(4)?,
        apagadas: serde_json::from_str(&fila.get::<_, String>(5)?).map_err(mal(5))?,
        tokens: fila.get(6)?,
        creado: fila.get(7)?,
        falta: false,
    })
}
