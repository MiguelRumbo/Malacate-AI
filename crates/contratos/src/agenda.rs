//! Contrato de `agenda`, versión 0.1.0. Trabajo que empieza solo, a la hora que eligió la persona.

use crate::hilos::ErrorHilos;
use crate::permisos::Modo;
use crate::pipelines::ErrorPipelines;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Programa {
    pub titulo: String,
    /// Lo que se le pide cada vez.
    pub objetivo: String,
    pub quien: Quien,
    /// Con el que empieza. Nunca `SinFreno`: no hay nadie delante.
    pub modo: Modo,
    /// Uno de los del proyecto. `None`: el principal.
    pub repositorio: Option<PathBuf>,
    pub cuando: Cuando,
    /// Minutos desde la medianoche, en la hora de este equipo.
    pub hora: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Quien {
    /// La IA que toque, en un hilo nuevo.
    Reparto,
    /// Ese agente, en un hilo nuevo.
    Agente(i64),
    Pipeline(i64),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Cuando {
    /// De domingo (0) a sábado (6), sin repetir.
    Dias(Vec<u8>),
    /// Una sola vez, escrito `2026-12-28`.
    Fecha(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Cita {
    pub id: i64,
    pub proyecto: i64,
    pub programa: Programa,
    /// Apagada no empieza. Una de una sola vez se apaga al pasar su hora.
    pub encendida: bool,
    /// La siguiente, en milisegundos Unix. `None`: apagada, o ya pasó.
    pub sigue: Option<i64>,
    /// Las últimas, de la más nueva a la más vieja.
    pub veces: Vec<Vez>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Vez {
    /// La hora a la que tocaba, en milisegundos Unix.
    pub cuando: i64,
    pub como: ComoFue,
    pub hilo: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ComoFue {
    /// Se está abriendo su hilo.
    Empezando,
    /// Cómo va lo dice el hilo.
    Empezo,
    /// Malacate no estaba abierta, o el equipo dormía.
    Cerrada,
    /// La agenda estaba apagada en Ajustes.
    Apagada,
    /// La vez anterior seguía trabajando o esperando a la persona.
    SigueOtra,
    /// La app se cerró al abrirlo. No se sabe si llegó a empezar.
    Cortada,
    Hilo(ErrorHilos),
    Pipeline(ErrorPipelines),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorAgenda {
    NoExiste,
    /// Está apagada en Ajustes.
    Apagada,
    /// Falta el título o lo que hay que hacer.
    TextoVacio,
    MuyLargo,
    ConSecreto,
    /// No hay días, o la fecha o la hora no existen.
    SinHora,
    /// Esa hora ya pasó.
    YaPaso,
    /// La vez anterior no ha terminado.
    YaVa,
    /// Nada empieza solo en Sin freno.
    SinFreno,
    Base(String),
}

pub trait Agenda: Send + Sync {
    /// De todos los proyectos, en orden de creación.
    fn todas(&self) -> Result<Vec<Cita>, ErrorAgenda>;
    fn crear(&self, proyecto: i64, programa: &Programa) -> Result<Cita, ErrorAgenda>;
    /// Lo que ya empezó sigue como estaba.
    fn cambiar(&self, id: i64, programa: &Programa) -> Result<Cita, ErrorAgenda>;
    fn encender(&self, id: i64, encendida: bool) -> Result<Cita, ErrorAgenda>;
    fn quitar(&self, id: i64) -> Result<(), ErrorAgenda>;
    /// La empieza ahora, sin mover su siguiente hora.
    fn empezar(&self, id: i64) -> Result<Cita, ErrorAgenda>;
    /// Ya no empieza nada más.
    fn cerrar(&self);
}
