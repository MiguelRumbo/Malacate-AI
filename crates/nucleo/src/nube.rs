//! Lo que quedó de «Mandar a la nube», que se retiró (ADR 0072). Lee las tablas de antes; no las cambia ni las borra.

use crate::ajustes::PASOS;
use crate::{Base, ErrorBase, abrir_afuera};
use contratos::ajustes::{DeLaNube, Mandado};
use contratos::motores::Ia;
use rusqlite::{Connection, OptionalExtension};

const AVISADA: &str = "nube_avisada";

fn esta(c: &Connection, clave: &str) -> rusqlite::Result<bool> {
    let valor: Option<String> =
        c.query_row("SELECT valor FROM ajustes WHERE clave = ?1", [clave], |f| f.get(0)).optional()?;
    Ok(valor.as_deref() == Some("true"))
}

fn hay_mandados(c: &Connection) -> rusqlite::Result<bool> {
    c.prepare("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'nube_mandados'")?.exists([])
}

/// `None`: no hay nada que decir, o ya se dijo.
pub fn de_la_nube(base: &Base) -> Result<Option<DeLaNube>, ErrorBase> {
    base.migrar("ajustes", PASOS)?;
    base.con(|c| {
        if esta(c, AVISADA)? {
            return Ok(None);
        }
        let mandados = if hay_mandados(c)? {
            let pedido =
                "SELECT id, ia, encargo, enlace IS NOT NULL, cuando FROM nube_mandados ORDER BY id DESC LIMIT 50";
            let leer = |f: &rusqlite::Row| {
                let ia = if f.get::<_, String>(1)?.contains("Codex") { Ia::Codex } else { Ia::Claude };
                Ok(Mandado { id: f.get(0)?, ia, encargo: f.get(2)?, con_enlace: f.get(3)?, cuando: f.get(4)? })
            };
            c.prepare(pedido)?.query_map([], leer)?.collect::<Result<_, _>>()?
        } else {
            Vec::new()
        };
        let dicho = DeLaNube { encendida: esta(c, "nube")?, mandados };
        Ok((dicho.encendida || !dicho.mandados.is_empty()).then_some(dicho))
    })
}

pub fn ver_en_la_nube(base: &Base, id: i64) -> Result<(), ErrorBase> {
    let enlace: Option<String> = base.con(|c| {
        let suyo = c.query_row("SELECT enlace FROM nube_mandados WHERE id = ?1", [id], |f| f.get(0));
        Ok(suyo.optional()?.flatten())
    })?;
    abrir_afuera(&enlace.unwrap_or_default()).map_err(|e| ErrorBase::Archivo(e.to_string()))
}

pub fn nube_leida(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("ajustes", PASOS)?;
    base.con(|c| c.execute("INSERT OR REPLACE INTO ajustes VALUES (?1, 'true')", [AVISADA]).map(drop))
}
