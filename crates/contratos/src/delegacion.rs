//! Contrato de `delegacion`, versión 0.3.0. Ver el ADR 0016.

use crate::hilos::{Hilo, Parte};
use crate::motores::{Ia, ServidorAyudantes};
use crate::reparto::Tarea;
use std::sync::Weak;

/// Qué herramientas recibe la IA de un hilo. Un ayudante no recibe ninguna.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alcance {
    /// `delegar`, `estado`, `resultado` y `proponer_recuerdo`.
    Delegar,
    /// Además `proponer_hilos`: solo el chat principal.
    DelegarYProponer,
}

/// Lo que ofrece a `hilos`.
pub trait Delegacion: Send + Sync {
    /// Crea la llave de este turno; la anterior del hilo deja de servir. `None`: apagado, o no se pudo; el turno sigue
    /// sin herramientas.
    fn abrir(&self, hilo: i64, alcance: Alcance) -> Option<ServidorAyudantes>;
    /// La llave deja de servir y su archivo se borra. Se puede llamar de más.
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
    /// La guarda para que la persona decida. No abre nada.
    fn proponer(&self, hilo: i64, partes: Vec<Parte>) -> Result<(), ErrorDelegar>;
    /// Deja una decisión para que la persona diga si toda IA del proyecto debe saberla.
    fn recordar(&self, hilo: i64, texto: &str) -> Result<(), ErrorDelegar>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encargo {
    pub tarea: Tarea,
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
    /// Un ayudante no delega, ni propone quien no es el chat principal.
    SinPermiso,
    NoExiste,
    AunTrabaja,
    /// Se detuvo sin terminar.
    Detenido(String),
    Invalido(String),
    Fallo(String),
}
