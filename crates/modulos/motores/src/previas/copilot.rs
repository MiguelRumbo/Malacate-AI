//! `~/.copilot/session-state/<id>/`: `events.jsonl` con lo que pasó y `workspace.yaml` con su nombre.

use super::{Conversacion, es_id, no_esta, no_se_leyo, por_fecha, su_lugar, titulo, una_vez};
use crate::adaptadores::claude::describir;
use contratos::motores::{ErrorMotor, Intercambio, Previa};
use nucleo::{a_la_vez, cuando_fue, por_lineas};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn carpeta() -> Option<PathBuf> {
    su_lugar("COPILOT_HOME", ".copilot").map(|c| c.join("session-state"))
}

pub(crate) fn todas(raiz: &Path) -> Vec<Previa> {
    let ids = fs::read_dir(raiz).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned());
    let ids: Vec<String> = ids.filter(|id| es_id(id)).collect();
    por_fecha(a_la_vez(&ids, |id| leer(raiz, id)).into_iter().flatten().map(|(previa, _)| previa).collect())
}

pub(crate) fn una(raiz: &Path, id: &str) -> Result<(Previa, Vec<Intercambio>), ErrorMotor> {
    if !es_id(id) {
        return Err(no_esta(id));
    }
    leer(raiz, id).ok_or_else(|| no_se_leyo(&raiz.join(id), "no tiene mensajes"))
}

fn leer(raiz: &Path, id: &str) -> Option<(Previa, Vec<Intercambio>)> {
    let suya = raiz.join(id);
    let mut conversacion = Conversacion::default();
    let (mut carpetas, mut movida) = (Vec::new(), 0);
    por_lineas(&suya.join("events.jsonl"), |linea| {
        let Ok(l) = serde_json::from_slice::<Value>(linea) else { return true };
        let dato = &l["data"];
        let cuando = l["timestamp"].as_str().and_then(cuando_fue).unwrap_or(0);
        match l["type"].as_str() {
            Some("session.start") => una_vez(&mut carpetas, dato["context"]["cwd"].as_str().unwrap_or_default()),
            Some("session.context_changed") => una_vez(&mut carpetas, dato["cwd"].as_str().unwrap_or_default()),
            // Con `source`, lo escribió una skill o el propio programa.
            Some("user.message") if dato["source"].as_str().is_none_or(|s| s == "user") => {
                conversacion.persona(cuando, dato["content"].as_str().unwrap_or_default());
                movida = movida.max(cuando);
            }
            // Con `parentToolCallId` habla un ayudante suyo.
            Some("assistant.message") if dato["parentToolCallId"].is_null() => {
                let modelo = dato["model"].as_str();
                conversacion.dijo(modelo, dato["content"].as_str().unwrap_or_default());
                for t in dato["toolRequests"].as_array().into_iter().flatten() {
                    conversacion.hizo(modelo, describir(t["name"].as_str().unwrap_or("herramienta"), &t["arguments"]));
                }
                movida = movida.max(cuando);
            }
            _ => {}
        }
        true
    })?;
    let primero = conversacion.0.first()?.persona.clone();
    let datos = fs::read_to_string(suya.join("workspace.yaml")).unwrap_or_default();
    let nombre = datos.lines().find_map(|l| l.strip_prefix("name: ")).map(|n| n.trim().trim_matches(['"', '\'']));
    Some((Previa { id: id.into(), titulo: titulo(nombre, &primero), carpetas, movida }, conversacion.0))
}
