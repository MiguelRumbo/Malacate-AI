//! Contrato de `pipelines`, versión 0.2.0. Una forma de trabajar guardada: pasos en orden, con paradas.

use crate::git::Cambios;
use crate::hilos::ErrorHilos;
use crate::motores::Ia;
use crate::permisos::Modo;
use crate::reparto::Tarea;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// El primero siempre es de una IA; `Publicar`, si está, es el último.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PasoDePipeline"))]
pub enum Paso {
    Ia {
        titulo: String,
        instrucciones: String,
        /// Con ella decide el reparto. `Revisar` da un veredicto: si pide corregir, vuelve al que construyó.
        tarea: Tarea,
        solo_lectura: bool,
        /// Siempre esta. `None`: la que toque.
        ia: Option<Ia>,
    },
    /// Se detiene hasta que la persona dé su visto bueno.
    Aprobar,
    /// Corre en la carpeta del hilo. Lo escribió la persona y se detiene si no acaba bien.
    Comprobar { orden: String },
    /// Nunca publica por su cuenta: la persona lo hace, o termina sin publicar.
    Publicar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Receta {
    /// Único en el proyecto, sin distinguir mayúsculas.
    pub nombre: String,
    pub detalle: String,
    pub pasos: Vec<Paso>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Pipeline {
    pub id: i64,
    pub proyecto: i64,
    pub receta: Receta,
    /// Lo más que hacen las IAs antes de la primera parada: cuántos mensajes, con las vueltas de una revisión.
    pub sin_parar: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "EncargoDePipeline"))]
pub struct Encargo {
    pub titulo: String,
    pub objetivo: String,
    /// Uno de los del proyecto. `None`: el principal.
    pub repositorio: Option<PathBuf>,
    /// El de los pasos que pueden cambiar archivos. Los demás van en `Plan`.
    pub modo: Modo,
}

/// Una vez que se usó un pipeline. Lleva sus propios pasos: cambiar el pipeline no la cambia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Corrida {
    pub id: i64,
    pub proyecto: i64,
    /// Cómo se llamaba el pipeline.
    pub pipeline: String,
    pub titulo: String,
    pub objetivo: String,
    pub pasos: Vec<Paso>,
    /// El paso en que va, desde 0. Igual a cuántos hay: acabó.
    pub va: u32,
    pub estado: EstadoCorrida,
    /// `None`: no se llegó a abrir.
    pub hilo: Option<i64>,
    /// En orden. Un paso puede salir varias veces.
    pub hechos: Vec<Hecho>,
    /// Archivos del proyecto que no viajaron por no estar guardados en Git.
    pub sin_guardar: u32,
    /// Milisegundos Unix.
    pub creada: i64,
    pub movida: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PasoHecho"))]
pub struct Hecho {
    pub paso: u32,
    pub ia: Option<Ia>,
    pub como: Como,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ComoAcabo"))]
pub enum Como {
    Bien,
    /// Pidió corregir y se volvió atrás.
    Corregir,
    /// La persona siguió sin él.
    Saltado,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum EstadoCorrida {
    /// Trabaja el hilo o el comando. Cómo va el hilo lo dice él.
    EnMarcha,
    /// Falta la persona.
    Espera(Parada),
    Detenida(Causa),
    Terminada,
    /// La persona no quiso seguir. Su hilo queda como estaba.
    Dejada,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Parada {
    pub que: Falta,
    /// Lo que la persona está viendo. Aprobar otra cosa se rechaza.
    pub huella: String,
    /// Lo último que dijo la IA.
    pub resumen: String,
    /// `None`: no se pudieron comparar.
    pub cambios: Option<Cambios>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "FaltaEnCorrida"))]
pub enum Falta {
    VistoBueno,
    Publicar,
    /// La revisión sigue pidiendo cambios después de dos vueltas.
    MuchasVueltas,
    /// La revisión no dijo si está bien.
    SinVeredicto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CausaDeCorrida"))]
pub enum Causa {
    /// Se detuvo el hilo: él dice por qué.
    Hilo,
    /// El comando no acabó bien. Con lo último que escribió, sin secretos.
    Comando { salida: String },
    /// El comando no acabó en 15 minutos.
    Tarde,
    /// La app se cerró a mitad de un comando, o lo detuvo la persona.
    Cortado,
    /// No se pudo enviar el paso.
    SinEnviar(ErrorHilos),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorPipelines {
    NoExiste,
    /// Está apagado en Ajustes.
    Apagado,
    NombreVacio,
    TextoVacio,
    MuyLargo,
    YaEsta,
    ConSecreto,
    /// Hace falta entre 1 y 12, y el primero es de una IA.
    Pasos,
    /// Publicar va al final, y una revisión necesita que antes alguien construya.
    Orden,
    /// Ya no es lo que se estaba viendo.
    Cambio,
    /// En este momento eso no se puede.
    NoToca,
    Hilo(ErrorHilos),
    Base(String),
}

pub trait Pipelines: Send + Sync {
    /// En orden de creación. Un proyecto que nunca los tuvo empieza con los de fábrica.
    fn todos(&self, proyecto: i64) -> Result<Vec<Pipeline>, ErrorPipelines>;
    fn crear(&self, proyecto: i64, receta: &Receta) -> Result<Pipeline, ErrorPipelines>;
    /// Las corridas que ya empezaron siguen con los pasos que tenían.
    fn cambiar(&self, id: i64, receta: &Receta) -> Result<Pipeline, ErrorPipelines>;
    fn quitar(&self, id: i64) -> Result<(), ErrorPipelines>;
    /// Abre su hilo y empieza.
    fn iniciar(&self, id: i64, encargo: Encargo) -> Result<Corrida, ErrorPipelines>;
    /// Las que siguen, y las últimas que acabaron. De la más nueva a la más vieja.
    fn corridas(&self, proyecto: i64) -> Result<Vec<Corrida>, ErrorPipelines>;
    fn corrida(&self, id: i64) -> Result<Corrida, ErrorPipelines>;
    /// Sigue con el paso que viene. Solo si `huella` es la de lo que hay ahora.
    fn aprobar(&self, id: i64, huella: &str) -> Result<Corrida, ErrorPipelines>;
    /// Vuelve a la última IA que no solo revisaba, con lo que hay que corregir.
    fn corregir(&self, id: i64, nota: &str) -> Result<Corrida, ErrorPipelines>;
    /// Vuelve a intentar un paso detenido.
    fn repetir(&self, id: i64) -> Result<Corrida, ErrorPipelines>;
    /// Sigue sin el paso en que se detuvo o espera.
    fn saltar(&self, id: i64) -> Result<Corrida, ErrorPipelines>;
    fn detener(&self, id: i64) -> Result<(), ErrorPipelines>;
    /// No sigue más. No borra nada.
    fn dejar(&self, id: i64) -> Result<Corrida, ErrorPipelines>;
    /// Corta los comandos en marcha.
    fn cerrar(&self);
}
