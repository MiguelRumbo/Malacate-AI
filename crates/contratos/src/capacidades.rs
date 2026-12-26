//! Contrato de `capacidades`, versión 0.4.0. Conectores y skills que se configuran una vez. Ver el ADR 0027.

use crate::delegacion::Dicho;
use crate::motores::Ia;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Lo que la persona aprueba, exacto. Ninguna clave: solo el nombre de la variable donde está.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct FichaConector {
    /// Único en la app, sin distinguir mayúsculas ni signos.
    pub nombre: String,
    pub para_que: String,
    /// Un nombre que se busca en el `PATH`, una ruta completa, o la dirección de un conector de internet. Con una
    /// dirección no hay argumentos, y la única variable es su clave (`Authorization: Bearer`).
    pub programa: String,
    pub argumentos: Vec<String>,
    /// Nombres de variables de entorno. Su valor se lee al abrirlo y no se guarda.
    pub variables: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum EstadoConector {
    /// Nuevo, cambiado o apagado: no se abre hasta que la persona vea su ficha y lo encienda.
    Apagado,
    /// Malacate no encuentra estas variables en el equipo.
    FaltanVariables(Vec<String>),
    /// La última vez no abrió, y por qué. Se intenta otra vez cuando se use.
    NoAbrio(String),
    Listo,
}

/// Como la describe el propio conector: es un dato de fuera.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Herramienta {
    pub nombre: String,
    pub detalle: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Conector {
    pub id: i64,
    pub ficha: FichaConector,
    pub estado: EstadoConector,
    pub herramientas: Vec<Herramienta>,
    /// Quiénes lo usan en el proyecto que se consulta.
    pub ias: Vec<Ia>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Skill {
    pub id: i64,
    pub nombre: String,
    pub detalle: String,
    /// Trae programas que una IA podría querer correr. Correrlos pide permiso.
    pub programas: bool,
    pub ias: Vec<Ia>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Capacidad {
    Conector(i64),
    Skill(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ClaseDeHallazgo {
    Conector,
    Skill,
    Plugin,
}

/// Algo que una CLI ya tiene por su cuenta. Malacate solo lo enseña.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct EnTuEquipo {
    pub ia: Ia,
    pub clase: ClaseDeHallazgo,
    pub nombre: String,
    /// Para configurarlo aquí sin escribirlo otra vez. `None` si no se entendió o llevaba una clave.
    pub ficha: Option<FichaConector>,
}

/// Una herramienta de un conector, como la recibe la IA en un turno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ofrecida {
    /// El nombre con que la pide la IA: letras, números, `_` y `-`.
    pub clave: String,
    pub conector: String,
    pub herramienta: String,
    pub detalle: String,
    /// JSON Schema, en texto.
    pub entrada: String,
}

/// Una skill que recibe la IA de un turno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDada {
    pub nombre: String,
    pub detalle: String,
    /// La copia de Malacate, con su `SKILL.md`.
    pub carpeta: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorCapacidades {
    NoExiste,
    NombreVacio,
    /// Lleva algo que no puede ir en un nombre.
    NombreInvalido,
    MuyLargo,
    /// Otro se llama igual.
    YaEsta,
    /// Parece llevar una contraseña o una llave.
    ConSecreto,
    /// Ni un nombre suelto ni una ruta completa.
    ProgramaInvalido,
    /// No es `https://` ni de este equipo, o lleva algo que no va con una dirección.
    DireccionInvalida,
    /// Se espera solo el nombre de la variable.
    VariableInvalida(String),
    /// Ya no es la ficha que la persona vio.
    Cambio,
    /// La carpeta no tiene un `SKILL.md` que se entienda.
    NoEsSkill,
    /// Trae un enlace a otra parte del equipo.
    ConEnlaces(String),
    Base(String),
}

/// Por qué una IA no obtuvo respuesta. El texto lo lee ella.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FalloAlUsar {
    /// El turno terminó o esa herramienta no se le dio.
    NoToca,
    /// Ya no hace lo que decía cuando se le dio permiso. Se olvidó el permiso: hay que pedirla de nuevo.
    Cambio,
    Fallo(String),
}

pub trait Capacidades: Send + Sync {
    fn conectores(&self, proyecto: i64) -> Result<Vec<Conector>, ErrorCapacidades>;
    /// Nace apagado, con esas IAs en ese proyecto.
    fn crear(&self, proyecto: i64, ficha: &FichaConector, ias: &[Ia]) -> Result<i64, ErrorCapacidades>;
    /// Si cambia lo que se abre, se apaga y olvida sus permisos.
    fn cambiar(&self, id: i64, ficha: &FichaConector) -> Result<(), ErrorCapacidades>;
    /// `visto` es lo que la persona tuvo delante al aprobar. Lo abre una vez para saber qué ofrece: puede tardar.
    fn encender(&self, proyecto: i64, id: i64, visto: &FichaConector) -> Result<(), ErrorCapacidades>;
    fn apagar(&self, id: i64) -> Result<(), ErrorCapacidades>;
    fn skills(&self, proyecto: i64) -> Result<Vec<Skill>, ErrorCapacidades>;
    /// Copia la carpeta: lo que cambie después en el original no llega.
    fn sumar_skill(&self, proyecto: i64, carpeta: &Path, ias: &[Ia]) -> Result<i64, ErrorCapacidades>;
    fn quitar(&self, cual: Capacidad) -> Result<(), ErrorCapacidades>;
    /// Quiénes la usan en ese proyecto. Vale desde su siguiente turno.
    fn repartir(&self, proyecto: i64, cual: Capacidad, ias: &[Ia]) -> Result<(), ErrorCapacidades>;
    /// Lee la configuración de cada CLI cuando la persona lo pide. No abre nada ni guarda nada.
    fn en_tu_equipo(&self) -> Vec<EnTuEquipo>;
    /// Copia una skill que se encontró ahí, por su nombre: la ruta no viene de la pantalla.
    fn sumar_hallada(&self, proyecto: i64, ia: Ia, nombre: &str, ias: &[Ia]) -> Result<i64, ErrorCapacidades>;

    /// Lo que esa IA puede usar en ese turno. No abre ningún programa todavía.
    fn empezar(&self, hilo: i64, proyecto: i64, ia: Ia) -> Vec<Ofrecida>;
    /// Con `datos` en JSON. Quien llama ya preguntó si se puede.
    fn usar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Dicho, FalloAlUsar>;
    /// Cierra lo que se abrió para ese turno. Se puede llamar de más.
    fn terminar(&self, hilo: i64);
    fn skills_de(&self, proyecto: i64, ia: Ia) -> Vec<SkillDada>;
}
