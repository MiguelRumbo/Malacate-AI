//! Contrato de `bases`, versión 0.1.0. Conectarse a bases de datos de la persona. Ver el ADR 0044.

use crate::credenciales::Secreto;
use crate::extensiones::AccesoIa;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ClaseServidor {
    Postgres,
    /// También MariaDB.
    MySql,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Cifrado {
    /// Va cifrado y se comprueba que el servidor es quien dice ser.
    Comprobado,
    /// Va cifrado, sin comprobar con quién se habla.
    SinComprobar,
    /// Todo viaja a la vista, también la contraseña.
    Ninguno,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum DondeBase {
    Servidor {
        clase: ClaseServidor,
        servidor: String,
        puerto: u16,
        base: String,
        usuario: String,
        cifrado: Cifrado,
    },
    /// SQLite.
    Archivo {
        ruta: PathBuf,
    },
    /// DynamoDB, con la AWS CLI y la sesión que la persona ya inició ahí.
    Dynamo {
        /// Vacío: el de siempre.
        perfil: String,
        /// Vacía: la del perfil.
        region: String,
        /// Una de este equipo, como `http://localhost:8000`. Vacía: la de AWS.
        local: String,
    },
}

/// Nunca lleva la contraseña.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct FichaBase {
    pub nombre: String,
    pub donde: DondeBase,
    /// Aquí nadie cambia nada, tampoco la persona. Así nace.
    pub solo_lectura: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Conexion {
    pub id: i64,
    pub ficha: FichaBase,
    pub ia: AccesoIa,
    /// Ya entró. La contraseña vive en la memoria hasta cerrarla, apagar la extensión o cerrar la app.
    pub abierta: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Tabla {
    pub esquema: String,
    pub nombre: String,
    pub vista: bool,
    /// Vacías en DynamoDB hasta pedirlas con `columnas`.
    pub columnas: Vec<Columna>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Columna {
    pub nombre: String,
    pub tipo: String,
}

/// Lo que contestó la base. Con varias órdenes juntas, las filas de la última que trajo.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Filas {
    pub columnas: Vec<String>,
    /// `None` es NULL.
    pub filas: Vec<Vec<Option<String>>>,
    /// Había más y no se leyeron, o alguna celda se cortó.
    pub cortado: bool,
    /// Cuántas filas cambió, si no era para leer.
    pub cambiadas: Option<u64>,
    /// Milisegundos.
    pub tardo: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorBases {
    Apagada,
    NoExiste,
    NombreVacio,
    /// Otra se llama igual.
    YaEsta,
    /// Cuál dato no se entiende: `servidor`, `puerto`, `ruta`, `perfil`, `region` o `local`.
    DatoInvalido(String),
    MuyLargo,
    /// Hay que abrirla primero.
    Cerrada,
    /// El usuario o la contraseña no entran.
    NoEntra(String),
    /// Su certificado no se pudo comprobar.
    SinCertificado,
    /// No acepta la contraseña si no va cifrada.
    PideCifrado,
    /// No sabe cifrar.
    NoCifra,
    /// Ese archivo es de Malacate.
    DeMalacate,
    /// Falta la AWS CLI.
    SinPrograma,
    ConsultaVacia,
    /// Puede cambiar datos y la conexión es solo para leer.
    SoloLectura,
    /// Puede cambiar datos: hace falta que la persona diga que sí.
    PideConfirmar,
    /// Para leer va una sola orden a la vez.
    UnaALaVez,
    Detenida,
    Tarde,
    Fallo(String),
    Base(String),
}

pub trait Bases: Send + Sync {
    fn conexiones(&self) -> Result<Vec<Conexion>, ErrorBases>;
    /// `None`: es nueva. Si cambia a dónde lleva, se cierra y las IAs la pierden.
    fn guardar(&self, id: Option<i64>, ficha: &FichaBase) -> Result<i64, ErrorBases>;
    /// Solo la olvida Malacate: en la base no se toca nada.
    fn quitar(&self, id: i64) -> Result<(), ErrorBases>;
    fn prestar(&self, id: i64, acceso: AccesoIa) -> Result<(), ErrorBases>;
    /// Entra una vez para comprobar que se puede. La contraseña no se guarda en ningún archivo.
    fn abrir(&self, id: i64, clave: Option<Secreto>) -> Result<(), ErrorBases>;
    fn cerrar(&self, id: i64) -> Result<(), ErrorBases>;
    fn estructura(&self, id: i64) -> Result<Vec<Tabla>, ErrorBases>;
    /// Las de una tabla, para las que no vienen en `estructura`.
    fn columnas(&self, id: i64, tabla: &str) -> Result<Vec<Columna>, ErrorBases>;
    /// Lo que solo lee corre de forma que la base misma no deje cambiar nada. Lo demás pide `confirmada`.
    fn consultar(&self, id: i64, texto: &str, confirmada: bool) -> Result<Filas, ErrorBases>;
    /// Detiene lo que esté corriendo en esa conexión.
    fn detener(&self, id: i64);
    /// Los perfiles que conoce la AWS CLI: solo sus nombres.
    fn perfiles(&self) -> Result<Vec<String>, ErrorBases>;
}
