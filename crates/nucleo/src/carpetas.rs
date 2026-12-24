//! Qué carpetas de la persona pueden abrirse a una IA.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// La ruta real de `carpeta`, si puede ser un proyecto o vincularse a uno. `casa`, ya resuelta, es la carpeta
/// personal. El error se le muestra a la persona.
pub fn carpeta_de_trabajo(carpeta: &Path, casa: &Path) -> Result<PathBuf, String> {
    let real = fs::canonicalize(carpeta).map_err(|e| match e.kind() {
        ErrorKind::NotFound => "Esa carpeta no existe.".into(),
        _ => format!("No pude abrir esa carpeta: {e}"),
    })?;
    if !real.is_dir() {
        return Err("Eso es un archivo. Elige una carpeta.".into());
    }
    if real.parent().is_none() {
        return Err("Esa es la raíz del disco. Elige la carpeta de un proyecto.".into());
    }
    if real == casa {
        return Err("Esa es tu carpeta personal. Elige una carpeta que esté dentro.".into());
    }
    if casa.starts_with(&real) {
        return Err("Esa carpeta contiene tu carpeta personal. Elige la carpeta de un proyecto.".into());
    }
    // ~/.ssh, ~/.config, ~/.local… guardan llaves, sesiones y ajustes de otros programas.
    let oculta = real.strip_prefix(casa).ok().and_then(|r| r.components().next());
    if oculta.is_some_and(|c| c.as_os_str().as_encoded_bytes().starts_with(b".")) {
        return Err("Esa carpeta guarda ajustes o llaves de tus programas. Elige la carpeta de un proyecto.".into());
    }
    if real.to_str().is_none() {
        return Err("El nombre de esa carpeta tiene caracteres que no puedo guardar. Cámbiale el nombre.".into());
    }
    Ok(real)
}
