//! Empieza a su hora lo que la persona programó. No abre hilos ni aprueba nada: eso es de `hilos` y `pipelines`.
//! Ver el ADR 0030.

mod manos;
mod repositorio;
mod vigias;

use contratos::agenda::*;
use contratos::avisos::Aviso;
use contratos::permisos::Modo;
use nucleo::{Avisos, Base, ErrorBase, leer_ajustes, tapar};
use repositorio::Fila;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

pub use manos::{Abierta, Manos, Mias};
pub use vigias::Visto;

/// Cada cuánto mira la hora.
const RONDA: Duration = Duration::from_secs(15);
/// Lo más tarde que empieza, en milisegundos. Pasado eso ya no es la hora que se eligió.
const TARDE: i64 = 60 * 60 * 1000;
/// El hilo lleva además el día.
const TITULO: usize = 70;
const OBJETIVO: usize = 8_000;

pub type Reloj = dyn Fn() -> i64 + Send + Sync;

pub struct ModuloAgenda {
    base: Base,
    avisos: Avisos,
    manos: Box<dyn Manos>,
    reloj: Box<Reloj>,
    /// Empezar algo, de una en una. Dentro, si ya se cerró.
    turno: Mutex<bool>,
    alto: Condvar,
}

fn de_base(error: ErrorBase) -> ErrorAgenda {
    ErrorAgenda::Base(error.to_string())
}

fn libre<T>(candado: &Mutex<T>) -> MutexGuard<'_, T> {
    candado.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ModuloAgenda {
    /// `reloj`: milisegundos Unix. No empieza nada hasta `vigilar`.
    pub fn abrir(base: Base, avisos: Avisos, manos: Box<dyn Manos>, reloj: Box<Reloj>) -> Result<Self, ErrorAgenda> {
        repositorio::migrar(&base).map_err(de_base)?;
        repositorio::cortar(&base).map_err(de_base)?;
        Ok(Self { base, avisos, manos, reloj, turno: Mutex::new(false), alto: Condvar::new() })
    }

    pub fn vigilar(self: &Arc<Self>) {
        self.cada_ronda(Self::revisar);
        // Aparte: preguntarle a GitHub tarda, y una cita empieza a su hora.
        self.cada_ronda(Self::revisar_pulls);
    }

    fn cada_ronda(self: &Arc<Self>, que: fn(&Self)) {
        let debil = Arc::downgrade(self);
        thread::spawn(move || {
            while let Some(yo) = debil.upgrade() {
                que(&yo);
                let cerrada = libre(&yo.turno);
                if yo.alto.wait_timeout_while(cerrada, RONDA, |c| !*c).is_ok_and(|(c, _)| *c) {
                    return;
                }
            }
        });
    }

    /// Empieza lo que ya toca y anota lo que se saltó.
    pub fn revisar(&self) {
        let cerrada = libre(&self.turno);
        if *cerrada {
            return;
        }
        // Una que falla no impide las demás, y en la siguiente ronda se intenta otra vez.
        for fila in repositorio::todas(&self.base).unwrap_or_default().iter().filter(|f| f.cita.encendida) {
            let _ = self.le_toca(fila);
        }
    }

    fn le_toca(&self, fila: &Fila) -> Result<(), ErrorAgenda> {
        let ahora = (self.reloj)();
        let Some(tocaba) = repositorio::tocaba(&self.base, fila, ahora).map_err(de_base)? else { return Ok(()) };
        let como = if !leer_ajustes(&self.base).map_err(de_base)?.agenda {
            ComoFue::Apagada
        } else if ahora - tocaba > TARDE {
            ComoFue::Cerrada
        } else if self.ocupada(fila) {
            ComoFue::SigueOtra
        } else {
            ComoFue::Empezando
        };
        // Se anota antes de empezar: si la app se corta aquí, no empieza dos veces.
        let vez = repositorio::pasar(&self.base, fila, tocaba, &como).map_err(de_base)?;
        if como == ComoFue::Empezando {
            self.lanzar(fila, vez, tocaba)?;
        }
        self.avisos.publicar(Aviso::Agenda);
        Ok(())
    }

    fn ocupada(&self, fila: &Fila) -> bool {
        fila.ultima.as_ref().is_some_and(|abierta| self.manos.sigue(fila.cita.proyecto, abierta))
    }

    fn lanzar(&self, fila: &Fila, vez: i64, cuando: i64) -> Result<(), ErrorAgenda> {
        self.avisos.publicar(Aviso::Agenda);
        let programa = &fila.cita.programa;
        let dia = repositorio::dia(&self.base, cuando).map_err(de_base)?;
        let (como, abierta) =
            match self.manos.empezar(fila.cita.proyecto, programa, format!("{} {dia}", programa.titulo)) {
                Ok(abierta) => (ComoFue::Empezo, abierta),
                Err(por_que) => (por_que, Abierta::default()),
            };
        repositorio::anotar(&self.base, vez, &como, &abierta).map_err(de_base)
    }

    fn revisado(&self, programa: &Programa) -> Result<Programa, ErrorAgenda> {
        let titulo = programa.titulo.split_whitespace().collect::<Vec<_>>().join(" ");
        let objetivo = programa.objetivo.trim().to_string();
        if titulo.is_empty() || objetivo.is_empty() {
            return Err(ErrorAgenda::TextoVacio);
        }
        if titulo.chars().count() > TITULO || objetivo.chars().count() > OBJETIVO {
            return Err(ErrorAgenda::MuyLargo);
        }
        if tapar(&titulo) != titulo || tapar(&objetivo) != objetivo {
            return Err(ErrorAgenda::ConSecreto);
        }
        if programa.modo == Modo::SinFreno {
            return Err(ErrorAgenda::SinFreno);
        }
        let cuando = match &programa.cuando {
            Cuando::Dias(dias) => {
                let mut dias = dias.clone();
                dias.sort_unstable();
                dias.dedup();
                if dias.is_empty() || dias.iter().any(|d| *d > 6) {
                    return Err(ErrorAgenda::SinHora);
                }
                Cuando::Dias(dias)
            }
            Cuando::Fecha(fecha) if repositorio::es_fecha(&self.base, fecha).map_err(de_base)? => {
                Cuando::Fecha(fecha.clone())
            }
            Cuando::Fecha(_) => return Err(ErrorAgenda::SinHora),
        };
        if programa.hora >= 24 * 60 {
            return Err(ErrorAgenda::SinHora);
        }
        Ok(Programa { titulo, objetivo, cuando, ..programa.clone() })
    }

    /// Falla si es de una sola vez y ya pasó.
    fn por_venir(&self, programa: &Programa, ahora: i64) -> Result<(), ErrorAgenda> {
        let sigue = repositorio::siguiente(&self.base, programa, ahora).map_err(de_base)?;
        sigue.map(drop).ok_or(ErrorAgenda::YaPaso)
    }

    fn fila(&self, id: i64) -> Result<Fila, ErrorAgenda> {
        repositorio::una(&self.base, id).map_err(de_base)?.ok_or(ErrorAgenda::NoExiste)
    }

    fn cita(&self, id: i64) -> Result<Cita, ErrorAgenda> {
        self.armar(self.fila(id)?)
    }

    fn armar(&self, Fila { mut cita, desde, .. }: Fila) -> Result<Cita, ErrorAgenda> {
        if cita.encendida {
            let desde = desde.max((self.reloj)());
            cita.sigue = repositorio::siguiente(&self.base, &cita.programa, desde).map_err(de_base)?;
        }
        Ok(cita)
    }

    fn cambio(&self, id: i64) -> Result<Cita, ErrorAgenda> {
        self.avisos.publicar(Aviso::Agenda);
        self.cita(id)
    }
}

impl Agenda for ModuloAgenda {
    fn todas(&self) -> Result<Vec<Cita>, ErrorAgenda> {
        repositorio::todas(&self.base).map_err(de_base)?.into_iter().map(|f| self.armar(f)).collect()
    }

    fn crear(&self, proyecto: i64, programa: &Programa) -> Result<Cita, ErrorAgenda> {
        let (programa, ahora) = (self.revisado(programa)?, (self.reloj)());
        self.por_venir(&programa, ahora)?;
        self.cambio(repositorio::crear(&self.base, proyecto, &programa, ahora).map_err(de_base)?)
    }

    fn cambiar(&self, id: i64, programa: &Programa) -> Result<Cita, ErrorAgenda> {
        let _turno = libre(&self.turno);
        let (programa, ahora, cita) = (self.revisado(programa)?, (self.reloj)(), self.fila(id)?.cita);
        // Una de una sola vez se apagó sola: con otra hora vuelve a valer.
        let otra = matches!(programa.cuando, Cuando::Fecha(_))
            && (&programa.cuando, programa.hora) != (&cita.programa.cuando, cita.programa.hora);
        let encendida = cita.encendida || otra;
        if encendida {
            self.por_venir(&programa, ahora)?;
        }
        repositorio::cambiar(&self.base, id, &programa, encendida, ahora).map_err(de_base)?;
        self.cambio(id)
    }

    fn encender(&self, id: i64, encendida: bool) -> Result<Cita, ErrorAgenda> {
        let _turno = libre(&self.turno);
        let (programa, ahora) = (self.fila(id)?.cita.programa, (self.reloj)());
        if encendida {
            self.por_venir(&programa, ahora)?;
        }
        repositorio::cambiar(&self.base, id, &programa, encendida, ahora).map_err(de_base)?;
        self.cambio(id)
    }

    fn quitar(&self, id: i64) -> Result<(), ErrorAgenda> {
        let _turno = libre(&self.turno);
        self.fila(id)?;
        repositorio::quitar(&self.base, id).map_err(de_base)?;
        self.avisos.publicar(Aviso::Agenda);
        Ok(())
    }

    fn empezar(&self, id: i64) -> Result<Cita, ErrorAgenda> {
        let cerrada = libre(&self.turno);
        let fila = self.fila(id)?;
        if *cerrada || !leer_ajustes(&self.base).map_err(de_base)?.agenda {
            return Err(ErrorAgenda::Apagada);
        }
        if self.ocupada(&fila) {
            return Err(ErrorAgenda::YaVa);
        }
        let ahora = (self.reloj)();
        let vez = repositorio::sumar(&self.base, id, ahora, &ComoFue::Empezando).map_err(de_base)?;
        self.lanzar(&fila, vez, ahora)?;
        self.cambio(id)
    }

    fn vigias(&self) -> Result<Vec<Vigia>, ErrorAgenda> {
        Ok(repositorio::vigias(&self.base).map_err(de_base)?.into_iter().map(|f| f.vigia).collect())
    }

    fn encargar_pull(&self, proyecto: i64, hilo: i64, numero: u64) -> Result<Vigia, ErrorAgenda> {
        ModuloAgenda::encargar_pull(self, proyecto, hilo, numero)
    }

    fn soltar_pull(&self, hilo: i64) -> Result<(), ErrorAgenda> {
        repositorio::soltar(&self.base, hilo).map_err(de_base)?;
        self.avisos.publicar(Aviso::Agenda);
        Ok(())
    }

    /// Espera a que acabe de abrirse lo que ya estaba empezando.
    fn cerrar(&self) {
        *libre(&self.turno) = true;
        self.alto.notify_all();
    }
}
