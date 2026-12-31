//! Todo el SQL del módulo. Los repositorios se guardan como texto: `proyectos` no deja entrar otro.

use contratos::instrucciones::{Como, QueDice};
use contratos::motores::Ia;
use nucleo::rusqlite::types::Type;
use nucleo::rusqlite::{self, Connection, OptionalExtension, Row, params};
use nucleo::{Base, ErrorBase};
use std::path::Path;

const PASOS: &[&str] = &["CREATE TABLE instrucciones_propuestas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    repositorio TEXT NOT NULL,
    archivo TEXT NOT NULL,
    que TEXT NOT NULL,
    cita TEXT NOT NULL,
    -- La sacó una IA: si el archivo cambia, se compara la cita.
    interpretada INTEGER NOT NULL,
    encendida INTEGER NOT NULL DEFAULT 0,
    -- La regla o el agente que puso al encenderse.
    enlace INTEGER,
    UNIQUE (proyecto, repositorio, archivo, que)
);
-- Cómo era cada archivo cuando se interpretó.
CREATE TABLE instrucciones_archivos (
    proyecto INTEGER NOT NULL,
    repositorio TEXT NOT NULL,
    ruta TEXT NOT NULL,
    huella INTEGER NOT NULL,
    PRIMARY KEY (proyecto, repositorio, ruta)
);
CREATE TABLE instrucciones_noes (proyecto INTEGER PRIMARY KEY);
CREATE TABLE instrucciones_corridas (id INTEGER PRIMARY KEY AUTOINCREMENT, proyecto INTEGER NOT NULL);
CREATE TABLE instrucciones_lecturas (
    proyecto INTEGER NOT NULL,
    repositorio TEXT NOT NULL,
    ruta TEXT NOT NULL,
    ia TEXT NOT NULL,
    turno INTEGER NOT NULL,
    como INTEGER NOT NULL,
    cuando INTEGER NOT NULL
);
CREATE INDEX lecturas_de_un_proyecto ON instrucciones_lecturas (proyecto, repositorio, ruta);
CREATE UNIQUE INDEX una_por_turno ON instrucciones_lecturas (proyecto, repositorio, ruta, ia, turno, como) WHERE como <> 1;", "CREATE TABLE instrucciones_solo_encendido (proyecto INTEGER PRIMARY KEY);"];

pub struct Fila {
    pub id: i64,
    pub proyecto: i64,
    pub repositorio: String,
    pub archivo: String,
    pub que: QueDice,
    pub cita: String,
    pub interpretada: bool,
    pub encendida: bool,
    pub enlace: Option<i64>,
}

pub struct Nueva<'a> {
    pub archivo: &'a str,
    pub que: &'a QueDice,
    pub cita: &'a str,
}

pub struct Cuenta {
    pub ruta: String,
    pub ia: String,
    pub como: i64,
    pub veces: u32,
    pub ultima: i64,
}

type R<T> = Result<T, ErrorBase>;

pub fn numero(como: Como) -> i64 {
    match como {
        Como::Sola => 0,
        Como::Abierta => 1,
        Como::Entregada => 2,
    }
}

fn texto(repositorio: &Path) -> String {
    repositorio.to_string_lossy().into_owned()
}

pub fn migrar(base: &Base) -> R<()> {
    base.migrar("instrucciones", PASOS)
}

pub fn propuestas(base: &Base, proyecto: i64) -> R<Vec<Fila>> {
    base.con(|c| {
        c.prepare("SELECT * FROM instrucciones_propuestas WHERE proyecto = ?1 ORDER BY id")?
            .query_map([proyecto], leer)?
            .collect()
    })
}

pub fn propuesta(base: &Base, id: i64) -> R<Option<Fila>> {
    base.con(|c| c.query_row("SELECT * FROM instrucciones_propuestas WHERE id = ?1", [id], leer).optional())
}

fn leer(f: &Row) -> rusqlite::Result<Fila> {
    let que = serde_json::from_str(&f.get::<_, String>(4)?)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(4, Type::Text, e.into()))?;
    Ok(Fila {
        id: f.get(0)?,
        proyecto: f.get(1)?,
        repositorio: f.get(2)?,
        archivo: f.get(3)?,
        que,
        cita: f.get(5)?,
        interpretada: f.get(6)?,
        encendida: f.get(7)?,
        enlace: f.get(8)?,
    })
}

fn sumar(c: &Connection, proyecto: i64, repositorio: &Path, nueva: &Nueva, interpretada: bool) -> rusqlite::Result<()> {
    let que = serde_json::to_string(nueva.que).map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))?;
    c.execute(
        "INSERT OR IGNORE INTO instrucciones_propuestas (proyecto, repositorio, archivo, que, cita, interpretada)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![proyecto, texto(repositorio), nueva.archivo, que, nueva.cita, interpretada],
    )
    .map(drop)
}

/// Lo que se entiende sin IA. Lo que ya estaba se queda como estaba.
pub fn sumar_directas(base: &Base, proyecto: i64, repositorio: &Path, nuevas: &[Nueva]) -> R<()> {
    base.con(|c| {
        let cambio = c.transaction()?;
        for nueva in nuevas {
            sumar(&cambio, proyecto, repositorio, nueva, false)?;
        }
        cambio.commit()
    })
}

/// Todo o nada: `sobran` son las apagadas que el archivo ya no dice.
pub fn guardar_interpretado(
    base: &Base,
    proyecto: i64,
    repositorio: &Path,
    archivos: &[(String, i64)],
    nuevas: &[Nueva],
    sobran: &[i64],
) -> R<()> {
    base.con(|c| {
        let cambio = c.transaction()?;
        for id in sobran {
            cambio.execute("DELETE FROM instrucciones_propuestas WHERE id = ?1 AND encendida = 0", [id])?;
        }
        for nueva in nuevas {
            sumar(&cambio, proyecto, repositorio, nueva, true)?;
        }
        for (ruta, huella) in archivos {
            cambio.execute(
                "INSERT OR REPLACE INTO instrucciones_archivos VALUES (?1, ?2, ?3, ?4)",
                params![proyecto, texto(repositorio), ruta, huella],
            )?;
        }
        cambio.commit()
    })
}

pub fn huellas(base: &Base, proyecto: i64, repositorio: &Path) -> R<Vec<(String, i64)>> {
    base.con(|c| {
        c.prepare("SELECT ruta, huella FROM instrucciones_archivos WHERE proyecto = ?1 AND repositorio = ?2")?
            .query_map(params![proyecto, texto(repositorio)], |f| Ok((f.get(0)?, f.get(1)?)))?
            .collect()
    })
}

pub fn encender(base: &Base, id: i64, encendida: bool, enlace: Option<i64>) -> R<()> {
    base.con(|c| {
        c.execute(
            "UPDATE instrucciones_propuestas SET encendida = ?2, enlace = ?3 WHERE id = ?1",
            params![id, encendida, enlace],
        )
        .map(drop)
    })
}

pub fn dijo_no(base: &Base, proyecto: i64) -> R<bool> {
    base.con(|c| {
        c.query_row("SELECT EXISTS (SELECT 1 FROM instrucciones_noes WHERE proyecto = ?1)", [proyecto], |f| f.get(0))
    })
}

pub fn decir_no(base: &Base, proyecto: i64, no: bool) -> R<()> {
    let orden = if no {
        "INSERT OR IGNORE INTO instrucciones_noes VALUES (?1)"
    } else {
        "DELETE FROM instrucciones_noes WHERE proyecto = ?1"
    };
    base.con(|c| c.execute(orden, [proyecto]).map(drop))
}

pub fn solo_encendido(base: &Base, proyecto: i64) -> R<bool> {
    let orden = "SELECT EXISTS (SELECT 1 FROM instrucciones_solo_encendido WHERE proyecto = ?1)";
    base.con(|c| c.query_row(orden, [proyecto], |f| f.get(0)))
}

pub fn mandar(base: &Base, proyecto: i64, solo_encendido: bool) -> R<()> {
    let orden = if solo_encendido {
        "INSERT OR IGNORE INTO instrucciones_solo_encendido VALUES (?1)"
    } else {
        "DELETE FROM instrucciones_solo_encendido WHERE proyecto = ?1"
    };
    base.con(|c| c.execute(orden, [proyecto]).map(drop))
}

/// Un número que no se repite, para medir lo que gastó.
pub fn corrida(base: &Base, proyecto: i64) -> R<i64> {
    base.con(|c| {
        c.query_row("INSERT INTO instrucciones_corridas (proyecto) VALUES (?1) RETURNING id", [proyecto], |f| f.get(0))
    })
}

pub struct Leido<'a> {
    pub proyecto: i64,
    pub repositorio: &'a Path,
    pub ia: Ia,
    pub turno: i64,
    pub como: Como,
    pub cuando: i64,
}

pub fn anotar(base: &Base, leido: &Leido, rutas: &[String]) -> R<()> {
    base.con(|c| {
        let cambio = c.transaction()?;
        for ruta in rutas {
            cambio.execute(
                "INSERT OR IGNORE INTO instrucciones_lecturas VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    leido.proyecto,
                    texto(leido.repositorio),
                    ruta,
                    leido.ia.to_string(),
                    leido.turno,
                    numero(leido.como),
                    leido.cuando
                ],
            )?;
        }
        cambio.commit()
    })
}

pub fn cuentas(base: &Base, proyecto: i64, repositorio: &Path) -> R<Vec<Cuenta>> {
    base.con(|c| {
        c.prepare(
            "SELECT ruta, ia, como, COUNT(*), MAX(cuando) FROM instrucciones_lecturas
             WHERE proyecto = ?1 AND repositorio = ?2 GROUP BY ruta, ia, como",
        )?
        .query_map(params![proyecto, texto(repositorio)], |f| {
            Ok(Cuenta { ruta: f.get(0)?, ia: f.get(1)?, como: f.get(2)?, veces: f.get(3)?, ultima: f.get(4)? })
        })?
        .collect()
    })
}
