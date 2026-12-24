//! Contrato de `contexto`, versión 0.1.0.

use crate::git::EstadoGit;
use crate::motores::Ia;
use serde::Serialize;

/// Algo que toda IA del proyecto debe saber. La escribe la persona.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Decision {
    pub id: i64,
    pub proyecto: i64,
    pub texto: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intervencion {
    /// `None`: la persona.
    pub quien: Option<Ia>,
    pub dijo: String,
    /// Qué hizo y si falló, sin lo que respondió cada acción.
    pub hizo: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Material {
    pub proyecto: i64,
    /// El primer mensaje de la conversación.
    pub objetivo: Option<String>,
    /// Lo que la IA que entra no vio, por turnos, del más viejo al más nuevo.
    pub historia: Vec<Vec<Intervencion>>,
    pub git: Option<EstadoGit>,
}

/// Lo que recibe la IA que entra, antes del mensaje.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Paquete {
    pub id: i64,
    /// Exactamente lo que se envía.
    pub texto: String,
    pub objetivo: Option<String>,
    pub decisiones: u32,
    /// Archivos cambiados. `None`: sin repositorio o no se pudo leer.
    pub archivos: Option<u32>,
    pub turnos: u32,
    /// Turnos que no cupieron.
    pub omitidos: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorContexto {
    TextoVacio,
    /// La decisión pasa del tamaño máximo.
    MuyLargo,
    NoExiste,
    Base(String),
}

pub trait Contexto: Send + Sync {
    /// Arma el paquete con las decisiones de ahora, tapa los secretos y lo guarda.
    fn armar(&self, material: &Material) -> Result<Paquete, ErrorContexto>;
    fn paquete(&self, id: i64) -> Result<Paquete, ErrorContexto>;
    fn decisiones(&self, proyecto: i64) -> Result<Vec<Decision>, ErrorContexto>;
    fn guardar_decision(&self, proyecto: i64, texto: &str) -> Result<Decision, ErrorContexto>;
    fn cambiar_decision(&self, id: i64, texto: &str) -> Result<Decision, ErrorContexto>;
    fn quitar_decision(&self, id: i64) -> Result<(), ErrorContexto>;
}
