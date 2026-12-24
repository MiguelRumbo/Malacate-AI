//! Contrato de `consumo`, versión 0.1.0.

use crate::motores::{Consumo, Ia};
use crate::permisos::Modo;
use std::fmt;

/// Un turno, con números y etiquetas; nunca texto de la conversación. Horas y tiempos en milisegundos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Medicion {
    pub turno: i64,
    pub hilo: i64,
    pub proyecto: i64,
    pub ia: Ia,
    /// El que se pidió; el que respondió va en `tokens`.
    pub modelo: Option<String>,
    pub esfuerzo: Option<String>,
    pub modo: Modo,
    pub inicio: i64,
    pub fin: i64,
    /// Desde `inicio` hasta la primera palabra de la respuesta.
    pub primer_texto: Option<i64>,
    /// Dentro del turno. Dos permisos a la vez cuentan una sola vez.
    pub espera_permiso: i64,
    /// Antes de `inicio`, mientras volvía la cuota.
    pub espera_cuota: i64,
    /// Uno por modelo. Vacío: la IA no informó.
    pub tokens: Vec<Consumo>,
}

impl Medicion {
    pub fn trabajo(&self) -> i64 {
        (self.fin - self.inicio - self.espera_permiso).max(0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorConsumo(pub String);

impl fmt::Display for ErrorConsumo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub trait Consumos: Send + Sync {
    /// Anotar otra vez el mismo turno lo reemplaza: nunca cuenta doble.
    fn anotar(&self, medicion: &Medicion) -> Result<(), ErrorConsumo>;
    /// Las de un proyecto, de la más vieja a la más nueva.
    fn mediciones(&self, proyecto: i64) -> Result<Vec<Medicion>, ErrorConsumo>;
}
