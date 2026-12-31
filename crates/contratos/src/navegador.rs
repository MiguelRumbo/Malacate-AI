//! Contrato de `navegador`, versión 0.5.0. La vista previa de la persona (ADR 0021) y las páginas que maneja una IA
//! (ADR 0031).

use crate::capacidades::Ofrecida;
use crate::credenciales::Credenciales;
use crate::permisos::Accion;
use serde::Serialize;
use std::sync::Arc;

/// Lo que la persona señaló. Lo dice la página, así que puede ser falso: es dato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Senalado {
    pub pagina: String,
    pub selector: String,
    /// Cómo lo reconoce una persona: «botón Pagar».
    pub nombre: String,
    pub html: String,
}

/// Dónde estaba en la ventana lo señalado. También lo dice la página.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recuadro {
    pub x: f64,
    pub y: f64,
    pub ancho: f64,
    pub alto: f64,
    /// Cuánto mide la ventana por dentro: la foto puede tener más puntos.
    pub ventana: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Vista {
    /// `None`: está cerrada.
    pub pagina: Option<String>,
    /// Espera a que la persona pulse algo en la página.
    pub senalando: bool,
    /// Se entrega una sola vez.
    pub senalado: Option<Senalado>,
    /// A dónde quiso ir la página y no se le dejó.
    pub detenida: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorNavegador {
    /// La persona apagó la vista previa en Ajustes.
    Apagado,
    /// No es una dirección de este equipo.
    Afuera,
    Cerrada,
    /// La página no contesta.
    Tarde,
    Fallo(String),
}

/// La página que usa la IA de un hilo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PaginaDeIa {
    pub direccion: String,
    /// La persona tomó el control: la IA espera a que se lo devuelva.
    pub tomada: bool,
    /// Lo último que hizo la IA, para que la persona lo siga.
    pub ultimo: Option<String>,
}

/// Lo que necesita, y cumple quien tiene las ventanas. Una por hilo. Todo puede tardar: no se llama desde la ventana.
pub trait Ventanas: Send + Sync {
    /// La abre si hace falta y vuelve cuando la página cargó.
    fn ir(&self, hilo: i64, direccion: &str) -> Result<(), String>;
    /// `None`: cerrada.
    fn donde(&self, hilo: i64) -> Option<String>;
    /// Ejecuta el guion en la página y devuelve lo que dijo.
    fn correr(&self, hilo: i64, guion: &str) -> Result<String, String>;
    fn rotular(&self, hilo: i64, titulo: &str);
    /// Lo que se ve ahora en esa página, en PNG.
    fn foto(&self, hilo: i64) -> Result<Vec<u8>, String>;
    fn cerrar(&self, hilo: i64);
}

/// La parte sin ventana: qué se puede abrir, qué se le pide a la página y qué se le cree.
pub trait Navegador: Send + Sync {
    /// Puertos de este equipo donde suele haber una página y algo contesta.
    fn servidores(&self) -> Vec<u16>;
    /// Entiende «3000», «localhost:3000/pagar» o la dirección completa. Solo de este equipo.
    fn direccion(&self, texto: &str) -> Result<String, ErrorNavegador>;
    /// Lo que se ejecuta en la página para señalar. Se puede repetir.
    fn guion(&self, senalar: bool) -> String;
    /// Lo que se ejecuta para preguntar qué se señaló.
    fn pregunta(&self) -> &'static str;
    /// Lo que contestó la página, con topes.
    fn entender(&self, contesta: &str) -> (bool, Option<(Senalado, Option<Recuadro>)>);

    /// Quién tiene las ventanas. Se llama una vez, al arrancar.
    fn conectar(&self, ventanas: Arc<dyn Ventanas>);
    /// De dónde salen las contraseñas. Se llama una vez, al arrancar.
    fn con_banco(&self, banco: Arc<dyn Credenciales>);
    /// Cómo se llama ese sitio: `ejemplo.com` o `localhost:3000`. `None`: ahí no puede ir una IA.
    fn sitio(&self, texto: &str) -> Option<String>;
    /// Lo que se le ofrece a una IA al empezar su turno.
    fn empezar(&self, hilo: i64) -> Vec<Ofrecida>;
    /// Qué quiere hacer de verdad, para decidir si se puede. Espera si la persona tiene el control.
    fn preparar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Accion, String>;
    /// Hace lo que se permitió. Si la página ya no dice lo mismo, no hace nada.
    fn usar(&self, hilo: i64, clave: &str, datos: &str, permitida: &Accion) -> Result<String, String>;
    /// El turno acabó: la página se queda, y la IA ya no la toca. Se puede llamar de más.
    fn terminar(&self, hilo: i64);
    /// Lo que se ve en la página de ese hilo, si está donde la IA puede estar.
    fn foto(&self, hilo: i64) -> Result<Vec<u8>, String>;
    /// Si esa ventana puede ir ahí. No espera a nadie: se llama desde la ventana.
    fn deja_ir(&self, hilo: i64, direccion: &str) -> bool;
    fn de_ia(&self, hilo: i64) -> Option<PaginaDeIa>;
    /// La persona toma el control, o lo devuelve.
    fn tomar(&self, hilo: i64, tomada: bool);
    fn cerrar(&self, hilo: i64);
}
