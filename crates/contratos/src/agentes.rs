//! Contrato de `agentes`, versión 0.2.0. Un oficio con sus instrucciones, que hace la IA que toque.

use crate::motores::Ia;
use crate::permisos::Modo;
use crate::reparto::Tarea;
use serde::{Deserialize, Serialize};

/// La forma con cara que lo identifica. Su color es el de la IA que trabaja, y su cara, cómo va. Los otros nombres son de
/// las figuras de antes, para abrir lo ya guardado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Figura {
    #[serde(alias = "venado")]
    Estrella,
    #[serde(alias = "arana")]
    Cuadrado,
    #[serde(alias = "tecolote")]
    Circulo,
    #[serde(alias = "mariposa")]
    Gota,
    #[serde(alias = "conejo")]
    Hoja,
    #[serde(alias = "murcielago")]
    Rombo,
    #[serde(alias = "jaguar")]
    Hexagono,
    #[serde(alias = "rana")]
    Triangulo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Ficha {
    /// Único en el proyecto, sin distinguir mayúsculas: por él lo piden las IAs.
    pub nombre: String,
    pub figura: Figura,
    /// Lo escribe la persona. Va al empezar cada conversación suya, sea con la IA que sea.
    pub instrucciones: String,
    /// Con ella decide el reparto quién lo hace.
    pub tarea: Tarea,
    /// Con lo más que empieza, y nunca más que quien lo pide. En su hilo, la persona puede darle otro.
    pub modo: Modo,
    /// Siempre esta, mientras el proyecto la permita. `None`: la que toque.
    pub ia: Option<Ia>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Agente {
    pub id: i64,
    pub proyecto: i64,
    pub ficha: Ficha,
    /// Apagado, ninguna IA lo ve ni lo puede pedir.
    pub encendido: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorAgentes {
    NoExiste,
    NombreVacio,
    /// Falta decirle qué hacer.
    TextoVacio,
    MuyLargo,
    /// Otro del proyecto se llama igual.
    YaEsta,
    /// Las instrucciones parecen llevar una contraseña o una llave.
    ConSecreto,
    Base(String),
}

pub trait Agentes: Send + Sync {
    /// En orden de creación. Un proyecto que nunca los tuvo empieza con los de fábrica.
    fn todos(&self, proyecto: i64) -> Result<Vec<Agente>, ErrorAgentes>;
    fn uno(&self, id: i64) -> Result<Agente, ErrorAgentes>;
    fn crear(&self, proyecto: i64, ficha: &Ficha) -> Result<Agente, ErrorAgentes>;
    fn cambiar(&self, id: i64, ficha: &Ficha) -> Result<Agente, ErrorAgentes>;
    fn encender(&self, id: i64, encendido: bool) -> Result<Agente, ErrorAgentes>;
    /// Los hilos que abrió siguen, sin sus instrucciones.
    fn quitar(&self, id: i64) -> Result<(), ErrorAgentes>;
}
