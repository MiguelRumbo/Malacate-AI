//! Las imágenes que la persona manda con un mensaje.

use crate::Interno;
use contratos::hilos::ErrorHilos;
use nucleo::{ahora, crear_carpeta};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

const TOPE: usize = 5 * 1024 * 1024;
pub(crate) const VARIAS: usize = 6;
/// La que se puso y no se mandó.
const ESPERA: i64 = 24 * 60 * 60 * 1000;

pub(crate) fn no(motivo: impl Into<String>) -> ErrorHilos {
    ErrorHilos::ImagenInvalida(motivo.into())
}

/// Por lo que contiene, no por su nombre.
fn formato(datos: &[u8]) -> Option<&'static str> {
    match datos {
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n', ..] => Some("png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("jpg"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        _ => None,
    }
}

impl Interno {
    fn lugar_de(&self, id: i64, formato: &str) -> PathBuf {
        self.servicios.imagenes.join(format!("{id}.{formato}"))
    }

    pub fn guardar_imagen(&self, proyecto: i64, datos: &[u8]) -> Result<i64, ErrorHilos> {
        self.proyecto(proyecto)?;
        if datos.len() > TOPE {
            return Err(no("Pesa más de 5 MB."));
        }
        let formato = formato(datos).ok_or_else(|| no("Solo sirven imágenes PNG, JPEG y WebP."))?;
        let id = self.repo.nueva_imagen(proyecto, formato, ahora())?;
        let guardar = || {
            crear_carpeta(&self.servicios.imagenes)?;
            let mut archivo = fs::File::create(self.lugar_de(id, formato))?;
            archivo.write_all(datos)?;
            archivo.sync_all()
        };
        guardar().map_err(|e| {
            let _ = self.repo.olvidar_imagen(id);
            no(format!("No pude guardarla: {e}."))
        })?;
        Ok(id)
    }

    pub fn ruta_de_imagen(&self, id: i64) -> Result<PathBuf, ErrorHilos> {
        let ruta = self.repo.imagen(id)?.map(|formato| self.lugar_de(id, &formato));
        ruta.filter(|r| r.is_file()).ok_or_else(|| no("Esa imagen ya no está."))
    }

    /// Lo que nadie mandó o se quitó de la cola. Si algo falla, queda para la próxima vez.
    pub fn limpiar_imagenes(&self) {
        for (id, formato) in self.repo.imagenes_sin_uso(ahora() - ESPERA).unwrap_or_default() {
            let borrado = fs::remove_file(self.lugar_de(id, &formato));
            if borrado.is_ok() || borrado.is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
                let _ = self.repo.olvidar_imagen(id);
            }
        }
    }
}
