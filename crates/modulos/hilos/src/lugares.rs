//! Cuántos hilos trabajan a la vez (RF-32).

use crate::Interno;
use crate::turno::{PASO, Salida, fallo};
use contratos::hilos::*;
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{MutexGuard, PoisonError};
use std::thread;

#[derive(Default)]
pub(crate) struct Lugares {
    ocupados: HashSet<i64>,
    /// Los que esperan, en orden de llegada.
    fila: VecDeque<i64>,
}

impl Interno {
    fn lugares(&self) -> MutexGuard<'_, Lugares> {
        self.lugares.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn formar(&self, hilos: impl Iterator<Item = i64>) {
        self.lugares().fila.extend(hilos);
    }

    /// `false`: queda en la fila. El tope se lee cada vez; bajarlo no detiene a nadie.
    pub(crate) fn tomar_lugar(&self, hilo: i64) -> Result<bool, ErrorHilos> {
        let mut lugares = self.lugares();
        if lugares.ocupados.contains(&hilo) {
            return Ok(true);
        }
        if !lugares.fila.contains(&hilo) {
            lugares.fila.push_back(hilo);
        }
        if lugares.fila.front() != Some(&hilo)
            || lugares.ocupados.len() >= usize::from(self.repo.ajustes()?.hilos_a_la_vez)
        {
            return Ok(false);
        }
        lugares.fila.pop_front();
        lugares.ocupados.insert(hilo);
        Ok(true)
    }

    pub(crate) fn dejar_lugar(&self, hilo: i64) {
        let mut lugares = self.lugares();
        lugares.ocupados.remove(&hilo);
        lugares.fila.retain(|otro| *otro != hilo);
    }

    /// Mantiene el hilo en la fila. `true`: ya se puede intentar otra vez.
    pub(crate) fn esperar_lugar(&self, hilo: i64, parar: &AtomicBool, salida: &Salida) -> bool {
        let anotado =
            self.repo.guardar_espera(hilo, salida).and_then(|()| self.guardar(hilo, 0, &[], Some(Estado::EsperaLugar)));
        let mut resultado = anotado.map(|()| false);
        loop {
            // Al cerrar la app el estado se queda: al abrirla sigue en la fila.
            if self.cerrado.load(Ordering::SeqCst) {
                self.soltar(self.activos(), hilo);
                return false;
            }
            let motivo = match resultado {
                Ok(true) => return true,
                Ok(false) if parar.load(Ordering::SeqCst) => Motivo::Detenido,
                Ok(false) => {
                    thread::sleep(PASO);
                    // Si retiraron el mensaje, al intentarlo se nota.
                    let sigue = self.repo.envio(salida.mensaje, salida.en_cola).map(|e| e.is_some());
                    resultado = sigue.and_then(|sigue| if sigue { self.tomar_lugar(hilo) } else { Ok(true) });
                    continue;
                }
                Err(error) => fallo(error),
            };
            let activos = self.activos();
            let _ = self.interrumpir(hilo, motivo);
            self.soltar(activos, hilo);
            return false;
        }
    }
}
