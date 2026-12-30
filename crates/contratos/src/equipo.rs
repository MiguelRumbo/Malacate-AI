//! Qué tan ocupada está la computadora, versión 0.2.0. Lo lee `nucleo`.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Equipo {
    pub sistema: String,
    pub nucleos: u32,
    /// De 0 a 100. `None`: este sistema no lo informa.
    pub cpu: Option<f64>,
    /// `None`: no hay tarjeta de video, o no dice cuánto trabaja.
    pub gpu: Option<Gpu>,
    pub memoria: Option<Uso>,
    /// El disco donde Malacate guarda sus datos.
    pub disco: Option<Uso>,
}

/// Si hay varias, la que más trabaja.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Gpu {
    /// De 0 a 100.
    pub uso: f64,
    /// La suya, aparte de la del equipo.
    pub memoria: Option<Uso>,
}

/// En bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Uso {
    pub usado: u64,
    pub total: u64,
}
