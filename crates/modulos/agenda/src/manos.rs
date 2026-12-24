//! Lo único que la agenda hace fuera de sí misma: abrir un trabajo y preguntar si sigue.

use contratos::agenda::{ComoFue, Programa, Quien};
use contratos::hilos::{Envio, Estado, Hilos, Nuevo, Situacion};
use contratos::pipelines::{Encargo, ErrorPipelines, EstadoCorrida, Pipelines};
use std::sync::Arc;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Abierta {
    pub hilo: Option<i64>,
    pub corrida: Option<i64>,
}

pub trait Manos: Send + Sync {
    fn empezar(&self, proyecto: i64, programa: &Programa, titulo: String) -> Result<Abierta, ComoFue>;
    /// Trabaja, hace fila o espera a la persona.
    fn sigue(&self, proyecto: i64, abierta: &Abierta) -> bool;
}

pub struct Mias {
    pub hilos: Arc<dyn Hilos>,
    pub pipelines: Arc<dyn Pipelines>,
}

impl Manos for Mias {
    fn empezar(&self, proyecto: i64, programa: &Programa, titulo: String) -> Result<Abierta, ComoFue> {
        let Programa { objetivo, modo, repositorio, .. } = programa.clone();
        let agente = match programa.quien {
            Quien::Pipeline(id) => {
                let suyo = self.pipelines.todos(proyecto).map_err(ComoFue::Pipeline)?.iter().any(|p| p.id == id);
                if !suyo {
                    return Err(ComoFue::Pipeline(ErrorPipelines::NoExiste));
                }
                let encargo = Encargo { titulo, objetivo, repositorio, modo };
                let corrida = self.pipelines.iniciar(id, encargo).map_err(|e| match e {
                    ErrorPipelines::Hilo(error) => ComoFue::Hilo(error),
                    otro => ComoFue::Pipeline(otro),
                })?;
                return Ok(Abierta { hilo: corrida.hilo, corrida: Some(corrida.id) });
            }
            Quien::Agente(id) => Some(id),
            Quien::Reparto => None,
        };
        let envio = Envio {
            texto: objetivo,
            ia: None,
            modelo: None,
            esfuerzo: None,
            modo,
            tarea: None,
            imagenes: Vec::new(),
            formato: None,
            revisor: None,
        };
        let nuevo = Nuevo { titulo, repositorio, envio, agente, ciego: false, ensaya: None, pull: None, desde: None };
        let abierto = self.hilos.abrir(proyecto, nuevo).map_err(ComoFue::Hilo)?;
        Ok(Abierta { hilo: Some(abierto.hilo.id), corrida: None })
    }

    fn sigue(&self, proyecto: i64, abierta: &Abierta) -> bool {
        if let Some(corrida) = abierta.corrida
            && let Ok(corrida) = self.pipelines.corrida(corrida)
        {
            return matches!(corrida.estado, EstadoCorrida::EnMarcha | EstadoCorrida::Espera(_));
        }
        let Some(hilo) = abierta.hilo else { return false };
        // Si no se puede saber, se toma como que sigue: peor es gastar de más.
        let Ok(todos) = self.hilos.todos(proyecto) else { return true };
        todos.iter().find(|h| h.id == hilo).is_some_and(|h| {
            !matches!(h.situacion, Situacion::EnPapelera | Situacion::Vaciado)
                && !matches!(h.estado, Estado::Listo | Estado::Interrumpido(_))
        })
    }
}
