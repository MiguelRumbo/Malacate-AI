//! Qué tan ocupada está la computadora, versión 0.1.0. Lo lee `nucleo`.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Equipo {
    pub sistema: String,
    pub nucleos: u32,
    /// De 0 a 100. `None`: este sistema no lo informa.
    pub cpu: Option<f64>,
    pub memoria: Option<Uso>,
    /// El disco donde Malacate guarda sus datos.
    pub disco: Option<Uso>,
}

/// En bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Uso {
    pub usado: u64,
    pub total: u64,
}
