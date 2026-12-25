//! Todo el SQL del módulo.

use contratos::contexto::{Adjunto, Decision, Paquete, Prueba, Recuerdo};
use contratos::motores::Ia;
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, OptionalExtension, Row};
use nucleo::{Base, ErrorBase, ahora};
use serde::Serialize;
use serde::de::DeserializeOwned;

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
    "ALTER TABLE decisiones ADD COLUMN propuso TEXT;
ALTER TABLE decisiones ADD COLUMN hilo INTEGER;
ALTER TABLE decisiones ADD COLUMN guardada INTEGER;
CREATE TABLE recuerdos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    texto TEXT NOT NULL,
    propuso TEXT NOT NULL,
    hilo INTEGER NOT NULL,
    creado INTEGER NOT NULL,
    respondido INTEGER NOT NULL DEFAULT 0,
    UNIQUE (proyecto, texto)
)",
    "ALTER TABLE decisiones ADD COLUMN prueba TEXT",
];

const COLUMNAS: &str = "id, proyecto, texto, propuso, hilo, guardada, prueba";
const DE_RECUERDO: &str = "id, proyecto, texto, propuso, hilo, creado";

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

pub fn insertar_decision(
    base: &Base,
    proyecto: i64,
    texto: &str,
    prueba: Option<&Prueba>,
) -> Result<Decision, ErrorBase> {
    let prueba = prueba.map(json).transpose().map_err(ErrorBase::from)?;
    base.con(|conexion| {
        conexion.query_row(
            &format!(
                "INSERT INTO decisiones (proyecto, texto, guardada, prueba) VALUES (?1, ?2, ?3, ?4) RETURNING {COLUMNAS}"
            ),
            (proyecto, texto, ahora(), prueba),
            leer,
        )
    })
}

pub fn cambiar_decision(base: &Base, id: i64, texto: &str) -> Result<Option<Decision>, ErrorBase> {
    base.con(|conexion| {
        conexion
            .query_row(
                &format!("UPDATE decisiones SET texto = ?2, guardada = ?3 WHERE id = ?1 RETURNING {COLUMNAS}"),
                (id, texto, ahora()),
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
    Ok(Decision {
        id: fila.get(0)?,
        proyecto: fila.get(1)?,
        texto: fila.get(2)?,
        propuso: fila.get::<_, Option<String>>(3)?.map(|ia| de_texto(&ia, 3)).transpose()?,
        hilo: fila.get(4)?,
        guardada: fila.get(5)?,
        prueba: fila.get::<_, Option<String>>(6)?.map(|p| de_texto(&p, 6)).transpose()?,
    })
}

fn leer_recuerdo(fila: &Row) -> rusqlite::Result<Recuerdo> {
    Ok(Recuerdo {
        id: fila.get(0)?,
        proyecto: fila.get(1)?,
        texto: fila.get(2)?,
        propuso: de_texto(&fila.get::<_, String>(3)?, 3)?,
        hilo: fila.get(4)?,
        creado: fila.get(5)?,
    })
}

fn json<T: Serialize>(valor: &T) -> rusqlite::Result<String> {
    serde_json::to_string(valor).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}

fn de_texto<T: DeserializeOwned>(texto: &str, columna: usize) -> rusqlite::Result<T> {
    serde_json::from_str(texto).map_err(|e| rusqlite::Error::FromSqlConversionFailure(columna, Type::Text, e.into()))
}

/// `false`: ya estaba, propuesta o rechazada.
pub fn proponer(base: &Base, proyecto: i64, hilo: i64, ia: Ia, texto: &str) -> Result<bool, ErrorBase> {
    base.con(|conexion| {
        let ia = json(&ia)?;
        let nuevas = conexion.execute(
            "INSERT OR IGNORE INTO recuerdos (proyecto, texto, propuso, hilo, creado) VALUES (?1, ?2, ?3, ?4, ?5)",
            (proyecto, texto, ia, hilo, ahora()),
        )?;
        Ok(nuevas > 0)
    })
}

pub fn recuerdos(base: &Base, proyecto: i64) -> Result<Vec<Recuerdo>, ErrorBase> {
    base.con(|conexion| {
        conexion
            .prepare(&format!(
                "SELECT {DE_RECUERDO} FROM recuerdos WHERE proyecto = ?1 AND NOT respondido ORDER BY id"
            ))?
            .query_map([proyecto], leer_recuerdo)?
            .collect()
    })
}

/// La respuesta y la decisión, las dos cosas o ninguna. `None`: ya se había contestado.
pub fn responder(
    base: &Base,
    id: i64,
    guardar: Option<&str>,
    prueba: Option<&Prueba>,
) -> Result<Option<Option<Decision>>, ErrorBase> {
    base.con(|conexion| {
        let prueba = prueba.map(json).transpose()?;
        let cambio = conexion.transaction()?;
        let hecho = cambio.execute("UPDATE recuerdos SET respondido = 1 WHERE id = ?1 AND NOT respondido", [id])?;
        if hecho == 0 {
            return Ok(None);
        }
        let decision = guardar.map(|texto| {
            cambio.query_row(
                &format!(
                    "INSERT INTO decisiones (proyecto, texto, propuso, hilo, guardada, prueba)
                     SELECT proyecto, ?2, propuso, hilo, ?3, ?4 FROM recuerdos WHERE id = ?1 RETURNING {COLUMNAS}"
                ),
                (id, texto, ahora(), &prueba),
                leer,
            )
        });
        let decision = decision.transpose()?;
        cambio.commit()?;
        Ok(Some(decision))
    })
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
