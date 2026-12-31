//! Cuántos hilos trabajan a la vez (RF-32), y cuántos compilan o prueban a la vez (RF-115).

use crate::Interno;
use crate::turno::{PASO, Salida, fallo};
use contratos::hilos::*;
use nucleo::{DeQuien, Entrada, tapar};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

/// Lo más que se espera un turno para lo pesado. Después se sigue: peor es que la IA se quede parada.
pub(crate) const ESPERA: Duration = Duration::from_secs(15 * 60);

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

    pub(crate) fn ofrecidos(&self) -> MutexGuard<'_, HashMap<i64, i64>> {
        self.ofrecidos.lock().unwrap_or_else(PoisonError::into_inner)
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

    /// Espera a que quepa algo pesado, y lo dice en la conversación. `false`: ya no hace falta.
    pub(crate) fn pedir_turno(
        &self,
        hilo: i64,
        turno: i64,
        comando: &str,
        limite: Duration,
        corta: &dyn Fn() -> bool,
    ) -> bool {
        let cuantos = || self.repo.ajustes().map_or(0, |a| usize::from(a.pesados_a_la_vez));
        // Si no se puede anotar, espera igual: solo no se ve.
        let decir = |que: Contenido| drop(self.guardar(hilo, turno, &[que], None));
        let mut en_fila = |ocupan: &[DeQuien]| {
            let delante =
                ocupan.iter().filter_map(|q| if let DeQuien::Hilo(h) = q { Some(*h) } else { None }).collect();
            decir(Contenido::EsperaTurno { comando: tapar(comando), delante });
        };
        let quien = DeQuien::Hilo(hilo);
        let segundos = |t: Duration| u32::try_from(t.as_secs()).unwrap_or(u32::MAX);
        match self.servicios.turnos.esperar(quien, &cuantos, corta, limite.min(ESPERA), &mut en_fila) {
            Entrada::Cortada => return false,
            Entrada::Directa => {}
            Entrada::TrasEsperar(t) => decir(Contenido::TuvoTurno { segundos: segundos(t), sin_lugar: false }),
            Entrada::Cansada(t) => decir(Contenido::TuvoTurno { segundos: segundos(t), sin_lugar: true }),
        }
        true
    }
}
