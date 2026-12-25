//! Todo el SQL del módulo.

use crate::anterior::Viejo;
use contratos::consumo::{Filtro, Medicion};
use contratos::motores::Consumo;
use contratos::permisos::Modo;
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, Connection, Row, TransactionBehavior};
use nucleo::{Base, ErrorBase};
use serde_json::Value;

const TABLAS: &str = "CREATE TABLE consumo_turnos (
    turno INTEGER PRIMARY KEY,
    hilo INTEGER NOT NULL,
    proyecto INTEGER NOT NULL,
    ia TEXT NOT NULL,
    modelo TEXT,
    esfuerzo TEXT,
    modo TEXT NOT NULL,
    inicio INTEGER NOT NULL,
    fin INTEGER NOT NULL,
    primer_texto INTEGER,
    espera_permiso INTEGER NOT NULL,
    espera_cuota INTEGER NOT NULL
);
CREATE INDEX consumo_turnos_proyecto ON consumo_turnos (proyecto, inicio, turno);
CREATE TABLE consumo_tokens (
    turno INTEGER NOT NULL,
    orden INTEGER NOT NULL,
    modelo TEXT,
    entrada_nueva INTEGER,
    cache_leida INTEGER,
    cache_escrita INTEGER,
    salida INTEGER,
    razonamiento INTEGER,
    PRIMARY KEY (turno, orden)
)";

/// `consumo_borrados` solo guarda números de turno: así uno borrado no vuelve.
const INFORMES: &str = "ALTER TABLE consumo_turnos ADD COLUMN tarea TEXT;
CREATE TABLE consumo_pausas (proyecto INTEGER PRIMARY KEY);
CREATE TABLE consumo_borrados (turno INTEGER PRIMARY KEY)";

/// Lo de antes de Malacate, aparte: nunca se confunde con un turno de la app. Una fila por turno y modelo.
const ANTERIOR: &str = "CREATE TABLE consumo_anterior (
    ia TEXT NOT NULL,
    clave TEXT NOT NULL,
    orden INTEGER NOT NULL,
    proyecto INTEGER NOT NULL,
    inicio INTEGER NOT NULL,
    esfuerzo TEXT,
    modelo TEXT,
    entrada_nueva INTEGER,
    cache_leida INTEGER,
    cache_escrita INTEGER,
    salida INTEGER,
    razonamiento INTEGER,
    PRIMARY KEY (ia, clave, orden)
);
CREATE INDEX consumo_anterior_proyecto ON consumo_anterior (proyecto, inicio)";

/// Un turno con sus fechas en la hora de este equipo: `2026-12-24 13:05:00`.
pub struct Turno {
    pub medicion: Medicion,
    pub inicio: String,
    pub fin: String,
    /// De antes de Malacate: su número, su hilo, su modo y sus tiempos no valen.
    pub anterior: bool,
}

impl Turno {
    pub fn dia(&self) -> &str {
        self.inicio.get(..10).unwrap_or_default()
    }

    pub fn hora(&self) -> &str {
        self.inicio.get(11..13).unwrap_or_default()
    }
}

pub fn migrar(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("consumo", &[TABLAS, INFORMES, ANTERIOR])
}

pub fn guardar(base: &Base, m: &Medicion) -> Result<(), ErrorBase> {
    base.con(|conexion| {
        let cambio = conexion.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let fuera: bool = cambio.query_row(
            "SELECT EXISTS (SELECT 1 FROM consumo_pausas WHERE proyecto = ?1)
                 OR EXISTS (SELECT 1 FROM consumo_borrados WHERE turno = ?2)",
            [m.proyecto, m.turno],
            |f| f.get(0),
        )?;
        if fuera {
            return Ok(());
        }
        let tarea = m.tarea.map(|t| etiqueta(serde_json::to_value(t))).transpose()?;
        cambio.execute(
            "INSERT OR REPLACE INTO consumo_turnos (turno, hilo, proyecto, ia, modelo, esfuerzo, modo,
                inicio, fin, primer_texto, espera_permiso, espera_cuota, tarea)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            (
                m.turno,
                m.hilo,
                m.proyecto,
                etiqueta(serde_json::to_value(m.ia))?,
                &m.modelo,
                &m.esfuerzo,
                etiqueta(serde_json::to_value(m.modo))?,
                m.inicio,
                m.fin,
                m.primer_texto,
                m.espera_permiso,
                m.espera_cuota,
                tarea,
            ),
        )?;
        cambio.execute("DELETE FROM consumo_tokens WHERE turno = ?1", [m.turno])?;
        for (orden, t) in m.tokens.iter().enumerate() {
            cambio.execute(
                "INSERT INTO consumo_tokens VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                (
                    m.turno,
                    orden as i64,
                    &t.modelo,
                    cifra(t.entrada_nueva),
                    cifra(t.cache_leida),
                    cifra(t.cache_escrita),
                    cifra(t.salida),
                    cifra(t.razonamiento),
                ),
            )?;
        }
        cambio.commit()
    })
}

/// De la más vieja a la más nueva.
pub fn turnos(base: &Base, filtro: Filtro) -> Result<Vec<Turno>, ErrorBase> {
    base.con(|conexion| {
        let mut turnos: Vec<Turno> = conexion
            .prepare(
                "SELECT turno, hilo, proyecto, ia, modelo, esfuerzo, modo,
                    inicio, fin, primer_texto, espera_permiso, espera_cuota, tarea,
                    strftime('%Y-%m-%d %H:%M:%S', inicio / 1000, 'unixepoch', 'localtime'),
                    strftime('%Y-%m-%d %H:%M:%S', fin / 1000, 'unixepoch', 'localtime')
                 FROM consumo_turnos
                 WHERE (?1 IS NULL OR proyecto = ?1) AND (?2 IS NULL OR hilo = ?2)
                   AND (?3 IS NULL OR inicio >= ?3) AND (?4 IS NULL OR inicio < ?4)
                 ORDER BY inicio, turno",
            )?
            .query_map((filtro.proyecto, filtro.hilo, filtro.desde, filtro.hasta), |f| {
                let fecha = |i| f.get::<_, Option<String>>(i).map(Option::unwrap_or_default);
                Ok(Turno { medicion: leer(f)?, inicio: fecha(13)?, fin: fecha(14)?, anterior: false })
            })?
            .collect::<rusqlite::Result<_>>()?;
        let mut tokens = conexion.prepare(
            "SELECT modelo, entrada_nueva, cache_leida, cache_escrita, salida, razonamiento
             FROM consumo_tokens WHERE turno = ?1 ORDER BY orden",
        )?;
        for turno in &mut turnos {
            let medicion = &mut turno.medicion;
            medicion.tokens = tokens.query_map([medicion.turno], leer_tokens)?.collect::<rusqlite::Result<_>>()?;
        }
        if filtro.hilo.is_none() {
            turnos.extend(leer_anteriores(conexion, filtro)?);
            turnos.sort_by_key(|t| (t.medicion.inicio, t.medicion.turno));
        }
        Ok(turnos)
    })
}

fn leer_anteriores(conexion: &Connection, filtro: Filtro) -> rusqlite::Result<Vec<Turno>> {
    let mut consulta = conexion.prepare(
        "SELECT modelo, entrada_nueva, cache_leida, cache_escrita, salida, razonamiento,
            ia, clave, proyecto, inicio, esfuerzo,
            strftime('%Y-%m-%d %H:%M:%S', inicio / 1000, 'unixepoch', 'localtime')
         FROM consumo_anterior
         WHERE (?1 IS NULL OR proyecto = ?1) AND (?2 IS NULL OR inicio >= ?2) AND (?3 IS NULL OR inicio < ?3)
         ORDER BY inicio, ia, clave, orden",
    )?;
    let mut filas = consulta.query((filtro.proyecto, filtro.desde, filtro.hasta))?;
    let (mut turnos, mut ultima): (Vec<Turno>, _) = (Vec::new(), None);
    while let Some(f) = filas.next()? {
        let cual = (f.get::<_, String>(6)?, f.get::<_, String>(7)?);
        if ultima.as_ref() != Some(&cual) {
            let (inicio, fecha) = (f.get(9)?, f.get::<_, Option<String>>(11)?.unwrap_or_default());
            let medicion = Medicion {
                turno: 0,
                hilo: 0,
                proyecto: f.get(8)?,
                ia: de_etiqueta(f, 6, serde_json::from_value)?,
                modelo: None,
                esfuerzo: f.get(10)?,
                modo: Modo::Auto,
                tarea: None,
                inicio,
                fin: inicio,
                primer_texto: None,
                espera_permiso: 0,
                espera_cuota: 0,
                tokens: Vec::new(),
            };
            turnos.push(Turno { medicion, inicio: fecha.clone(), fin: fecha, anterior: true });
            ultima = Some(cual);
        }
        if let Some(turno) = turnos.last_mut() {
            turno.medicion.tokens.push(leer_tokens(f)?);
        }
    }
    Ok(turnos)
}

pub fn anteriores(base: &Base, proyecto: i64) -> Result<u32, ErrorBase> {
    base.con(|conexion| {
        let consulta = "SELECT count(*) FROM consumo_anterior WHERE proyecto = ?1 AND orden = 0";
        conexion.query_row(consulta, [proyecto], |f| f.get(0))
    })
}

/// Reemplaza todo lo anterior de ese proyecto.
pub fn guardar_anteriores(base: &Base, proyecto: i64, turnos: &[Viejo]) -> Result<(), ErrorBase> {
    base.con(|conexion| {
        let cambio = conexion.transaction_with_behavior(TransactionBehavior::Immediate)?;
        cambio.execute("DELETE FROM consumo_anterior WHERE proyecto = ?1", [proyecto])?;
        {
            let mut poner = cambio.prepare(
                "INSERT OR IGNORE INTO consumo_anterior VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            )?;
            for turno in turnos {
                let ia = etiqueta(serde_json::to_value(turno.ia))?;
                for (orden, t) in turno.tokens.iter().enumerate() {
                    poner.execute((
                        &ia,
                        &turno.clave,
                        orden as i64,
                        proyecto,
                        turno.inicio,
                        &turno.esfuerzo,
                        &t.modelo,
                        cifra(t.entrada_nueva),
                        cifra(t.cache_leida),
                        cifra(t.cache_escrita),
                        cifra(t.salida),
                        cifra(t.razonamiento),
                    ))?;
                }
            }
        }
        cambio.commit()
    })
}

pub fn pausar(base: &Base, proyecto: i64, pausa: bool) -> Result<(), ErrorBase> {
    let consulta = if pausa {
        "INSERT OR IGNORE INTO consumo_pausas (proyecto) VALUES (?1)"
    } else {
        "DELETE FROM consumo_pausas WHERE proyecto = ?1"
    };
    base.con(|conexion| conexion.execute(consulta, [proyecto]).map(drop))
}

pub fn en_pausa(base: &Base, proyecto: i64) -> Result<bool, ErrorBase> {
    base.con(|conexion| {
        let consulta = "SELECT EXISTS (SELECT 1 FROM consumo_pausas WHERE proyecto = ?1)";
        conexion.query_row(consulta, [proyecto], |f| f.get(0))
    })
}

pub fn borrar(base: &Base, proyecto: Option<i64>) -> Result<(), ErrorBase> {
    base.con(|conexion| {
        let cambio = conexion.transaction_with_behavior(TransactionBehavior::Immediate)?;
        for consulta in [
            "INSERT OR IGNORE INTO consumo_borrados
             SELECT turno FROM consumo_turnos WHERE ?1 IS NULL OR proyecto = ?1",
            "DELETE FROM consumo_tokens
             WHERE turno IN (SELECT turno FROM consumo_turnos WHERE ?1 IS NULL OR proyecto = ?1)",
            "DELETE FROM consumo_turnos WHERE ?1 IS NULL OR proyecto = ?1",
            "DELETE FROM consumo_anterior WHERE ?1 IS NULL OR proyecto = ?1",
        ] {
            cambio.execute(consulta, [proyecto])?;
        }
        cambio.commit()
    })?;
    // Que lo borrado tampoco quede en el archivo de cambios de la base.
    base.limpiar()
}

fn leer(fila: &Row) -> rusqlite::Result<Medicion> {
    Ok(Medicion {
        turno: fila.get(0)?,
        hilo: fila.get(1)?,
        proyecto: fila.get(2)?,
        ia: de_etiqueta(fila, 3, serde_json::from_value)?,
        modelo: fila.get(4)?,
        esfuerzo: fila.get(5)?,
        modo: de_etiqueta(fila, 6, serde_json::from_value)?,
        inicio: fila.get(7)?,
        fin: fila.get(8)?,
        primer_texto: fila.get(9)?,
        espera_permiso: fila.get(10)?,
        espera_cuota: fila.get(11)?,
        tarea: fila.get::<_, Option<String>>(12)?.map(|_| de_etiqueta(fila, 12, serde_json::from_value)).transpose()?,
        tokens: Vec::new(),
    })
}

fn leer_tokens(fila: &Row) -> rusqlite::Result<Consumo> {
    let cifra = |i| fila.get::<_, Option<i64>>(i).map(|v| v.and_then(|v| u64::try_from(v).ok()));
    Ok(Consumo {
        modelo: fila.get(0)?,
        entrada_nueva: cifra(1)?,
        cache_leida: cifra(2)?,
        cache_escrita: cifra(3)?,
        salida: cifra(4)?,
        razonamiento: cifra(5)?,
    })
}

fn cifra(valor: Option<u64>) -> Option<i64> {
    valor.and_then(|v| i64::try_from(v).ok())
}

// Texto sin comillas, para agrupar por él desde SQL.
pub(crate) fn etiqueta(valor: serde_json::Result<Value>) -> rusqlite::Result<String> {
    match valor {
        Ok(Value::String(texto)) => Ok(texto),
        _ => Err(rusqlite::Error::ToSqlConversionFailure("no es una etiqueta".into())),
    }
}

fn de_etiqueta<T>(fila: &Row, columna: usize, leer: fn(Value) -> serde_json::Result<T>) -> rusqlite::Result<T> {
    leer(Value::String(fila.get(columna)?))
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(columna, Type::Text, e.into()))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rnf_12_abre_una_base_sin_tarea_ni_pausas() {
        let carpeta = tempfile::TempDir::new().unwrap();
        let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
        base.migrar("consumo", &[TABLAS]).unwrap();
        base.con(|c| {
            c.execute_batch(
                "INSERT INTO consumo_turnos VALUES (4, 2, 1, 'Codex', NULL, 'high', 'Auto', 100, 900, 5, 0, 0);
                 INSERT INTO consumo_tokens VALUES (4, 0, 'm', 1, 2, 3, 4, NULL);",
            )
        })
        .unwrap();
        migrar(&base).unwrap();
        let turno = turnos(&base, Filtro::default()).unwrap().remove(0).medicion;
        assert_eq!((turno.turno, turno.esfuerzo.as_deref(), turno.tarea), (4, Some("high"), None));
        assert_eq!(turno.tokens[0].salida, Some(4));
        assert!(!en_pausa(&base, 1).unwrap());
        borrar(&base, None).unwrap();
        assert!(turnos(&base, Filtro::default()).unwrap().is_empty());
    }
}
