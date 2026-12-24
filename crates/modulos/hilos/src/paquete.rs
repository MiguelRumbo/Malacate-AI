//! Reúne lo que la IA que entra no sabe.

use crate::Interno;
use crate::turno::fallo;
use contratos::contexto::{Intervencion, Material, Paquete};
use contratos::hilos::{Contenido, Evento, Hilo, Motivo};
use contratos::motores::Ia;
use std::collections::HashMap;
use std::path::Path;

/// Con esto ya se llena cualquier paquete: lo más viejo solo se cuenta.
const SUFICIENTE: usize = 256 * 1024;

impl Interno {
    /// El paquete, si hace falta, y las decisiones que la IA conocerá al recibirlo.
    pub(crate) fn paquete(
        &self,
        hilo: &Hilo,
        carpeta: &Path,
        ia: Ia,
        sesion: Option<&(String, String)>,
    ) -> Result<(Option<Paquete>, String), Motivo> {
        let no_se_pudo = |e| Motivo::Error(format!("No pude preparar lo que recibe la IA: {e:?}"));
        let decisiones = self.servicios.contexto.decisiones(hilo.proyecto).map_err(no_se_pudo)?;
        let decisiones: Vec<String> = decisiones.into_iter().map(|d| d.texto).collect();
        let decisiones = serde_json::to_string(&decisiones).map_err(|e| Motivo::Error(e.to_string()))?;
        let no_vistos = self.repo.no_vistos(hilo.id, ia, sesion.is_some()).map_err(fallo)?;
        let conoce = sesion.map_or("[]", |(_, conoce)| conoce);
        // En una copia a medias, hasta la primera IA necesita saber cómo quedó.
        let rescata = hilo.copia.is_some() && sesion.is_none();
        if no_vistos.is_empty() && !rescata && conoce == decisiones {
            return Ok((None, decisiones));
        }

        let mut material = Material { proyecto: hilo.proyecto, ..Material::default() };
        if !no_vistos.is_empty() || rescata {
            material.objetivo = self.repo.objetivo(hilo.id).map_err(fallo)?;
            // Sin el estado de Git se puede seguir: la IA lo consulta por su cuenta.
            material.git = self.servicios.git.estado(carpeta).unwrap_or_default();
            let mut reunido = 0;
            for turno in no_vistos {
                let turno = if reunido < SUFICIENTE {
                    intervenciones(self.repo.eventos_de(turno).map_err(fallo)?)
                } else {
                    Vec::new()
                };
                reunido += turno.iter().map(|i| i.dijo.len().min(4096)).sum::<usize>();
                material.historia.push(turno);
            }
            material.historia.reverse();
        }
        self.servicios.contexto.armar(&material).map_err(no_se_pudo).map(|paquete| (Some(paquete), decisiones))
    }
}

fn intervenciones(eventos: Vec<Evento>) -> Vec<Intervencion> {
    let mut salida: Vec<Intervencion> = Vec::new();
    // Cómo acabó cada acción: sin esto, la IA que entra da por hecho lo que se negó o falló.
    let acabaron: HashMap<String, bool> = eventos
        .iter()
        .filter_map(|e| match &e.contenido {
            Contenido::AccionTermina { id, bien, .. } => Some((id.clone(), *bien)),
            _ => None,
        })
        .collect();
    for evento in eventos {
        match evento.contenido {
            Contenido::Mensaje(dijo) => salida.push(Intervencion { quien: None, dijo, hizo: Vec::new() }),
            Contenido::Inicio { ia, .. } => {
                salida.push(Intervencion { quien: Some(ia), dijo: String::new(), hizo: Vec::new() });
            }
            Contenido::Texto(texto) => salida.iter_mut().last().into_iter().for_each(|i| i.dijo.push_str(&texto)),
            Contenido::AccionInicia { id, que } => {
                let que = match acabaron.get(&id) {
                    Some(true) => que,
                    Some(false) => format!("Falló o se negó: {que}"),
                    None => format!("Quedó sin terminar: {que}"),
                };
                salida.iter_mut().last().into_iter().for_each(|i| i.hizo.push(que.clone()))
            }
            _ => {}
        }
    }
    salida
}
