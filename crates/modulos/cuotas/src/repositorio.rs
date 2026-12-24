//! El único lugar con SQL de este módulo.

use contratos::cuotas::CuotaDeIa;
use contratos::motores::{Ia, Ventana};
use nucleo::rusqlite::{self, Connection, OptionalExtension};
use nucleo::{Base, ErrorBase};

const PASOS: &[&str] = &["CREATE TABLE ventanas (
    ia TEXT NOT NULL,
    grupo TEXT,
    minutos INTEGER,
    usado REAL NOT NULL,
    reinicio INTEGER
);
CREATE TABLE lecturas (
    ia TEXT PRIMARY KEY,
    leida INTEGER,
    limite INTEGER,
    problema TEXT
)"];

pub fn migrar(base: &Base) -> Result<(), ErrorBase> {
    base.migrar("cuotas", PASOS)
}

/// Lo guardado tal cual, sin ordenar ni descartar el límite pasado.
pub fn leer(base: &Base, ia: Ia) -> Result<CuotaDeIa, ErrorBase> {
    base.con(|c| {
        let (leida, limite, problema) = c
            .query_row("SELECT leida, limite, problema FROM lecturas WHERE ia = ?1", [ia.to_string()], |f| {
                Ok((f.get(0)?, f.get(1)?, f.get(2)?))
            })
            .optional()?
            .unwrap_or_default();
        Ok(CuotaDeIa { ia, ventanas: ventanas(c, ia)?, leida, limite, problema })
    })
}

/// Con `conservar`, las ventanas que no vienen en `nuevas` se quedan.
// La mezcla va aquí y no en una clave única: en SQLite dos NULL no chocan.
pub fn guardar_ventanas(
    base: &Base,
    ia: Ia,
    nuevas: Vec<Ventana>,
    conservar: bool,
    cuando: i64,
) -> Result<(), ErrorBase> {
    let clave = |v: &Ventana| (v.grupo.as_ref().map(|g| g.to_lowercase()), v.minutos);
    base.con(|c| {
        let cambio = c.transaction()?;
        let mut todas = if conservar { ventanas(&cambio, ia)? } else { vec![] };
        for nueva in nuevas {
            todas.retain(|v| clave(v) != clave(&nueva));
            todas.push(nueva);
        }
        cambio.execute("DELETE FROM ventanas WHERE ia = ?1", [ia.to_string()])?;
        for v in todas {
            cambio.execute(
                "INSERT INTO ventanas VALUES (?1, ?2, ?3, ?4, ?5)",
                (ia.to_string(), v.grupo, v.minutos, v.usado, v.reinicio),
            )?;
        }
        // Una lectura completa borra el problema; unas ventanas sueltas, no.
        cambio.execute(
            "INSERT INTO lecturas (ia, leida) VALUES (?1, ?2)
             ON CONFLICT (ia) DO UPDATE SET leida = ?2, problema = iif(?3, problema, NULL)",
            (ia.to_string(), cuando, conservar),
        )?;
        cambio.commit()
    })
}

pub fn guardar_problema(base: &Base, ia: Ia, problema: &str) -> Result<(), ErrorBase> {
    base.con(|c| {
        c.execute(
            "INSERT INTO lecturas (ia, problema) VALUES (?1, ?2) ON CONFLICT (ia) DO UPDATE SET problema = ?2",
            (ia.to_string(), problema),
        )
    })?;
    Ok(())
}

pub fn guardar_limite(base: &Base, ia: Ia, limite: i64) -> Result<(), ErrorBase> {
    base.con(|c| {
        c.execute(
            "INSERT INTO lecturas (ia, limite) VALUES (?1, ?2) ON CONFLICT (ia) DO UPDATE SET limite = ?2",
            (ia.to_string(), limite),
        )
    })?;
    Ok(())
}

/// `true` si había un límite.
pub fn borrar_limite(base: &Base, ia: Ia) -> Result<bool, ErrorBase> {
    let borrados = base.con(|c| {
        c.execute("UPDATE lecturas SET limite = NULL WHERE ia = ?1 AND limite IS NOT NULL", [ia.to_string()])
    })?;
    Ok(borrados > 0)
}

fn ventanas(c: &Connection, ia: Ia) -> rusqlite::Result<Vec<Ventana>> {
    c.prepare("SELECT grupo, minutos, usado, reinicio FROM ventanas WHERE ia = ?1")?
        .query_map([ia.to_string()], |f| {
            Ok(Ventana { grupo: f.get(0)?, minutos: f.get(1)?, usado: f.get(2)?, reinicio: f.get(3)? })
        })?
        .collect()
}
