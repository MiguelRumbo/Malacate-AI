//! Versiones nuevas de Malacate, versión 0.1.0. Las busca `github`; las comprueba y las instala la app.

use crate::github::ErrorGitHub;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct VersionNueva {
    /// Sin la `v`, como `0.1.2`.
    pub version: String,
    /// Las novedades. Se muestran como texto.
    pub notas: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorActualizar {
    /// No se pudo preguntar o bajar.
    GitHub(ErrorGitHub),
    /// Esta copia no salió de un instalador, o no hay instalador para este equipo.
    SinInstalador,
    /// Lo que se bajó no lo firmó quien publica Malacate, o es de otra versión. No se instaló.
    Falsa,
    /// Ya no hay ninguna más nueva que esta.
    AlDia,
    /// Con lo que dijo el sistema.
    Fallo(String),
}
