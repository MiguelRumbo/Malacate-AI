//! Ajustes de toda la app, versión 0.1.0. Los de un proyecto están en `proyectos` y `permisos`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Ajustes {
    pub apariencia: Apariencia,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Apariencia {
    /// La del equipo.
    #[default]
    Sistema,
    Clara,
    Oscura,
}
