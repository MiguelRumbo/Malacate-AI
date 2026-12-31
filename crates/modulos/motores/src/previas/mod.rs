//! Las conversaciones que la persona tuvo con cada CLI fuera de Malacate. Solo se leen: aquí nada escribe, ni abre el
//! proyecto donde pasaron. Ver el ADR 0064.

pub(crate) mod claude;
pub(crate) mod codex;
pub(crate) mod copilot;
pub(crate) mod opencode;

use contratos::motores::{Dicha, ErrorMotor, Intercambio, Previa};
use std::path::{Path, PathBuf};

/// Lo que cabe de un mensaje. Un archivo pegado completo no se lee en una conversación.
const MENSAJE: usize = 64 * 1024;
const TITULO: usize = 80;

/// La carpeta que dice esa variable, o la de siempre dentro de la casa de la persona.
fn su_lugar(variable: &str, siempre: &str) -> Option<PathBuf> {
    if let Some(dada) = std::env::var_os(variable).filter(|v| !v.is_empty()) {
        return Some(dada.into());
    }
    let casa = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
    Some(PathBuf::from(casa).join(siempre))
}

/// Con él se forma una ruta: no puede llevar a otra parte.
fn es_id(id: &str) -> bool {
    id.len() >= 8 && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

pub(crate) fn no_esta(id: &str) -> ErrorMotor {
    ErrorMotor::NoDisponible(format!("Ya no está la conversación «{id}»"))
}

fn no_se_leyo(que: &Path, e: impl std::fmt::Display) -> ErrorMotor {
    ErrorMotor::NoDisponible(format!("No pude leer {}: {e}", que.display()))
}

fn cabe(texto: &str) -> String {
    let texto = texto.trim();
    match texto.char_indices().nth(MENSAJE) {
        None => texto.into(),
        Some((hasta, _)) => format!("{}…", &texto[..hasta]),
    }
}

/// El que tenga, o cómo empezó.
fn titulo(puesto: Option<&str>, primero: &str) -> String {
    let limpio = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let elegido = puesto.map(limpio).filter(|t| !t.is_empty()).unwrap_or_else(|| limpio(primero));
    match elegido.char_indices().nth(TITULO) {
        None => elegido,
        Some((hasta, _)) => format!("{}…", &elegido[..hasta]),
    }
}

fn una_vez(carpetas: &mut Vec<PathBuf>, nueva: &str) {
    if !nueva.is_empty() && !carpetas.iter().any(|c| c == Path::new(nueva)) {
        carpetas.push(nueva.into());
    }
}

fn por_fecha(mut todas: Vec<Previa>) -> Vec<Previa> {
    todas.sort_by_key(|p| std::cmp::Reverse(p.movida));
    todas
}

/// Va juntando la conversación conforme se lee.
#[derive(Default)]
struct Conversacion(Vec<Intercambio>);

impl Conversacion {
    fn persona(&mut self, cuando: i64, texto: &str) {
        let persona = cabe(texto);
        if !persona.is_empty() {
            self.0.push(Intercambio { cuando, persona, ..Intercambio::default() });
        }
    }

    /// Lo que la IA dijo antes del primer mensaje no responde a nadie.
    fn ultima(&mut self, modelo: Option<&str>) -> Option<&mut Vec<Dicha>> {
        let ultimo = self.0.last_mut()?;
        if let Some(modelo) = modelo {
            ultimo.modelo = Some(modelo.into());
        }
        Some(&mut ultimo.partes)
    }

    fn dijo(&mut self, modelo: Option<&str>, texto: &str) {
        let texto = cabe(texto);
        if !texto.is_empty()
            && let Some(partes) = self.ultima(modelo)
        {
            partes.push(Dicha::Texto(texto));
        }
    }

    fn hizo(&mut self, modelo: Option<&str>, que: String) {
        if let Some(partes) = self.ultima(modelo) {
            partes.push(Dicha::Accion(que));
        }
    }
}

#[cfg(test)]
mod pruebas;
