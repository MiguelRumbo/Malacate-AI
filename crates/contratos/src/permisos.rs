//! Contrato de `permisos`, versión 0.4.0.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Modo {
    Plan,
    Preguntar,
    Auto,
    SinFreno,
}

/// Dónde trabaja el hilo que pide la acción.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lugar {
    pub proyecto: i64,
    /// La copia de trabajo.
    pub carpeta: PathBuf,
    /// Carpetas de fuera que esta IA puede leer, nunca cambiar: lo que la persona adjuntó.
    pub lecturas: Vec<PathBuf>,
}

/// Lo que una IA quiere hacer, dicho igual para todas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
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

/// Una acción detenida que espera a la persona.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Solicitud {
    pub id: i64,
    pub hilo: i64,
    pub accion: Accion,
    pub motivo: String,
    /// Milisegundos Unix.
    pub creada: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Respuesta {
    Permitida,
    Negada,
    /// El turno terminó sin respuesta. Nada se ejecutó.
    Vencida,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorPermisos {
    YaResuelta,
    Vencida,
    NoExiste,
    Base(String),
}

pub trait Permisos: Send + Sync {
    fn evaluar(&self, modo: Modo, accion: &Accion, lugar: &Lugar) -> Veredicto;
    fn pedir(&self, hilo: i64, accion: &Accion, motivo: &str) -> Result<Solicitud, ErrorPermisos>;
    /// `None` mientras la persona no decide. Un error nunca es un sí.
    fn respuesta(&self, id: i64) -> Result<Option<Respuesta>, ErrorPermisos>;
    fn resolver(&self, id: i64, permitir: bool) -> Result<(), ErrorPermisos>;
    fn pendientes(&self) -> Result<Vec<Solicitud>, ErrorPermisos>;
    /// Vence lo pendiente de un hilo, o todo con `None`.
    fn vencer(&self, hilo: Option<i64>) -> Result<(), ErrorPermisos>;
}
