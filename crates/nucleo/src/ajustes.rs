use crate::{Base, ErrorBase};
use contratos::ajustes::{Ajustes, Apariencia};
use rusqlite::OptionalExtension;

const PASOS: &[&str] = &["CREATE TABLE ajustes (clave TEXT PRIMARY KEY, valor TEXT NOT NULL)"];
const APARIENCIA: &str = "apariencia";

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
    let guardada: Option<String> =
        base.con(|c| c.query_row("SELECT valor FROM ajustes WHERE clave = ?1", [APARIENCIA], |f| f.get(0)).optional())?;
    let todas = [Apariencia::Sistema, Apariencia::Clara, Apariencia::Oscura];
    let apariencia = todas.into_iter().find(|a| guardada.as_deref() == Some(nombre(*a))).unwrap_or_default();
    Ok(Ajustes { apariencia })
}

pub fn guardar_ajustes(base: &Base, ajustes: &Ajustes) -> Result<(), ErrorBase> {
    base.migrar("ajustes", PASOS)?;
    let fila = (APARIENCIA, nombre(ajustes.apariencia));
    base.con(|c| c.execute("INSERT OR REPLACE INTO ajustes (clave, valor) VALUES (?1, ?2)", fila).map(drop))
}
