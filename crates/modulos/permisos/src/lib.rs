//! Decide si una acción procede, se niega o se pregunta.

use contratos::permisos::{Accion, Modo, Veredicto};
use std::path::Path;

pub fn evaluar(_modo: Modo, _accion: &Accion, _carpeta: &Path) -> Veredicto {
    Veredicto::Preguntar { motivo: "sin construir".into() }
}
