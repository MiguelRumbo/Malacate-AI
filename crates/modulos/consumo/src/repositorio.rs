//! Todo el SQL del módulo.

use contratos::consumo::Medicion;
use contratos::motores::Consumo;
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, Row, TransactionBehavior};
use nucleo::{Base, ErrorBase};
use serde_json::Value;

const PASOS: &[&str] = &["CREATE TABLE consumo_turnos (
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
)"];

pub fn migrar(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("consumo", PASOS)
}

pub fn guardar(base: &Base, m: &Medicion) -> Result<(), ErrorBase> {
    base.con(|conexion| {
        let cambio = conexion.transaction_with_behavior(TransactionBehavior::Immediate)?;
        cambio.execute(
            "INSERT OR REPLACE INTO consumo_turnos (turno, hilo, proyecto, ia, modelo, esfuerzo, modo,
                inicio, fin, primer_texto, espera_permiso, espera_cuota)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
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

pub fn del_proyecto(base: &Base, proyecto: i64) -> Result<Vec<Medicion>, ErrorBase> {
    base.con(|conexion| {
        let mut mediciones: Vec<Medicion> = conexion
            .prepare(
                "SELECT turno, hilo, proyecto, ia, modelo, esfuerzo, modo,
                    inicio, fin, primer_texto, espera_permiso, espera_cuota
                 FROM consumo_turnos WHERE proyecto = ?1 ORDER BY inicio, turno",
            )?
            .query_map([proyecto], leer)?
            .collect::<rusqlite::Result<_>>()?;
        let mut tokens = conexion.prepare(
            "SELECT modelo, entrada_nueva, cache_leida, cache_escrita, salida, razonamiento
             FROM consumo_tokens WHERE turno = ?1 ORDER BY orden",
        )?;
        for medicion in &mut mediciones {
            medicion.tokens = tokens.query_map([medicion.turno], leer_tokens)?.collect::<rusqlite::Result<_>>()?;
        }
        Ok(mediciones)
    })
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
fn etiqueta(valor: serde_json::Result<Value>) -> rusqlite::Result<String> {
    match valor {
        Ok(Value::String(texto)) => Ok(texto),
        _ => Err(rusqlite::Error::ToSqlConversionFailure("no es una etiqueta".into())),
    }
}

fn de_etiqueta<T>(fila: &Row, columna: usize, leer: fn(Value) -> serde_json::Result<T>) -> rusqlite::Result<T> {
    leer(Value::String(fila.get(columna)?))
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(columna, Type::Text, e.into()))
}
