//! Deduce el consumo y los tiempos de la conversación guardada.

use crate::Interno;
use contratos::consumo::Medicion;
use contratos::hilos::{Contenido, Evento, Motivo};

impl Interno {
    /// Lo que no se pueda medir ahora se intenta al abrir la app.
    pub(crate) fn medir_pendientes(&self) {
        for (turno, hilo, proyecto) in self.repo.sin_medir().unwrap_or_default() {
            let Ok(eventos) = self.repo.eventos_de(turno) else { continue };
            let Some(medicion) = medir(turno, hilo, proyecto, &eventos) else { continue };
            if self.servicios.consumo.anotar(&medicion).is_ok() {
                let _ = self.repo.medido(turno);
            }
        }
    }
}

/// `None` si el turno sigue en marcha.
fn medir(turno: i64, hilo: i64, proyecto: i64, eventos: &[Evento]) -> Option<Medicion> {
    let cierre = eventos.iter().position(|e| matches!(e.contenido, Contenido::Fin | Contenido::Interrumpido(_)))?;
    let fin = match eventos[cierre].contenido {
        // Ese aviso se escribe al volver a abrir la app, quizá días después.
        Contenido::Interrumpido(Motivo::AppCerrada) => eventos[..cierre]
            .iter()
            .rfind(|e| !matches!(e.contenido, Contenido::PermisoResuelto { .. }))
            .map_or(eventos[cierre].cuando, |e| e.cuando),
        _ => eventos[cierre].cuando,
    };
    let mut medicion = None;
    let mut espero = 0;
    let mut abiertos: Vec<i64> = Vec::new();
    let mut espera_desde = 0;
    for evento in &eventos[..cierre] {
        if let Contenido::Espero { desde } = evento.contenido {
            espero = evento.cuando - desde;
        }
        if let Contenido::Inicio { ia, modelo, esfuerzo, modo, .. } = &evento.contenido {
            medicion = Some(Medicion {
                turno,
                hilo,
                proyecto,
                ia: *ia,
                modelo: modelo.clone(),
                esfuerzo: esfuerzo.clone(),
                modo: *modo,
                inicio: evento.cuando,
                fin,
                primer_texto: None,
                espera_permiso: 0,
                espera_cuota: espero,
                tokens: Vec::new(),
            });
        }
        let Some(medicion) = &mut medicion else { continue };
        match &evento.contenido {
            Contenido::Texto(_) if medicion.primer_texto.is_none() => {
                medicion.primer_texto = Some(evento.cuando - medicion.inicio);
            }
            Contenido::Consumo(consumo) => medicion.tokens.push(consumo.clone()),
            Contenido::Permiso(solicitud) => {
                if abiertos.is_empty() {
                    espera_desde = evento.cuando;
                }
                abiertos.push(solicitud.id);
            }
            Contenido::PermisoResuelto { solicitud, .. } if abiertos.contains(solicitud) => {
                abiertos.retain(|id| id != solicitud);
                if abiertos.is_empty() {
                    medicion.espera_permiso += evento.cuando.min(fin) - espera_desde;
                }
            }
            _ => {}
        }
    }
    medicion
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use contratos::motores::{Consumo, Ia};
    use contratos::permisos::{Accion, Modo, Respuesta, Solicitud};

    fn eventos(lista: Vec<(i64, Contenido)>) -> Vec<Evento> {
        lista.into_iter().map(|(cuando, contenido)| Evento { numero: cuando, turno: 1, cuando, contenido }).collect()
    }

    fn inicio() -> Contenido {
        Contenido::Inicio { ia: Ia::Claude, modelo: None, esfuerzo: None, modo: Modo::Auto, paquete: None, regla: None }
    }

    #[test]
    fn rf_57_mide_un_turno_completo() {
        let permiso = |id| {
            let accion = Accion::Escribir { rutas: vec!["a".into()] };
            Contenido::Permiso(Solicitud { id, hilo: 1, accion, motivo: String::new(), creada: 0, recordable: false })
        };
        let resuelto = |solicitud| Contenido::PermisoResuelto { solicitud, respuesta: Respuesta::Permitida };
        let consumo = Consumo { salida: Some(7), ..Consumo::default() };
        let turno = eventos(vec![
            (1_000, Contenido::Espero { desde: 400 }),
            (1_000, inicio()),
            (1_200, Contenido::Texto("a".into())),
            (2_000, permiso(1)),
            (2_500, permiso(2)),
            (3_000, resuelto(1)),
            (4_000, resuelto(2)),
            (4_500, Contenido::Texto("b".into())),
            (4_800, Contenido::Consumo(consumo.clone())),
            (5_000, Contenido::Fin),
        ]);
        let m = medir(1, 1, 1, &turno).unwrap();
        assert_eq!((m.inicio, m.fin, m.primer_texto), (1_000, 5_000, Some(200)));
        assert_eq!((m.espera_cuota, m.espera_permiso, m.trabajo()), (600, 2_000, 2_000));
        assert_eq!(m.tokens, [consumo]);
        assert_eq!(medir(1, 1, 1, &turno[..9]), None);
    }

    #[test]
    fn la_app_cerrada_no_cuenta_como_trabajo() {
        let turno = eventos(vec![
            (1_000, inicio()),
            (1_500, Contenido::Texto("a".into())),
            (900_000, Contenido::Interrumpido(Motivo::AppCerrada)),
        ]);
        assert_eq!(medir(1, 1, 1, &turno).unwrap().fin, 1_500);
    }
}
