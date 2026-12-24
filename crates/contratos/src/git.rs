//! Contrato de `git`, versión 0.1.0.

use std::fmt;
use std::path::Path;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorGit(pub String);

impl fmt::Display for ErrorGit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub trait Git: Send + Sync {
    /// `None` si la carpeta no es la raíz de un repositorio. Leer no ejecuta nada del repositorio.
    fn estado(&self, carpeta: &Path) -> Result<Option<EstadoGit>, ErrorGit>;
}
