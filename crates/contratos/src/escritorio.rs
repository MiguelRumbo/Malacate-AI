//! Contrato de `escritorio`, versión 0.1.0. Una IA usa la ventana de otra app que la persona eligió. Ver el ADR 0039.

use crate::capacidades::Ofrecida;
use crate::delegacion::Dicho;
use crate::motores::Ia;
use crate::permisos::Accion;
use serde::Serialize;

/// Una ventana que la persona puede prestar. La IA nunca recibe esta lista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct VentanaAbierta {
    pub id: u32,
    pub app: String,
    pub titulo: String,
    /// Un navegador de internet: ahí están las sesiones de la persona.
    pub con_sesiones: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorEscritorio {
    /// Linux con Wayland no deja que una app mire ni maneje a otra.
    Wayland,
    /// Este sistema todavía no se puede.
    NoSePuede,
    /// La solicitud ya no espera.
    YaNoEspera,
    /// Esa ventana se cerró o no se presta.
    NoEsta,
    Fallo(String),
}

/// Lo que una IA usa ahora, para la barra del hilo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct EscritorioDeIa {
    pub app: String,
    pub titulo: String,
    /// La persona tiene el control: la IA espera a que se lo devuelva.
    pub tomada: bool,
    pub ultimo: Option<String>,
    /// Cambia con cada imagen de `recorte`.
    pub recorte: Option<i64>,
}

pub trait Escritorio: Send + Sync {
    /// Las que se pueden prestar, la de más adelante primero.
    fn ventanas(&self) -> Result<Vec<VentanaAbierta>, ErrorEscritorio>;
    /// La persona presta esa a la IA de ese hilo. Vale hasta que se cierre, la quite o el hilo cambie de IA.
    fn prestar(&self, hilo: i64, ventana: u32) -> Result<(), ErrorEscritorio>;
    fn quitar(&self, hilo: i64);

    /// Lo que se le ofrece a una IA al empezar su turno. Vacío si este equipo no se puede manejar.
    fn empezar(&self, hilo: i64, ia: Ia) -> Vec<Ofrecida>;
    /// Qué quiere hacer de verdad, para decidir si se puede. Espera si la persona tiene el control.
    fn preparar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Accion, String>;
    /// Hace lo que se permitió. Si la pantalla ya no es la que vio la IA, no hace nada.
    fn usar(&self, hilo: i64, clave: &str, datos: &str, permitida: &Accion) -> Result<Dicho, String>;
    /// El turno acabó: suelta lo que estuviera pulsado y no toca más. Se puede llamar de más.
    fn terminar(&self, hilo: i64);
    fn de_ia(&self, hilo: i64) -> Option<EscritorioDeIa>;
    /// Lo que ve la IA o, si va a pulsar, dónde. Un PNG.
    fn recorte(&self, hilo: i64) -> Option<Vec<u8>>;
    /// La persona toma el control, o lo devuelve.
    fn tomar(&self, hilo: i64, tomada: bool);
}
