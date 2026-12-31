//! La prueba con las IAs de la persona: pocas preguntas a muchas combinaciones y, a las que van bien, más. Ver el ADR 0069.

use crate::banco::{self, Azar, ESQUEMA, Pregunta};
use contratos::balanceador::{AVISO_DE_AFINAR, Afinado, PlanDeAfinar, Probada};
use contratos::motores::{Decision, ErrorMotor, EventoMotor, Ia, Motor, Pedido};
use contratos::permisos::Modo;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

const PASO: Duration = Duration::from_millis(200);
const PLAZO: Duration = Duration::from_secs(5 * 60);
/// Cuántas combinaciones trabajan a la vez.
const A_LA_VEZ: usize = 3;
const LARGO: usize = 64 * 1024;

/// Cada vuelta: cuántas combinaciones siguen y cuántas preguntas contesta cada una. En cada una se gasta la mitad de lo
/// que queda y se va la mitad de las combinaciones.
pub fn vueltas(hay: usize, tope: u32) -> Vec<(usize, usize)> {
    let mut quedan = hay.min(if tope >= 30 { 8 } else { 4 });
    let mut tope = tope as usize;
    let mut salida = Vec::new();
    while quedan >= 2 {
        let ultima = quedan == 2;
        let cuantas = if ultima { tope / quedan } else { (tope / (2 * quedan)).max(1) };
        if cuantas == 0 || cuantas * quedan > tope {
            break;
        }
        salida.push((quedan, cuantas));
        tope -= cuantas * quedan;
        if ultima {
            break;
        }
        quedan = quedan.div_ceil(2);
    }
    salida
}

/// `combinaciones`: de la que más conviene probar a la que menos.
pub fn plan(mut combinaciones: Vec<Probada>, tope: u32) -> PlanDeAfinar {
    let vueltas = vueltas(combinaciones.len(), tope);
    combinaciones.truncate(vueltas.first().map_or(0, |v| v.0));
    PlanDeAfinar {
        mensajes: vueltas.iter().map(|(n, k)| (n * k) as u32).sum(),
        combinaciones,
        aviso: AVISO_DE_AFINAR.into(),
    }
}

pub struct Prueba<'a> {
    pub motores: &'a [Arc<dyn Motor>],
    /// De quién es el bloqueo con que trabajan.
    pub proyecto: i64,
    /// Una carpeta vacía: no hay nada del proyecto que leer.
    pub carpeta: &'a Path,
    pub parar: &'a AtomicBool,
    /// Cuántos mensajes van.
    pub contar: &'a (dyn Fn(u32) + Sync),
    /// Lo que se supo de una combinación con una pregunta.
    pub anotar: &'a (dyn Fn(&Probada, &Pregunta, bool) + Sync),
}

impl Prueba<'_> {
    pub fn correr(&self, plan: PlanDeAfinar, tope: u32, semilla: u64) -> Afinado {
        let mut azar = Azar::nuevo(semilla);
        let van = AtomicU32::new(0);
        let todas = Mutex::new(plan.combinaciones);
        let mut siguen: Vec<usize> = (0..todas.lock().unwrap_or_else(PoisonError::into_inner).len()).collect();
        for (quedan, cuantas) in vueltas(siguen.len(), tope) {
            siguen.truncate(quedan);
            // Las mismas para todas: si no, ganaría la que tuvo suerte.
            let preguntas = banco::preguntas(cuantas, &mut azar);
            for grupo in siguen.chunks(A_LA_VEZ) {
                thread::scope(|s| {
                    for i in grupo {
                        s.spawn(|| self.probar(&todas, *i, &preguntas, &van));
                    }
                });
            }
            let todas = todas.lock().unwrap_or_else(PoisonError::into_inner);
            siguen.retain(|i| todas[*i].fallo.is_none());
            // Empatadas, sigue primero la que iba mejor según lo publicado.
            siguen.sort_by_key(|i| (std::cmp::Reverse(todas[*i].bien * 1_000 / todas[*i].de.max(1)), *i));
            if self.parar.load(Ordering::SeqCst) {
                break;
            }
        }
        let mut combinaciones = todas.into_inner().unwrap_or_else(PoisonError::into_inner);
        combinaciones.sort_by_key(|p| (p.fallo.is_some(), std::cmp::Reverse((p.de, p.bien))));
        Afinado { mensajes: van.into_inner(), combinaciones, detenida: self.parar.load(Ordering::SeqCst) }
    }

    fn probar(&self, todas: &Mutex<Vec<Probada>>, cual: usize, preguntas: &[Pregunta], van: &AtomicU32) {
        let guardadas = || todas.lock().unwrap_or_else(PoisonError::into_inner);
        let quien = guardadas()[cual].clone();
        for pregunta in preguntas {
            // Sin cuota o sin sesión, las demás de esa IA tampoco podrían.
            if self.parar.load(Ordering::SeqCst) || guardadas()[cual].fallo.is_some() {
                return;
            }
            (self.contar)(van.fetch_add(1, Ordering::SeqCst) + 1);
            match self.preguntar(&quien, &pregunta.texto) {
                Ok(dicho) => {
                    let bien = banco::acierta(&dicho, &pregunta.respuesta);
                    (self.anotar)(&quien, pregunta, bien);
                    let suya = &mut guardadas()[cual];
                    suya.de += 1;
                    suya.bien += u32::from(bien);
                }
                Err(No::Detenida) => return,
                Err(No::Combinacion(que)) => guardadas()[cual].fallo = Some(que),
                Err(No::Ia(que)) => {
                    let mut todas = guardadas();
                    let suyas = todas.iter_mut().filter(|p| p.ia == quien.ia);
                    suyas.for_each(|p| p.fallo = Some(que.clone()));
                }
            }
        }
    }

    /// Lo que contestó. Todo lo que pida se niega: no le hace falta nada.
    fn preguntar(&self, quien: &Probada, texto: &str) -> Result<String, No> {
        let motor = self.motores.iter().find(|m| m.ia() == quien.ia);
        let motor = motor.ok_or_else(|| No::Ia("No está instalada.".into()))?;
        let mut sesion = motor.iniciar(Pedido {
            de_cuenta: Vec::new(),
            sin_archivos: false,
            proyecto: Some(self.proyecto),
            carpeta: self.carpeta.into(),
            mensaje: texto.into(),
            modo: Modo::Plan,
            modelo: Some(quien.modelo.clone()),
            esfuerzo: quien.esfuerzo.clone(),
            sesion_previa: None,
            ayudantes: None,
            filtro: None,
            skills: Vec::new(),
            ofrecidas: Vec::new(),
            lecturas: Vec::new(),
            imagenes: Vec::new(),
            formato: Some(ESQUEMA.into()),
            revisor: None,
        })?;
        let (desde, mut dicho, mut con_formato) = (Instant::now(), String::new(), None);
        loop {
            if self.parar.load(Ordering::SeqCst) {
                let _ = sesion.interrumpir();
                return Err(No::Detenida);
            }
            if desde.elapsed() > PLAZO {
                let _ = sesion.interrumpir();
                return Err(No::Combinacion("Tardó más de 5 minutos en contestar.".into()));
            }
            match sesion.siguiente(PASO)? {
                None => {}
                Some(EventoMotor::Permiso(p)) => {
                    let motivo = "Aquí no se usa ninguna herramienta. Contesta solo con el JSON.".into();
                    match sesion.responder(&p.id, Decision::Negar { motivo }) {
                        Ok(()) | Err(ErrorMotor::PermisoVencido) => {}
                        Err(e) => return Err(e.into()),
                    }
                }
                Some(EventoMotor::Texto(t)) if dicho.len() < LARGO => dicho.push_str(&t),
                Some(EventoMotor::ConFormato(json)) => con_formato = Some(json),
                Some(EventoMotor::Limite { .. }) => return Err(No::Ia("Se quedó sin cuota.".into())),
                Some(EventoMotor::Error(que)) => return Err(No::Combinacion(nucleo::tapar(&que))),
                Some(EventoMotor::Fin) => return Ok(con_formato.unwrap_or(dicho)),
                Some(_) => {}
            }
        }
    }
}

/// Por qué no hubo respuesta. No cuenta como mala: no dice nada de lo que sabe hacer.
enum No {
    Detenida,
    Combinacion(String),
    Ia(String),
}

impl From<ErrorMotor> for No {
    fn from(error: ErrorMotor) -> Self {
        match error {
            ErrorMotor::NoInstalado(_) | ErrorMotor::SinSesion => Self::Ia(error.to_string()),
            _ => Self::Combinacion(nucleo::tapar(&error.to_string())),
        }
    }
}

pub fn combinacion(ia: Ia, modelo: &str, nombre: &str, esfuerzo: Option<&String>) -> Probada {
    let esfuerzo = esfuerzo.cloned();
    Probada { ia, modelo: modelo.into(), nombre: nombre.into(), esfuerzo, bien: 0, de: 0, fallo: None }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_132_nunca_pasa_del_tope() {
        assert_eq!(vueltas(20, 32), [(8, 2), (4, 2), (2, 4)]);
        assert_eq!(vueltas(20, 16), [(4, 2), (2, 4)]);
        assert_eq!(vueltas(20, 64), [(8, 4), (4, 4), (2, 8)]);
        assert_eq!(vueltas(3, 16), [(3, 2), (2, 5)]);
        assert_eq!(vueltas(1, 32), []);
        for hay in 0..12 {
            for tope in 0..70 {
                let gasta: usize = vueltas(hay, tope).iter().map(|(n, k)| n * k).sum();
                assert!(gasta <= tope as usize, "{hay} {tope}");
            }
        }
    }
}
