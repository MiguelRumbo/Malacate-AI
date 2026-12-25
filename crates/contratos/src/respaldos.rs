//! Copias de la base de datos en este equipo, versión 0.1.0. Las hace `nucleo`.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Respaldo {
    /// Con este nombre se pide volver a él.
    pub nombre: String,
    pub cuando: i64,
    pub clase: ClaseRespaldo,
    /// En bytes.
    pub tamano: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorRespaldos {
    /// Una IA sigue trabajando: no se puede cerrar para volver.
    Ocupada,
    /// Alguien dejó ahí un enlace hacia otro archivo.
    EsEnlace,
    /// Con lo que dijo el sistema.
    Respaldo(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ClaseRespaldo {
    /// Uno al día, solo.
    Diario,
    /// Justo antes de que una versión nueva cambie la forma de los datos.
    Actualizar,
    /// Lo que había justo antes de volver a otro.
    Volver,
    /// Lo pidió la persona.
    Pedido,
}
