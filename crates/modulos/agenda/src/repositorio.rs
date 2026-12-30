//! Todo el SQL del módulo. También convierte entre días y horas de este equipo y milisegundos: SQLite ya sabe hacerlo, con
//! los cambios de horario.

use crate::manos::Abierta;
use contratos::agenda::*;
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, Connection, OptionalExtension, Row};
use nucleo::{Base, ErrorBase};
use serde::Serialize;
use serde::de::DeserializeOwned;

const PASOS: &[&str] = &[
    "CREATE TABLE citas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    programa TEXT NOT NULL,
    encendida INTEGER NOT NULL DEFAULT 1,
    desde INTEGER NOT NULL
);
CREATE TABLE citas_veces (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    cita INTEGER NOT NULL,
    cuando INTEGER NOT NULL,
    como TEXT NOT NULL,
    hilo INTEGER,
    corrida INTEGER
);
CREATE INDEX citas_veces_de ON citas_veces (cita)",
    "CREATE TABLE vigias (
    hilo INTEGER PRIMARY KEY,
    proyecto INTEGER NOT NULL,
    numero INTEGER NOT NULL,
    veces INTEGER NOT NULL,
    estado TEXT NOT NULL,
    problema TEXT NOT NULL,
    dicho TEXT NOT NULL,
    mirado INTEGER NOT NULL
)",
];

/// Las que se guardan de cada una.
const VECES: u32 = 30;
const SEMANA: i64 = 7 * 24 * 60 * 60 * 1000;

pub struct Fila {
    pub cita: Cita,
    /// Hasta cuándo ya se atendió lo que tocaba, en milisegundos Unix.
    pub desde: i64,
    /// Lo que abrió la última vez que empezó.
    pub ultima: Option<Abierta>,
}

pub struct FilaVigia {
    pub vigia: Vigia,
    /// De qué se avisó la última vez.
    pub dicho: String,
    /// Milisegundos Unix.
    pub mirado: i64,
}

pub fn vigias(base: &Base) -> Result<Vec<FilaVigia>, ErrorBase> {
    base.con(|c| {
        c.prepare("SELECT hilo, proyecto, numero, veces, estado, problema, dicho, mirado FROM vigias ORDER BY hilo")?
            .query_map([], |f| {
                let vigia = Vigia {
                    hilo: f.get(0)?,
                    proyecto: f.get(1)?,
                    numero: f.get::<_, i64>(2)? as u64,
                    veces: f.get(3)?,
                    estado: de_texto(&f.get::<_, String>(4)?, 4)?,
                    problema: de_texto(&f.get::<_, String>(5)?, 5)?,
                };
                Ok(FilaVigia { vigia, dicho: f.get(6)?, mirado: f.get(7)? })
            })?
            .collect()
    })
}

pub fn encargar(base: &Base, v: &Vigia) -> Result<(), ErrorBase> {
    base.con(|c| {
        let sql = "INSERT OR REPLACE INTO vigias VALUES (?1, ?2, ?3, ?4, ?5, ?6, '', 0)";
        c.execute(sql, (v.hilo, v.proyecto, v.numero as i64, v.veces, texto(&v.estado)?, texto(&v.problema)?)).map(drop)
    })
}

/// Dice si seguía encargado.
pub fn anotar_vigia(base: &Base, v: &Vigia, dicho: &str, mirado: i64) -> Result<bool, ErrorBase> {
    base.con(|c| {
        let sql = "UPDATE vigias SET veces = ?3, estado = ?4, problema = ?5, dicho = ?6, mirado = ?7
                   WHERE hilo = ?1 AND numero = ?2";
        let datos = (v.hilo, v.numero as i64, v.veces, texto(&v.estado)?, texto(&v.problema)?, dicho, mirado);
        Ok(c.execute(sql, datos)? > 0)
    })
}

pub fn soltar(base: &Base, hilo: i64) -> Result<(), ErrorBase> {
    base.con(|c| c.execute("DELETE FROM vigias WHERE hilo = ?1", [hilo]).map(drop))
}

pub fn migrar(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("agenda", PASOS)
}

/// Lo que se quedó empezando al cerrarse la app.
pub fn cortar(base: &Base) -> Result<(), ErrorBase> {
    base.con(|c| {
        let sql = "UPDATE citas_veces SET como = ?1 WHERE como = ?2";
        c.execute(sql, (texto(&ComoFue::Cortada)?, texto(&ComoFue::Empezando)?)).map(drop)
    })
}

pub fn todas(base: &Base) -> Result<Vec<Fila>, ErrorBase> {
    base.con(|c| {
        let filas: Vec<Fila> =
            c.prepare("SELECT * FROM citas ORDER BY id")?.query_map([], leer)?.collect::<rusqlite::Result<_>>()?;
        filas.into_iter().map(|f| con_veces(c, f)).collect()
    })
}

pub fn una(base: &Base, id: i64) -> Result<Option<Fila>, ErrorBase> {
    base.con(|c| {
        let fila = c.query_row("SELECT * FROM citas WHERE id = ?1", [id], leer).optional()?;
        fila.map(|f| con_veces(c, f)).transpose()
    })
}

pub fn crear(base: &Base, proyecto: i64, programa: &Programa, desde: i64) -> Result<i64, ErrorBase> {
    base.con(|c| {
        let sql = "INSERT INTO citas (proyecto, programa, desde) VALUES (?1, ?2, ?3)";
        c.execute(sql, (proyecto, texto(programa)?, desde))?;
        Ok(c.last_insert_rowid())
    })
}

pub fn cambiar(base: &Base, id: i64, programa: &Programa, encendida: bool, desde: i64) -> Result<(), ErrorBase> {
    base.con(|c| {
        let sql = "UPDATE citas SET programa = ?2, encendida = ?3, desde = ?4 WHERE id = ?1";
        c.execute(sql, (id, texto(programa)?, encendida, desde)).map(drop)
    })
}

pub fn quitar(base: &Base, id: i64) -> Result<(), ErrorBase> {
    base.con(|c| {
        let cambio = c.transaction()?;
        cambio.execute("DELETE FROM citas_veces WHERE cita = ?1", [id])?;
        cambio.execute("DELETE FROM citas WHERE id = ?1", [id])?;
        cambio.commit()
    })
}

/// Deja atrás esa hora y anota cómo fue. Devuelve la vez.
pub fn pasar(base: &Base, fila: &Fila, cuando: i64, como: &ComoFue) -> Result<i64, ErrorBase> {
    let sigue = matches!(fila.cita.programa.cuando, Cuando::Dias(_));
    base.con(|c| {
        let cambio = c.transaction()?;
        cambio.execute("UPDATE citas SET desde = ?2, encendida = ?3 WHERE id = ?1", (fila.cita.id, cuando, sigue))?;
        let vez = insertar(&cambio, fila.cita.id, cuando, como)?;
        cambio.commit()?;
        Ok(vez)
    })
}

pub fn sumar(base: &Base, cita: i64, cuando: i64, como: &ComoFue) -> Result<i64, ErrorBase> {
    base.con(|c| insertar(c, cita, cuando, como))
}

pub fn anotar(base: &Base, vez: i64, como: &ComoFue, abierta: &Abierta) -> Result<(), ErrorBase> {
    base.con(|c| {
        let sql = "UPDATE citas_veces SET como = ?2, hilo = ?3, corrida = ?4 WHERE id = ?1";
        c.execute(sql, (vez, texto(como)?, abierta.hilo, abierta.corrida)).map(drop)
    })
}

fn insertar(c: &Connection, cita: i64, cuando: i64, como: &ComoFue) -> rusqlite::Result<i64> {
    c.execute("INSERT INTO citas_veces (cita, cuando, como) VALUES (?1, ?2, ?3)", (cita, cuando, texto(como)?))?;
    let vez = c.last_insert_rowid();
    let viejas = "DELETE FROM citas_veces WHERE cita = ?1 AND id NOT IN
        (SELECT id FROM citas_veces WHERE cita = ?1 ORDER BY id DESC LIMIT ?2)";
    c.execute(viejas, (cita, VECES))?;
    Ok(vez)
}

/// La primera después de `desde`.
pub fn siguiente(base: &Base, programa: &Programa, desde: i64) -> Result<Option<i64>, ErrorBase> {
    base.con(|c| despues(c, programa, desde))
}

/// La última que ya pasó y no se ha atendido.
pub fn tocaba(base: &Base, fila: &Fila, ahora: i64) -> Result<Option<i64>, ErrorBase> {
    let programa = &fila.cita.programa;
    let hace_poco = matches!(programa.cuando, Cuando::Dias(_)).then_some(ahora - SEMANA - 1);
    base.con(|c| {
        let (mut desde, mut ultima) = (fila.desde.max(hace_poco.unwrap_or(i64::MIN)), None);
        while let Some(cuando) = despues(c, programa, desde)?.filter(|t| *t <= ahora) {
            (desde, ultima) = (cuando, Some(cuando));
        }
        Ok(ultima)
    })
}

fn despues(c: &Connection, programa: &Programa, desde: i64) -> rusqlite::Result<Option<i64>> {
    let hora = format!("{:02}:{:02}", programa.hora / 60, programa.hora % 60);
    match &programa.cuando {
        Cuando::Fecha(fecha) => {
            let sql = "SELECT CAST(strftime('%s', ?1 || ' ' || ?2, 'utc') AS INTEGER) * 1000";
            let cuando = c.query_row(sql, (fecha, hora), |f| f.get::<_, Option<i64>>(0))?;
            Ok(cuando.filter(|t| *t > desde))
        }
        Cuando::Dias(dias) => {
            let mut busca = c.prepare_cached(
                "SELECT CAST(strftime('%w', dia) AS INTEGER),
                    CAST(strftime('%s', dia || ' ' || ?2, 'utc') AS INTEGER) * 1000
                 FROM (SELECT date(?1 / 1000, 'unixepoch', 'localtime', '+' || ?3 || ' days') AS dia)",
            )?;
            for mas in 0..=7 {
                let (dia, cuando): (u8, i64) = busca.query_row((desde, &hora, mas), |f| Ok((f.get(0)?, f.get(1)?)))?;
                if cuando > desde && dias.contains(&dia) {
                    return Ok(Some(cuando));
                }
            }
            Ok(None)
        }
    }
}

pub fn es_fecha(base: &Base, fecha: &str) -> Result<bool, ErrorBase> {
    base.con(|c| c.query_row("SELECT date(?1) IS ?1", [fecha], |f| f.get(0)))
}

/// `28/12`, en la hora de este equipo.
pub fn dia(base: &Base, cuando: i64) -> Result<String, ErrorBase> {
    let sql = "SELECT strftime('%d/%m', ?1 / 1000, 'unixepoch', 'localtime')";
    base.con(|c| c.query_row(sql, [cuando], |f| f.get(0)))
}

fn con_veces(c: &Connection, mut fila: Fila) -> rusqlite::Result<Fila> {
    let sql = "SELECT cuando, como, hilo, corrida FROM citas_veces WHERE cita = ?1 ORDER BY id DESC";
    let veces: Vec<(Vez, Option<i64>)> = c
        .prepare_cached(sql)?
        .query_map([fila.cita.id], |f| {
            let como = de_texto(&f.get::<_, String>(1)?, 1)?;
            Ok((Vez { cuando: f.get(0)?, como, hilo: f.get(2)? }, f.get(3)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let empezo = veces.iter().find(|(v, _)| v.como == ComoFue::Empezo);
    fila.ultima = empezo.map(|(v, corrida)| Abierta { hilo: v.hilo, corrida: *corrida });
    fila.cita.veces = veces.into_iter().map(|(v, _)| v).collect();
    Ok(fila)
}

fn leer(f: &Row) -> rusqlite::Result<Fila> {
    let programa = de_texto(&f.get::<_, String>(2)?, 2)?;
    let (id, proyecto, encendida) = (f.get(0)?, f.get(1)?, f.get(3)?);
    let cita = Cita { id, proyecto, programa, encendida, sigue: None, veces: Vec::new() };
    Ok(Fila { cita, desde: f.get(4)?, ultima: None })
}

fn texto<T: Serialize>(valor: &T) -> rusqlite::Result<String> {
    serde_json::to_string(valor).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))
}

fn de_texto<T: DeserializeOwned>(texto: &str, columna: usize) -> rusqlite::Result<T> {
    serde_json::from_str(texto).map_err(|e| rusqlite::Error::FromSqlConversionFailure(columna, Type::Text, e.into()))
}
