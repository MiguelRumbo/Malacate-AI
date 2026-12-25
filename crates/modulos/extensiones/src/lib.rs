//! Qué extensiones están prendidas y qué reciben de ellas las IAs. No conoce a ninguna por dentro (ADR 0043).

use contratos::capacidades::Ofrecida;
use contratos::extensiones::*;
use contratos::permisos::Accion;
use nucleo::Base;
use std::sync::{Arc, OnceLock};

const PASOS: &[&str] = &["CREATE TABLE extensiones (nombre TEXT PRIMARY KEY, encendida INTEGER NOT NULL)"];
const APAGADA: &str = "La persona apagó esa extensión. Sigue sin ella.";
const CAMBIO: &str = "Mientras se decidía cambió lo que haría. No se hizo nada: vuelve a pedirlo.";

type Suplementos = Vec<(Extension, Arc<dyn Suplemento>)>;

pub struct ModuloExtensiones {
    base: Base,
    suplementos: OnceLock<Suplementos>,
}

fn nombre(cual: Extension) -> &'static str {
    match cual {
        Extension::Docker => "docker",
        Extension::Bases => "bases",
    }
}

/// Si no se puede leer, está apagada.
fn encendida(base: &Base, cual: Extension) -> bool {
    let leer = "SELECT encendida FROM extensiones WHERE nombre = ?1";
    base.con(|c| c.query_row(leer, [nombre(cual)], |f| f.get(0))).unwrap_or(false)
}

impl ModuloExtensiones {
    pub fn abrir(base: Base) -> Result<Self, String> {
        base.migrar("extensiones", PASOS).map_err(|e| e.to_string())?;
        Ok(Self { base, suplementos: OnceLock::new() })
    }

    /// Con esto cada extensión se niega sola si está apagada.
    pub fn interruptor(&self, cual: Extension) -> Encendida {
        let base = self.base.clone();
        Arc::new(move || encendida(&base, cual))
    }

    /// Una vez, al arrancar.
    pub fn conectar(&self, suplementos: Suplementos) {
        let _ = self.suplementos.set(suplementos);
    }

    fn prendidas(&self) -> impl Iterator<Item = &Arc<dyn Suplemento>> {
        let todas = self.suplementos.get().into_iter().flatten();
        todas.filter(|(cual, _)| encendida(&self.base, *cual)).map(|(_, s)| s)
    }

    /// La de esa clave, si sigue prendida y la sigue ofreciendo.
    fn de(&self, clave: &str) -> Result<&Arc<dyn Suplemento>, String> {
        self.prendidas().find(|s| s.ofrece().iter().any(|o| o.clave == clave)).ok_or(APAGADA.into())
    }
}

impl Extensiones for ModuloExtensiones {
    fn lista(&self) -> Result<Vec<EstadoExtension>, String> {
        let estado = |&cual: &Extension| EstadoExtension { cual, encendida: encendida(&self.base, cual) };
        Ok(Extension::TODAS.iter().map(estado).collect())
    }

    fn poner(&self, cual: Extension, si: bool) -> Result<(), String> {
        let guardar = "INSERT OR REPLACE INTO extensiones VALUES (?1, ?2)";
        self.base.con(|c| c.execute(guardar, (nombre(cual), si))).map_err(|e| e.to_string())?;
        if !si {
            let suyo = self.suplementos.get().into_iter().flatten().find(|(c, _)| *c == cual);
            suyo.inspect(|(_, s)| s.apagar());
        }
        Ok(())
    }

    fn ofrecidas(&self) -> Vec<Ofrecida> {
        self.prendidas().flat_map(|s| s.ofrece()).collect()
    }

    fn preparar(&self, clave: &str, datos: &str) -> Result<Accion, String> {
        self.de(clave)?.preparar(clave, datos)
    }

    fn usar(&self, clave: &str, datos: &str, permitida: &Accion) -> Result<String, String> {
        let suya = self.de(clave)?;
        // La persona pudo quitar el permiso o cambiar a dónde lleva mientras lo pensaba.
        if suya.preparar(clave, datos)? != *permitida {
            return Err(CAMBIO.into());
        }
        suya.usar(clave, datos)
    }
}
