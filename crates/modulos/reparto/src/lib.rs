//! Decide quién trabaja, con una función sin efectos.

use contratos::motores::Ia;
use contratos::reparto::*;

pub struct ModuloReparto;

impl Reparto for ModuloReparto {
    fn elegir(&self, caso: &Caso) -> Eleccion {
        if caso.permitidas.is_empty() {
            return Eleccion::SinPermitidas;
        }
        let sirven: Vec<Ia> = caso.permitidas.iter().copied().filter(|ia| caso.disponibles.contains(ia)).collect();
        let sigue = caso.actual.filter(|_| !caso.relevo.volver);
        let orden = || {
            let antes = [caso.pedida, sigue].into_iter().flatten().filter(|ia| sirven.contains(ia));
            antes.chain(sirven.iter().copied())
        };
        let Some(esperada) = orden().next() else { return Eleccion::SinModo };
        let hasta = |ia| caso.agotadas.iter().find(|(agotada, _)| *agotada == ia).map(|(_, hasta)| *hasta);
        let sin_cuota = |ia| hasta(ia).is_some() || caso.intentadas.contains(&ia);

        let Some(ia) = orden().find(|ia| !sin_cuota(*ia)) else {
            let vuelve = sirven.iter().filter_map(|ia| Some((hasta(*ia)?, *ia))).min_by_key(|(hasta, _)| *hasta);
            return match vuelve {
                Some((hasta, ia)) if caso.relevo.esperar => Eleccion::Espera { ia, hasta },
                otra => Eleccion::SinCuota { reinicio: otra.map(|(hasta, _)| hasta) },
            };
        };
        let de = caso.actual.unwrap_or(esperada);
        let por_que = if caso.pedida == Some(ia) {
            PorQue::APeticion
        } else if sin_cuota(de) {
            PorQue::SinCuota
        } else {
            PorQue::Reglas
        };
        if ia != de && por_que == PorQue::SinCuota && !caso.relevo.solo {
            return Eleccion::Pregunta;
        }
        Eleccion::Trabaja { ia, releva: (ia != de).then_some((de, por_que)) }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use Ia::*;
    use contratos::proyectos::Relevo;

    fn caso() -> Caso {
        Caso {
            permitidas: vec![Claude, Codex, Antigravity],
            disponibles: vec![Antigravity, Claude, Codex],
            agotadas: vec![],
            intentadas: vec![],
            actual: Some(Claude),
            pedida: None,
            relevo: Relevo::default(),
        }
    }

    fn trabaja(ia: Ia) -> Eleccion {
        Eleccion::Trabaja { ia, releva: None }
    }

    fn releva(ia: Ia, de: Ia, por_que: PorQue) -> Eleccion {
        Eleccion::Trabaja { ia, releva: Some((de, por_que)) }
    }

    #[test]
    fn tabla_de_casos() {
        let casos = [
            ("sigue la misma", caso(), trabaja(Claude)),
            ("la primera vez, la primera de la lista", Caso { actual: None, ..caso() }, trabaja(Claude)),
            (
                "RF-15: sin cuota sigue la próxima",
                Caso { agotadas: vec![(Claude, 90)], ..caso() },
                releva(Codex, Claude, PorQue::SinCuota),
            ),
            (
                "sin hora de reinicio también",
                Caso { intentadas: vec![Claude], ..caso() },
                releva(Codex, Claude, PorQue::SinCuota),
            ),
            (
                "RF-11: una IA fuera de la lista nunca entra",
                Caso { permitidas: vec![Claude], agotadas: vec![(Claude, 90)], ..caso() },
                Eleccion::Espera { ia: Claude, hasta: 90 },
            ),
            (
                "tampoco si la pide un mensaje viejo",
                Caso { permitidas: vec![Claude], pedida: Some(Codex), ..caso() },
                trabaja(Claude),
            ),
            (
                "quitar a la que trabajaba la releva",
                Caso { permitidas: vec![Codex], ..caso() },
                releva(Codex, Claude, PorQue::Reglas),
            ),
            (
                "una sin ese modo se salta",
                Caso { disponibles: vec![Claude, Antigravity], agotadas: vec![(Claude, 90)], ..caso() },
                releva(Antigravity, Claude, PorQue::SinCuota),
            ),
            (
                "RF-16: la que pide la persona",
                Caso { pedida: Some(Codex), ..caso() },
                releva(Codex, Claude, PorQue::APeticion),
            ),
            ("pedir la misma no es un relevo", Caso { pedida: Some(Claude), ..caso() }, trabaja(Claude)),
            (
                "la pedida sin cuota cede el paso",
                Caso { pedida: Some(Codex), agotadas: vec![(Codex, 90)], ..caso() },
                trabaja(Claude),
            ),
            ("no regresa sola a la primera", Caso { actual: Some(Codex), ..caso() }, trabaja(Codex)),
            (
                "salvo que el proyecto lo pida",
                Caso { actual: Some(Codex), relevo: Relevo { volver: true, ..Relevo::default() }, ..caso() },
                releva(Claude, Codex, PorQue::Reglas),
            ),
            (
                "RF-18: espera el reinicio más cercano",
                Caso { agotadas: vec![(Claude, 90), (Codex, 50), (Antigravity, 70)], ..caso() },
                Eleccion::Espera { ia: Codex, hasta: 50 },
            ),
            (
                "no espera si el proyecto no quiere",
                Caso {
                    agotadas: vec![(Claude, 90), (Codex, 50), (Antigravity, 70)],
                    relevo: Relevo { esperar: false, ..Relevo::default() },
                    ..caso()
                },
                Eleccion::SinCuota { reinicio: Some(50) },
            ),
            (
                "sin ninguna hora no hay a qué esperar",
                Caso { intentadas: vec![Claude, Codex, Antigravity], ..caso() },
                Eleccion::SinCuota { reinicio: None },
            ),
            (
                "pregunta antes de cambiar si el proyecto lo pide",
                Caso { agotadas: vec![(Claude, 90)], relevo: Relevo { solo: false, ..Relevo::default() }, ..caso() },
                Eleccion::Pregunta,
            ),
            (
                "agotada desde el primer mensaje",
                Caso { actual: None, agotadas: vec![(Claude, 90)], ..caso() },
                releva(Codex, Claude, PorQue::SinCuota),
            ),
            ("ninguna ofrece el modo", Caso { disponibles: vec![], ..caso() }, Eleccion::SinModo),
            ("proyecto sin IAs", Caso { permitidas: vec![], ..caso() }, Eleccion::SinPermitidas),
        ];
        for (nombre, caso, esperado) in casos {
            assert_eq!(ModuloReparto.elegir(&caso), esperado, "{nombre}");
        }
    }
}
