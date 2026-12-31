//! Contrato de `contexto`, versión 0.5.0.

use crate::git::EstadoGit;
use crate::motores::Ia;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Algo que toda IA del proyecto debe saber. La escribe la persona, o una IA la propone y la persona la acepta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Decision {
    pub id: i64,
    pub proyecto: i64,
    pub texto: String,
    /// La IA que la propuso. `None`: la escribió la persona.
    pub propuso: Option<Ia>,
    /// El hilo donde se propuso.
    pub hilo: Option<i64>,
    /// Cuándo se guardó o cambió, en milisegundos Unix. `None`: antes de que se anotara.
    pub guardada: Option<i64>,
    /// Lo que la respalda, si salió de una comparación.
    pub prueba: Option<Prueba>,
}

/// Lo que se vio al comparar dos trabajos. Es para la persona: las IAs reciben solo la decisión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Prueba {
    pub visto: String,
    pub comparacion: i64,
}

/// Una decisión que propone una IA. No la recibe nadie hasta que la persona la acepta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Recuerdo {
    pub id: i64,
    pub proyecto: i64,
    /// Lo escribió una IA: es dato.
    pub texto: String,
    pub propuso: Ia,
    pub hilo: i64,
    /// Milisegundos Unix.
    pub creado: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intervencion {
    /// `None`: la persona.
    pub quien: Option<Ia>,
    pub dijo: String,
    /// Qué hizo y si falló, sin lo que respondió cada acción.
    pub hizo: Vec<String>,
}

/// Algo que la persona puso al alcance de las IAs del proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Adjunto {
    pub id: i64,
    pub proyecto: i64,
    pub nombre: String,
    pub origen: Origen,
    /// Viaja completo en cada hilo nuevo. Si no, la IA sabe que existe y lo abre si le hace falta.
    pub fijado: bool,
    /// Las IAs que no lo reciben ni ven su nombre.
    pub apagadas: Vec<Ia>,
    /// Estimado, si se enviara completo. `None`: no es texto y no se puede saber.
    pub tokens: Option<u32>,
    /// Milisegundos Unix.
    pub creado: i64,
    /// Ya no está donde se dejó.
    pub falta: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Origen {
    /// Una copia que guarda Malacate: el original puede cambiar o borrarse.
    Archivo,
    /// Se lee lo que haya en ella cada vez.
    Carpeta {
        ruta: PathBuf,
    },
    Enlace {
        url: String,
    },
}

/// Un archivo o carpeta elegido, antes de agregarlo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Candidato {
    pub nombre: String,
    pub carpeta: bool,
    pub tokens: Option<u32>,
    /// Líneas que parecen tener una contraseña o una llave.
    pub secretos: Vec<u32>,
    /// Por qué no se puede agregar.
    pub problema: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Material {
    pub proyecto: i64,
    /// La que lo recibe: solo ve los adjuntos que no están apagados para ella.
    pub ia: Option<Ia>,
    /// Lo que ya sabía, como lo devolvió `Contexto::conoce`.
    pub sabia: Option<String>,
    /// El primer mensaje de la conversación.
    pub objetivo: Option<String>,
    /// Lo que la IA que entra no vio, por turnos, del más viejo al más nuevo.
    pub historia: Vec<Vec<Intervencion>>,
    pub git: Option<EstadoGit>,
    /// Una regla que se está ensayando: viaja como una decisión más, sin decir que es un ensayo.
    pub ensaya: Option<String>,
    /// La IA que entra puede leer lo que no cupo con `leer_conversacion`.
    pub puede_leer: bool,
}

/// Lo que recibe la IA que entra, antes del mensaje.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Paquete {
    pub id: i64,
    /// Exactamente lo que se envía.
    pub texto: String,
    pub objetivo: Option<String>,
    pub decisiones: u32,
    /// Archivos cambiados. `None`: sin repositorio o no se pudo leer.
    pub archivos: Option<u32>,
    /// Los que puede usar, fijados o no.
    pub adjuntos: u32,
    pub turnos: u32,
    /// Turnos que no cupieron.
    pub omitidos: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorContexto {
    TextoVacio,
    /// Una lección tiene que decir qué se vio.
    SinPrueba,
    /// La decisión pasa del tamaño máximo.
    MuyLargo,
    /// Lo fijado pasaría del máximo.
    NoCabe,
    /// Trae algo que parece una contraseña o una llave, en estas líneas.
    Secretos(Vec<u32>),
    /// Eso no se puede adjuntar, y por qué.
    NoSePuede(String),
    /// Ya se guardó, ya se propuso o la persona ya dijo que no.
    YaEsta,
    NoExiste,
    Base(String),
}

pub trait Contexto: Send + Sync {
    /// Arma el paquete con las decisiones de ahora, tapa los secretos y lo guarda.
    fn armar(&self, material: &Material) -> Result<Paquete, ErrorContexto>;
    fn paquete(&self, id: i64) -> Result<Paquete, ErrorContexto>;
    /// Un texto de la conversación como lo puede ver esa IA: sin secretos ni los nombres de lo que no recibe.
    fn para_ella(&self, proyecto: i64, ia: Ia, texto: &str) -> Result<String, ErrorContexto>;
    fn decisiones(&self, proyecto: i64) -> Result<Vec<Decision>, ErrorContexto>;
    fn guardar_decision(&self, proyecto: i64, texto: &str) -> Result<Decision, ErrorContexto>;
    /// La que dejó una comparación. Con una propuesta, la responde: las dos cosas o ninguna.
    fn guardar_leccion(
        &self,
        proyecto: i64,
        texto: &str,
        prueba: &Prueba,
        propuesta: Option<i64>,
    ) -> Result<Decision, ErrorContexto>;
    fn cambiar_decision(&self, id: i64, texto: &str) -> Result<Decision, ErrorContexto>;
    fn quitar_decision(&self, id: i64) -> Result<(), ErrorContexto>;
    /// La deja esperando el sí de la persona. Una con algo que parezca un secreto se rechaza entera.
    fn proponer_recuerdo(&self, proyecto: i64, hilo: i64, ia: Ia, texto: &str) -> Result<(), ErrorContexto>;
    /// Los que esperan respuesta, del más viejo al más nuevo.
    fn recuerdos(&self, proyecto: i64) -> Result<Vec<Recuerdo>, ErrorContexto>;
    /// Con un texto se guarda así, como lo dejó la persona. Sin él se descarta y no se vuelve a proponer.
    fn responder_recuerdo(&self, id: i64, guardar: Option<&str>) -> Result<Option<Decision>, ErrorContexto>;
    fn adjuntos(&self, proyecto: i64) -> Result<Vec<Adjunto>, ErrorContexto>;
    /// Mira un archivo o una carpeta sin agregarlo.
    fn revisar(&self, ruta: &Path) -> Candidato;
    /// Copia un archivo o vincula una carpeta. Con `tapar`, la copia va sin lo que parezca un secreto; sin él, si lo
    /// hay, falla con `Secretos`.
    fn adjuntar(&self, proyecto: i64, ruta: &Path, tapar: bool, apagadas: &[Ia]) -> Result<Adjunto, ErrorContexto>;
    fn adjuntar_enlace(&self, proyecto: i64, url: &str, apagadas: &[Ia]) -> Result<Adjunto, ErrorContexto>;
    fn cambiar_adjunto(&self, id: i64, fijado: bool, apagadas: &[Ia]) -> Result<Adjunto, ErrorContexto>;
    /// Lo saca del proyecto. El archivo de la persona no se toca.
    fn quitar_adjunto(&self, id: i64) -> Result<(), ErrorContexto>;
    /// Las carpetas de lo adjunto que esa IA puede leer.
    fn lecturas(&self, proyecto: i64, ia: Ia) -> Result<Vec<PathBuf>, ErrorContexto>;
    /// Lo que esa IA sabrá del proyecto al recibir un paquete ahora: decisiones y adjuntos. Solo sirve para comparar.
    fn conoce(&self, proyecto: i64, ia: Ia, ensaya: Option<&str>) -> Result<String, ErrorContexto>;
}
