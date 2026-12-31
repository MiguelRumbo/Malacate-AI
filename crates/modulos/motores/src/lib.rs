//! Habla con cada IA y traduce su idioma al de la app.

mod adaptadores;
mod encerrada;
mod previas;
mod proceso;
mod sesion;

pub use adaptadores::simulado;
pub use adaptadores::{
    antigravity::{MotorAntigravity, PARA_ANTIGRAVITY, para_antigravity},
    claude::MotorClaude,
    codex::MotorCodex,
    copilot::MotorCopilot,
    opencode::MotorOpenCode,
};
pub use proceso::buscar;
