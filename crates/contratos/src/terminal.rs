//! Contrato de `terminal`, versión 0.2.0. Una consola de la persona en la carpeta de un hilo. Las IAs no la ven.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// En letras.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Tamano {
    pub columnas: u16,
    pub filas: u16,
}

/// Lo que salió después de lo ya leído, con los códigos que mueven el cursor y dan color.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Tramo {
    pub texto: String,
    /// Desde dónde seguir leyendo.
    pub hasta: i64,
    /// El programa acabó y ya se leyó todo.
    pub fin: bool,
}

/// Un programa que se corre en la terminal de un hilo, a la vista. Lo arma la app, nunca la pantalla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Orden {
    pub programa: PathBuf,
    pub argumentos: Vec<String>,
    pub carpeta: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorTerminal {
    /// Está apagada en Ajustes.
    Apagada,
    /// No se abrió, y por qué.
    NoAbrio(String),
    /// Ese hilo no tiene ninguna abierta.
    NoExiste,
    /// Se pegó demasiado de una vez.
    MuyLargo,
    /// Hay algo corriendo en ella.
    Ocupada,
}

pub trait Terminales: Send + Sync {
    /// La de ese hilo, en su carpeta. Si ya hay una trabajando se queda esa.
    fn abrir(&self, hilo: i64, tamano: Tamano) -> Result<(), ErrorTerminal>;
    /// En lugar de la consola, ese programa. Al acabar queda lo que escribió.
    fn correr(&self, hilo: i64, tamano: Tamano, orden: Orden) -> Result<(), ErrorTerminal>;
    /// Tiene una consola o un programa corriendo.
    fn ocupada(&self, hilo: i64) -> bool;
    /// Lo que siga a `desde`; 0 es lo más viejo que se guarda. Si no hay nada nuevo, espera unos segundos.
    fn leer(&self, hilo: i64, desde: i64) -> Result<Tramo, ErrorTerminal>;
    fn escribir(&self, hilo: i64, texto: &str) -> Result<(), ErrorTerminal>;
    fn ajustar(&self, hilo: i64, tamano: Tamano) -> Result<(), ErrorTerminal>;
    /// Cierra lo que esté corriendo en ella.
    fn cerrar(&self, hilo: i64);
    fn cerrar_todas(&self);
}
