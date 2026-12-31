//! Contrato de `capacidades`, versión 0.7.0. Conectores y skills que se configuran una vez, y lo que cada IA ya trae. Ver los ADR
//! 0027, 0065 y 0071.

use crate::delegacion::Dicho;
use crate::motores::Ia;
use crate::permisos::Modo;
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
    /// Un plugin entero. Lo que trae va aparte, con su nombre en `plugin`.
    Complemento,
    Conector,
    Skill,
    Agente,
    /// Las instrucciones de la persona para todos sus proyectos, como `~/.claude/CLAUDE.md`.
    Instrucciones,
}

/// Si le llega a su IA cuando Malacate la abre en ese proyecto, con el bloqueo y el modo que tiene ahora.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Llega {
    /// La carga la CLI.
    Sola,
    /// La CLI no la carga así como se abre, y Malacate se la da.
    Dada,
    /// Un conector no se abre fuera de los permisos de Malacate: hay que configurarlo aquí.
    PorConfigurar,
    /// Un agente que esa IA no carga así como se abre.
    NoLlega,
    /// El plugin está apagado en esa CLI.
    Apagada,
}

/// Algo que una CLI ya tiene por su cuenta en este equipo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct EnTuEquipo {
    pub ia: Ia,
    pub clase: ClaseDeHallazgo,
    /// Como la llama su IA: la de un plugin va como `plugin:nombre`.
    pub nombre: String,
    pub detalle: String,
    /// El plugin que la trae, como `metodo@dev-stack`. `None`: está suelta.
    pub plugin: Option<String>,
    pub llega: Llega,
    /// Para configurarlo aquí sin escribirlo otra vez. `None` si no se entendió o llevaba una clave.
    pub ficha: Option<FichaConector>,
    /// Su CLI la bajó de la cuenta de la persona, o es de un plugin que bajó de ahí.
    pub cuenta: bool,
}

/// Por qué no se supo qué hay en la cuenta de una IA.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum SinCuenta {
    /// Su programa no está en este equipo.
    SinInstalar,
    /// Está, y nadie ha entrado en él.
    SinSesion,
    NoContesto,
}

/// Un conector que la persona tiene en su cuenta de esa IA, no en este equipo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeCuenta {
    /// El que le puso el servicio.
    pub id: String,
    pub nombre: String,
    /// Lo que su CLI pide para nombrarlo otra vez. Vacío si con el id basta.
    pub direccion: String,
    /// Falso: le falta algo que la persona arregla en su cuenta, como volver a iniciar sesión.
    pub listo: bool,
}

/// Un complemento que la persona instaló en su cuenta, como lo dice su CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Complemento {
    /// `nombre@tienda`, como en `EnTuEquipo.plugin`.
    pub id: String,
    pub encendido: bool,
}

/// Uno de la cuenta, como lo ve la persona.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ConectorDeCuenta {
    pub ia: Ia,
    pub id: String,
    pub nombre: String,
    pub listo: bool,
    /// Lo eligió para ese proyecto. Nace en no.
    pub usa: bool,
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
    /// La copia de Malacate o la que instaló la persona, con su `SKILL.md`.
    pub carpeta: PathBuf,
    /// Lo que puede leer para usarla: la carpeta misma, o la del plugin que la trae.
    pub raiz: PathBuf,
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
    fn en_tu_equipo(&self, proyecto: i64) -> Vec<EnTuEquipo>;
    /// Copia una skill que se encontró ahí, por su nombre: la ruta no viene de la pantalla.
    fn sumar_hallada(&self, proyecto: i64, ia: Ia, nombre: &str, ias: &[Ia]) -> Result<i64, ErrorCapacidades>;

    /// El archivo de un agente que se encontró ahí, con su texto.
    fn agente_hallado(&self, ia: Ia, nombre: &str) -> Option<(PathBuf, String)>;
    /// Guarda lo que esa CLI dijo que hay en la cuenta. El que ya no está deja de usarse.
    fn anotar_cuenta(&self, ia: Ia, hay: &[DeCuenta]) -> Result<(), ErrorCapacidades>;
    /// Lo mismo con los complementos. Vale mientras Malacate siga abierto.
    fn anotar_complementos(&self, ia: Ia, hay: Vec<Complemento>);
    /// Los que se anotaron, de todas las IAs.
    fn de_cuenta(&self, proyecto: i64) -> Result<Vec<ConectorDeCuenta>, ErrorCapacidades>;
    fn usar_de_cuenta(&self, proyecto: i64, ia: Ia, id: &str, si: bool) -> Result<(), ErrorCapacidades>;

    /// Los que esa IA recibe en ese proyecto. Cada uso pregunta.
    fn elegidos_de_cuenta(&self, proyecto: i64, ia: Ia) -> Vec<DeCuenta>;
    /// Lo que esa IA puede usar en ese turno. No abre ningún programa todavía.
    fn empezar(&self, hilo: i64, proyecto: i64, ia: Ia) -> Vec<Ofrecida>;
    /// Con `datos` en JSON. Quien llama ya preguntó si se puede.
    fn usar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Dicho, FalloAlUsar>;
    /// Cierra lo que se abrió para ese turno. Se puede llamar de más.
    fn terminar(&self, hilo: i64);
    /// Las que se le reparten en el proyecto y las que ya son suyas pero su CLI no carga así como se abre.
    fn skills_de(&self, proyecto: i64, ia: Ia, modo: Modo) -> Vec<SkillDada>;
}
