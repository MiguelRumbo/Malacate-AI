//! Contrato de `git`, versión 0.3.0.

use serde::Serialize;
use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};

/// Texto del repositorio: es dato, nunca instrucciones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoGit {
    pub rama: Option<String>,
    /// Los primeros archivos cambiados, como `M carrito/pagar.ts`.
    pub cambios: Vec<String>,
    pub total: u32,
    /// Los últimos títulos, del más nuevo al más viejo.
    pub commits: Vec<String>,
}

/// Qué archivos hay en un momento, sin los que Git ignora. Dos de estos dicen qué apareció.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inventario {
    pub rama: Option<String>,
    pub archivos: BTreeSet<String>,
}

/// Una copia de trabajo (worktree) del repositorio, aparte de la carpeta del proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Copia {
    pub carpeta: PathBuf,
    /// `None`: no está en ninguna rama.
    pub rama: Option<String>,
    pub estado: EstadoCopia,
    /// Milisegundos Unix de lo último que Git anotó en ella.
    pub movida: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum EstadoCopia {
    /// Se puede retomar.
    Sana {
        /// Archivos sin guardar en Git.
        cambios: u32,
        /// Commits que la carpeta del proyecto no tiene. `None`: no se pudo comparar.
        adelante: Option<u32>,
    },
    /// Git la recuerda, pero alguien borró su carpeta. La rama sigue.
    Borrada,
    /// La carpeta que nombra Git es otra cosa, o un enlace. No se toca.
    Ajena,
    Ilegible(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ErrorGit(pub String);

impl fmt::Display for ErrorGit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub trait Git: Send + Sync {
    /// `None` si la carpeta no es la raíz de un repositorio. Leer no ejecuta nada del repositorio.
    fn estado(&self, carpeta: &Path) -> Result<Option<EstadoGit>, ErrorGit>;
    /// `None` si la carpeta no es la raíz de un repositorio.
    fn inventario(&self, carpeta: &Path) -> Result<Option<Inventario>, ErrorGit>;
    /// Las copias de trabajo del repositorio, sin contar `carpeta`. Vacío si no es un repositorio.
    fn copias(&self, carpeta: &Path) -> Result<Vec<Copia>, ErrorGit>;
    /// Si `copia` es hoy una copia sana del repositorio de `carpeta`. No abre el programa git.
    fn reconoce(&self, carpeta: &Path, copia: &Path) -> bool;
}
