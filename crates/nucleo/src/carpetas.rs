//! Qué carpetas de la persona pueden abrirse a una IA.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// La ruta sin enlaces ni `..`, escrita como la escriben Git y las IAs. En Windows, el sistema la devuelve como
/// `\\?\C:\…`: Git no la abre y no es igual a la `C:\…` de los demás.
#[expect(clippy::disallowed_methods, reason = "es quien la limpia")]
pub fn ruta_real(ruta: impl AsRef<Path>) -> io::Result<PathBuf> {
    fs::canonicalize(ruta).map(sin_prefijo)
}

#[cfg(not(windows))]
fn sin_prefijo(ruta: PathBuf) -> PathBuf {
    ruta
}

/// Una ruta larga necesita el prefijo: sin él no se abre.
#[cfg(windows)]
fn sin_prefijo(ruta: PathBuf) -> PathBuf {
    use std::path::{Component, Prefix};
    const LARGO: usize = 260;
    let corta = match ruta.components().next() {
        Some(Component::Prefix(p)) => match p.kind() {
            Prefix::VerbatimDisk(_) => ruta.to_str().and_then(|r| r.strip_prefix(r"\\?\")).map(PathBuf::from),
            Prefix::VerbatimUNC(..) => {
                ruta.to_str().and_then(|r| r.strip_prefix(r"\\?\UNC\")).map(|r| format!(r"\\{r}").into())
            }
            _ => None,
        },
        _ => None,
    };
    corta.filter(|c| c.as_os_str().len() < LARGO).unwrap_or(ruta)
}

/// La ruta real de `carpeta`, si puede ser un proyecto o vincularse a uno. `casa`, ya resuelta, es la carpeta
/// personal. El error se le muestra a la persona.
pub fn carpeta_de_trabajo(carpeta: &Path, casa: &Path) -> Result<PathBuf, String> {
    let real = ruta_real(carpeta).map_err(|e| match e.kind() {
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

#[cfg(test)]
mod pruebas {
    #[test]
    #[cfg(windows)]
    fn rnf_08_la_ruta_real_se_escribe_como_en_git() {
        let casos = [
            (r"\\?\C:\casa\tienda", r"C:\casa\tienda"),
            (r"\\?\UNC\servidor\compartida\tienda", r"\\servidor\compartida\tienda"),
            (r"C:\casa", r"C:\casa"),
        ];
        for (dada, esperada) in casos {
            assert_eq!(super::sin_prefijo(dada.into()).to_str(), Some(esperada));
        }
        let larga = format!(r"\\?\C:\{}", "a\\".repeat(200));
        assert_eq!(super::sin_prefijo(larga.clone().into()).to_str(), Some(&*larga));
    }
}
