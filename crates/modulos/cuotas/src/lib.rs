//! Cuánta cuota queda en cada IA.

mod repositorio;

use contratos::avisos::Aviso;
use contratos::cuotas::{CuotaDeIa, Cuotas, ErrorCuotas};
use contratos::motores::{Ia, Motor, Ventana};
use nucleo::{Avisos, Base, ErrorBase, ahora, tapar};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

#[cfg(test)]
mod pruebas;

const PAUSA: Duration = Duration::from_secs(60);

pub struct ModuloCuotas {
    base: Base,
    avisos: Avisos,
    motores: Vec<Arc<dyn Motor>>,
    /// Cuándo terminó la última lectura de cada IA; `None` mientras sigue en marcha.
    lecturas: Mutex<HashMap<Ia, Option<Instant>>>,
    terminada: Condvar,
}

/// Al soltarla la lectura queda cerrada, también si el motor entra en pánico.
struct EnCurso<'a>(&'a ModuloCuotas, Ia);

impl Drop for EnCurso<'_> {
    fn drop(&mut self) {
        self.0.lecturas().insert(self.1, Some(Instant::now()));
        self.0.terminada.notify_all();
    }
}

impl ModuloCuotas {
    pub fn abrir(base: Base, avisos: Avisos, motores: Vec<Arc<dyn Motor>>) -> Result<Self, ErrorCuotas> {
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self { base, avisos, motores, lecturas: Mutex::default(), terminada: Condvar::new() })
    }

    fn lecturas(&self) -> MutexGuard<'_, HashMap<Ia, Option<Instant>>> {
        self.lecturas.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn cuota(&self, ia: Ia) -> Result<CuotaDeIa, ErrorCuotas> {
        let mut cuota = repositorio::leer(&self.base, ia).map_err(de_base)?;
        cuota.ventanas.sort_by_key(|v| (v.grupo.as_ref().map(|g| g.to_lowercase()), v.minutos));
        cuota.limite = cuota.limite.filter(|&l| l > ahora_en_segundos());
        Ok(cuota)
    }

    fn anunciar(&self, ia: Ia) -> Result<(), ErrorCuotas> {
        self.avisos.publicar(Aviso::Cuota(self.cuota(ia)?));
        Ok(())
    }

    /// `forzar` ignora la pausa y, si ya hay una lectura en marcha, la espera.
    fn preguntar(&self, ia: Ia, forzar: bool) -> Result<(), ErrorCuotas> {
        let Some(motor) = self.motores.iter().find(|m| m.ia() == ia) else { return Ok(()) };
        {
            let mut lecturas = self.lecturas();
            let mut espere = false;
            while let Some(None) = lecturas.get(&ia) {
                if !forzar {
                    return Ok(());
                }
                espere = true;
                lecturas = self.terminada.wait(lecturas).unwrap_or_else(PoisonError::into_inner);
            }
            let reciente = lecturas.get(&ia).copied().flatten().is_some_and(|t| t.elapsed() < PAUSA);
            if (!forzar && reciente) || (espere && self.agotada(ia)?.is_some()) {
                return Ok(());
            }
            lecturas.insert(ia, None);
        }
        let _en_curso = EnCurso(self, ia);
        match motor.cuota() {
            Ok(ventanas) => repositorio::guardar_ventanas(&self.base, ia, limpias(&ventanas), false, ahora()),
            Err(error) => repositorio::guardar_problema(&self.base, ia, &tapar(&error.to_string())),
        }
        .map_err(de_base)?;
        self.anunciar(ia)
    }
}

impl Cuotas for ModuloCuotas {
    fn todas(&self) -> Result<Vec<CuotaDeIa>, ErrorCuotas> {
        self.motores.iter().map(|m| self.cuota(m.ia())).collect()
    }

    fn actualizar(&self, ia: Ia) -> Result<(), ErrorCuotas> {
        self.preguntar(ia, false)
    }

    fn anotar(&self, ia: Ia, ventanas: &[Ventana]) -> Result<(), ErrorCuotas> {
        let ventanas = limpias(ventanas);
        if ventanas.is_empty() {
            return Ok(());
        }
        repositorio::guardar_ventanas(&self.base, ia, ventanas, true, ahora()).map_err(de_base)?;
        self.anunciar(ia)
    }

    fn anotar_limite(&self, ia: Ia, reinicio: Option<i64>) -> Result<Option<i64>, ErrorCuotas> {
        // Guardar una hora pasada haría repetir el turno sin pausa.
        match reinicio.filter(|&r| r > ahora_en_segundos()) {
            Some(reinicio) => {
                repositorio::guardar_limite(&self.base, ia, reinicio).map_err(de_base)?;
                self.anunciar(ia)?;
            }
            None => {
                self.preguntar(ia, true)?;
                // La IA se detuvo: si solo un grupo o un modelo está agotado, fue por ese.
                if self.agotada(ia)?.is_none() {
                    let ventanas = self.cuota(ia)?.ventanas;
                    if let Some(vuelve) = ventanas.iter().filter_map(|v| llena(v, ahora_en_segundos())).min() {
                        repositorio::guardar_limite(&self.base, ia, vuelve).map_err(de_base)?;
                        self.anunciar(ia)?;
                    }
                }
            }
        }
        self.agotada(ia)
    }

    fn quitar_limite(&self, ia: Ia) -> Result<(), ErrorCuotas> {
        if repositorio::borrar_limite(&self.base, ia).map_err(de_base)? {
            self.anunciar(ia)?;
        }
        Ok(())
    }

    fn agotada(&self, ia: Ia) -> Result<Option<i64>, ErrorCuotas> {
        let cuota = self.cuota(ia)?;
        Ok(cuota.limite.max(por_ventanas(&cuota.ventanas, ahora_en_segundos())))
    }
}

fn llena(ventana: &Ventana, ahora: i64) -> Option<i64> {
    ventana.reinicio.filter(|&r| ventana.usado >= 100.0 && r > ahora)
}

/// Hasta cuándo dicen las ventanas que no hay cuota.
fn por_ventanas(ventanas: &[Ventana], ahora: i64) -> Option<i64> {
    let agotada = |v: &Ventana| llena(v, ahora);
    // Con ventanas generales, las de grupo son de un modelo suelto y no detienen a la IA.
    if ventanas.iter().any(|v| v.grupo.is_none()) {
        return ventanas.iter().filter(|v| v.grupo.is_none()).filter_map(agotada).max();
    }
    let mut grupos = BTreeMap::new();
    for v in ventanas {
        let reinicio = grupos.entry(v.grupo.as_ref().map(|g| g.to_lowercase())).or_insert(None);
        *reinicio = agotada(v).max(*reinicio);
    }
    grupos.into_values().collect::<Option<Vec<i64>>>()?.into_iter().min()
}

fn limpias(ventanas: &[Ventana]) -> Vec<Ventana> {
    let validas = ventanas.iter().filter(|v| v.usado.is_finite());
    validas.map(|v| Ventana { usado: v.usado.clamp(0.0, 100.0), ..v.clone() }).collect()
}

fn ahora_en_segundos() -> i64 {
    ahora() / 1000
}

fn de_base(error: ErrorBase) -> ErrorCuotas {
    ErrorCuotas::Base(error.to_string())
}
