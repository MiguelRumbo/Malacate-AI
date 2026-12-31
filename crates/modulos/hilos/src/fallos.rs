//! Cuándo una IA se atoró en una conversación. Solo mira cómo acabaron sus turnos, nunca el texto. Ver el ADR 0068.

use crate::Interno;
use contratos::balanceador::Nivel;
use contratos::hilos::{Contenido, ErrorHilos, Hilo, Motivo};
use contratos::motores::Ia;
use contratos::reparto::Tarea;

/// Los turnos que se leen hacia atrás.
pub(crate) const TURNOS: u32 = 12;

/// Un turno ya cerrado, con solo los eventos que dicen cómo acabó.
pub(crate) struct Acabado {
    pub ia: Ia,
    /// Lo hizo un revisor, fuera de la conversación.
    pub aparte: bool,
    pub eventos: Vec<Contenido>,
}

/// Los fallos seguidos de la última IA que trabajó. `turnos`: del más nuevo al más viejo.
pub(crate) fn seguidos(turnos: &[Acabado]) -> u8 {
    let mut fallos = 0;
    let mut mal_revisado = false;
    let mut ultima = None;
    for turno in turnos {
        let dictamen = turno.eventos.iter().find_map(|e| match e {
            Contenido::Dictamen(d) => Some(d.bien),
            _ => None,
        });
        // Revisar no es hacer el trabajo: cuenta contra el turno de antes.
        if dictamen.is_some() || turno.aparte {
            mal_revisado |= dictamen == Some(false);
            continue;
        }
        if *ultima.get_or_insert(turno.ia) != turno.ia {
            break;
        }
        let deshecho = turno.eventos.iter().rev().find_map(|e| match e {
            Contenido::Deshecho { .. } => Some(true),
            Contenido::Rehecho => Some(false),
            _ => None,
        });
        let error = turno.eventos.iter().any(|e| matches!(e, Contenido::Interrumpido(Motivo::Error(_))));
        let mal = error || mal_revisado || deshecho == Some(true);
        // Detenerlo, cerrar la app o quedarse sin cuota o sin sesión no dice nada del trabajo.
        let acabo = turno.eventos.contains(&Contenido::Fin);
        if mal {
            fallos += 1;
        } else if acabo {
            break;
        }
        mal_revisado = false;
    }
    fallos
}

impl Interno {
    /// Lo que la persona agrega en un hilo propio es parte de su trabajo, salvo tras una revisión.
    pub(crate) fn trabajo_del_hilo(&self, hilo: &Hilo) -> Result<Option<(Tarea, Option<Nivel>)>, ErrorHilos> {
        if hilo.copia.is_none() || hilo.padre.is_some() {
            return Ok(None);
        }
        self.repo.ultimo_trabajo(hilo.id)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use contratos::hilos::Dictamen;

    fn turno(ia: Ia, eventos: Vec<Contenido>) -> Acabado {
        Acabado { ia, aparte: false, eventos }
    }

    #[test]
    fn rf_127_que_cuenta_como_fallo() {
        let error = || Contenido::Interrumpido(Motivo::Error("x".into()));
        let deshecho = || Contenido::Deshecho { archivos: 1 };
        let bien = || turno(Ia::Claude, vec![Contenido::Fin]);
        let falla = || turno(Ia::Claude, vec![error()]);
        let revision = |bien| Acabado {
            ia: Ia::Codex,
            aparte: true,
            eventos: vec![Contenido::Dictamen(Dictamen { bien, hallazgos: vec![] }), Contenido::Fin],
        };
        let detenido = || turno(Ia::Claude, vec![Contenido::Interrumpido(Motivo::Detenido)]);
        let casos = [
            ("nada", vec![], 0),
            ("dos errores", vec![falla(), falla(), bien()], 2),
            ("uno bueno corta la cuenta", vec![falla(), bien(), falla()], 1),
            ("los de otra IA no cuentan", vec![falla(), turno(Ia::Codex, vec![error()])], 1),
            ("deshacer es un fallo", vec![turno(Ia::Claude, vec![Contenido::Fin, deshecho()]), falla()], 2),
            ("rehacer lo quita", vec![turno(Ia::Claude, vec![Contenido::Fin, deshecho(), Contenido::Rehecho])], 0),
            ("dos revisiones con correcciones", vec![revision(false), bien(), revision(false), bien()], 2),
            ("la segunda salió bien", vec![revision(true), bien(), revision(false), bien()], 0),
            ("detenerlo ni suma ni corta", vec![falla(), detenido(), falla()], 2),
            (
                "sin cuota tampoco",
                vec![turno(Ia::Claude, vec![Contenido::Interrumpido(Motivo::SinCuota { reinicio: None })])],
                0,
            ),
        ];
        for (nombre, turnos, esperado) in casos {
            assert_eq!(seguidos(&turnos), esperado, "{nombre}");
        }
    }
}
