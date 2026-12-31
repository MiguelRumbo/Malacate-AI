//! Contrato de `delegacion`, versión 0.10.0. Ver los ADR 0016, 0027, 0039, 0045, 0049, 0051, 0059, 0060 y 0069.

use crate::balanceador::Nivel;
use crate::capacidades::Ofrecida;
use crate::git::Cambio;
use crate::hilos::{Apertura, Encadenado, Hilo, Parte};
use crate::motores::{Filtro, Ia, ServidorAyudantes};
use crate::reparto::Tarea;
use std::sync::Weak;
use std::time::Duration;

/// Lo que tarda como mucho una herramienta, con la persona pensándolo. Claude deja de esperar a los 30 minutos.
pub const ESPERA_MAXIMA: Duration = Duration::from_secs(28 * 60);

/// Qué herramientas propias de Malacate recibe la IA de un hilo. Las de los conectores van aparte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alcance {
    /// Solo `leer_conversacion`. Los demás también la tienen, menos `Nada`.
    Leer,
    /// `delegar`, `estado`, `resultado` y `proponer_recuerdo`.
    Delegar,
    /// Además abrir, ver y dirigir hilos: solo el chat principal.
    Dirigir,
    /// Ninguna: solo los conectores, si los hay.
    Nada,
}

/// Lo que ofrece a `hilos`.
pub trait Delegacion: Send + Sync {
    /// Crea la llave de este turno; la anterior del hilo deja de servir. `None`: apagado, o no se pudo; el turno sigue
    /// sin herramientas.
    fn abrir(&self, hilo: i64, alcance: Alcance) -> Option<ServidorAyudantes>;
    /// Con qué consulta la CLI de este turno antes de cada acción. `None`: no se pudo.
    fn filtro(&self, hilo: i64) -> Option<Filtro>;
    /// Las llaves dejan de servir y sus archivos se borran. Se puede llamar de más.
    fn cerrar(&self, hilo: i64);
    /// A quién le pide las cosas. Se llama una vez, al arrancar. Es débil: `hilos` ya guarda a este módulo.
    fn conectar(&self, ayudantes: Weak<dyn Ayudantes>);
}

/// Lo que necesita, y cumple `hilos`. `padre` sale de la llave, nunca de lo que diga la IA.
pub trait Ayudantes: Send + Sync {
    /// Guarda el ayudante y contesta sin esperar a que trabaje.
    fn delegar(&self, padre: i64, encargo: Encargo) -> Result<Delegado, ErrorDelegar>;
    /// Solo ve a los ayudantes de `padre`.
    fn estado(&self, padre: i64, ayudante: i64) -> Result<Hilo, ErrorDelegar>;
    /// Lo último que respondió, cuando ya no trabaja.
    fn resultado(&self, padre: i64, ayudante: i64) -> Result<Resumen, ErrorDelegar>;
    /// Los textos de las reglas que no eligen a nadie, para que la IA los tenga en cuenta.
    fn consejos(&self, padre: i64) -> Vec<String>;
    /// Los que puede pedir la IA de ese hilo: su nombre y qué hacen.
    fn agentes(&self, padre: i64) -> Vec<(String, String)>;
    /// Los abre, o deja la propuesta para que la persona decida (`None`), según las reglas del proyecto.
    fn abrir_hilos(&self, hilo: i64, partes: Vec<Parte>) -> Result<Option<Apertura>, ErrorDelegar>;
    /// Los del proyecto que no se han archivado ni borrado, con lo último que respondió cada uno.
    fn ver_hilos(&self, hilo: i64) -> Result<Vista, ErrorDelegar>;
    /// Lo que cambió uno desde que nació, sin enseñar credenciales. Con `archivo`, solo ese.
    fn ver_cambios(&self, hilo: i64, cual: i64, archivo: Option<&str>) -> Result<Revision, ErrorDelegar>;
    /// Le deja un mensaje a otro hilo del proyecto.
    fn escribir_a_hilo(&self, hilo: i64, a: i64, texto: &str) -> Result<(), ErrorDelegar>;
    /// Detiene uno que abrió el chat principal, sin esperar a que cierre.
    fn detener_hilo(&self, hilo: i64, cual: i64) -> Result<(), ErrorDelegar>;
    /// Un pedazo de su propia conversación, o de la de otro hilo si es el chat principal. Sin secretos ni lo que esa IA
    /// no debe ver.
    fn leer_conversacion(&self, hilo: i64, de: Option<i64>, que: Pedazo) -> Result<Leido, ErrorDelegar>;
    /// Las de los conectores que esa IA tiene en este turno.
    fn ofrecidas(&self, hilo: i64) -> Vec<Ofrecida>;
    /// Pregunta a la persona si hace falta y la usa: puede tardar hasta `ESPERA_MAXIMA`.
    fn usar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Dicho, String>;
    /// Si procede lo que la CLI va a hacer, dicho como ella lo dice. El error es el motivo. Puede esperar a la persona.
    fn filtrar(&self, hilo: i64, dicho: &str) -> Result<(), String>;
    /// Deja una decisión para que la persona diga si toda IA del proyecto debe saberla.
    fn recordar(&self, hilo: i64, texto: &str) -> Result<(), ErrorDelegar>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pedazo {
    /// Los últimos turnos, o los anteriores a ese.
    Antes(Option<i64>),
    /// Uno solo, con lo que respondió cada acción.
    Turno(i64),
    /// Dónde se dijo eso.
    Buscar(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leido {
    /// Por turnos, del más viejo al más nuevo. Vacío: no hay nada.
    pub texto: String,
    /// Hay turnos anteriores: se piden con `Pedazo::Antes` y este número.
    pub antes: Option<i64>,
}

/// Lo que contesta una herramienta.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dicho {
    pub texto: String,
    pub imagenes: Vec<ImagenDicha>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagenDicha {
    /// `image/png`, `image/jpeg` o `image/webp`.
    pub tipo: String,
    /// En base64.
    pub datos: String,
}

impl From<String> for Dicho {
    fn from(texto: String) -> Self {
        Self { texto, imagenes: Vec::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encargo {
    pub tarea: Tarea,
    /// Cuánto pide, según el peso que le puso quien la encarga.
    pub nivel: Option<Nivel>,
    /// Un nombre corto para que la persona lo reconozca.
    pub titulo: String,
    pub objetivo: String,
    /// Por su nombre. Entonces valen su tarea, su IA y sus instrucciones.
    pub agente: Option<String>,
    /// No va a cambiar archivos: trabaja en Plan y ve la carpeta del padre como está.
    pub solo_lectura: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delegado {
    pub hilo: Hilo,
    /// `None`: todavía ninguna tiene cuota.
    pub ia: Option<Ia>,
    pub modelo: Option<String>,
    pub por_que: String,
    /// Archivos del padre que no viajaron por no estar guardados en Git.
    pub sin_guardar: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Vista {
    pub hilos: Vec<Visto>,
    /// Los que todavía no se abren porque esperan a otros.
    pub esperan: Vec<Encadenado>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visto {
    pub hilo: Hilo,
    pub rama: Option<String>,
    /// Recortado. Vacío: no ha respondido nada.
    pub resumen: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub hilo: Hilo,
    /// Los que cambió, aunque en `archivos` haya menos.
    pub total: u32,
    pub archivos: Vec<Revisado>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revisado {
    pub cambio: Cambio,
    /// Tiene algo que no está en un commit.
    pub sin_guardar: bool,
    pub muestra: Muestra,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Muestra {
    /// Uno nuevo, tal cual. En los demás cada línea lleva antes `+| `, `-| ` o ` | `.
    Texto { texto: String, cortado: bool },
    /// No cupo: se pide aparte.
    NoCupo,
    /// Por qué no se enseña.
    Omitido(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resumen {
    pub texto: String,
    pub archivos: Vec<String>,
    pub rama: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDelegar {
    /// Ya hay tres trabajando.
    TopeAlcanzado,
    /// Un ayudante no delega, ni abre hilos quien no es el chat principal.
    SinPermiso,
    NoExiste,
    AunTrabaja,
    /// Se detuvo sin terminar.
    Detenido(String),
    Invalido(String),
    Fallo(String),
}
