//! Si el trabajo de cada turno quedó bien o mal, por lo que pasó después: nunca por lo que dice la IA. Ver el ADR 0069.

use crate::Interno;
use contratos::aprendizaje::Calificado;
use contratos::balanceador::Nivel;
use contratos::hilos::{Contenido, ErrorHilos};
use contratos::motores::Ia;
use contratos::reparto::Tarea;

/// Los turnos que se miran hacia atrás.
const TURNOS: u32 = 30;

pub(crate) struct Turno {
    pub id: i64,
    /// Milisegundos Unix del último evento.
    pub cuando: i64,
    /// Lo hizo un revisor, fuera de la conversación.
    pub aparte: bool,
    pub deshecho: bool,
    pub eventos: Vec<Contenido>,
}

struct Trabajo {
    ia: Ia,
    modelo: String,
    esfuerzo: Option<String>,
    tarea: Tarea,
    nivel: Nivel,
}

impl Turno {
    /// `None`: no se sabe qué trabajo era o con qué modelo, o fue una revisión.
    fn trabajo(&self) -> Option<Trabajo> {
        let usado = self.eventos.iter().find_map(|e| match e {
            Contenido::Consumo(c) => c.modelo.clone(),
            _ => None,
        });
        self.eventos.iter().find_map(|e| match e {
            Contenido::Inicio { ia, modelo, esfuerzo, tarea: Some(tarea), nivel, .. } if *tarea != Tarea::Revisar => {
                Some(Trabajo {
                    ia: *ia,
                    // El que dice haber usado: «opus» cambia de modelo con el tiempo.
                    modelo: usado.clone().or(modelo.clone())?,
                    esfuerzo: esfuerzo.clone(),
                    tarea: *tarea,
                    nivel: nivel.unwrap_or(Nivel::de(*tarea)),
                })
            }
            _ => None,
        })
    }

    fn dictamen(&self) -> Option<bool> {
        self.eventos.iter().find_map(|e| match e {
            Contenido::Dictamen(d) => Some(d.bien),
            _ => None,
        })
    }
}

/// De los que se sabe algo, si quedó bien. `turnos`: del más viejo al más nuevo. `juntado`: ya está en el proyecto.
///
/// Un error del programa, detenerlo o quedarse sin cuota no dicen nada de la calidad del trabajo.
fn como_quedaron(turnos: &[Turno], juntado: bool) -> Vec<(usize, bool)> {
    let mut saldo: Vec<(usize, bool)> = Vec::new();
    let mut revisado = None;
    let mut buenas: Vec<(Ia, String, Option<String>)> = Vec::new();
    for (i, turno) in turnos.iter().enumerate().rev() {
        if turno.aparte || turno.dictamen().is_some() {
            // La última revisión de ese trabajo es la que vale.
            revisado = revisado.or(turno.dictamen());
            continue;
        }
        let dicho = revisado.take();
        let Some(suyo) = turno.trabajo() else { continue };
        let acabo = turno.eventos.contains(&Contenido::Fin);
        let quien = (suyo.ia, suyo.modelo, suyo.esfuerzo);
        if turno.deshecho || (acabo && dicho == Some(false)) {
            saldo.push((i, false));
        } else if acabo && (dicho == Some(true) || (juntado && !buenas.contains(&quien))) {
            saldo.push((i, true));
            buenas.push(quien);
        }
    }
    saldo.reverse();
    saldo
}

impl Interno {
    /// Un fallo aquí no se le muestra a nadie: solo se aprende menos.
    pub(crate) fn calificar(&self, hilo: i64, juntado: bool) {
        let _ = self.anotar_calificaciones(hilo, juntado);
    }

    fn anotar_calificaciones(&self, hilo: i64, juntado: bool) -> Result<(), ErrorHilos> {
        if self.es_ciego(hilo) {
            return Ok(());
        }
        let proyecto = self.repo.hilo(hilo)?.proyecto;
        let turnos = self.repo.para_calificar(hilo, TURNOS)?;
        for (i, bien) in como_quedaron(&turnos, juntado) {
            let turno = &turnos[i];
            let Some(Trabajo { ia, modelo, esfuerzo, tarea, nivel }) = turno.trabajo() else { continue };
            let (turno, cuando) = (turno.id, turno.cuando);
            let calificado = Calificado { turno, proyecto, ia, modelo, esfuerzo, tarea, nivel, bien, cuando };
            let _ = self.servicios.aprendizaje.calificar(&calificado);
        }
        Ok(())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use contratos::hilos::{Dictamen, Motivo};
    use contratos::permisos::Modo;

    fn turno(modelo: &str, tarea: Tarea, mas: Vec<Contenido>) -> Turno {
        let inicio = Contenido::Inicio {
            ia: Ia::Claude,
            modelo: Some(modelo.into()),
            esfuerzo: None,
            modo: Modo::Auto,
            paquete: None,
            regla: None,
            tarea: Some(tarea),
            nivel: None,
        };
        let eventos = [inicio].into_iter().chain(mas).collect();
        Turno { id: 1, cuando: 1, aparte: false, deshecho: false, eventos }
    }

    #[test]
    fn rf_131_que_dice_si_quedo_bien() {
        let bien = |modelo| turno(modelo, Tarea::Implementar, vec![Contenido::Fin]);
        let deshecho = || Turno { deshecho: true, ..bien("a") };
        let revision = |bien| {
            let dictamen = Contenido::Dictamen(Dictamen { bien, hallazgos: vec![] });
            turno("b", Tarea::Revisar, vec![dictamen, Contenido::Fin])
        };
        let falla = |motivo| turno("a", Tarea::Implementar, vec![Contenido::Interrumpido(motivo)]);
        let casos = [
            ("terminar no dice nada", vec![bien("a")], false, vec![]),
            (
                "juntarlo, sí, del último de cada quien",
                vec![bien("a"), bien("a"), bien("b")],
                true,
                vec![(1, true), (2, true)],
            ),
            ("deshacerlo", vec![deshecho()], false, vec![(0, false)]),
            ("deshecho y juntado", vec![deshecho(), bien("a")], true, vec![(0, false), (1, true)]),
            (
                "la revisión cuenta contra el turno de antes",
                vec![bien("a"), revision(false), bien("a"), revision(true)],
                false,
                vec![(0, false), (2, true)],
            ),
            (
                "de dos revisiones vale la última",
                vec![bien("a"), revision(false), revision(true)],
                false,
                vec![(0, true)],
            ),
            ("un error del programa no", vec![falla(Motivo::Error("x".into()))], true, vec![]),
            ("ni quedarse sin cuota", vec![falla(Motivo::SinCuota { reinicio: None })], true, vec![]),
        ];
        for (nombre, turnos, juntado, esperado) in casos {
            assert_eq!(como_quedaron(&turnos, juntado), esperado, "{nombre}");
        }
    }
}
