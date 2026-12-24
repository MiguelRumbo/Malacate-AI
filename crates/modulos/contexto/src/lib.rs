//! Lo que una IA necesita saber para empezar o continuar.

mod paquete;
mod repositorio;

use contratos::contexto::{Contexto, Decision, ErrorContexto, Material, Paquete};
use nucleo::{Base, ErrorBase, tapar};

/// Caracteres.
const LARGO_DECISION: usize = 2000;

pub struct ModuloContexto {
    base: Base,
}

impl ModuloContexto {
    pub fn abrir(base: Base) -> Result<Self, ErrorContexto> {
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self { base })
    }
}

impl Contexto for ModuloContexto {
    fn armar(&self, material: &Material) -> Result<Paquete, ErrorContexto> {
        let decisiones = self.decisiones(material.proyecto)?;
        let paquete = paquete::armar(material, &decisiones);
        repositorio::guardar_paquete(&self.base, material.proyecto, paquete).map_err(de_base)
    }

    fn paquete(&self, id: i64) -> Result<Paquete, ErrorContexto> {
        repositorio::paquete(&self.base, id).map_err(de_base)?.ok_or(ErrorContexto::NoExiste)
    }

    fn decisiones(&self, proyecto: i64) -> Result<Vec<Decision>, ErrorContexto> {
        repositorio::decisiones(&self.base, proyecto).map_err(de_base)
    }

    fn guardar_decision(&self, proyecto: i64, texto: &str) -> Result<Decision, ErrorContexto> {
        repositorio::insertar_decision(&self.base, proyecto, &revisar(texto)?).map_err(de_base)
    }

    fn cambiar_decision(&self, id: i64, texto: &str) -> Result<Decision, ErrorContexto> {
        repositorio::cambiar_decision(&self.base, id, &revisar(texto)?).map_err(de_base)?.ok_or(ErrorContexto::NoExiste)
    }

    fn quitar_decision(&self, id: i64) -> Result<(), ErrorContexto> {
        match repositorio::quitar_decision(&self.base, id).map_err(de_base)? {
            true => Ok(()),
            false => Err(ErrorContexto::NoExiste),
        }
    }
}

/// El texto tal como se puede guardar.
fn revisar(texto: &str) -> Result<String, ErrorContexto> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(ErrorContexto::TextoVacio);
    }
    if texto.chars().count() > LARGO_DECISION {
        return Err(ErrorContexto::MuyLargo);
    }
    Ok(tapar(texto))
}

fn de_base(error: ErrorBase) -> ErrorContexto {
    ErrorContexto::Base(error.to_string())
}
