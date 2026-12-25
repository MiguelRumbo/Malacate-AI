//! Los agentes de cada proyecto. No abre hilos ni elige IA: eso es de `hilos` y `reparto`. Ver el ADR 0025.

mod fabrica;
mod repositorio;

use contratos::agentes::*;
use nucleo::{Base, ErrorBase, tapar};

const NOMBRE: usize = 40;
/// Los que trae un proyecto suelen ser largos.
const INSTRUCCIONES: usize = 16_000;

pub struct ModuloAgentes(Base);

fn de_base(error: ErrorBase) -> ErrorAgentes {
    ErrorAgentes::Base(error.to_string())
}

impl ModuloAgentes {
    pub fn abrir(base: Base) -> Result<Self, ErrorAgentes> {
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self(base))
    }

    /// La ficha como se puede guardar. `suyo`: el que se está cambiando.
    fn revisar(&self, proyecto: i64, ficha: &Ficha, suyo: Option<i64>) -> Result<Ficha, ErrorAgentes> {
        // Un nombre viaja en una línea a las IAs.
        let nombre = ficha.nombre.split_whitespace().collect::<Vec<_>>().join(" ");
        let instrucciones = ficha.instrucciones.trim().to_string();
        if nombre.is_empty() {
            return Err(ErrorAgentes::NombreVacio);
        }
        if instrucciones.is_empty() {
            return Err(ErrorAgentes::TextoVacio);
        }
        if nombre.chars().count() > NOMBRE || instrucciones.chars().count() > INSTRUCCIONES {
            return Err(ErrorAgentes::MuyLargo);
        }
        if tapar(&nombre) != nombre || tapar(&instrucciones) != instrucciones {
            return Err(ErrorAgentes::ConSecreto);
        }
        let igual = |a: &Agente| Some(a.id) != suyo && a.ficha.nombre.to_lowercase() == nombre.to_lowercase();
        if self.todos(proyecto)?.iter().any(igual) {
            return Err(ErrorAgentes::YaEsta);
        }
        Ok(Ficha { nombre, instrucciones, ..ficha.clone() })
    }
}

impl Agentes for ModuloAgentes {
    fn todos(&self, proyecto: i64) -> Result<Vec<Agente>, ErrorAgentes> {
        repositorio::todos(&self.0, proyecto, &fabrica::fichas()).map_err(de_base)
    }

    fn uno(&self, id: i64) -> Result<Agente, ErrorAgentes> {
        repositorio::uno(&self.0, id).map_err(de_base)?.ok_or(ErrorAgentes::NoExiste)
    }

    fn crear(&self, proyecto: i64, ficha: &Ficha) -> Result<Agente, ErrorAgentes> {
        repositorio::crear(&self.0, proyecto, &self.revisar(proyecto, ficha, None)?).map_err(de_base)
    }

    fn cambiar(&self, id: i64, ficha: &Ficha) -> Result<Agente, ErrorAgentes> {
        let ficha = self.revisar(self.uno(id)?.proyecto, ficha, Some(id))?;
        repositorio::cambiar(&self.0, id, &ficha).map_err(de_base)?;
        self.uno(id)
    }

    fn encender(&self, id: i64, encendido: bool) -> Result<Agente, ErrorAgentes> {
        repositorio::encender(&self.0, id, encendido).map_err(de_base)?;
        self.uno(id)
    }

    fn quitar(&self, id: i64) -> Result<(), ErrorAgentes> {
        self.uno(id)?;
        repositorio::quitar(&self.0, id).map_err(de_base)
    }
}
