//! Motor con guion, para probar la app sin red ni cuota.

use contratos::motores::*;
use contratos::permisos::Modo;
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Accion {
    Emite(EventoMotor),
    Escribe {
        archivo: &'static str,
        texto: String,
    },
    /// Se detiene aquí; lo de `si_permiten` solo ocurre con un sí.
    Pide {
        solicitud: SolicitudPermiso,
        si_permiten: Vec<Accion>,
    },
}

pub struct MotorSimulado {
    ia: Ia,
    guiones: Mutex<VecDeque<Vec<Accion>>>,
    recibidos: Arc<Mutex<Vec<Pedido>>>,
}

impl MotorSimulado {
    /// Cada guion es un turno.
    pub fn nuevo(ia: Ia, guiones: Vec<Vec<Accion>>) -> Self {
        Self { ia, guiones: Mutex::new(guiones.into()), recibidos: Arc::default() }
    }

    /// Lo que ha recibido esta IA, en orden.
    pub fn recibidos(&self) -> Vec<Pedido> {
        self.recibidos.lock().unwrap().clone()
    }
}

impl Motor for MotorSimulado {
    fn ia(&self) -> Ia {
        self.ia
    }
    fn modos(&self) -> Vec<Modo> {
        vec![Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno]
    }

    fn version(&self) -> Result<String, ErrorMotor> {
        Ok("simulado".into())
    }
    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        Ok(vec![Modelo {
            id: "simulado".into(),
            nombre: "Simulado".into(),
            esfuerzos: vec!["medium".into()],
            local: false,
        }])
    }
    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        Err(ErrorMotor::NoDisponible("motor simulado".into()))
    }
    fn iniciar(&self, pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        let guion = self.guiones.lock().unwrap().pop_front();
        let guion = guion.ok_or_else(|| ErrorMotor::Falla("El guion ya no tiene turnos".into()))?;
        let carpeta = pedido.carpeta.clone();
        self.recibidos.lock().unwrap().push(pedido);
        Ok(Box::new(SesionSimulada { carpeta, guion: guion.into(), espera: None, cerrada: false }))
    }
}

struct SesionSimulada {
    carpeta: PathBuf,
    guion: VecDeque<Accion>,
    espera: Option<(String, Vec<Accion>)>,
    cerrada: bool,
}

impl Sesion for SesionSimulada {
    fn siguiente(&mut self, _espera: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
        if self.cerrada {
            return Err(ErrorMotor::SesionCerrada);
        }
        if self.espera.is_some() {
            return Ok(None);
        }
        loop {
            let evento = match self.guion.pop_front() {
                Some(Accion::Emite(evento)) => evento,
                Some(Accion::Escribe { archivo, texto }) => {
                    fs::write(self.carpeta.join(archivo), texto).map_err(|e| ErrorMotor::Falla(e.to_string()))?;
                    continue;
                }
                Some(Accion::Pide { solicitud, si_permiten }) => {
                    self.espera = Some((solicitud.id.clone(), si_permiten));
                    EventoMotor::Permiso(solicitud)
                }
                None => EventoMotor::Error("El guion terminó sin fin".into()),
            };
            self.cerrada = evento.termina();
            return Ok(Some(evento));
        }
    }

    fn responder(&mut self, permiso: &str, decision: Decision) -> Result<(), ErrorMotor> {
        if self.cerrada {
            return Err(ErrorMotor::SesionCerrada);
        }
        match self.espera.take() {
            Some((id, pasos)) if id == permiso => {
                if decision == Decision::Permitir {
                    pasos.into_iter().rev().for_each(|p| self.guion.push_front(p));
                }
                Ok(())
            }
            otra => {
                self.espera = otra;
                Err(ErrorMotor::PermisoVencido)
            }
        }
    }

    fn interrumpir(&mut self) -> Result<(), ErrorMotor> {
        self.espera = None;
        self.guion = [Accion::Emite(EventoMotor::Error("Interrumpido".into()))].into();
        Ok(())
    }
}
