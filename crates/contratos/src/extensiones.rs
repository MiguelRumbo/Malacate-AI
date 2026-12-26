//! Contrato de `extensiones`, versión 0.1.0. Módulos que la persona prende y apaga. Ver el ADR 0043.

use crate::capacidades::Ofrecida;
use crate::permisos::Accion;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Para sumar una: una línea aquí, su módulo con `Suplemento` y su pantalla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Extension {
    Docker,
    Bases,
}

impl Extension {
    pub const TODAS: &[Self] = &[Self::Docker, Self::Bases];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct EstadoExtension {
    pub cual: Extension,
    /// Vienen apagadas.
    pub encendida: bool,
}

/// Hasta dónde llega una IA con algo que la persona le prestó: un contenedor o una base de datos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum AccesoIa {
    /// Ni sabe que existe.
    #[default]
    Nada,
    /// Lo que lea le llega a la IA, y con ella a su empresa.
    Leer,
    /// Además pide cambios. Cada uno se pregunta.
    Cambiar,
}

/// Si esa extensión está prendida en este momento.
pub type Encendida = Arc<dyn Fn() -> bool + Send + Sync>;

/// Lo que una extensión ofrece a las IAs. Lo cumple cada una.
pub trait Suplemento: Send + Sync {
    /// Vacío si la persona no prestó nada.
    fn ofrece(&self) -> Vec<Ofrecida>;
    /// Qué haría de verdad, para decidir si se puede. No hace nada.
    fn preparar(&self, clave: &str, datos: &str) -> Result<Accion, String>;
    /// Lo hace. Quien llama ya tiene el sí.
    fn usar(&self, clave: &str, datos: &str) -> Result<String, String>;
    /// La persona la apagó: suelta lo que tenga abierto.
    fn apagar(&self);
}

pub trait Extensiones: Send + Sync {
    fn lista(&self) -> Result<Vec<EstadoExtension>, String>;
    /// Vale desde ese momento, también para una IA a medio turno.
    fn poner(&self, cual: Extension, encendida: bool) -> Result<(), String>;

    /// Lo que recibe la IA de un turno, de todas las prendidas. Cada clave empieza con `extension_`.
    fn ofrecidas(&self) -> Vec<Ofrecida>;
    fn preparar(&self, clave: &str, datos: &str) -> Result<Accion, String>;
    /// Si desde que se preguntó cambió lo que haría, no hace nada.
    fn usar(&self, clave: &str, datos: &str, permitida: &Accion) -> Result<String, String>;
}
