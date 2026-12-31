//! Lo que contesta `codex app-server`: su propia lista, sin leer sus archivos.

use super::{Conversacion, titulo};
use crate::adaptadores::codex::que_hace;
use contratos::motores::{Intercambio, Previa};
use serde_json::Value;

/// Las que no son de Malacate ni de un ayudante.
pub(crate) fn leer_lista(resultado: &Value) -> (Vec<Previa>, Option<String>) {
    let hilos = resultado["data"].as_array().into_iter().flatten();
    let suyas =
        hilos.filter(|h| h["originator"] != "malacate" && h["parentThreadId"].is_null() && h["ephemeral"] != true);
    (suyas.filter_map(previa).collect(), resultado["nextCursor"].as_str().map(str::to_string))
}

fn previa(hilo: &Value) -> Option<Previa> {
    let titulo = titulo(hilo["name"].as_str(), hilo["preview"].as_str().unwrap_or_default());
    let movida = hilo["updatedAt"].as_i64().or(hilo["createdAt"].as_i64())? * 1000;
    Some(Previa {
        id: hilo["id"].as_str()?.into(),
        titulo: Some(titulo).filter(|t| !t.is_empty())?,
        carpetas: vec![hilo["cwd"].as_str()?.into()],
        movida,
    })
}

pub(crate) fn leer_una(resultado: &Value) -> Option<(Previa, Vec<Intercambio>)> {
    let hilo = &resultado["thread"];
    let modelo = hilo["model"].as_str();
    let mut conversacion = Conversacion::default();
    for turno in hilo["turns"].as_array().into_iter().flatten() {
        let cuando = turno["startedAt"].as_i64().unwrap_or(0) * 1000;
        for item in turno["items"].as_array().into_iter().flatten() {
            match item["type"].as_str() {
                Some("userMessage") => {
                    let textos = item["content"].as_array().into_iter().flatten().filter_map(|c| c["text"].as_str());
                    let cuando = item["startedAtMs"].as_i64().unwrap_or(cuando);
                    conversacion.persona(cuando, &textos.collect::<Vec<_>>().join("\n"));
                }
                Some("agentMessage") => conversacion.dijo(modelo, item["text"].as_str().unwrap_or_default()),
                _ => {
                    if let Some(que) = que_hace(item) {
                        conversacion.hizo(modelo, que);
                    }
                }
            }
        }
    }
    Some((previa(hilo)?, conversacion.0))
}
