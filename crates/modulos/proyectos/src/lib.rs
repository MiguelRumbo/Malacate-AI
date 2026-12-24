//! Qué carpetas son proyectos y qué reglas tiene cada uno.

mod repositorio;

use contratos::avisos::Aviso;
use contratos::motores::Ia;
use contratos::permisos::Modo;
use contratos::proyectos::{ErrorProyectos, Proyecto, Proyectos, Reglas, Relevo};
use nucleo::{Avisos, Base, ErrorBase};
use std::fs;
use std::path::{Path, PathBuf};

pub struct ModuloProyectos {
    base: Base,
    avisos: Avisos,
    casa: PathBuf,
}

impl ModuloProyectos {
    /// `casa` es la carpeta personal: ni ella ni una que la contenga puede ser proyecto.
    pub fn abrir(base: Base, avisos: Avisos, casa: &Path) -> Result<Self, ErrorProyectos> {
        let casa = fs::canonicalize(casa).map_err(|e| invalida(format!("No pude revisar tu carpeta personal: {e}")))?;
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self { base, avisos, casa })
    }

    fn carpeta_valida(&self, carpeta: &Path) -> Result<String, ErrorProyectos> {
        let real = fs::canonicalize(carpeta).map_err(|e| {
            invalida(match e.kind() {
                std::io::ErrorKind::NotFound => "Esa carpeta no existe.".into(),
                _ => format!("No pude abrir esa carpeta: {e}"),
            })
        })?;
        if !real.is_dir() {
            return Err(invalida("Eso es un archivo. Elige una carpeta."));
        }
        if real.parent().is_none() {
            return Err(invalida("Esa es la raíz del disco. Elige la carpeta de un proyecto."));
        }
        if real == self.casa {
            return Err(invalida("Esa es tu carpeta personal. Elige una carpeta que esté dentro."));
        }
        if self.casa.starts_with(&real) {
            return Err(invalida("Esa carpeta contiene tu carpeta personal. Elige la carpeta de un proyecto."));
        }
        // ~/.ssh, ~/.config, ~/.local… guardan llaves, sesiones y ajustes de otros programas.
        let oculta = real.strip_prefix(&self.casa).ok().and_then(|r| r.components().next());
        if oculta.is_some_and(|c| c.as_os_str().as_encoded_bytes().starts_with(b".")) {
            return Err(invalida(
                "Esa carpeta guarda ajustes o llaves de tus programas. Elige la carpeta de un proyecto.",
            ));
        }
        real.into_os_string().into_string().map_err(|_| {
            invalida("El nombre de esa carpeta tiene caracteres que no puedo guardar. Cámbiale el nombre.")
        })
    }

    fn anunciar(&self, proyecto: Proyecto) -> Result<Proyecto, ErrorProyectos> {
        self.avisos.publicar(Aviso::Proyecto(proyecto.clone()));
        Ok(proyecto)
    }
}

impl Proyectos for ModuloProyectos {
    fn registrar(&self, carpeta: &Path, nombre: &str, ia: Ia) -> Result<Proyecto, ErrorProyectos> {
        let nombre = nombre.trim();
        if nombre.is_empty() {
            return Err(ErrorProyectos::NombreVacio);
        }
        let carpeta = self.carpeta_valida(carpeta)?;
        let reglas = Reglas { ias: vec![ia], modo: Modo::Auto, relevo: Relevo::default() };
        let proyecto = repositorio::insertar(&self.base, nombre, &carpeta, &reglas)
            .map_err(de_base)?
            .map_err(|proyecto| ErrorProyectos::CarpetaEnUso { proyecto })?;
        self.anunciar(proyecto)
    }

    fn listar(&self) -> Result<Vec<Proyecto>, ErrorProyectos> {
        repositorio::listar(&self.base).map_err(de_base)
    }

    fn obtener(&self, id: i64) -> Result<Proyecto, ErrorProyectos> {
        repositorio::obtener(&self.base, id).map_err(de_base)?.ok_or(ErrorProyectos::NoExiste)
    }

    fn cambiar_reglas(&self, id: i64, reglas: Reglas) -> Result<Proyecto, ErrorProyectos> {
        let regla = |motivo: &str| Err(ErrorProyectos::ReglaInvalida(motivo.into()));
        if reglas.ias.is_empty() {
            return regla("El proyecto necesita al menos una IA.");
        }
        if reglas.ias.iter().enumerate().any(|(i, ia)| reglas.ias[..i].contains(ia)) {
            return regla("Hay una IA repetida en la lista.");
        }
        if reglas.modo == Modo::SinFreno {
            return regla("El modo Sin freno todavía no está disponible.");
        }
        let proyecto =
            repositorio::guardar_reglas(&self.base, id, &reglas).map_err(de_base)?.ok_or(ErrorProyectos::NoExiste)?;
        self.anunciar(proyecto)
    }
}

fn invalida(motivo: impl Into<String>) -> ErrorProyectos {
    ErrorProyectos::CarpetaInvalida(motivo.into())
}

fn de_base(error: ErrorBase) -> ErrorProyectos {
    ErrorProyectos::Base(error.to_string())
}
