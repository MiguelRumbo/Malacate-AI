//! Qué se puede aprender de los hechos. Sin efectos: decide con lo que recibe.

use contratos::aprendizaje::{Final, Hecho, Que};
use contratos::cuotas::CuotaDeIa;
use contratos::motores::Ia;
use contratos::proyectos::Reglas;
use contratos::reparto::{Origen, Preferencia, Tarea};

const DIA: i64 = 86_400_000;
const PLAZO: i64 = 14 * DIA;
const SEMANA: i64 = 7 * DIA;
/// Varios hilos que topan a la vez con el mismo límite son un solo corte.
const MISMO_CORTE: i64 = DIA / 24;
pub const CODIGO: [Tarea; 3] = [Tarea::Implementar, Tarea::Reorganizar, Tarea::Depurar];

/// Lo gastado de su ventana más llena, de 0 a 100; con un límite vigente, 100. `None`: no se sabe.
fn gastado(cuotas: &[CuotaDeIa], ia: Ia, cuando: i64) -> Option<f64> {
    let cuota = cuotas.iter().find(|c| c.ia == ia)?;
    if cuota.limite.is_some_and(|hasta| hasta > cuando / 1000) {
        return Some(100.0);
    }
    cuota.ventanas.iter().map(|v| v.usado).max_by(f64::total_cmp)
}

fn menos_gastada(cuotas: &[CuotaDeIa], ias: impl Iterator<Item = Ia>, cuando: i64) -> Option<(Ia, f64)> {
    ias.filter_map(|ia| Some((ia, gastado(cuotas, ia, cuando)?))).min_by(|a, b| a.1.total_cmp(&b.1))
}

/// A quién darle la documentación, y con cuántos casos.
pub fn documenta(hechos: &[Hecho], reglas: &Reglas, cuotas: &[CuotaDeIa], cuando: i64) -> Option<(Que, u32)> {
    if hechos.first().is_none_or(|primero| cuando - primero.cuando < PLAZO)
        || reglas.reparto.iter().any(|r| r.encendida && r.tareas.contains(&Tarea::Documentar))
    {
        return None;
    }
    let (ia, usado) = menos_gastada(cuotas, reglas.ias.iter().copied(), cuando)?;
    let otra_llena = reglas.ias.iter().any(|o| *o != ia && gastado(cuotas, *o, cuando).is_some_and(|g| g >= 70.0));
    let recientes: Vec<&Hecho> = hechos.iter().filter(|h| h.cuando > cuando - PLAZO).collect();
    let suyos = recientes.iter().filter(|h| h.ia == ia).count();
    (usado <= 30.0 && otra_llena && suyos * 10 < recientes.len())
        .then_some((Que::Documenta { ia }, recientes.len() as u32))
}

/// Lo que la persona eligió a mano, de lo último a lo primero. No cuenta lo que eligió mientras otra IA seguía sin
/// cuota: eso fue por necesidad.
fn a_mano(hechos: &[Hecho]) -> impl Iterator<Item = &Preferencia> {
    hechos.iter().enumerate().rev().filter_map(|(i, h)| {
        let elegida = h.a_mano.as_ref()?;
        let antes = || hechos[..i].iter().rev().take_while(|a| a.cuando > h.cuando - SEMANA);
        let agotada = |ia: Ia| antes().find(|a| a.ia == ia).is_some_and(|a| a.resultado == Final::SinCuota);
        let por_necesidad = [Ia::Claude, Ia::Codex, Ia::Antigravity].into_iter().any(|ia| ia != h.ia && agotada(ia));
        (!por_necesidad).then_some(elegida)
    })
}

/// De las cinco últimas veces, en tres eligió otra cosa: lo que se dejaba puesto ya estorba.
pub fn ya_no_prefiere(hechos: &[Hecho], puesta: &Preferencia) -> bool {
    a_mano(hechos).take(5).filter(|p| *p != puesta).count() >= 3
}

/// Las tres últimas veces que la persona eligió a mano, si fueron lo mismo.
pub fn prefiere(hechos: &[Hecho], reglas: &Reglas) -> Option<(Que, u32)> {
    let mut ultimas = a_mano(hechos);
    let primera = ultimas.next().filter(|p| reglas.ias.contains(&p.ia))?;
    let iguales = 1 + ultimas.take(2).filter(|p| *p == primera).count();
    (iguales == 3).then(|| (Que::Prefiere(primera.clone()), 3))
}

/// Con quién empezar el código en vez de `cansada`. `rechazadas`: parejas a las que ya se dijo que no.
pub fn programa(
    hechos: &[Hecho],
    reglas: &Reglas,
    cuotas: &[CuotaDeIa],
    cuando: i64,
    cansada: Ia,
    rechazadas: &[Que],
) -> Option<(Que, u32)> {
    let manda_la_persona = reglas
        .reparto
        .iter()
        .any(|r| r.encendida && r.origen == Origen::Persona && r.tareas.iter().any(|t| CODIGO.contains(t)));
    let mut ultimo = i64::MIN;
    let cortes = hechos
        .iter()
        .filter(|h| h.ia == cansada && h.resultado == Final::SinCuota && h.cuando > cuando - PLAZO)
        .filter(|h| {
            let otro = h.cuando.saturating_sub(ultimo) >= MISMO_CORTE;
            ultimo = h.cuando;
            otro
        })
        .count() as u32;
    if manda_la_persona || cortes < 3 {
        return None;
    }
    let suyo = gastado(cuotas, cansada, cuando)?;
    let libres = reglas
        .ias
        .iter()
        .copied()
        .filter(|ia| *ia != cansada && !rechazadas.contains(&Que::Programa { ia: *ia, cansada }));
    let (ia, usado) = menos_gastada(cuotas, libres, cuando)?;
    (usado < suyo).then_some((Que::Programa { ia, cansada }, cortes))
}
