use contratos::avisos::Aviso;
use contratos::permisos::{Accion, ErrorPermisos, Lugar, Modo, Permisos, Respuesta, Veredicto};
use nucleo::{Avisos, Base};
use permisos::ModuloPermisos;
use std::path::{Path, PathBuf};
use std::sync::Barrier;
use std::sync::mpsc::Receiver;
use std::thread;
use std::time::Duration;
use tempfile::TempDir;

struct Mesa {
    carpeta: TempDir,
    base: Base,
    avisos: Avisos,
    permisos: ModuloPermisos,
}

impl Mesa {
    fn nueva() -> Mesa {
        let carpeta = tempfile::tempdir().unwrap();
        let base = Base::abrir(&carpeta.path().join("malacate.db")).unwrap();
        let avisos = Avisos::default();
        let permisos = ModuloPermisos::abrir(base.clone(), avisos.clone()).unwrap();
        Mesa { carpeta, base, avisos, permisos }
    }

    fn pedir(&self, hilo: i64) -> i64 {
        self.permisos.pedir(hilo, 1, &publicar(), "Publica cambios fuera de tu equipo", false, &[]).unwrap().id
    }

    fn sql(&self, orden: &str) {
        self.base.con(|c| c.execute_batch(orden)).unwrap();
    }
}

fn publicar() -> Accion {
    Accion::Ejecutar { comando: "git push".into(), carpeta: None }
}

fn recibidos(oyente: &Receiver<Aviso>) -> Vec<Aviso> {
    oyente.try_iter().collect()
}

#[test]
fn rf_20_guarda_completo_lo_que_la_persona_va_a_aprobar() {
    let mesa = Mesa::nueva();
    let accion = Accion::Ejecutar {
        comando: format!("echo '{}'\n\u{1b}[2K\u{202e}\u{2066} && git push", "x".repeat(100_000)),
        carpeta: Some(PathBuf::from("sub carpeta")),
    };
    let motivo = "Publica \u{202e}cambios'; DROP TABLE solicitudes;--";
    let pedida = mesa.permisos.pedir(7, 1, &accion, motivo, false, &[]).unwrap();

    assert_eq!((pedida.hilo, &pedida.accion, pedida.motivo.as_str()), (7, &accion, motivo));
    assert!(pedida.creada > 0);
    assert_eq!(mesa.permisos.pendientes().unwrap(), std::slice::from_ref(&pedida));
    assert_eq!(mesa.permisos.respuesta(pedida.id), Ok(None));
}

#[test]
fn rf_20_permitir_y_negar_se_guardan() {
    let mesa = Mesa::nueva();
    let (si, no) = (mesa.pedir(1), mesa.pedir(1));
    mesa.permisos.resolver(si, true).unwrap();
    mesa.permisos.resolver(no, false).unwrap();

    assert_eq!(mesa.permisos.respuesta(si), Ok(Some(Respuesta::Permitida)));
    assert_eq!(mesa.permisos.respuesta(no), Ok(Some(Respuesta::Negada)));
    assert_eq!(mesa.permisos.pendientes(), Ok(vec![]));
}

#[test]
fn rf_20_resolver_dos_veces_no_cambia_la_primera() {
    let mesa = Mesa::nueva();
    for (primera, queda) in [(true, Respuesta::Permitida), (false, Respuesta::Negada)] {
        let id = mesa.pedir(1);
        mesa.permisos.resolver(id, primera).unwrap();
        let oyente = mesa.avisos.escuchar();

        assert_eq!(mesa.permisos.resolver(id, !primera), Err(ErrorPermisos::YaResuelta));
        assert_eq!(mesa.permisos.resolver(id, primera), Err(ErrorPermisos::YaResuelta));
        mesa.permisos.vencer(None).unwrap();
        assert_eq!(mesa.permisos.respuesta(id), Ok(Some(queda)));
        assert_eq!(recibidos(&oyente), []);
    }
}

#[test]
fn rf_20_aprobar_una_vencida_no_permite_nada() {
    let mesa = Mesa::nueva();
    let id = mesa.pedir(1);
    mesa.permisos.vencer(Some(1)).unwrap();
    let oyente = mesa.avisos.escuchar();

    assert_eq!(mesa.permisos.resolver(id, true), Err(ErrorPermisos::Vencida));
    assert_eq!(mesa.permisos.respuesta(id), Ok(Some(Respuesta::Vencida)));
    assert_eq!(recibidos(&oyente), []);
}

#[test]
fn rf_20_una_que_no_existe_no_se_aprueba() {
    let mesa = Mesa::nueva();
    assert_eq!(mesa.permisos.resolver(99, true), Err(ErrorPermisos::NoExiste));
    assert_eq!(mesa.permisos.respuesta(99), Err(ErrorPermisos::NoExiste));
}

#[test]
fn rf_20_un_id_borrado_no_se_reutiliza() {
    let mesa = Mesa::nueva();
    let id = mesa.pedir(1);
    mesa.sql("DELETE FROM solicitudes");
    assert_ne!(mesa.pedir(1), id);
}

#[test]
fn al_abrir_todo_lo_pendiente_vence() {
    let mesa = Mesa::nueva();
    let (uno, otro, aprobada) = (mesa.pedir(1), mesa.pedir(2), mesa.pedir(2));
    mesa.permisos.resolver(aprobada, true).unwrap();

    let base = Base::abrir(&mesa.carpeta.path().join("malacate.db")).unwrap();
    let permisos = ModuloPermisos::abrir(base, Avisos::default()).unwrap();

    assert_eq!(permisos.pendientes(), Ok(vec![]));
    assert_eq!(permisos.respuesta(uno), Ok(Some(Respuesta::Vencida)));
    assert_eq!(permisos.respuesta(otro), Ok(Some(Respuesta::Vencida)));
    assert_eq!(permisos.respuesta(aprobada), Ok(Some(Respuesta::Permitida)));
}

#[test]
fn vencer_un_hilo_no_toca_otro() {
    let mesa = Mesa::nueva();
    let (a, b, ajena) = (mesa.pedir(1), mesa.pedir(1), mesa.pedir(2));
    let oyente = mesa.avisos.escuchar();
    mesa.permisos.vencer(Some(1)).unwrap();

    let vencida = |id| Aviso::PermisoResuelto { id, respuesta: Respuesta::Vencida };
    let mut avisos = recibidos(&oyente);
    avisos.sort_by_key(|a| matches!(a, Aviso::PermisoResuelto { id, .. } if *id == b));
    assert_eq!(avisos, [vencida(a), vencida(b)]);
    assert_eq!(mesa.permisos.respuesta(ajena), Ok(None));
    assert_eq!(mesa.permisos.pendientes().unwrap().len(), 1);
}

#[test]
fn rnf_03_un_error_de_la_base_no_es_un_si() {
    let mesa = Mesa::nueva();
    for raro in ["'permitida'", "'Permitida '", "''", "1", "x'5065726D6974696461'"] {
        let id = mesa.pedir(1);
        mesa.sql(&format!("UPDATE solicitudes SET respuesta = {raro} WHERE id = {id}"));
        assert!(matches!(mesa.permisos.respuesta(id), Err(ErrorPermisos::Base(_))), "{raro}");
        assert!(matches!(mesa.permisos.resolver(id, true), Err(ErrorPermisos::Base(_))), "{raro}");
    }

    let id = mesa.pedir(1);
    let oyente = mesa.avisos.escuchar();
    mesa.sql("ALTER TABLE solicitudes RENAME TO rota");
    let base = |e| matches!(e, ErrorPermisos::Base(_));
    assert!(mesa.permisos.respuesta(id).is_err_and(base));
    assert!(mesa.permisos.resolver(id, true).is_err_and(base));
    assert!(mesa.permisos.pendientes().is_err_and(base));
    assert!(mesa.permisos.vencer(None).is_err_and(base));
    assert!(mesa.permisos.pedir(1, 1, &publicar(), "x", false, &[]).is_err_and(base));
    assert_eq!(recibidos(&oyente), [], "no se avisa lo que no se guardó");
}

#[test]
fn rf_20_dos_respuestas_a_la_vez_dejan_una_sola() {
    let mesa = Mesa::nueva();
    // Con su propia conexión, para que no las ordene el candado de `Base`.
    let otra_base = Base::abrir(&mesa.carpeta.path().join("malacate.db")).unwrap();
    let otro = ModuloPermisos::abrir(otra_base, mesa.avisos.clone()).unwrap();
    for _ in 0..30 {
        let id = mesa.pedir(1);
        let oyente = mesa.avisos.escuchar();
        let salida = Barrier::new(2);
        let responder = |permisos: &ModuloPermisos, permitir| {
            salida.wait();
            permisos.resolver(id, permitir)
        };
        let (si, no) = thread::scope(|s| {
            let si = s.spawn(|| responder(&mesa.permisos, true));
            let no = s.spawn(|| responder(&otro, false));
            (si.join().unwrap(), no.join().unwrap())
        });

        let gano = match (si, no) {
            (Ok(()), Err(ErrorPermisos::YaResuelta)) => Respuesta::Permitida,
            (Err(ErrorPermisos::YaResuelta), Ok(())) => Respuesta::Negada,
            otro => panic!("{otro:?}"),
        };
        assert_eq!(mesa.permisos.respuesta(id), Ok(Some(gano)));
        assert_eq!(recibidos(&oyente), [Aviso::PermisoResuelto { id, respuesta: gano }]);
    }
}

#[test]
fn el_aviso_llega_despues_de_guardarse() {
    let mesa = Mesa::nueva();
    // Otra conexión solo ve lo que ya se confirmó.
    let otra = Base::abrir(&mesa.carpeta.path().join("malacate.db")).unwrap();
    let guardada = move |id: i64| {
        otra.con(|c| {
            c.query_row("SELECT respuesta FROM solicitudes WHERE id = ?1", [id], |f| f.get::<_, Option<String>>(0))
        })
        .unwrap()
    };
    let oyente = mesa.avisos.escuchar();
    let testigo = thread::spawn(move || {
        let siguiente = || oyente.recv_timeout(Duration::from_secs(5)).unwrap();
        let Aviso::Permiso(solicitud) = siguiente() else { panic!("faltó la solicitud") };
        assert_eq!(guardada(solicitud.id), None);
        let resuelto = siguiente();
        assert_eq!(resuelto, Aviso::PermisoResuelto { id: solicitud.id, respuesta: Respuesta::Permitida });
        assert_eq!(guardada(solicitud.id).as_deref(), Some("Permitida"));
    });
    let id = mesa.pedir(1);
    // Que el testigo lea la solicitud antes de responderla.
    thread::sleep(Duration::from_millis(100));
    mesa.permisos.resolver(id, true).unwrap();
    testigo.join().unwrap();
}

#[test]
fn evaluar_usa_el_mismo_freno() {
    let mesa = Mesa::nueva();
    let carpeta: &Path = mesa.carpeta.path();
    let lugar = Lugar { carpeta: carpeta.into(), ..Lugar::default() };
    for modo in [Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno] {
        let accion = publicar();
        assert_eq!(mesa.permisos.evaluar(modo, &accion, &lugar), permisos::evaluar(modo, &accion, carpeta));
    }
    assert!(matches!(mesa.permisos.evaluar(Modo::Auto, &publicar(), &lugar), Veredicto::Preguntar { .. }));
}
