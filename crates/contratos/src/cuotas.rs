//! Contrato de `cuotas`, versión 0.1.0.

use crate::motores::{Ia, Ventana};
use serde::Serialize;

/// Lo último que se sabe de una IA. Un dato que falta es `None`, nunca 0.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct CuotaDeIa {
    pub ia: Ia,
    /// Las que informó la IA. Vacía: no disponible.
    pub ventanas: Vec<Ventana>,
    /// Milisegundos Unix de la última lectura buena.
    pub leida: Option<i64>,
    /// La IA dijo que se quedó sin cuota hasta esta hora, en segundos Unix.
    pub limite: Option<i64>,
    /// Por qué falló la última lectura.
    pub problema: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorCuotas {
    Base(String),
}

pub trait Cuotas: Send + Sync {
    /// Lo guardado, sin preguntar a nadie. Una por IA conectada.
    fn todas(&self) -> Result<Vec<CuotaDeIa>, ErrorCuotas>;
    /// Pregunta a la IA; tarda segundos. No repite antes de un minuto.
    fn actualizar(&self, ia: Ia) -> Result<(), ErrorCuotas>;
    /// Ventanas que la IA informó mientras trabajaba. Las demás se conservan.
    fn anotar(&self, ia: Ia, ventanas: &[Ventana]) -> Result<(), ErrorCuotas>;
    /// La IA se detuvo por su límite. Sin hora, se la pregunta. Devuelve lo mismo que `agotada`.
    fn anotar_limite(&self, ia: Ia, reinicio: Option<i64>) -> Result<Option<i64>, ErrorCuotas>;
    /// La IA terminó un turno: el límite anotado ya no vale.
    fn quitar_limite(&self, ia: Ia) -> Result<(), ErrorCuotas>;
    /// Hasta qué segundo Unix no tiene cuota. `None`: tiene, o no se sabe cuándo vuelve.
    fn agotada(&self, ia: Ia) -> Result<Option<i64>, ErrorCuotas>;
}
