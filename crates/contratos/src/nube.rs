//! Contrato de `nube`, versión 0.1.0. Mandar un trabajo a la nube de una IA. Ver el ADR 0035.

use crate::motores::Ia;
use crate::terminal::Tamano;
use serde::{Deserialize, Serialize};

/// Lo que se iría, para que la persona lo vea antes. Todo está ya en GitHub: de este equipo no sale nada más.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PorMandar {
    pub repositorio: String,
    pub publico: bool,
    pub rama: String,
    pub commit: String,
    /// Archivos cambiados que esa nube no verá, porque no están guardados en Git.
    pub sin_guardar: u32,
    /// Las que pueden recibir un encargo. Las demás se usan desde su propia terminal.
    pub ias: Vec<Ia>,
    /// De esas, a cuáles dejó la persona recibir el código de este proyecto.
    pub permitidas: Vec<Ia>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PorEncargar {
    pub ia: Ia,
    /// El que vio la persona.
    pub commit: String,
    pub encargo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Mandado {
    pub id: i64,
    pub hilo: i64,
    pub ia: Ia,
    pub encargo: String,
    pub rama: String,
    /// Dónde verlo, si la CLI lo dijo.
    pub enlace: Option<String>,
    /// Milisegundos Unix.
    pub cuando: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorNube {
    /// Está apagada en Ajustes, que es como viene.
    Apagada,
    /// La persona no dejó que esa IA reciba este proyecto.
    SinPermiso(Ia),
    /// Esa no recibe encargos así.
    NoRecibe(Ia),
    /// Su programa no está en el equipo.
    NoInstalada(Ia),
    /// La rama no está en GitHub, o allá no tiene lo último.
    SinPublicar,
    TextoVacio,
    MuyLargo,
    /// Ya no es lo que la persona vio.
    Cambio,
    /// Ese hilo tiene una terminal abierta con algo corriendo.
    Ocupada,
    NoExiste,
    Fallo(String),
}

pub trait Nube: Send + Sync {
    /// Pregunta a GitHub, no manda nada.
    fn revisar(&self, proyecto: i64, hilo: i64) -> Result<PorMandar, ErrorNube>;
    /// Vale para todo el proyecto y se puede quitar.
    fn permitir(&self, proyecto: i64, ia: Ia, si: bool) -> Result<(), ErrorNube>;
    /// Abre la CLI de esa IA en la terminal del hilo, a la vista, con el encargo.
    fn mandar(&self, proyecto: i64, hilo: i64, que: &PorEncargar, tamano: Tamano) -> Result<Mandado, ErrorNube>;
    /// Los del proyecto, del más nuevo al más viejo.
    fn mandados(&self, proyecto: i64) -> Result<Vec<Mandado>, ErrorNube>;
    /// Lo quita de la lista. En la nube sigue.
    fn olvidar(&self, id: i64) -> Result<(), ErrorNube>;
    /// En el navegador de la persona.
    fn ver(&self, id: i64) -> Result<(), ErrorNube>;
}
