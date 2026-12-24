//! Ajustes de toda la app, versión 0.2.0. Los de un proyecto están en `proyectos` y `permisos`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Ajustes {
    pub apariencia: Apariencia,
    /// Cuántos trabajan al mismo tiempo en toda la app, de 1 a 8. Los chats principales no cuentan.
    pub hilos_a_la_vez: u8,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self { apariencia: Apariencia::default(), hilos_a_la_vez: 3 }
    }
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
