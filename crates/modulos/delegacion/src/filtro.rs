//! Lo que corre la CLI antes de cada acción: le pregunta a la app y sale con su respuesta. Ver el ADR 0045.

use crate::puente::{leer_llave, preguntar};
use serde_json::Value;
use std::io::Read;
use std::path::Path;

const SIN_RESPUESTA: &str = "Malacate no pudo revisar esta acción, así que no se hizo. Díselo a la persona.";

/// El error es lo que se le dice a la IA. Solo un sí de la app deja pasar: todo lo demás es un no.
pub fn filtro(archivo: &Path, mut entrada: impl Read) -> Result<(), String> {
    let preguntada = || {
        let mut dicho = String::new();
        entrada.read_to_string(&mut dicho).ok()?;
        // En una sola línea: así viaja por el puente.
        let dicho = serde_json::from_str::<Value>(&dicho).ok()?.to_string();
        let (app, llave) = leer_llave(archivo).ok()?;
        serde_json::from_str::<Value>(&preguntar(&app, &llave, dicho.as_bytes())?).ok()
    };
    let respuesta = { preguntada }().unwrap_or_default();
    match respuesta["no"].as_str() {
        None if respuesta["si"] == true => Ok(()),
        no => Err(no.unwrap_or(SIN_RESPUESTA).into()),
    }
}
