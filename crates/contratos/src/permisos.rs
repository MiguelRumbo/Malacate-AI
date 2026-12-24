//! Contrato de `permisos`, versión 0.2.0.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modo {
    Plan,
    Preguntar,
    Auto,
    SinFreno,
}

/// Lo que una IA quiere hacer, dicho igual para todas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accion {
    Leer {
        rutas: Vec<PathBuf>,
    },
    Escribir {
        rutas: Vec<PathBuf>,
    },
    Ejecutar {
        comando: String,
        carpeta: Option<PathBuf>,
    },
    Red {
        destino: String,
    },
    /// Una herramienta MCP, como `malacate/delegar`.
    Herramienta {
        nombre: String,
    },
    /// El adaptador no supo traducirla. Nunca procede sola.
    Desconocida {
        que: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Veredicto {
    Permitir,
    Preguntar { motivo: String },
    Negar { motivo: String },
}
