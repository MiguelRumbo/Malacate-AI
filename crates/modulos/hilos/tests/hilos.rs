mod ayudantes;
mod cambios;
mod comun;
mod conectores;
mod encadenar;
mod imagenes;
mod instrucciones;
mod recorrido;
mod relevo;
mod seguido;
mod traer;
mod turnos;
mod vida;

use comun::*;
use contratos::avisos::Aviso;
use contratos::hilos::*;
use contratos::motores::*;
use contratos::permisos::*;
use hilos::{ModuloHilos, Servicios};
use nucleo::{Avisos, Base};
use std::sync::atomic::Ordering;
use std::thread;

const NEGADO: &str = "No autorizado: cambia un archivo. No busques otra forma de hacerlo.";

fn negar() -> Decision {
    Decision::Negar { motivo: NEGADO.into() }
}

fn interrumpido_error(mundo: &Mundo) {
    esperar("error", || matches!(mundo.estado(), Estado::Interrumpido(Motivo::Error(_))));
}

#[test]
fn rf_12_guarda_la_respuesta_conforme_llega() {
    let mundo = Mundo::nuevo();
    let avisos = mundo.avisos.escuchar();
    let (sigue, acaba) = (Llave::default(), Llave::default());
    mundo.claude.guion(vec![
        texto("Ho"),
        texto("la"),
        Paso::Espera(sigue.clone()),
        texto(" a"),
        texto("dios"),
        Paso::Emite(EventoMotor::AccionInicia { id: "a".into(), que: "lee".into() }),
        Paso::Emite(EventoMotor::AccionTermina { id: "a".into(), bien: true, salida: "ok".into() }),
        Paso::Emite(EventoMotor::Contexto { usados: 10, ventana: None }),
        Paso::Emite(EventoMotor::Consumo(Consumo { salida: Some(3), ..Consumo::default() })),
        Paso::Espera(acaba.clone()),
        fin(),
    ]);
    mundo.enviar("hola");

    // Con el turno detenido, solo el reloj puede haber guardado el texto.
    esperar("el texto", || mundo.contenidos().contains(&Contenido::Texto("Hola".into())));
    assert_eq!(mundo.estado(), Estado::Trabajando);
    sigue.abrir();
    esperar("el consumo", || mundo.contenidos().iter().any(|c| matches!(c, Contenido::Consumo(_))));
    acaba.abrir();
    mundo.esperar_estado(Estado::Listo);

    let contenidos = mundo.contenidos();
    assert_eq!(contenidos[0], Contenido::Mensaje("hola".into()));
    assert!(matches!(contenidos[1], Contenido::Inicio { ia: Ia::Claude, .. }));
    assert_eq!(contenidos[2], Contenido::Texto("Hola".into()));
    assert_eq!(contenidos[3], Contenido::Texto(" adios".into()));
    assert!(matches!(contenidos[4], Contenido::AccionInicia { .. }));
    assert!(matches!(contenidos[5], Contenido::AccionTermina { bien: true, .. }));
    assert_eq!(contenidos[6], Contenido::Contexto { usados: 10, ventana: None });
    assert!(matches!(contenidos[7], Contenido::Consumo(Consumo { salida: Some(3), .. })));
    assert_eq!(contenidos[8], Contenido::Fin);

    // Se avisa después de guardar: «Listo» se ve antes que el último aviso.
    let mut avisados: Vec<Evento> = Vec::new();
    let evento = |a| if let Aviso::HiloEvento { evento, .. } = a { Some(evento) } else { None };
    esperar("el aviso del fin", || {
        avisados.extend(avisos.try_iter().filter_map(evento));
        avisados.last().is_some_and(|e| e.contenido == Contenido::Fin)
    });
    assert_eq!(avisados, mundo.hilos.historia(mundo.hilo, None, 500).unwrap());
    assert_eq!(mundo.abiertas(), 0);
}

#[test]
fn rf_13_el_mensaje_llega_al_disco_antes_que_a_la_ia() {
    let mundo = Mundo::nuevo();
    mundo.claude.falla_al_iniciar(ErrorMotor::Falla("no arrancó".into()));
    mundo.enviar("no me pierdas");

    mundo.esperar_estado(Estado::Interrumpido(Motivo::Error("no arrancó".into())));
    let disco = mundo.claude.registro.en_disco.lock().unwrap()[0].clone();
    assert!(disco[0].contains("no me pierdas"), "{disco:?}");
    assert_eq!(mundo.contenidos()[0], Contenido::Mensaje("no me pierdas".into()));
    assert!(mundo.cola().is_empty());

    mundo.claude.falla_al_iniciar(ErrorMotor::SinSesion);
    mundo.enviar("otra");
    mundo.esperar_estado(Estado::Interrumpido(Motivo::SinSesion));
    assert_eq!(mundo.claude.registro.mensajes(), ["no me pierdas", "no me pierdas"]);
    assert_eq!(mundo.cola(), ["otra"]);
    mundo.enviar("y otra");
    esperar("todo", || mundo.cola().is_empty() && mundo.estado() == Estado::Listo);
    assert_eq!(mundo.claude.registro.mensajes()[2..], ["no me pierdas", "otra", "y otra"]);
}

#[test]
fn rf_13_un_mensaje_detenido_no_se_reenvia_solo() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![Paso::Espera(Llave::default())]);
    mundo.enviar("borra todo");
    esperar("en marcha", || mundo.abiertas() == 1);
    // El doble no responde a la interrupción: `detener` agota su espera.
    mundo.hilos.detener(mundo.hilo).unwrap();
    mundo.enviar("mejor no");
    esperar("el nuevo", || mundo.claude.registro.mensajes().len() == 2 && mundo.estado() == Estado::Listo);
    assert_eq!(mundo.claude.registro.mensajes(), ["borra todo", "mejor no"]);
}

#[test]
fn una_sesion_perdida_no_deja_el_hilo_sin_salida() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s1".into())), fin()]);
    mundo.enviar("uno");
    esperar("uno", || mundo.claude.registro.mensajes().len() == 1 && mundo.estado() == Estado::Listo);
    let perdida = || vec![Paso::Emite(EventoMotor::Error("no existe esa sesión".into()))];
    mundo.claude.guion(perdida());
    mundo.enviar("dos");
    mundo.esperar_estado(Estado::Interrumpido(Motivo::Error("no existe esa sesión".into())));
    mundo.claude.guion(perdida());
    mundo.continuar(mundo.hilo, None);
    esperar(
        "lo dice",
        || matches!(mundo.estado(), Estado::Interrumpido(Motivo::Error(d)) if d.contains("empezará una nueva")),
    );
    mundo.continuar(mundo.hilo, None);
    esperar("sale", || mundo.claude.registro.mensajes().len() == 4 && mundo.estado() == Estado::Listo);
    let previas: Vec<_> = mundo
        .claude
        .registro
        .recibidos
        .lock()
        .unwrap()
        .iter()
        .map(|p| (p.mensaje.clone(), p.sesion_previa.is_some()))
        .collect();
    let con_paquete = "PAQUETE 1\n\nMensaje actual:\ndos".to_string();
    assert_eq!(previas[1..], [("dos".into(), true), ("dos".into(), true), (con_paquete, false)]);
}

#[test]
fn una_salida_enorme_se_recorta() {
    let mundo = Mundo::nuevo();
    let accion = EventoMotor::AccionTermina { id: "a".into(), bien: true, salida: "ñ".repeat(4_000_000) };
    mundo.claude.guion(vec![Paso::Emite(accion), fin()]);
    mundo.enviar("ruido");
    esperar("listo", || mundo.contenidos().last() == Some(&Contenido::Fin));
    let Contenido::AccionTermina { salida, .. } = &mundo.contenidos()[2] else { panic!() };
    assert!(salida.len() < 70_000 && salida.ends_with("KB]"));
}

#[cfg(unix)]
#[test]
fn una_carpeta_cambiada_por_un_enlace_no_se_abre() {
    let mundo = Mundo::nuevo();
    let (carpeta, otra) = (mundo.carpeta.path().join("p"), mundo.carpeta.path().join("otra"));
    std::fs::create_dir(&otra).unwrap();
    std::os::unix::fs::symlink(&otra, &carpeta).unwrap();
    mundo.proyectos.0.lock().unwrap().carpeta = carpeta;
    mundo.enviar("hola");
    esperar("se niega", || matches!(mundo.estado(), Estado::Interrumpido(Motivo::Error(d)) if d.contains("enlace")));
    assert_eq!(mundo.abiertas(), 0);
    assert!(mundo.claude.registro.mensajes().is_empty());
    assert_eq!(mundo.cola(), ["hola"]);
}

#[test]
fn rf_13_dos_mensajes_salen_en_orden() {
    let mundo = Mundo::nuevo();
    let llave = Llave::default();
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s1".into())), Paso::Espera(llave.clone()), fin()]);
    let uno = mundo.enviar("uno");
    esperar("el primero", || mundo.claude.registro.mensajes().len() == 1);
    let dos = mundo.enviar("dos");
    mundo.enviar("tres");
    let cuatro = mundo.enviar("cuatro");
    assert_eq!(mundo.cola(), ["dos", "tres", "cuatro"]);
    mundo.hilos.retirar(cuatro.id).unwrap();
    assert_eq!(mundo.hilos.retirar(uno.id), Err(ErrorHilos::YaEnviado));
    llave.abrir();

    esperar("los tres", || mundo.claude.registro.mensajes().len() == 3 && mundo.estado() == Estado::Listo);
    assert_eq!(mundo.claude.registro.mensajes(), ["uno", "dos", "tres"]);
    assert_eq!(mundo.claude.registro.recibidos.lock().unwrap()[1].sesion_previa.as_deref(), Some("s1"));
    assert_eq!(mundo.hilos.retirar(dos.id), Err(ErrorHilos::YaEnviado));
    assert_eq!(mundo.hilos.retirar(cuatro.id), Err(ErrorHilos::NoExiste));
}

#[test]
fn enviar_mientras_otro_turno_termina_no_olvida_el_mensaje() {
    let mundo = Mundo::nuevo();
    for vuelta in 1..=200 {
        mundo.enviar("a");
        mundo.enviar("b");
        esperar(&format!("vuelta {vuelta}"), || {
            mundo.claude.registro.mensajes().len() == vuelta * 2 && mundo.estado() == Estado::Listo
        });
    }
}

#[test]
fn enviar_justo_al_interrumpirse_reactiva_la_cola() {
    let mundo = Mundo::nuevo();
    for _ in 0..100 {
        let antes = mundo.claude.registro.mensajes().len();
        let sesion = Paso::Emite(EventoMotor::Sesion("s".into()));
        mundo.claude.guion(vec![sesion, Paso::Emite(EventoMotor::Error("x".into()))]);
        mundo.enviar("falla");
        interrumpido_error(&mundo);
        mundo.enviar("sigue");
        esperar("reactivado", || {
            mundo.claude.registro.mensajes().len() == antes + 2 && mundo.estado() == Estado::Listo
        });
    }
}

#[test]
fn retirar_contra_enviar_a_la_vez() {
    let mundo = Mundo::nuevo();
    for vuelta in 0..100 {
        let llave = Llave::default();
        mundo.claude.guion(vec![Paso::Espera(llave.clone()), fin()]);
        let antes = mundo.claude.registro.mensajes().len();
        mundo.enviar("primero");
        let segundo = mundo.enviar(&format!("segundo {vuelta}"));
        let hilos = mundo.hilos.clone();
        let retiro = thread::spawn(move || hilos.retirar(segundo.id));
        llave.abrir();
        let retiro = retiro.join().unwrap();

        let esperados = if retiro.is_ok() { antes + 1 } else { antes + 2 };
        esperar("fin", || {
            mundo.claude.registro.mensajes().len() == esperados
                && mundo.estado() == Estado::Listo
                && mundo.abiertas() == 0
        });
        assert!(matches!(retiro, Ok(()) | Err(ErrorHilos::YaEnviado)), "{retiro:?}");
        assert!(mundo.cola().is_empty());
        let llego = mundo.claude.registro.mensajes().contains(&format!("segundo {vuelta}"));
        assert_eq!(llego, retiro.is_err());
    }
}

#[test]
fn rf_62_la_medicion_lleva_la_tarea_del_mensaje_y_no_se_anota_otra_vez() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![fin()]);
    let pedido = Envio { tarea: Some(contratos::reparto::Tarea::Depurar), ..envio("falla") };
    mundo.hilos.enviar(mundo.hilo, pedido).unwrap();
    let medidas = || mundo.consumo.0.lock().unwrap().iter().map(|m| m.tarea).collect::<Vec<_>>();
    esperar("la medición", || !medidas().is_empty());
    assert_eq!(medidas(), [Some(contratos::reparto::Tarea::Depurar)]);
    // Lo que `consumo` borró o no quiso guardar no vuelve al abrir la app.
    mundo.consumo.0.lock().unwrap().clear();
    mundo.hilos.cerrar();
    let _otra = reabrir(&mundo);
    assert!(medidas().is_empty());
}

#[test]
fn rf_48_cada_turno_deja_un_hecho_sin_texto() {
    use contratos::aprendizaje::Final;
    let mundo = Mundo::nuevo();
    let avisos = mundo.avisos.escuchar();
    let limite = EventoMotor::Limite { reinicio: Some(nucleo::ahora() / 1000 + 3600), detalle: "límite".into() };
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s".into())), Paso::Emite(limite)]);
    let pide = Envio { ia: None, modelo: None, esfuerzo: None, ..envio("solo") };
    mundo.hilos.enviar(mundo.hilo, pide).unwrap();
    let hechos = || mundo.aprendizaje.0.lock().unwrap().clone();
    esperar("el primero", || hechos().len() == 1);
    assert_eq!((hechos()[0].resultado, hechos()[0].a_mano.clone()), (Final::SinCuota, None));
    // Sale después de contarlo: quien lo escucha ya lee lo nuevo.
    esperar("el aviso", || avisos.try_iter().any(|a| a == Aviso::Aprendido { proyecto: 1 }));

    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![fin()]);
    let elige = Envio { ia: Some(Ia::Claude), esfuerzo: Some("high".into()), ..envio("a mano") };
    mundo.hilos.enviar(mundo.hilo, elige).unwrap();
    esperar("el segundo", || mundo.aprendizaje.0.lock().unwrap().len() == 1);
    let hecho = mundo.aprendizaje.0.lock().unwrap()[0].clone();
    assert_eq!(hecho.resultado, Final::Termino);
    assert_eq!(hecho.a_mano.unwrap().esfuerzo.as_deref(), Some("high"));
    // Que no se pueda aprender no estorba a la medición.
    esperar("la medición", || mundo.consumo.0.lock().unwrap().len() == 1);
}

#[test]
fn rf_48_lo_que_sigue_puesto_no_es_elegir_otra_vez() {
    let mundo = Mundo::nuevo();
    let elige = |esfuerzo: &str| Envio { ia: Some(Ia::Claude), esfuerzo: Some(esfuerzo.into()), ..envio("sigue") };
    for (i, esfuerzo) in ["high", "high", "high", "low"].into_iter().enumerate() {
        mundo.claude.guion(vec![fin()]);
        mundo.hilos.enviar(mundo.hilo, elige(esfuerzo)).unwrap();
        esperar("el hecho", || mundo.aprendizaje.0.lock().unwrap().len() == i + 1);
    }
    let elegidos: Vec<bool> = mundo.aprendizaje.0.lock().unwrap().iter().map(|h| h.a_mano.is_some()).collect();
    assert_eq!(elegidos, [true, false, false, true]);
}

#[test]
fn rf_14_detener_conserva_lo_hecho() {
    let mundo = Mundo::nuevo();
    assert_eq!(mundo.hilos.detener(mundo.hilo), Err(ErrorHilos::SinTurno));
    mundo.claude.guion(vec![texto("a medias"), Paso::Espera(Llave::default())]);
    mundo.enviar("uno");
    esperar("lectura", || mundo.claude.registro.lecturas.load(Ordering::SeqCst) > 2);
    mundo.enviar("dos");

    mundo.hilos.detener(mundo.hilo).unwrap();

    assert_eq!(mundo.estado(), Estado::Interrumpido(Motivo::Detenido));
    assert_eq!(mundo.abiertas(), 0);
    let contenidos = mundo.contenidos();
    assert!(contenidos.contains(&Contenido::Texto("a medias".into())));
    assert!(contenidos.iter().any(|c| matches!(c, Contenido::Consumo(Consumo { salida: Some(7), .. }))));
    assert_eq!(contenidos.last(), Some(&Contenido::Interrumpido(Motivo::Detenido)));
    assert_eq!(mundo.cola(), ["dos"]);
    assert_eq!(mundo.claude.registro.mensajes(), ["uno"]);
}

#[test]
fn rf_20_sin_respuesta_no_hay_accion() {
    for caso in ["si", "no", "vencida", "error"] {
        let mundo = Mundo::nuevo();
        mundo.claude.guion(vec![Paso::Pide("a.txt"), Paso::Respuestas, fin()]);
        mundo.enviar("escribe");
        mundo.esperar_estado(Estado::EsperaPermiso);
        mundo.dejar_leer();
        assert!(!mundo.escrito("a.txt"));
        assert!(mundo.claude.registro.respuestas.lock().unwrap().is_empty());
        assert!(mundo.contenidos().iter().any(|c| matches!(c, Contenido::Permiso(_))));

        match caso {
            "si" => mundo.resolver(1, true),
            "no" => mundo.resolver(1, false),
            "vencida" => mundo.permisos.vencer(None).unwrap(),
            _ => mundo.permisos.falla_respuesta.store(true, Ordering::SeqCst),
        }
        mundo.esperar_estado(Estado::Listo);

        assert_eq!(mundo.escrito("a.txt"), caso == "si", "{caso}");
        let decision = if caso == "si" { Decision::Permitir } else { negar() };
        assert_eq!(*mundo.claude.registro.respuestas.lock().unwrap(), [("p1".to_string(), decision)], "{caso}");
        let respuesta = match caso {
            "si" => Respuesta::Permitida,
            "vencida" => Respuesta::Vencida,
            _ => Respuesta::Negada,
        };
        assert!(mundo.contenidos().contains(&Contenido::PermisoResuelto { solicitud: 1, respuesta }), "{caso}");
    }
}

#[test]
fn rf_20_lo_que_no_se_pregunta() {
    let casos = [
        (Veredicto::Permitir, false, Decision::Permitir),
        (Veredicto::Negar { motivo: "cambia un archivo".into() }, false, negar()),
        // Si no se puede preguntar, se niega.
        (
            Veredicto::Preguntar { motivo: "cambia un archivo".into(), recordable: false, programas: Vec::new() },
            true,
            negar(),
        ),
    ];
    for (veredicto, falla_pedir, decision) in casos {
        let mundo = Mundo::nuevo();
        *mundo.permisos.veredicto.lock().unwrap() = veredicto;
        mundo.permisos.falla_pedir.store(falla_pedir, Ordering::SeqCst);
        mundo.claude.guion(vec![Paso::Pide("a.txt"), Paso::Respuestas, fin()]);
        mundo.enviar("escribe");
        esperar("fin", || mundo.contenidos().contains(&Contenido::Fin));

        assert_eq!(mundo.escrito("a.txt"), decision == Decision::Permitir);
        assert_eq!(*mundo.claude.registro.respuestas.lock().unwrap(), [("p1".to_string(), decision)]);
    }
}

#[test]
fn una_peticion_que_la_ia_retira_no_rompe_el_turno() {
    let mundo = Mundo::nuevo();
    mundo.claude.retira.store(true, Ordering::SeqCst);
    mundo.claude.guion(vec![Paso::Pide("a.txt"), Paso::Respuestas, fin()]);
    mundo.enviar("escribe");
    mundo.resolver(1, true);
    mundo.esperar_estado(Estado::Listo);
    esperar("fin", || mundo.contenidos().contains(&Contenido::Fin));
    assert!(!mundo.escrito("a.txt"));
}

#[test]
fn dos_permisos_a_la_vez() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![Paso::Pide("a.txt"), Paso::Pide("b.txt"), Paso::Respuestas, fin()]);
    mundo.enviar("escribe los dos");
    esperar("las dos", || mundo.permisos.solicitudes.lock().unwrap().len() == 2);

    mundo.resolver(2, true);
    esperar("el segundo", || mundo.escrito("b.txt"));
    mundo.dejar_leer();
    assert_eq!(mundo.estado(), Estado::EsperaPermiso);
    assert!(!mundo.escrito("a.txt"));

    mundo.resolver(1, false);
    mundo.esperar_estado(Estado::Listo);
    assert!(!mundo.escrito("a.txt"));
}

#[test]
fn un_error_de_la_base_no_permite_nada() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![Paso::Pide("a.txt"), Paso::Respuestas, fin()]);
    mundo.enviar("escribe");
    mundo.esperar_estado(Estado::EsperaPermiso);
    romper(&mundo, "NEW.contenido LIKE '%PermisoResuelto%'");
    mundo.resolver(1, true);

    interrumpido_error(&mundo);
    assert!(!mundo.escrito("a.txt"));
    assert!(mundo.claude.registro.respuestas.lock().unwrap().is_empty());
    assert_eq!(mundo.abiertas(), 0);
}

fn romper(mundo: &Mundo, cuando: &str) {
    let sql =
        format!("CREATE TRIGGER falla BEFORE INSERT ON eventos WHEN {cuando} BEGIN SELECT RAISE(ABORT, 'disco'); END");
    mundo.base.con(|c| c.execute_batch(&sql)).unwrap();
}

#[test]
fn si_ni_el_cierre_se_puede_guardar_el_hilo_no_queda_atorado() {
    let mundo = Mundo::nuevo();
    let llave = Llave::default();
    let sesion = Paso::Emite(EventoMotor::Sesion("s".into()));
    mundo.claude.guion(vec![sesion, Paso::Espera(llave.clone()), texto("x"), Paso::Espera(Llave::default())]);
    mundo.enviar("uno");
    esperar("en marcha", || {
        mundo.base.con(|c| c.query_row("SELECT EXISTS (SELECT 1 FROM sesiones)", [], |f| f.get(0))).unwrap()
    });
    // Leer se puede; escribir no. Así `detener` solo da error cuando de verdad ya no hay turno.
    let roto = "CREATE TRIGGER roto BEFORE INSERT ON eventos BEGIN SELECT RAISE(ABORT, 'disco lleno'); END";
    mundo.base.con(|c| c.execute_batch(roto)).unwrap();
    llave.abrir();
    // La CLI se cierra aunque no se pueda escribir ni el motivo.
    esperar("cerrada", || mundo.abiertas() == 0);
    // Error solo cuando ya no queda turno: intenta reparar el estado y no puede.
    esperar("sin turno", || mundo.hilos.detener(mundo.hilo).is_err());
    mundo.base.con(|c| c.execute_batch("DROP TRIGGER roto")).unwrap();

    mundo.enviar("dos");
    esperar("el segundo", || mundo.claude.registro.mensajes() == ["uno", "dos"] && mundo.estado() == Estado::Listo);
}

#[test]
fn un_panico_no_deja_el_hilo_trabajando() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s".into())), Paso::Panico]);
    mundo.enviar("uno");
    interrumpido_error(&mundo);
    esperar("cerrada", || mundo.abiertas() == 0);
    mundo.enviar("dos");
    esperar("el segundo", || mundo.claude.registro.mensajes().len() == 2 && mundo.estado() == Estado::Listo);
}

/// Copia de la base a medio turno: lo que quedaría si la app muriera ahí.
fn reabrir(mundo: &Mundo) -> (Base, std::sync::Arc<MotorDoble>, ModuloHilos) {
    let archivo = mundo.carpeta.path().join("copia.db");
    mundo.base.con(|c| c.execute("VACUUM INTO ?1", [archivo.to_str().unwrap()])).unwrap();
    let base = Base::abrir(&archivo).unwrap();
    let nuevo = motor(Ia::Claude, &base);
    let servicios = Servicios { motores: vec![nuevo.clone()], ..mundo.servicios.clone() };
    let hilos = ModuloHilos::abrir(base.clone(), Avisos::default(), servicios).unwrap();
    (base, nuevo, hilos)
}

#[test]
fn rf_24_al_abrir_marca_lo_interrumpido() {
    for pide in [false, true] {
        let mundo = Mundo::nuevo();
        let primero = if pide { Paso::Pide("a.txt") } else { texto("a medias") };
        mundo.claude.guion(vec![primero, Paso::Espera(Llave::default())]);
        mundo.enviar("uno");
        mundo.enviar("dos");
        esperar("a medias", || mundo.contenidos().len() == 3);

        let (_base, nuevo, hilos) = reabrir(&mundo);

        let cerrada = Estado::Interrumpido(Motivo::AppCerrada);
        assert_eq!(hilos.principal(1).unwrap().estado, cerrada);
        let historia = hilos.historia(mundo.hilo, None, 500).unwrap();
        let ultimo = historia.last().unwrap();
        assert_eq!(ultimo.contenido, Contenido::Interrumpido(Motivo::AppCerrada));
        assert_eq!(ultimo.turno, historia[0].turno);
        assert_eq!(hilos.cola(mundo.hilo).unwrap().len(), 1);
        assert!(nuevo.registro.mensajes().is_empty());
        assert_eq!(mundo.permisos.pendientes().unwrap(), []);
        let vencido = Contenido::PermisoResuelto { solicitud: 1, respuesta: Respuesta::Vencida };
        assert_eq!(historia.iter().any(|e| e.contenido == vencido), pide);
    }
}

#[test]
fn rf_64_lo_creado_se_anota_aunque_la_app_muera() {
    let mundo = Mundo::nuevo();
    *mundo.permisos.veredicto.lock().unwrap() = Veredicto::Permitir;
    std::fs::write(mundo.carpeta.path().join("viejo.txt"), "x").unwrap();
    let pasos = vec![Paso::Pide("viejo.txt"), Paso::Pide("plan.md"), Paso::Respuestas, Paso::Espera(Llave::default())];
    mundo.claude.guion(pasos);
    mundo.enviar("haz el plan");
    esperar("el archivo", || mundo.escrito("plan.md"));

    let (base, _nuevo, hilos) = reabrir(&mundo);

    let hechos: Vec<_> = hilos.resultados(1).unwrap().into_iter().map(|r| (r.ia, r.ruta)).collect();
    assert!(hechos.contains(&(Ia::Claude, "plan.md".into())), "{hechos:?}");
    assert!(!hechos.iter().any(|(_, ruta)| ruta == "viejo.txt"), "{hechos:?}");
    let historia = hilos.historia(mundo.hilo, None, 500).unwrap();
    assert_eq!(historia.last().unwrap().contenido, Contenido::Interrumpido(Motivo::AppCerrada));
    // Cerrado el turno, la lista de archivos ya no se guarda y no se anotan dos veces.
    let guardadas = "SELECT COUNT(*) FROM turnos WHERE antes IS NOT NULL";
    assert_eq!(base.con(|c| c.query_row(guardadas, [], |f| f.get::<_, i64>(0))).unwrap(), 0);
}

#[test]
fn rf_24_un_mensaje_guardado_sin_turno_no_queda_varado() {
    let mundo = Mundo::nuevo();
    let envio = serde_json::to_string(&envio("no salí")).unwrap();
    let sql = "INSERT INTO mensajes (hilo, envio, situacion) VALUES (?1, ?2, 'en_cola')";
    mundo.base.con(|c| c.execute(sql, (mundo.hilo, envio))).unwrap();
    let (_base, nuevo, hilos) = reabrir(&mundo);
    hilos.continuar(mundo.hilo, None).unwrap();
    esperar("sale", || nuevo.registro.mensajes() == ["no salí"]);
}

#[test]
fn rf_24_continuar_retoma_la_sesion() {
    let mundo = Mundo::nuevo();
    assert_eq!(mundo.hilos.continuar(mundo.hilo, None), Err(ErrorHilos::NadaQueContinuar));
    mundo.claude.guion(vec![
        Paso::Emite(EventoMotor::Sesion("s1".into())),
        Paso::Emite(EventoMotor::Sesion("s2".into())),
        Paso::Emite(EventoMotor::Error("se cayó".into())),
    ]);
    mundo.enviar("haz algo");
    interrumpido_error(&mundo);
    mundo.continuar(mundo.hilo, None);
    mundo.esperar_estado(Estado::Listo);
    esperar("el segundo", || mundo.claude.registro.mensajes().len() == 2);

    let pedido = mundo.claude.registro.recibidos.lock().unwrap()[1].clone();
    assert_eq!(pedido.mensaje, "Continúa donde quedaste. Revisa primero qué quedó hecho.");
    assert_eq!(pedido.sesion_previa.as_deref(), Some("s2"));
    assert_eq!(
        (pedido.modelo.as_deref(), pedido.esfuerzo.as_deref(), pedido.modo),
        (Some("m1"), Some("alto"), Modo::Auto)
    );
    assert!(mundo.contenidos().contains(&Contenido::Mensaje(pedido.mensaje)));
    assert_eq!(mundo.hilos.continuar(mundo.hilo, None), Err(ErrorHilos::NadaQueContinuar));
}

#[test]
fn rf_24_continuar_no_pierde_un_mensaje_que_la_ia_no_recibio() {
    let mundo = Mundo::nuevo();
    let sesion = || Paso::Emite(EventoMotor::Sesion("s1".into()));
    mundo.claude.guion(vec![sesion(), fin()]);
    mundo.enviar("primero");
    esperar("el primero", || mundo.claude.registro.mensajes().len() == 1 && mundo.estado() == Estado::Listo);
    mundo.claude.falla_al_iniciar(ErrorMotor::Falla("no arrancó".into()));
    mundo.enviar("segundo");
    interrumpido_error(&mundo);

    // Se envía el original, pero ya recibido no se repite: la IA pudo haber hecho algo.
    mundo.claude.guion(vec![sesion(), Paso::Emite(EventoMotor::Error("se cayó".into()))]);
    mundo.continuar(mundo.hilo, None);
    esperar("el original", || mundo.claude.registro.mensajes().len() == 3);
    interrumpido_error(&mundo);
    mundo.claude.falla_al_iniciar(ErrorMotor::Falla("no arrancó".into()));
    mundo.continuar(mundo.hilo, None);
    esperar("continúa", || mundo.claude.registro.mensajes().len() == 4);
    interrumpido_error(&mundo);
    mundo.continuar(mundo.hilo, None);
    esperar("otra vez", || mundo.claude.registro.mensajes().len() == 5 && mundo.estado() == Estado::Listo);

    let continua = "Continúa donde quedaste. Revisa primero qué quedó hecho.";
    assert_eq!(mundo.claude.registro.mensajes(), ["primero", "segundo", "segundo", continua, continua]);
    assert_eq!(mundo.claude.registro.recibidos.lock().unwrap()[2].sesion_previa.as_deref(), Some("s1"));
}

#[test]
fn rf_24_continuar_sin_sesion_manda_el_original_y_antes_que_la_cola() {
    let mundo = Mundo::nuevo();
    let llave = Llave::default();
    mundo.claude.guion(vec![Paso::Espera(llave.clone()), Paso::Emite(EventoMotor::Error("x".into()))]);
    mundo.enviar("original");
    esperar("en marcha", || mundo.abiertas() == 1);
    mundo.enviar("después");
    llave.abrir();
    interrumpido_error(&mundo);

    mundo.continuar(mundo.hilo, None);
    esperar("todo", || mundo.claude.registro.mensajes().len() == 3 && mundo.estado() == Estado::Listo);
    assert_eq!(mundo.claude.registro.mensajes(), ["original", "original", "después"]);
    assert_eq!(mundo.claude.registro.recibidos.lock().unwrap()[1].sesion_previa, None);
}

#[test]
fn rf_25_usa_lo_elegido() {
    let mundo = Mundo::nuevo();
    let pedido = Envio { modo: Modo::Plan, ..envio("planea") };
    mundo.hilos.enviar(mundo.hilo, pedido).unwrap();
    esperar("recibido", || mundo.claude.registro.mensajes().len() == 1);
    let recibido = mundo.claude.registro.recibidos.lock().unwrap()[0].clone();
    assert_eq!(
        (recibido.modelo.as_deref(), recibido.esfuerzo.as_deref(), recibido.modo),
        (Some("m1"), Some("alto"), Modo::Plan)
    );
    assert_eq!(recibido.carpeta, mundo.carpeta.path());

    let libre = Envio { modo: Modo::SinFreno, ..envio("todo") };
    assert_eq!(mundo.hilos.enviar(mundo.hilo, libre), Err(ErrorHilos::ModoNoDisponible));
    assert_eq!(mundo.hilos.enviar(mundo.hilo, envio(" \n ")), Err(ErrorHilos::TextoVacio));
    assert_eq!(mundo.hilos.enviar(99, envio("x")), Err(ErrorHilos::NoExiste));
    assert_eq!(mundo.hilos.principal(99), Err(ErrorHilos::NoExiste));
    assert!(mundo.cola().is_empty());
    // Tampoco al abrir un hilo: no queda una copia sin dueño.
    let nuevo = Nuevo {
        titulo: "Pago".into(),
        repositorio: None,
        envio: envio(&"a".repeat(MENSAJE_MAXIMO + 1)),
        agente: None,
        ciego: false,
        ensaya: None,
        despues_de: Vec::new(),
        pull: None,
        desde: None,
    };
    assert_eq!(mundo.hilos.abrir(1, nuevo).unwrap_err(), ErrorHilos::MuyLargo);
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 1);
}

#[test]
fn rf_29_sin_freno_solo_si_el_proyecto_lo_encendio() {
    let mundo = Mundo::nuevo();
    let libre = |texto: &str| Envio { modo: Modo::SinFreno, ..envio(texto) };
    assert_eq!(mundo.hilos.enviar(mundo.hilo, libre("uno")), Err(ErrorHilos::ModoNoDisponible));
    mundo.proyectos.modo(Modo::SinFreno);
    let llave = Llave::default();
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s1".into())), Paso::Espera(llave.clone()), fin()]);
    mundo.hilos.enviar(mundo.hilo, libre("uno")).unwrap();
    esperar("en marcha", || mundo.abiertas() == 1);
    mundo.hilos.enviar(mundo.hilo, libre("dos")).unwrap();
    // Se apaga con otro mensaje en cola: ese ya no sale sin freno.
    mundo.proyectos.modo(Modo::Auto);
    llave.abrir();
    esperar("los dos", || mundo.claude.registro.mensajes().len() == 2);
    let modos: Vec<_> = mundo.claude.registro.recibidos.lock().unwrap().iter().map(|p| p.modo).collect();
    assert_eq!(modos, [Modo::SinFreno, Modo::Auto]);
}

#[test]
fn rf_11_una_ia_no_permitida_no_recibe_nada() {
    for nuevas in [vec![Ia::Codex], vec![]] {
        let mundo = Mundo::nuevo();
        let llave = Llave::default();
        mundo.claude.guion(vec![Paso::Espera(llave.clone()), fin()]);
        mundo.enviar("uno");
        esperar("en marcha", || mundo.abiertas() == 1);
        mundo.enviar("dos");
        mundo.proyectos.ias(nuevas.clone());
        llave.abrir();

        if nuevas.is_empty() {
            interrumpido_error(&mundo);
            assert_eq!(mundo.cola(), ["dos"]);
            assert!(mundo.codex.registro.mensajes().is_empty());
            assert_eq!(mundo.hilos.enviar(mundo.hilo, envio("tres")), Err(ErrorHilos::IaNoPermitida));
        } else {
            esperar("codex", || mundo.codex.registro.mensajes() == ["dos"]);
        }
        assert_eq!(mundo.claude.registro.mensajes(), ["uno"]);
    }
}

#[test]
fn continuar_tras_un_turno_acabado_solo_saca_la_cola() {
    let mundo = Mundo::nuevo();
    let llave = Llave::default();
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s1".into())), Paso::Espera(llave.clone()), fin()]);
    mundo.enviar("uno");
    esperar("en marcha", || mundo.abiertas() == 1);
    mundo.enviar("dos");
    mundo.proyectos.ias(vec![]);
    llave.abrir();
    interrumpido_error(&mundo);
    mundo.proyectos.ias(vec![Ia::Claude]);

    mundo.continuar(mundo.hilo, None);
    esperar("la cola", || mundo.claude.registro.mensajes().len() == 2 && mundo.estado() == Estado::Listo);
    assert_eq!(mundo.claude.registro.mensajes(), ["uno", "dos"]);
}

#[test]
fn un_limite_sin_hora_util_se_detiene_y_no_pierde_el_mensaje() {
    let mundo = Mundo::nuevo();
    let llave = Llave::default();
    mundo.claude.guion(vec![
        Paso::Espera(llave.clone()),
        Paso::Emite(EventoMotor::Limite { reinicio: Some(123), detalle: "agotada".into() }),
    ]);
    mundo.enviar("uno");
    esperar("en marcha", || mundo.abiertas() == 1);
    mundo.enviar("dos");
    llave.abrir();

    mundo.esperar_estado(Estado::Interrumpido(Motivo::SinCuota { reinicio: None }));
    assert_eq!(mundo.contenidos()[0], Contenido::Mensaje("uno".into()));
    assert_eq!(mundo.cola(), ["dos"]);
    assert_eq!(mundo.claude.registro.mensajes(), ["uno"]);

    mundo.enviar("tres");
    esperar("la cola", || mundo.claude.registro.mensajes().len() == 4 && mundo.estado() == Estado::Listo);
    assert_eq!(mundo.claude.registro.mensajes(), ["uno", "uno", "dos", "tres"]);
}

#[test]
fn cerrar_con_un_permiso_pendiente() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![Paso::Pide("a.txt"), Paso::Respuestas, fin()]);
    mundo.enviar("escribe");
    mundo.esperar_estado(Estado::EsperaPermiso);

    mundo.hilos.cerrar();

    assert_eq!(mundo.estado(), Estado::Interrumpido(Motivo::AppCerrada));
    assert_eq!(mundo.abiertas(), 0);
    assert!(!mundo.escrito("a.txt"));
    assert_eq!(mundo.permisos.pendientes().unwrap(), []);
    let resuelto = Contenido::PermisoResuelto { solicitud: 1, respuesta: Respuesta::Vencida };
    assert!(mundo.contenidos().contains(&resuelto));

    mundo.enviar("guardado");
    assert_eq!(mundo.cola(), ["guardado"]);
    assert_eq!(mundo.hilos.detener(mundo.hilo), Err(ErrorHilos::SinTurno));
    assert_eq!(mundo.claude.registro.mensajes(), ["escribe"]);
}

#[test]
fn historia_por_paginas() {
    let mundo = Mundo::nuevo();
    mundo.enviar("uno");
    esperar("fin", || mundo.contenidos().len() == 3);
    let todo = mundo.hilos.historia(mundo.hilo, None, 9999).unwrap();
    assert_eq!(mundo.hilos.historia(mundo.hilo, None, 2).unwrap(), todo[1..]);
    assert_eq!(mundo.hilos.historia(mundo.hilo, Some(todo[2].numero), 1).unwrap(), todo[1..2]);
    assert_eq!(mundo.hilos.historia(99, None, 1), Err(ErrorHilos::NoExiste));
}

#[test]
fn rf_23_abre_un_hilo_sobre_la_copia_elegida() {
    let mundo = Mundo::nuevo();
    let copia = nucleo::ruta_real(mundo.carpeta.path()).unwrap().join("copia");
    std::fs::create_dir(&copia).unwrap();
    assert!(matches!(mundo.hilos.de_copia(1, &copia), Err(ErrorHilos::CopiaInvalida(_))));
    mundo.git.1.lock().unwrap().push(copia.clone());

    let hilo = mundo.hilos.de_copia(1, &copia).unwrap();
    assert_eq!((hilo.copia.as_ref(), hilo.id == mundo.hilo), (Some(&copia), false));
    assert_eq!(mundo.hilos.de_copia(1, &copia).unwrap().id, hilo.id);
    let todos: Vec<_> = mundo.hilos.todos(1).unwrap().into_iter().map(|h| h.id).collect();
    assert_eq!(todos, [mundo.hilo, hilo.id]);

    let en_copia = |texto: &str| {
        mundo.hilos.enviar(hilo.id, envio(texto)).unwrap();
        esperar("la copia", || mundo.hilos.cola(hilo.id).unwrap().is_empty() && !trabaja(&mundo, hilo.id));
    };
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("c".into())), texto("sigo"), fin()]);
    en_copia("sigue");
    mundo.enviar("en el principal");
    esperar("los dos", || mundo.claude.registro.recibidos.lock().unwrap().len() == 2);
    {
        let recibidos = mundo.claude.registro.recibidos.lock().unwrap();
        assert_eq!((&recibidos[0].carpeta, &recibidos[1].carpeta), (&copia, &mundo.carpeta.path().to_path_buf()));
        // La primera IA de una copia a medias recibe cómo quedó; la del chat principal no lo necesita.
        assert_eq!(recibidos[0].mensaje, "PAQUETE 1\n\nMensaje actual:\nsigue");
        assert_eq!((recibidos[1].mensaje.as_str(), &recibidos[1].sesion_previa), ("en el principal", &None));
    }
    assert!(!mundo.contenidos().contains(&Contenido::Mensaje("sigue".into())));

    // Borrada o cambiada después de abrir el hilo: no trabaja en otro lado.
    mundo.git.1.lock().unwrap().clear();
    mundo.hilos.enviar(hilo.id, envio("otra")).unwrap();
    esperar("que lo diga", || {
        let estado = &mundo.hilos.todos(1).unwrap()[1].estado;
        matches!(estado, Estado::Interrumpido(Motivo::Error(d)) if d.contains("ya no es una copia"))
    });
    assert_eq!(mundo.hilos.cola(hilo.id).unwrap().len(), 1);
    assert_eq!(mundo.claude.registro.recibidos.lock().unwrap().len(), 2);
}

fn trabaja(mundo: &Mundo, hilo: i64) -> bool {
    mundo.hilos.todos(1).unwrap().iter().any(|h| h.id == hilo && h.estado == Estado::Trabajando)
}

#[test]
fn rf_80_una_revision_se_guarda_como_dictamen() {
    for (dicho, espera) in [
        (
            r#"{"veredicto":"CORREGIR","hallazgos":["Falta el total"]}"#,
            Contenido::Dictamen(Dictamen { bien: false, hallazgos: vec!["Falta el total".into()] }),
        ),
        // Sin la forma pedida se ve tal cual.
        (r#"{"otra":1}"#, Contenido::Texto(r#"{"otra":1}"#.into())),
    ] {
        let mundo = Mundo::nuevo();
        mundo.claude.guion(vec![texto("Reviso. "), Paso::Emite(EventoMotor::ConFormato(dicho.into())), fin()]);
        mundo.hilos.enviar(mundo.hilo, Envio { formato: Some(Formato::Revision), ..envio("revisa") }).unwrap();
        esperar("el turno", || mundo.claude.registro.mensajes().len() == 1 && mundo.estado() == Estado::Listo);
        let pedido = mundo.claude.registro.recibidos.lock().unwrap()[0].formato.clone().unwrap();
        assert!(serde_json::from_str::<serde_json::Value>(&pedido).unwrap()["properties"]["veredicto"].is_object());
        assert!(mundo.contenidos().contains(&espera));
        let resumen = mundo.hilos.resumen(mundo.hilo).unwrap();
        assert_eq!(
            resumen.contains("- Falta el total\n\nVEREDICTO: CORREGIR"),
            matches!(espera, Contenido::Dictamen(_))
        );
    }
}

#[test]
fn rnf_un_mensaje_enorme_o_un_modelo_que_parece_opcion_no_entran() {
    let mundo = Mundo::nuevo();
    let manda = |envio| mundo.hilos.enviar(mundo.hilo, envio).unwrap_err();
    assert_eq!(manda(envio(&"a".repeat(MENSAJE_MAXIMO + 1))), ErrorHilos::MuyLargo);
    for malo in ["--dangerously-skip-permissions", "a\nb"] {
        assert_eq!(manda(Envio { modelo: Some(malo.into()), ..envio("x") }), ErrorHilos::ModeloInvalido);
        assert_eq!(manda(Envio { esfuerzo: Some(malo.into()), ..envio("x") }), ErrorHilos::ModeloInvalido);
    }
    assert!(mundo.cola().is_empty());
    // Tampoco al abrir un hilo: no queda una copia sin dueño.
    let nuevo = Nuevo {
        titulo: "Pago".into(),
        repositorio: None,
        envio: envio(&"a".repeat(MENSAJE_MAXIMO + 1)),
        agente: None,
        ciego: false,
        ensaya: None,
        despues_de: Vec::new(),
        pull: None,
        desde: None,
    };
    assert_eq!(mundo.hilos.abrir(1, nuevo).unwrap_err(), ErrorHilos::MuyLargo);
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 1);
}
