//! Contrato de `navegador`, versión 0.1.0. La vista previa de una página que corre en este equipo.

use serde::Serialize;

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
    fn entender(&self, contesta: &str) -> (bool, Option<Senalado>);
}
