use crate::{Base, ErrorBase};
use contratos::ajustes::{Ajustes, Apariencia};
use rusqlite::OptionalExtension;

const PASOS: &[&str] = &["CREATE TABLE ajustes (clave TEXT PRIMARY KEY, valor TEXT NOT NULL)"];
const APARIENCIA: &str = "apariencia";
const HILOS: &str = "hilos_a_la_vez";
const AYUDANTES: &str = "ayudantes";
const HILOS_MAXIMOS: u8 = 8;

fn nombre(apariencia: Apariencia) -> &'static str {
    match apariencia {
        Apariencia::Sistema => "sistema",
        Apariencia::Clara => "clara",
        Apariencia::Oscura => "oscura",
    }
}

/// Lo que falte o no se reconozca queda en su valor inicial.
pub fn leer_ajustes(base: &Base) -> Result<Ajustes, ErrorBase> {
    base.migrar("ajustes", PASOS)?;
    let leer = |clave: &str| -> Result<Option<String>, ErrorBase> {
        base.con(|c| c.query_row("SELECT valor FROM ajustes WHERE clave = ?1", [clave], |f| f.get(0)).optional())
    };
    let guardada = leer(APARIENCIA)?;
    let todas = [Apariencia::Sistema, Apariencia::Clara, Apariencia::Oscura];
    let apariencia = todas.into_iter().find(|a| guardada.as_deref() == Some(nombre(*a))).unwrap_or_default();
    let hilos = leer(HILOS)?.and_then(|h| h.parse().ok()).filter(|h| (1..=HILOS_MAXIMOS).contains(h));
    let inicial = Ajustes::default();
    Ok(Ajustes {
        apariencia,
        hilos_a_la_vez: hilos.unwrap_or(inicial.hilos_a_la_vez),
        ayudantes: leer(AYUDANTES)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.ayudantes),
    })
}

pub fn guardar_ajustes(base: &Base, ajustes: &Ajustes) -> Result<(), ErrorBase> {
    base.migrar("ajustes", PASOS)?;
    let hilos = ajustes.hilos_a_la_vez.clamp(1, HILOS_MAXIMOS).to_string();
    let filas = (APARIENCIA, nombre(ajustes.apariencia), HILOS, hilos, AYUDANTES, ajustes.ayudantes.to_string());
    const GUARDAR: &str = "INSERT OR REPLACE INTO ajustes (clave, valor) VALUES (?1, ?2), (?3, ?4), (?5, ?6)";
    base.con(|c| c.execute(GUARDAR, filas).map(drop))
}
