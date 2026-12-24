//! Contrato de `comparaciones`, versión 0.2.0. El mismo trabajo dos veces, con dos IAs o con y sin una regla, y la persona elige sin saber cuál es
//! cuál.

use crate::git::{Cambios, Detalle};
use crate::hilos::ErrorHilos;
use crate::permisos::{Modo, Solicitud};
use crate::reparto::{Preferencia, Tarea};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct AComparar {
    pub titulo: String,
    pub objetivo: String,
    /// Uno de los del proyecto. `None`: el principal.
    pub repositorio: Option<PathBuf>,
    /// Dos distintas.
    pub ias: [Preferencia; 2],
    pub modo: Modo,
    pub tarea: Tarea,
    /// Con una regla, las dos partes las hace la primera IA y solo una la recibe.
    #[serde(default)]
    pub ensaya: Option<Ensayo>,
}

/// Una regla que se prueba antes de dejarla fija.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Ensayo {
    pub regla: String,
    /// El recuerdo del que salió, si la propuso una IA.
    pub propuesta: Option<i64>,
}

/// Sin resolver, nada de aquí dice qué IA hizo cuál.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Comparacion {
    pub id: i64,
    pub proyecto: i64,
    pub titulo: String,
    pub objetivo: String,
    /// Milisegundos Unix.
    pub creada: i64,
    /// Archivos del proyecto que ninguna recibió por no estar guardados en Git.
    pub sin_guardar: u32,
    /// Alguna trabaja o espera. Hasta que acaban las dos no se enseña nada de ninguna: el tiempo también delata.
    pub en_marcha: bool,
    /// Lo que piden mientras trabajan.
    pub piden: Vec<Solicitud>,
    /// Vacío mientras `en_marcha`. Primero la A.
    pub partes: Vec<Candidata>,
    /// `None`: falta elegir.
    pub eleccion: Option<Quedo>,
    pub ensaya: Option<Ensayo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Letra {
    A,
    B,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Candidata {
    pub letra: Letra,
    /// `None`: terminó. Una que no terminó se puede elegir, pero no cuenta para el aprendizaje.
    pub falla: Option<Falla>,
    /// Lo último que dijo, con los nombres de las IAs tapados mientras no se elija.
    pub resumen: String,
    /// `None`: no se pudieron comparar.
    pub cambios: Option<Cambios>,
    /// Solo al elegir.
    pub quien: Option<Preferencia>,
    /// Su hilo. Solo al elegir.
    pub hilo: Option<i64>,
    /// Si recibió la regla que se ensaya. Solo al elegir.
    pub con_regla: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Falla {
    SinCuota,
    /// La detuvo la persona o se cerró la app.
    Detenida,
    /// No se pudo abrir su hilo.
    SinAbrir,
    /// Con los nombres de las IAs tapados.
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Quedo {
    /// La otra va a la papelera.
    Una(Letra),
    /// Las dos van a la papelera.
    Ninguna,
    /// Quedan dos hilos.
    LasDos,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorComparaciones {
    NoExiste,
    /// Son la misma IA con el mismo modelo.
    Iguales,
    /// La regla está vacía, es muy larga o parece llevar una contraseña.
    ReglaInvalida,
    /// Todavía trabaja alguna.
    EnMarcha,
    YaElegida,
    /// Está apagado en Ajustes.
    Apagado,
    Hilo(ErrorHilos),
    Base(String),
}

pub trait Comparaciones: Send + Sync {
    /// Cuesta dos trabajos. Las letras se sortean aquí.
    fn comparar(&self, proyecto: i64, que: AComparar) -> Result<Comparacion, ErrorComparaciones>;
    /// Las que faltan por elegir, de la más vieja a la más nueva.
    fn abiertas(&self, proyecto: i64) -> Result<Vec<Comparacion>, ErrorComparaciones>;
    fn una(&self, id: i64) -> Result<Comparacion, ErrorComparaciones>;
    /// Las líneas de un archivo de `cambios`, por su lugar en la lista.
    fn detalle(&self, id: i64, letra: Letra, archivo: u32) -> Result<Detalle, ErrorComparaciones>;
    fn detener(&self, id: i64) -> Result<(), ErrorComparaciones>;
    /// Vuelve a intentar lo que no terminó.
    fn seguir(&self, id: i64) -> Result<(), ErrorComparaciones>;
    /// Dice quién era quién. Si una carpeta no se puede mover, no se elige nada.
    fn elegir(&self, id: i64, eleccion: Quedo) -> Result<Comparacion, ErrorComparaciones>;
}
