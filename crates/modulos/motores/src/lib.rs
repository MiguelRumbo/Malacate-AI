//! Habla con cada IA y traduce su idioma al de la app.

mod adaptadores;
mod encerrada;
mod proceso;
mod sesion;

pub use adaptadores::simulado;
pub use adaptadores::{antigravity::MotorAntigravity, claude::MotorClaude, codex::MotorCodex};
pub use proceso::buscar;
