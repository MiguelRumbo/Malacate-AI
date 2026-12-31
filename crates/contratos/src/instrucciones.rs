//! Contrato de `instrucciones`, versión 0.2.0. Los archivos que un proyecto trae escritos para las IAs. Malacate los lee
//! y nunca los cambia.

use crate::agentes::Ficha;
use crate::motores::Ia;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ClaseDeArchivo {
    Instrucciones,
    /// Lo que una CLI ya tiene permitido o prohibido.
    Permisos,
    Agente,
    /// Se enseña y nada más: se suma en Integraciones.
    Skill,
    /// Igual: Malacate no abre conectores que trae un repositorio.
    Conectores,
}

/// Qué hace una IA con un archivo cuando Malacate la abre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Carga {
    /// Al empezar, sin que nadie se lo pida.
    Sola,
    /// Solo cuando trabaja en esa parte del proyecto.
    SiToca,
    No,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Lector {
    pub ia: Ia,
    pub carga: Carga,
    /// Turnos en los que lo cargó sola al empezar. `None`: esta IA no lo informa.
    pub solas: Option<u32>,
    /// Veces que lo abrió mientras trabajaba.
    pub abiertas: u32,
    /// Conversaciones en las que Malacate le dio lo que la persona aprobó de este archivo.
    pub entregadas: u32,
    /// Milisegundos Unix de la última de cualquiera de las tres.
    pub ultima: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum EstadoDeArchivo {
    /// Una IA todavía no lo interpreta.
    Nuevo,
    Interpretado,
    /// Se interpretó y después cambió.
    Cambio,
    /// Malacate lo entiende sin ayuda, o solo lo enseña.
    SinIa,
    /// Pasa del tamaño que se puede interpretar.
    MuyGrande,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ArchivoDeIa {
    pub repositorio: PathBuf,
    /// Relativa a su repositorio y con `/`.
    pub ruta: String,
    pub clase: ClaseDeArchivo,
    pub bytes: u64,
    pub estado: EstadoDeArchivo,
    /// Una por IA del proyecto. Vacío si no son instrucciones.
    pub lectores: Vec<Lector>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum QueDice {
    Instruccion {
        texto: String,
    },
    Bloqueo {
        texto: String,
        /// Las palabras con las que Malacate lo detiene. `None`: es solo texto, y la IA puede no hacerle caso.
        freno: Option<String>,
    },
    /// Un comando exacto que dejaría de preguntar.
    Permiso {
        comando: String,
    },
    Agente(Ficha),
}

/// Algo que dice un archivo. No vale hasta que la persona lo enciende.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Propuesta {
    pub id: i64,
    pub proyecto: i64,
    pub repositorio: PathBuf,
    /// La ruta del archivo, como en `ArchivoDeIa`.
    pub archivo: String,
    pub que: QueDice,
    /// Lo que dice el archivo, tal cual. Vacía: no hizo falta interpretarlo.
    pub cita: String,
    pub encendida: bool,
    /// El archivo cambió y ya no lo dice.
    pub vieja: bool,
}

/// Qué vale de lo que un proyecto trae escrito, cuando la IA carga ese archivo por su cuenta (ADR 0067).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Manda {
    /// Cada IA carga sus archivos completos. Apagar algo aquí no se lo quita.
    #[default]
    Archivos,
    /// La IA no carga los archivos: recibe solo lo encendido. Copilot y Antigravity los cargan igual.
    Encendido,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DelProyecto {
    pub manda: Manda,
    pub archivos: Vec<ArchivoDeIa>,
    pub propuestas: Vec<Propuesta>,
    /// Los que se mandarían a interpretar ahora, y cuántos tokens suman, más o menos.
    pub por_interpretar: Vec<String>,
    pub tokens: u32,
    /// La persona dijo que no. Vuelve a preguntarse solo si ella lo pide.
    pub dijo_no: bool,
    /// La que los interpreta en este momento.
    pub en_marcha: Option<Ia>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorInstrucciones {
    NoExiste,
    /// El proyecto no permite esa IA, o no se puede usar en este equipo.
    IaNoPermitida,
    /// Hasta cuándo, en segundos Unix, si se sabe.
    SinCuota(Option<i64>),
    SinSesion,
    /// Ya hay una interpretando los de este proyecto.
    EnMarcha,
    NadaQueInterpretar,
    Detenida,
    /// La IA contestó algo que no se puede usar.
    NoSeEntendio,
    /// Ese comando no se puede permitir para siempre.
    NoRecordable,
    /// Ese comando ya pasa sin preguntar.
    YaProcede,
    /// Ya hay un agente que se llama así.
    YaEsta,
    MuyLargo,
    Fallo(String),
    Base(String),
}

/// Lo aprobado que una IA no recibe por su cuenta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dado {
    pub texto: String,
    /// Los archivos de los que sale.
    pub archivos: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Como {
    Sola,
    Abierta,
    Entregada,
}

/// Dónde trabaja un turno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sitio {
    pub proyecto: i64,
    /// El del proyecto del que es la carpeta.
    pub repositorio: PathBuf,
    /// La del hilo: el repositorio mismo o una copia suya.
    pub carpeta: PathBuf,
}

pub struct Lectura<'a> {
    pub sitio: &'a Sitio,
    pub turno: i64,
    pub ia: Ia,
    /// Completas, o a partir de la carpeta del hilo.
    pub rutas: &'a [PathBuf],
    pub como: Como,
}

pub trait Instrucciones: Send + Sync {
    /// Lo que hay ahora en las carpetas. No usa ninguna IA ni cambia los archivos.
    fn del_proyecto(&self, proyecto: i64) -> Result<DelProyecto, ErrorInstrucciones>;
    /// Gasta un mensaje de esa IA. Espera a que acabe. Nada de lo que encuentra queda encendido.
    fn interpretar(&self, proyecto: i64, ia: Ia) -> Result<(), ErrorInstrucciones>;
    fn detener(&self, proyecto: i64);
    fn decir_no(&self, proyecto: i64, no: bool) -> Result<(), ErrorInstrucciones>;
    /// Vale desde el siguiente mensaje.
    fn mandar(&self, proyecto: i64, manda: Manda) -> Result<(), ErrorInstrucciones>;
    fn manda(&self, proyecto: i64) -> Manda;
    /// Suma al equipo un agente que la persona ya tiene en una de sus CLIs, con ese nombre.
    fn traer_agente(&self, proyecto: i64, nombre: &str, ruta: &Path, texto: &str) -> Result<(), ErrorInstrucciones>;
    /// Encender un bloqueo pone su freno; un permiso, su regla; un agente, lo suma al equipo. Apagar lo deshace.
    fn encender(&self, id: i64, encendida: bool) -> Result<(), ErrorInstrucciones>;
    /// Lo encendido que esa IA no carga sola ahí. `None`: nada.
    fn para(&self, sitio: &Sitio, ia: Ia) -> Option<Dado>;
    /// Cuenta las que son archivos de IA y olvida las demás. La misma en el mismo turno cuenta una vez, salvo `Abierta`.
    fn anotar(&self, lectura: &Lectura);
}
