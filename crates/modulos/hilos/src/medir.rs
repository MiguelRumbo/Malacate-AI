//! Deduce el consumo y los tiempos de la conversación guardada.

use crate::Interno;
use crate::repositorio::SinMedir;
use contratos::aprendizaje::{Final, Hecho};
use contratos::avisos::Aviso;
use contratos::consumo::Medicion;
use contratos::hilos::{Contenido, Envio, Evento, Motivo};
use contratos::permisos::{Accion, Modo, Respuesta};
use contratos::reparto::{Preferencia, Tarea};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

impl Interno {
    /// Lo que no se pueda medir ahora se intenta al abrir la app.
    pub(crate) fn medir_pendientes(&self) {
        for SinMedir { turno, hilo, proyecto, envio, eligio } in self.repo.sin_medir().unwrap_or_default() {
            let Ok(eventos) = self.repo.eventos_de(turno) else { continue };
            let Some(medicion) = medir(turno, hilo, proyecto, envio.as_ref().and_then(|e| e.tarea), &eventos) else {
                continue;
            };
            if self.servicios.consumo.anotar(&medicion).is_err() || self.repo.medido(turno).is_err() {
                continue;
            }
            // Aprender es aparte: aunque falle o entre en pánico, el turno y su medición ya quedaron.
            let hecho = hecho(&medicion, envio.filter(|_| eligio && !self.es_ciego(hilo)), &eventos);
            let aprende = || self.servicios.aprendizaje.observar(&hecho);
            if matches!(catch_unwind(AssertUnwindSafe(aprende)), Ok(Ok(()))) {
                self.avisos.publicar(Aviso::Aprendido { proyecto });
            }
            self.calificar(hilo, false);
        }
    }
}

/// Lo que `aprendizaje` puede contar. Nada de esto sale del texto. `elegido`: el envío, si con él la persona eligió.
fn hecho(m: &Medicion, elegido: Option<Envio>, eventos: &[Evento]) -> Hecho {
    let regla = eventos.iter().find_map(|e| match &e.contenido {
        Contenido::Inicio { regla, .. } => regla.clone(),
        _ => None,
    });
    let motivo = eventos.iter().find_map(|e| match &e.contenido {
        Contenido::Interrumpido(motivo) => Some(motivo),
        _ => None,
    });
    let a_mano = elegido.filter(|e| e.ia == Some(m.ia)).map(|e| Preferencia {
        ia: m.ia,
        modelo: e.modelo,
        esfuerzo: e.esfuerzo,
    });
    Hecho {
        turno: m.turno,
        proyecto: m.proyecto,
        ia: m.ia,
        modelo: m.tokens.iter().find_map(|t| t.modelo.clone()).or(m.modelo.clone()),
        esfuerzo: m.esfuerzo.clone(),
        tarea: m.tarea,
        a_mano,
        regla,
        resultado: match motivo {
            None => Final::Termino,
            Some(Motivo::SinCuota { .. }) => Final::SinCuota,
            Some(Motivo::Detenido | Motivo::AppCerrada) => Final::Detenido,
            Some(Motivo::SinSesion | Motivo::Error(_)) => Final::Fallo,
        },
        cuando: m.fin,
    }
}

/// `None` si el turno sigue en marcha.
fn medir(turno: i64, hilo: i64, proyecto: i64, dicha: Option<Tarea>, eventos: &[Evento]) -> Option<Medicion> {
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
        if let Contenido::Inicio { ia, modelo, esfuerzo, modo, tarea, .. } = &evento.contenido {
            medicion = Some(Medicion {
                turno,
                hilo,
                proyecto,
                ia: *ia,
                modelo: modelo.clone(),
                esfuerzo: esfuerzo.clone(),
                modo: *modo,
                // Solo si cada escritura pregunta se sabe todo lo que cambió.
                tarea: dicha.or(*tarea).or_else(|| por_archivos(eventos).filter(|_| *modo == Modo::Preguntar)),
                inicio: evento.cuando,
                fin,
                primer_texto: None,
                espera_permiso: 0,
                espera_cuota: espero,
                tokens: Vec::new(),
                // La IA los dice al terminar: si la app se cerró antes, no se sabe.
                usos: (eventos[cierre].contenido != Contenido::Interrumpido(Motivo::AppCerrada)).then(Vec::new),
            });
        }
        let Some(medicion) = &mut medicion else { continue };
        match &evento.contenido {
            Contenido::Texto(_) if medicion.primer_texto.is_none() => {
                medicion.primer_texto = Some(evento.cuando - medicion.inicio);
            }
            Contenido::Consumo(consumo) => medicion.tokens.push(consumo.clone()),
            Contenido::Uso(uso) => medicion.usos.get_or_insert_default().push(uso.clone()),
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

/// Sin tarea dicha, solo se sabe si todo lo que cambió es documentación. No se lee texto ni se pregunta a un modelo.
fn por_archivos(eventos: &[Evento]) -> Option<Tarea> {
    let permitida = |id: i64| {
        eventos.iter().any(|e| {
            matches!(e.contenido, Contenido::PermisoResuelto { solicitud, respuesta: Respuesta::Permitida }
                if solicitud == id)
        })
    };
    let mut rutas: Vec<&Path> = Vec::new();
    for evento in eventos {
        match &evento.contenido {
            Contenido::Creados(creados) => rutas.extend(creados.iter().map(Path::new)),
            Contenido::Permiso(solicitud) if permitida(solicitud.id) => {
                if let Accion::Escribir { rutas: pedidas } = &solicitud.accion {
                    rutas.extend(pedidas.iter().map(|r| r.as_path()));
                }
            }
            _ => {}
        }
    }
    let documento =
        |ruta: &&Path| ruta.starts_with("docs") || ruta.extension().is_some_and(|e| e.eq_ignore_ascii_case("md"));
    (!rutas.is_empty() && rutas.iter().all(documento)).then_some(Tarea::Documentar)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use contratos::motores::{ClaseDeUso, Consumo, Ia, UsoAnotado};
    use contratos::permisos::Solicitud;

    fn eventos(lista: Vec<(i64, Contenido)>) -> Vec<Evento> {
        lista.into_iter().map(|(cuando, contenido)| Evento { numero: cuando, turno: 1, cuando, contenido }).collect()
    }

    fn inicio() -> Contenido {
        en_modo(Modo::Preguntar)
    }

    fn en_modo(modo: Modo) -> Contenido {
        Contenido::Inicio {
            ia: Ia::Claude,
            modelo: None,
            esfuerzo: None,
            modo,
            paquete: None,
            regla: None,
            tarea: None,
            nivel: None,
        }
    }

    #[test]
    fn rf_57_mide_un_turno_completo() {
        let permiso = |id| {
            let accion = Accion::Escribir { rutas: vec!["a".into()] };
            Contenido::Permiso(Solicitud {
                id,
                hilo: 1,
                accion,
                motivo: String::new(),
                creada: 0,
                recordable: false,
                programas: Vec::new(),
            })
        };
        let resuelto = |solicitud| Contenido::PermisoResuelto { solicitud, respuesta: Respuesta::Permitida };
        let consumo = Consumo { salida: Some(7), ..Consumo::default() };
        let uso = UsoAnotado {
            clase: ClaseDeUso::Skill,
            nombre: "recibos".into(),
            plugin: None,
            subagente: None,
            veces: 1,
            fallas: 0,
            herramientas: Vec::new(),
            tokens: None,
        };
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
            (4_800, Contenido::Uso(uso.clone())),
            (5_000, Contenido::Fin),
        ]);
        let m = medir(1, 1, 1, None, &turno).unwrap();
        assert_eq!((m.inicio, m.fin, m.primer_texto), (1_000, 5_000, Some(200)));
        assert_eq!((m.espera_cuota, m.espera_permiso, m.trabajo()), (600, 2_000, 2_000));
        assert_eq!((m.tokens, m.usos), (vec![consumo], Some(vec![uso])));
        assert_eq!(medir(1, 1, 1, None, &turno[..10]), None);
    }

    #[test]
    fn la_app_cerrada_no_cuenta_como_trabajo() {
        let turno = eventos(vec![
            (1_000, inicio()),
            (1_500, Contenido::Texto("a".into())),
            (900_000, Contenido::Interrumpido(Motivo::AppCerrada)),
        ]);
        let medicion = medir(1, 1, 1, None, &turno).unwrap();
        assert_eq!((medicion.fin, medicion.usos), (1_500, None));
    }

    #[test]
    fn rf_62_la_tarea_dicha_o_la_que_delatan_los_archivos() {
        let tarea = |dicha, contenidos: Vec<Contenido>| {
            let mut turno = vec![(1_000, inicio())];
            turno.extend(contenidos.into_iter().map(|c| (2_000, c)));
            turno.push((3_000, Contenido::Fin));
            medir(1, 1, 1, dicha, &eventos(turno)).unwrap().tarea
        };
        let creados = |rutas: &[&str]| Contenido::Creados(rutas.iter().map(|r| r.to_string()).collect());
        let pide = |id, ruta: &str| {
            let accion = Accion::Escribir { rutas: vec![ruta.into()] };
            Contenido::Permiso(Solicitud {
                id,
                hilo: 1,
                accion,
                motivo: String::new(),
                creada: 0,
                recordable: false,
                programas: Vec::new(),
            })
        };
        let resuelto = |solicitud, respuesta| Contenido::PermisoResuelto { solicitud, respuesta };
        let documentar = Some(Tarea::Documentar);
        assert_eq!(tarea(None, vec![creados(&["docs/plan.txt", "LEEME.MD"])]), documentar);
        assert_eq!(tarea(Some(Tarea::Depurar), vec![creados(&["a.md"])]), Some(Tarea::Depurar));
        assert_eq!(tarea(None, vec![creados(&["a.md", "src/main.rs"])]), None);
        assert_eq!(tarea(None, vec![creados(&["misdocs/a.txt"])]), None);
        assert_eq!(tarea(None, vec![]), None);
        // En Auto pudo cambiar código sin preguntar.
        let auto = eventos(vec![(1, en_modo(Modo::Auto)), (2, creados(&["a.md"])), (3, Contenido::Fin)]);
        assert_eq!(medir(1, 1, 1, None, &auto).unwrap().tarea, None);
        // Lo que se permitió escribir cuenta; lo negado no cambió nada.
        let permitido = vec![pide(1, "/p/nota.md"), resuelto(1, Respuesta::Permitida)];
        assert_eq!(tarea(None, permitido), documentar);
        let codigo = vec![pide(1, "/docs/p/a.rs"), resuelto(1, Respuesta::Permitida), creados(&["a.md"])];
        assert_eq!(tarea(None, codigo), None);
        assert_eq!(tarea(None, vec![pide(1, "a.rs"), resuelto(1, Respuesta::Negada), creados(&["a.md"])]), documentar);
    }
}
