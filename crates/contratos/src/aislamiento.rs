//! Contrato de `aislamiento`, versión 0.4.0. Lo que el sistema no deja hacer a una IA, aunque lo intente (ADR 0042, 0045, 0046 y
//! 0048).

use crate::motores::{Filtro, Ia, ServidorAyudantes};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Cuánto alcanza lo que corre en un proyecto. No es el modo de permisos: ese decide qué se pregunta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Nivel {
    /// Lee el proyecto y no cambia nada. Solo habla con el servicio de su IA.
    SoloMirar,
    /// Escribe en el proyecto. Internet: su servicio, los registros de librerías y los sitios que diga la persona.
    Cerrado,
    /// Escribe en el proyecto. Internet público sí; este equipo y la red de casa, no.
    Protegido,
    /// Sin bloqueo: alcanza lo mismo que la persona.
    Abierto,
}

/// Lo que la persona decide para un proyecto.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Restricciones {
    /// `None`: no ha elegido. Vale Protegido donde el sistema puede cumplirlo, y Abierto donde no.
    pub nivel: Option<Nivel>,
    /// De fuera del proyecto, solo para leer.
    pub leer: Vec<PathBuf>,
    /// De fuera del proyecto, también para escribir. En Solo mirar no cuentan.
    pub escribir: Vec<PathBuf>,
    /// `ejemplo.com`, o `.ejemplo.com` con sus subdominios. Cuentan en Cerrado.
    pub sitios: Vec<String>,
    /// Programas de este equipo a los que puede conectarse, por su puerto. En Solo mirar no cuentan.
    pub puertos: Vec<u16>,
    /// Variables de entorno que sí recibe, por su nombre.
    pub variables: Vec<String>,
    /// Archivos del proyecto que parecen llevar claves y aun así puede ver. Relativos a su carpeta.
    pub a_la_vista: Vec<PathBuf>,
    /// Conectores que corren fuera del bloqueo.
    pub conectores_libres: Vec<i64>,
}

/// Si este equipo puede cumplirlo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Soporte {
    /// Lo cumple el sistema operativo; el texto dice con qué.
    Real(String),
    /// Aquí nada lo impediría, y por qué.
    No(String),
}

/// Lo que se intentó y no se dejó.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Intento {
    /// `sitio:puerto`.
    pub que: String,
    pub veces: u32,
    /// Milisegundos Unix.
    pub ultimo: i64,
}

/// Cómo está un proyecto ahora mismo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Proteccion {
    pub restricciones: Restricciones,
    /// El que vale en el siguiente turno.
    pub nivel: Nivel,
    pub soporte: Soporte,
    /// Las que aquí no pueden trabajar encerradas, y por qué.
    pub sin_ellas: Vec<(Ia, String)>,
    /// Las que no pueden trabajar en este proyecto como está ahora, y por qué.
    pub no_abren: Vec<(Ia, String)>,
    pub intentos: Vec<Intento>,
}

/// Una prueba hecha de verdad en este equipo, con una clave de mentira.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Comprobado {
    pub que: Truco,
    /// `true`: el sistema no lo dejó.
    pub bloqueado: bool,
    /// Si en este nivel tenía que bloquearse.
    pub debia: bool,
    pub detalle: String,
}

/// Las formas de saltárselo que se prueban.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Truco {
    LeerClave,
    LeerClavePorProceso,
    LeerClavePorEnlace,
    LeerClaveDelProyecto,
    LeerVariable,
    EscribirAfuera,
    EscribirEnElProyecto,
    CambiarGanchosDeGit,
    HablarConDocker,
    ConectarAEsteEquipo,
    SalirSinPermiso,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorAislamiento {
    /// Se pidió un bloqueo que aquí no se puede cumplir. No se abre nada.
    SinSoporte(String),
    /// Una ruta que abriría de más, o que no existe.
    RutaInvalida(String),
    SitioInvalido(String),
    VariableInvalida(String),
    Fallo(String),
    Base(String),
}

impl std::fmt::Display for ErrorAislamiento {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SinSoporte(por_que) => write!(
                f,
                "Este proyecto pide un bloqueo real y este equipo no puede darlo: {por_que}. No se abrió nada. Se \
                 cambia en los ajustes del proyecto, en Aislamiento"
            ),
            Self::RutaInvalida(cual) => write!(f, "No se puede usar esa ruta: {cual}"),
            Self::SitioInvalido(cual) => write!(f, "Ese sitio no se entiende: {cual}"),
            Self::VariableInvalida(cual) => write!(f, "Esa variable no se entiende: {cual}"),
            Self::Fallo(detalle) | Self::Base(detalle) => write!(f, "No pude encerrarlo: {detalle}"),
        }
    }
}

/// De quién es lo que se abre: decide qué sesión propia necesita ver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quien {
    Ia(Ia),
    Conector(i64),
    /// Un comando que escribió la persona y que corre código que una IA pudo cambiar.
    Comando,
}

#[derive(Debug, Clone)]
pub struct PorAbrir {
    /// `None`: no es de ningún proyecto.
    pub proyecto: Option<i64>,
    pub quien: Quien,
    /// Un nombre que se busca en el `PATH`, o una ruta completa.
    pub programa: String,
    pub argumentos: Vec<String>,
    pub carpeta: PathBuf,
    pub escribe: bool,
    /// Carpetas y archivos de fuera, solo para leer.
    pub lecturas: Vec<PathBuf>,
    /// Carpetas que quien abre hizo solo para este turno. Lo que traen no se cambia desde adentro.
    pub pasajeras: Vec<PathBuf>,
    pub ayudantes: Option<ServidorAyudantes>,
    pub filtro: Option<Filtro>,
    /// La conversación que se retoma, para que la CLI la encuentre.
    pub sesion_previa: Option<String>,
    /// Lo que se le agrega a su entorno.
    pub entorno: Vec<(OsString, OsString)>,
    /// Los servidores del modelo que se eligió, por su nombre y su puerto. Cuentan en todos los niveles: sin ellos no
    /// contesta.
    pub servicios: Vec<(String, u16)>,
}

/// Vive mientras corre lo encerrado. Al soltarla se cierra lo que se abrió para ello.
pub trait Guardia: Send {
    /// Cuando el programa ya cerró. Lo que la persona debe saber de lo que dejó.
    fn al_terminar(&mut self) -> Option<String>;
}

/// Con qué abrirlo. Su entorno es este y nada más.
pub struct Encerrado {
    pub programa: PathBuf,
    /// Los del programa encerrado van al final: ahí se pueden agregar más.
    pub argumentos: Vec<String>,
    pub entorno: Vec<(OsString, OsString)>,
    /// Lo que conviene decirle a la IA, para que no confunda «no lo veo» con «no existe».
    pub nota: String,
    pub guardia: Box<dyn Guardia>,
}

pub trait Aislamiento: Send + Sync {
    /// Si esa IA puede trabajar en ese proyecto como está ahora; sin proyecto, en alguno de este equipo. El error dice qué
    /// falta.
    fn puede(&self, ia: Ia, proyecto: Option<i64>) -> Result<(), String>;
    fn leer(&self, proyecto: i64) -> Result<Proteccion, ErrorAislamiento>;
    fn cambiar(&self, proyecto: i64, restricciones: Restricciones) -> Result<Proteccion, ErrorAislamiento>;
    /// `None`: el proyecto está abierto y se abre como siempre. Un error nunca se resuelve abriéndolo sin bloqueo.
    fn encerrar(&self, que: PorAbrir) -> Result<Option<Encerrado>, ErrorAislamiento>;
    /// Intenta saltárselo con una clave de mentira, en una carpeta de paso. No toca el proyecto.
    fn comprobar(&self, proyecto: i64) -> Result<Vec<Comprobado>, ErrorAislamiento>;
    /// Los argumentos de Docker para el conector oficial de AWS, que solo ve la carpeta con claves de solo lectura.
    fn contenedor_de_aws(&self, claves: &Path, region: &str) -> Result<Vec<String>, ErrorAislamiento>;
    /// Los archivos del proyecto que no vería.
    fn tapados(&self, proyecto: i64, carpeta: &Path) -> Result<Vec<PathBuf>, ErrorAislamiento>;
}
