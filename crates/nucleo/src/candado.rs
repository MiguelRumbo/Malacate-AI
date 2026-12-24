use crate::{abrir_privado, crear_carpeta};
use std::fmt;
use std::fs::{File, TryLockError};
use std::io;
use std::path::Path;

/// Mientras viva, ninguna otra app usa la carpeta.
#[derive(Debug)]
pub struct Candado {
    _archivo: File,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ErrorCandado {
    YaAbierta,
    Archivo(String),
}

impl fmt::Display for ErrorCandado {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::YaAbierta => write!(f, "la app ya está abierta"),
            Self::Archivo(causa) => write!(f, "no se pudo comprobar si la app ya está abierta: {causa}"),
        }
    }
}

impl std::error::Error for ErrorCandado {}

pub fn candado(carpeta: &Path) -> Result<Candado, ErrorCandado> {
    let fallo = |e: io::Error| ErrorCandado::Archivo(e.to_string());
    crear_carpeta(carpeta).map_err(fallo)?;
    let archivo = abrir_privado(&carpeta.join("candado")).map_err(fallo)?;
    match archivo.try_lock() {
        Ok(()) => Ok(Candado { _archivo: archivo }),
        Err(TryLockError::WouldBlock) => Err(ErrorCandado::YaAbierta),
        Err(TryLockError::Error(e)) => Err(fallo(e)),
    }
}
