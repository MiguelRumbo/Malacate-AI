//! Contrato de `proyectos`, versión 0.8.0.

use crate::balanceador::Balance;
use crate::motores::Ia;
use crate::permisos::Modo;
use crate::reparto::{Regla, de_fabrica};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Reglas {
    /// En orden de preferencia. Una IA que no está aquí nunca recibe nada.
    pub ias: Vec<Ia>,
    pub modo: Modo,
    #[serde(default)]
    pub relevo: Relevo,
    /// Quién hace cada tipo de tarea, de arriba abajo. Un proyecto de antes recibe las de fábrica.
    #[serde(default = "de_fabrica")]
    pub reparto: Vec<Regla>,
    #[serde(default)]
    pub hilos: AbrirHilos,
    /// Lo que la persona agrega a lo que se le explica de Malacate a cada IA. Hasta `MANUAL_MAXIMO` caracteres.
    #[serde(default)]
    pub manual: String,
    /// Lo que se corre una vez en la copia de cada hilo nuevo, antes de su IA. Vacío: nada. Hasta `PREPARAR_MAXIMO`.
    #[serde(default)]
    pub preparar: String,
    /// Un proyecto de antes lo recibe encendido.
    #[serde(default)]
    pub balance: Balance,
}

pub const MANUAL_MAXIMO: usize = 4_000;
pub const PREPARAR_MAXIMO: usize = 500;

/// Qué pasa cuando el chat principal reparte el trabajo en hilos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum AbrirHilos {
    /// Los abre, los dirige y sigue cuando acaban.
    Solo,
    /// Los propone; los abre la persona. Un proyecto de antes queda así.
    #[default]
    ConPermiso,
}

/// Qué hacer cuando una IA se queda sin cuota.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Relevo {
    /// Cambiar de IA sin preguntar.
    pub solo: bool,
    /// Volver a la primera de la lista cuando recupere su cuota.
    pub volver: bool,
    /// Si ninguna tiene cuota, esperar y continuar sin que la persona lo pida.
    pub esperar: bool,
}

impl Default for Relevo {
    fn default() -> Self {
        Self { solo: true, volver: false, esperar: true }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Proyecto {
    pub id: i64,
    pub nombre: String,
    /// Ruta real, sin enlaces simbólicos.
    pub carpeta: PathBuf,
    /// Los demás repositorios del proyecto, también con su ruta real. El chat principal trabaja en `carpeta`.
    pub otros: Vec<PathBuf>,
    pub reglas: Reglas,
}

impl Proyecto {
    /// Todos, el principal primero.
    pub fn repositorios(&self) -> impl Iterator<Item = &Path> {
        std::iter::once(self.carpeta.as_path()).chain(self.otros.iter().map(PathBuf::as_path))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorProyectos {
    /// La misma carpeta, o una dentro de la otra.
    CarpetaEnUso {
        proyecto: String,
    },
    CarpetaInvalida(String),
    /// La principal no se quita.
    EsPrincipal,
    NombreVacio,
    NoExiste,
    ReglaInvalida(String),
    Base(String),
}

pub trait Proyectos: Send + Sync {
    fn registrar(&self, carpeta: &Path, nombre: &str, ia: Ia) -> Result<Proyecto, ErrorProyectos>;
    fn listar(&self) -> Result<Vec<Proyecto>, ErrorProyectos>;
    fn obtener(&self, id: i64) -> Result<Proyecto, ErrorProyectos>;
    /// Una carpeta más, con las mismas reglas que las demás. Vale lo mismo que al registrar.
    fn agregar_repositorio(&self, id: i64, carpeta: &Path) -> Result<Proyecto, ErrorProyectos>;
    /// Deja de ser parte del proyecto. No toca la carpeta ni las copias de sus hilos.
    fn quitar_repositorio(&self, id: i64, carpeta: &Path) -> Result<Proyecto, ErrorProyectos>;
    /// Con qué se prepararía una copia, según los archivos de librerías de su carpeta. Solo es una sugerencia.
    fn sugerir_preparar(&self, id: i64) -> Result<Option<String>, ErrorProyectos>;
    fn cambiar_reglas(&self, id: i64, reglas: Reglas) -> Result<Proyecto, ErrorProyectos>;
    /// Lee y escribe solo el reparto, sin que nadie más escriba en medio: no pisa las IAs, el modo ni el relevo.
    fn cambiar_reparto(&self, id: i64, cambio: &mut dyn FnMut(&mut Vec<Regla>)) -> Result<(), ErrorProyectos>;
}
