//! Lo único que la agenda hace fuera de sí misma: abrir un trabajo, preguntar si sigue y mirar un pull request.

use crate::vigias::Visto;
use contratos::agenda::{ComoFue, Programa, Quien};
use contratos::github::{ErrorGitHub, GitHub, MotivoPull};
use contratos::hilos::{Envio, ErrorHilos, Estado, Hilo, Hilos, Nuevo, Situacion};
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
    /// `None`: ya no está.
    fn hilo(&self, proyecto: i64, hilo: i64) -> Result<Option<Hilo>, ErrorHilos>;
    fn rama(&self, hilo: i64) -> Option<String>;
    fn mirar(&self, hilo: i64, numero: u64) -> Result<Visto, ErrorGitHub>;
    /// Falla si el hilo trabaja o espera algo.
    fn escribir(&self, hilo: i64, texto: String) -> Result<(), ErrorHilos>;
}

pub struct Mias {
    pub hilos: Arc<dyn Hilos>,
    pub pipelines: Arc<dyn Pipelines>,
    pub github: Arc<dyn GitHub>,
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
            nivel: None,
            imagenes: Vec::new(),
            formato: None,
            revisor: None,
        };
        let nuevo = Nuevo {
            titulo,
            repositorio,
            envio,
            agente,
            ciego: false,
            ensaya: None,
            despues_de: Vec::new(),
            pull: None,
            desde: None,
        };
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

    fn hilo(&self, proyecto: i64, hilo: i64) -> Result<Option<Hilo>, ErrorHilos> {
        Ok(self.hilos.todos(proyecto)?.into_iter().find(|h| h.id == hilo))
    }

    fn rama(&self, hilo: i64) -> Option<String> {
        self.hilos.entorno(hilo).ok()?.git?.rama
    }

    fn mirar(&self, hilo: i64, numero: u64) -> Result<Visto, ErrorGitHub> {
        let carpeta = self.hilos.entorno(hilo).map_err(|_| ErrorGitHub::Fallo("No está su carpeta".into()))?.carpeta;
        let detalle = self.github.pull(&carpeta, numero)?;
        let piden = detalle.pull.veredicto.motivos.contains(&MotivoPull::PidenCambios);
        let publico = piden && self.github.repositorio(&carpeta)?.publico;
        Ok(Visto { detalle, publico })
    }

    fn escribir(&self, hilo: i64, texto: String) -> Result<(), ErrorHilos> {
        self.hilos.avisar_de_github(hilo, &texto)
    }
}
