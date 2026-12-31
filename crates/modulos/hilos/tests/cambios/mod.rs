//! Lo que cambió un hilo, lo que la persona no ha visto y sus notas.

use crate::comun::*;
use crate::reabrir;
use contratos::avisos::Aviso;
use contratos::balanceador::Nivel;
use contratos::git::ClaseLinea;
use contratos::hilos::*;
use contratos::motores::*;
use contratos::permisos::Modo;
use std::time::Duration;

fn turno(mundo: &Mundo, mensaje: &str) {
    let van = mundo.claude.registro.mensajes().len();
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s1".into())), texto("Listo"), fin()]);
    mundo.enviar(mensaje);
    esperar(mensaje, || mundo.claude.registro.mensajes().len() > van && mundo.estado() == Estado::Listo);
}

fn desde(mundo: &Mundo, periodo: Periodo) -> Result<String, ErrorHilos> {
    mundo.hilos.cambios(mundo.hilo, periodo).map(|c| c.archivos[0].ruta.clone())
}

fn linea(ruta: &str) -> Sobre {
    Sobre::Linea { ruta: ruta.into(), clase: ClaseLinea::Mas, numero: 24, codigo: "enviar()".into() }
}

#[test]
fn rf_40_cada_periodo_compara_con_su_punto() {
    let mundo = Mundo::nuevo();
    assert_eq!(desde(&mundo, Periodo::SinGuardar).unwrap(), "HEAD");
    assert_eq!(desde(&mundo, Periodo::UltimoTurno), Err(ErrorHilos::SinPunto));
    assert_eq!(desde(&mundo, Periodo::TodoElHilo), Err(ErrorHilos::SinPunto), "el chat principal no nació de nada");
    turno(&mundo, "uno");
    let primera = mundo.git.4.lock().unwrap()[0].clone();
    assert_eq!(desde(&mundo, Periodo::UltimoTurno).unwrap(), primera);
    turno(&mundo, "dos");
    assert_ne!(desde(&mundo, Periodo::UltimoTurno).unwrap(), primera);
    let h = mundo
        .hilos
        .abrir(
            1,
            Nuevo {
                agente: None,
                ciego: false,
                ensaya: None,
                despues_de: Vec::new(),
                pull: None,
                desde: None,
                repositorio: None,
                titulo: "Pago".into(),
                envio: envio("haz el pago"),
            },
        )
        .unwrap()
        .hilo;
    assert_eq!(mundo.hilos.cambios(h.id, Periodo::TodoElHilo).unwrap().archivos[0].ruta, "c0");
}

#[test]
fn rf_40_en_plan_no_se_marca_y_las_marcas_viejas_se_sueltan() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s1".into())), fin()]);
    mundo.hilos.enviar(mundo.hilo, Envio { modo: Modo::Plan, ..envio("piensa") }).unwrap();
    esperar("el plan", || mundo.claude.registro.mensajes().len() == 1 && mundo.estado() == Estado::Listo);
    assert!(mundo.git.4.lock().unwrap().is_empty());
    for n in 0..12 {
        turno(&mundo, &format!("turno {n}"));
    }
    let quedan = mundo.git.4.lock().unwrap().clone();
    assert_eq!(quedan.len(), 10);
    assert_eq!(desde(&mundo, Periodo::UltimoTurno).unwrap(), quedan[9]);
}

#[test]
fn rf_40_vaciar_un_hilo_suelta_sus_marcas() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s1".into())), fin()]);
    let h = mundo
        .hilos
        .abrir(
            1,
            Nuevo {
                agente: None,
                ciego: false,
                ensaya: None,
                despues_de: Vec::new(),
                pull: None,
                desde: None,
                repositorio: None,
                titulo: "Pago".into(),
                envio: envio("haz el pago"),
            },
        )
        .unwrap()
        .hilo;
    let listo = || mundo.hilos.todos(1).unwrap().iter().any(|x| x.id == h.id && x.estado == Estado::Listo);
    esperar("el hilo", || listo() && mundo.git.4.lock().unwrap().len() == 1);
    esperar("que se pueda borrar", || mundo.hilos.borrar(h.id).is_ok());
    assert!(mundo.hilos.cambios(h.id, Periodo::UltimoTurno).is_ok(), "en la papelera todavía se ve");
    mundo.hilos.vaciar(h.id).unwrap();
    assert!(mundo.git.4.lock().unwrap().is_empty());
}

#[test]
fn rf_35_lo_que_termino_sin_que_lo_vieras() {
    let mundo = Mundo::nuevo();
    let sin_ver = || mundo.hilos.principal(1).unwrap().sin_ver;
    assert!(!sin_ver());
    let avisos = mundo.avisos.escuchar();
    turno(&mundo, "uno");
    assert!(sin_ver());
    // El aviso sale justo después de guardarse: se espera por él.
    let llega = std::iter::from_fn(|| avisos.recv_timeout(Duration::from_secs(10)).ok());
    let dicho = llega.into_iter().find_map(|a| if let Aviso::Hilo(h) = a { Some(h.sin_ver) } else { None });
    assert_eq!(dicho, Some(true), "la pantalla se entera al terminar");
    let avisos = mundo.avisos.escuchar();
    mundo.hilos.visto(mundo.hilo).unwrap();
    mundo.hilos.visto(mundo.hilo).unwrap();
    assert!(!sin_ver());
    let dichos = avisos.try_iter().filter(|a| matches!(a, Aviso::Hilo(_))).count();
    assert_eq!(dichos, 1, "solo se avisa si algo cambió");

    turno(&mundo, "dos");
    let (_base, _nuevo, hilos) = reabrir(&mundo);
    assert!(hilos.principal(1).unwrap().sin_ver, "sigue sin ver al volver a abrir la app");
}

#[test]
fn rf_40_las_notas_se_guardan_y_viajan_en_un_mensaje() {
    let mundo = Mundo::nuevo();
    let anotar = |ruta: &str, texto: &str| mundo.hilos.anotar(mundo.hilo, linea(ruta), texto);
    assert_eq!(anotar("a.ts", "  ").unwrap_err(), ErrorHilos::TextoVacio);
    assert_eq!(mundo.hilos.enviar_notas(mundo.hilo, envio("")).unwrap_err(), ErrorHilos::TextoVacio);
    let una = anotar("a.ts", " Falta el número ").unwrap();
    let otra = anotar("b.ts", "Sobra").unwrap();
    anotar("c.ts", "Bien").unwrap();
    assert_eq!(una.texto, "Falta el número");
    mundo.hilos.cambiar_nota(una.id, "Falta el número de pedido").unwrap();
    mundo.hilos.quitar_nota(otra.id).unwrap();
    assert_eq!(mundo.hilos.quitar_nota(otra.id), Err(ErrorHilos::NoExiste));

    let (_base, _nuevo, hilos) = reabrir(&mundo);
    let guardadas: Vec<String> = hilos.notas(mundo.hilo).unwrap().into_iter().map(|n| n.texto).collect();
    assert_eq!(guardadas, ["Falta el número de pedido", "Bien"], "siguen ahí al volver a abrir");
    drop(hilos);

    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s1".into())), fin()]);
    mundo.hilos.enviar_notas(mundo.hilo, envio("")).unwrap();
    esperar("el mensaje", || mundo.claude.registro.mensajes().len() == 1);
    let mensaje = &mundo.claude.registro.mensajes()[0];
    for parte in ["`a.ts`, línea 24", "enviar()", "Falta el número de pedido", "2. En `c.ts`"] {
        assert!(mensaje.contains(parte), "{mensaje}");
    }
    assert!(!mensaje.contains("Sobra"));
    assert_eq!(mundo.hilos.notas(mundo.hilo).unwrap(), []);
}

#[test]
fn rf_107_deshacer_regresa_al_punto_del_turno_y_la_ia_se_entera() {
    let mundo = Mundo::nuevo();
    let nada = mundo.hilos.deshacible(mundo.hilo).unwrap();
    assert_eq!((nada.deshacer, nada.rehacer), (None, None));
    turno(&mundo, "uno");
    turno(&mundo, "dos");
    let puntos = mundo.git.4.lock().unwrap().clone();
    let segundo = mundo.hilos.deshacible(mundo.hilo).unwrap().deshacer.unwrap();
    assert_eq!(mundo.hilos.deshacer(mundo.hilo, segundo - 1), Err(ErrorHilos::SinPunto), "no es el que se vio");
    mundo.hilos.deshacer(mundo.hilo, segundo).unwrap();
    let (de, a) = mundo.git.7.lock().unwrap().last().cloned().unwrap();
    assert_eq!(a, puntos[1]);

    // Se puede rehacer, o deshacer también el anterior.
    let ve = mundo.hilos.deshacible(mundo.hilo).unwrap();
    assert_eq!((ve.deshacer, ve.rehacer), (Some(segundo - 1), Some(segundo)));
    mundo.hilos.rehacer(mundo.hilo, segundo).unwrap();
    assert_eq!(mundo.git.7.lock().unwrap().last().unwrap().1, de);
    let ve = mundo.hilos.deshacible(mundo.hilo).unwrap();
    assert_eq!((ve.deshacer, ve.rehacer), (Some(segundo), None));

    mundo.hilos.deshacer(mundo.hilo, segundo).unwrap();
    turno(&mundo, "tres");
    let mensajes = mundo.claude.registro.mensajes();
    assert!(mensajes.last().unwrap().contains("la persona deshizo"), "{mensajes:?}");
    assert_eq!(mundo.hilos.deshacible(mundo.hilo).unwrap().rehacer, None, "ya se trabajó encima");
    turno(&mundo, "cuatro");
    assert!(!mundo.claude.registro.mensajes().last().unwrap().contains("la persona deshizo"));
    let eventos = mundo.hilos.historia(mundo.hilo, None, 100).unwrap();
    assert_eq!(eventos.iter().filter(|e| matches!(e.contenido, Contenido::Deshecho { archivos: 1 })).count(), 2);
}

#[test]
fn rf_108_se_encuentra_lo_que_dijo_la_persona_y_lo_que_dijo_la_ia() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![
        Paso::Emite(EventoMotor::Sesion("s1".into())),
        texto("La función está"),
        texto(" lista"),
        fin(),
    ]);
    mundo.enviar("Arregla el pago");
    esperar("el turno", || mundo.claude.registro.mensajes().len() == 1 && mundo.estado() == Estado::Listo);
    turno(&mundo, "Ahora el correo");
    let uno = |que: &str| mundo.hilos.buscar(que).unwrap();
    let hallado = uno("FUNCION esta lista");
    assert_eq!(hallado.len(), 1, "una frase entre dos pedazos");
    assert_eq!((hallado[0].quien, hallado[0].hilo), (Some(Ia::Claude), mundo.hilo));
    assert_eq!(uno("pago")[0].quien, None);
    assert_eq!(uno("listo").len() + uno("lista").len(), 2);
    assert!(uno("a").is_empty() && uno("no está en ningún lado").is_empty());
}

#[test]
fn rf_131_deshacer_cuenta_en_contra_y_rehacer_lo_olvida() {
    let mundo = Mundo::nuevo();
    let anotadas = || mundo.aprendizaje.1.lock().unwrap().values().map(|c| (c.turno, c.bien)).collect::<Vec<_>>();
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s1".into())), fin()]);
    let tarea = Some(contratos::reparto::Tarea::Implementar);
    mundo.hilos.enviar(mundo.hilo, Envio { tarea, ..envio("uno") }).unwrap();
    esperar("el turno", || mundo.contenidos().contains(&Contenido::Fin) && mundo.estado() == Estado::Listo);
    // Terminar no dice si quedó bien.
    assert_eq!(anotadas(), []);
    let turno = mundo.hilos.deshacible(mundo.hilo).unwrap().deshacer.unwrap();
    mundo.hilos.deshacer(mundo.hilo, turno).unwrap();
    assert_eq!(anotadas(), [(turno, false)]);
    let suya = mundo.aprendizaje.1.lock().unwrap()[&turno].clone();
    assert_eq!((suya.modelo.as_str(), suya.esfuerzo.as_deref(), suya.nivel), ("m1", Some("alto"), Nivel::Medio));
    mundo.hilos.rehacer(mundo.hilo, turno).unwrap();
    assert_eq!(anotadas(), []);
}
