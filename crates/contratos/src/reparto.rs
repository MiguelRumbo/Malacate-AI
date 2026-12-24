//! Contrato de `reparto`, versión 0.1.0.

use crate::motores::Ia;
use crate::proyectos::Relevo;
use serde::{Deserialize, Serialize};

/// Todo lo que hace falta para decidir. Las mismas entradas dan la misma respuesta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caso {
    /// Las del proyecto, en orden de preferencia.
    pub permitidas: Vec<Ia>,
    /// Las que ofrecen el modo pedido en este equipo.
    pub disponibles: Vec<Ia>,
    /// Sin cuota, y hasta qué segundo Unix.
    pub agotadas: Vec<(Ia, i64)>,
    /// Las que ya no pudieron con este mensaje.
    pub intentadas: Vec<Ia>,
    /// La que hizo el último turno.
    pub actual: Option<Ia>,
    /// La que eligió la persona.
    pub pedida: Option<Ia>,
    pub relevo: Relevo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum PorQue {
    SinCuota,
    APeticion,
    /// Cambió la lista del proyecto, su orden, o la otra no ofrece el modo.
    Reglas,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Eleccion {
    Trabaja {
        ia: Ia,
        /// A quién releva y por qué. `None` si sigue la misma o es la primera.
        releva: Option<(Ia, PorQue)>,
    },
    Espera {
        ia: Ia,
        hasta: i64,
    },
    /// Hay otra con cuota, pero el proyecto pide preguntar antes de cambiar.
    Pregunta,
    /// Ninguna tiene cuota y no se puede o no se quiere esperar.
    SinCuota {
        reinicio: Option<i64>,
    },
    /// Ninguna permitida ofrece ese modo.
    SinModo,
    SinPermitidas,
}

pub trait Reparto: Send + Sync {
    fn elegir(&self, caso: &Caso) -> Eleccion;
}
