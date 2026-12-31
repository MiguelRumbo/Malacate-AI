//! Reúne lo que la IA que entra no sabe.

use crate::Interno;
use crate::repositorio::Sabe;
use crate::turno::fallo;
use contratos::contexto::{Intervencion, Material, Paquete};
use contratos::delegacion::Alcance;
use contratos::hilos::{Contenido, Entrega, Evento, Hilo, Motivo};
use contratos::motores::Ia;
use contratos::permisos::{Accion, Solicitud};
use std::collections::HashMap;
use std::path::Path;

/// Con esto ya se llena cualquier paquete: lo más viejo solo se cuenta.
const SUFICIENTE: usize = 256 * 1024;
/// Los archivos de una entrega que se nombran.
const NOMBRADOS: usize = 30;

impl Interno {
    /// El paquete, si hace falta, y lo que la IA sabrá al recibirlo.
    pub(crate) fn paquete(
        &self,
        hilo: &Hilo,
        carpeta: &Path,
        ia: Ia,
        sesion: Option<&(String, Sabe)>,
    ) -> Result<(Option<Paquete>, Sabe), Motivo> {
        let no_se_pudo = |e| Motivo::Error(format!("No pude preparar lo que recibe la IA: {e:?}"));
        let ensaya = self.repo.ensaya(hilo.id).map_err(fallo)?;
        let conocera = self.servicios.contexto.conoce(hilo.proyecto, ia, ensaya.as_deref()).map_err(no_se_pudo)?;
        let no_vistos = self.repo.no_vistos(hilo.id, ia, sesion.is_some()).map_err(fallo)?;
        let (conoce, recibidas) = sesion.map_or(("[]", 0), |(_, sabe)| (&sabe.proyecto, sabe.entregas));
        let entregas = self.repo.entregas(hilo.id, recibidas).map_err(fallo)?;
        let entregadas = entregas.last().map_or(recibidas, |e| e.numero);
        let sabra = Sabe { proyecto: conocera, entregas: entregadas, ..Sabe::default() };
        // En una copia a medias, hasta la primera IA necesita saber cómo quedó. Una nueva no trae nada que contar.
        let rescata = hilo.copia.is_some() && hilo.titulo.is_none() && sesion.is_none();
        if no_vistos.is_empty() && entregas.is_empty() && !rescata && conoce == sabra.proyecto {
            return Ok((None, sabra));
        }

        let mut material = Material {
            proyecto: hilo.proyecto,
            ia: Some(ia),
            sabia: Some(conoce.into()),
            ensaya,
            puede_leer: self.alcance(hilo, ia).map_err(fallo)? != Alcance::Nada,
            ..Material::default()
        };
        // Cada turno y cada entrega, con el número de su primer evento: van en el orden en que pasaron.
        let mut historia: Vec<(i64, Vec<Intervencion>)> = Vec::new();
        if !no_vistos.is_empty() || rescata {
            material.objetivo = self.repo.objetivo(hilo.id).map_err(fallo)?;
            // Sin el estado de Git se puede seguir: la IA lo consulta por su cuenta.
            material.git = self.servicios.git.estado(carpeta).unwrap_or_default();
            let mut reunido = 0;
            for turno in no_vistos {
                let eventos =
                    if reunido < SUFICIENTE { self.repo.eventos_de(turno).map_err(fallo)? } else { Vec::new() };
                let primero = eventos.first().map_or(0, |e| e.numero);
                let turno = intervenciones(eventos);
                reunido += turno.iter().map(|i| i.dijo.len().min(4096)).sum::<usize>();
                historia.push((primero, turno));
            }
        }
        historia.extend(entregas.into_iter().filter_map(|e| match e.contenido {
            Contenido::Entrega(entrega) => Some((e.numero, vec![contada(entrega)])),
            _ => None,
        }));
        historia.sort_by_key(|(numero, _)| *numero);
        material.historia = historia.into_iter().map(|(_, turno)| turno).collect();
        self.servicios.contexto.armar(&material).map_err(no_se_pudo).map(|paquete| (Some(paquete), sabra))
    }
}

/// La entrega de un hilo, como la lee la IA del principal.
fn contada(entrega: Entrega) -> Intervencion {
    let Entrega { titulo, ia, resumen, archivos, total, rama, .. } = entrega;
    let rama = rama.map(|r| format!(", en la rama {r}")).unwrap_or_default();
    let mut hizo: Vec<String> = archivos.iter().take(NOMBRADOS).map(|a| format!("Cambió {a}")).collect();
    let faltan = (total.unwrap_or_default() as usize).saturating_sub(hizo.len());
    if faltan > 0 {
        hizo.push(format!("Cambió {faltan} archivos más"));
    }
    let dijo = format!(
        "Terminé el hilo «{titulo}», que trabajó en su propia copia{rama}. Sus cambios no están en esta carpeta hasta \
         que se unan. Mi resumen:\n{resumen}"
    );
    Intervencion { quien: Some(ia), dijo, hizo }
}

pub(crate) fn intervenciones(eventos: Vec<Evento>) -> Vec<Intervencion> {
    let mut salida: Vec<Intervencion> = Vec::new();
    // Cómo acabó cada acción: sin esto, la IA que entra da por hecho lo que se negó o falló.
    let acabaron: HashMap<String, bool> = eventos
        .iter()
        .filter_map(|e| match &e.contenido {
            Contenido::AccionTermina { id, bien, .. } => Some((id.clone(), *bien)),
            _ => None,
        })
        .collect();
    let mut preguntadas = HashMap::new();
    for evento in eventos {
        match evento.contenido {
            Contenido::Permiso(Solicitud { id, accion: Accion::Preguntar { preguntas }, .. }) => {
                preguntadas.insert(id, preguntas);
            }
            // Sin esto, la que entra volvería a preguntar lo mismo.
            Contenido::Contestado { solicitud, respuestas } => {
                let preguntas = preguntadas.remove(&solicitud).unwrap_or_default();
                let dichas = preguntas
                    .iter()
                    .zip(&respuestas)
                    .map(|(p, r)| format!("Preguntó «{}» y la persona contestó: {}", p.texto, r.join(", ")));
                salida.iter_mut().last().into_iter().for_each(|i| i.hizo.extend(dichas.clone()));
            }
            Contenido::Mensaje(dijo) => salida.push(Intervencion { quien: None, dijo, hizo: Vec::new() }),
            // La misma respuesta sigue después.
            Contenido::Agregado(dijo) => {
                let ia = salida.last().and_then(|i| i.quien);
                salida.push(Intervencion { quien: None, dijo, hizo: Vec::new() });
                salida.push(Intervencion { quien: ia, dijo: String::new(), hizo: Vec::new() });
            }
            Contenido::Encargo(dijo) => {
                let dijo = format!("(Lo pidió la IA del chat principal, no la persona.) {dijo}");
                salida.push(Intervencion { quien: None, dijo, hizo: Vec::new() })
            }
            Contenido::Retoma(dijo) | Contenido::DeGitHub(dijo) => {
                let dijo = format!("(Aviso de Malacate, no de la persona.) {dijo}");
                salida.push(Intervencion { quien: None, dijo, hizo: Vec::new() })
            }
            Contenido::Imagenes(varias) => {
                let nota = format!("\n(Mandó imágenes: {}.)", varias.len());
                salida.iter_mut().last().into_iter().for_each(|i| i.dijo.push_str(&nota))
            }
            Contenido::Inicio { ia, .. } => {
                salida.push(Intervencion { quien: Some(ia), dijo: String::new(), hizo: Vec::new() });
            }
            Contenido::Dictamen(d) => {
                salida.iter_mut().last().into_iter().for_each(|i| i.dijo.push_str(&crate::vida::redactado(&d)))
            }
            Contenido::Recorrido(r) => {
                salida.iter_mut().last().into_iter().for_each(|i| i.dijo.push_str(&crate::recorrido::redactado(&r)))
            }
            Contenido::Deshecho { .. } => salida
                .iter_mut()
                .last()
                .into_iter()
                .for_each(|i| i.hizo.push("La persona deshizo estos cambios".into())),
            Contenido::Rehecho => {
                salida.iter_mut().last().into_iter().for_each(|i| i.hizo.push("La persona los volvió a poner".into()))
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
