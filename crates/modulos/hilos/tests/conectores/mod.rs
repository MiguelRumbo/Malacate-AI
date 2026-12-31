//! Los conectores y las skills dentro de un turno.

use crate::comun::*;
use contratos::capacidades::{DeCuenta, Ofrecida, SkillDada};
use contratos::delegacion::{Alcance, Ayudantes, Dicho};
use contratos::hilos::*;
use contratos::instrucciones::Manda;
use contratos::motores::*;
use contratos::permisos::{Accion, Permisos, Respuesta, Veredicto};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::thread;

const CLAVE: &str = "tienda__buscar";

fn ofrecer(mundo: &Mundo, ia: Ia) {
    let ofrecida = Ofrecida {
        clave: CLAVE.into(),
        conector: "Tienda".into(),
        herramienta: "buscar".into(),
        detalle: String::new(),
        entrada: "{}".into(),
    };
    mundo.capacidades.ofrece.lock().unwrap().push((ia, ofrecida));
}

/// Un turno abierto con el conector a la mano, hasta que se abra la llave.
fn en_turno(mundo: &Mundo) -> Llave {
    let llave = Llave::default();
    let sesion = Paso::Emite(EventoMotor::Sesion("s".into()));
    mundo.claude.guion(vec![sesion, Paso::Espera(llave.clone()), Paso::Emite(EventoMotor::Fin)]);
    mundo.enviar("busca");
    esperar("el turno", || !mundo.hilos.ofrecidas(mundo.hilo).is_empty());
    llave
}

fn pedir(mundo: &Mundo) -> thread::JoinHandle<Result<Dicho, String>> {
    let (hilos, hilo) = (mundo.hilos.clone(), mundo.hilo);
    thread::spawn(move || hilos.usar(hilo, CLAVE, r#"{"texto":"ayer"}"#))
}

#[test]
fn rf_50_nada_se_usa_sin_preguntar() {
    let mundo = Mundo::nuevo();
    ofrecer(&mundo, Ia::Claude);
    let llave = en_turno(&mundo);
    let pide = pedir(&mundo);
    esperar("la pregunta", || !mundo.permisos.pendientes().unwrap().is_empty());
    let solicitud = mundo.permisos.pendientes().unwrap().remove(0);
    let accion = Accion::Conector {
        conector: "Tienda".into(),
        herramienta: "buscar".into(),
        datos: r#"{"texto":"ayer"}"#.into(),
    };
    assert_eq!((solicitud.accion, solicitud.hilo), (accion, mundo.hilo));
    esperar("que se vea", || mundo.estado() == Estado::EsperaPermiso);
    assert!(mundo.capacidades.usadas.lock().unwrap().is_empty());
    mundo.permisos.resolver(solicitud.id, true).unwrap();
    assert_eq!(pide.join().unwrap(), Ok("3 pedidos".to_string().into()));

    let pide = pedir(&mundo);
    esperar("otra pregunta", || !mundo.permisos.pendientes().unwrap().is_empty());
    mundo.permisos.resolver(2, false).unwrap();
    assert!(pide.join().unwrap().unwrap_err().contains("No autorizado"));
    assert_eq!(mundo.capacidades.usadas.lock().unwrap().len(), 1);

    // Con permiso de antes, no pregunta.
    *mundo.permisos.veredicto.lock().unwrap() = Veredicto::Permitir;
    assert!(pedir(&mundo).join().unwrap().is_ok());
    llave.abrir();
    esperar("el fin", || mundo.estado() == Estado::Listo);
    esperar("que cierre", || mundo.capacidades.abiertos.lock().unwrap().is_empty());
    let respuestas =
        mundo.hilos.historia(mundo.hilo, None, 100).unwrap().into_iter().filter_map(|e| match e.contenido {
            Contenido::PermisoResuelto { respuesta, .. } => Some(respuesta),
            _ => None,
        });
    assert_eq!(respuestas.collect::<Vec<_>>(), [Respuesta::Permitida, Respuesta::Negada]);
}

#[test]
fn rf_50_al_terminar_el_turno_ya_nadie_espera() {
    let mundo = Mundo::nuevo();
    ofrecer(&mundo, Ia::Claude);
    assert!(mundo.hilos.usar(mundo.hilo, CLAVE, "{}").is_err());
    let llave = en_turno(&mundo);
    assert!(mundo.hilos.usar(mundo.hilo, "tienda__otra", "{}").is_err());
    let pide = pedir(&mundo);
    esperar("la pregunta", || !mundo.permisos.pendientes().unwrap().is_empty());
    llave.abrir();
    assert!(pide.join().unwrap().is_err() && mundo.capacidades.usadas.lock().unwrap().is_empty());
    esperar("que venza", || mundo.permisos.pendientes().unwrap().is_empty());
}

#[test]
fn rf_50_con_los_ayudantes_apagados_quedan_los_conectores() {
    let mundo = Mundo::nuevo();
    let mut ajustes = nucleo::leer_ajustes(&mundo.base).unwrap();
    ajustes.ayudantes = false;
    nucleo::guardar_ajustes(&mundo.base, &ajustes).unwrap();
    ofrecer(&mundo, Ia::Claude);
    let llave = Llave::default();
    let que = format!("herramienta: malacate/{CLAVE}");
    let usa = Paso::Emite(EventoMotor::AccionInicia { id: "a".into(), que });
    mundo.claude.guion(vec![usa, Paso::Espera(llave.clone()), Paso::Emite(EventoMotor::Fin)]);
    mundo.enviar("busca");
    // Se lee como la conoce la persona, no como la nombra la CLI.
    let vista =
        |e: Evento| matches!(e.contenido, Contenido::AccionInicia { que, .. } if que == "herramienta: Tienda: buscar");
    esperar("la acción", || mundo.hilos.historia(mundo.hilo, None, 100).unwrap().into_iter().any(vista));
    assert_eq!(*mundo.delegacion.pedidas.lock().unwrap(), [(mundo.hilo, Alcance::Nada)]);
    llave.abrir();
    esperar("el fin", || mundo.estado() == Estado::Listo);

    // Apagado todo, el turno es el de siempre.
    ajustes.capacidades = false;
    nucleo::guardar_ajustes(&mundo.base, &ajustes).unwrap();
    mundo.capacidades.skills.lock().unwrap().push(SkillDada {
        nombre: "Recibos".into(),
        detalle: "Escribe recibos".into(),
        carpeta: "/s/1".into(),
        raiz: "/s/1".into(),
    });
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Fin)]);
    mundo.enviar("sigue");
    esperar("el fin", || mundo.claude.registro.mensajes().len() == 2 && mundo.estado() == Estado::Listo);
    let pedido = mundo.claude.registro.recibidos.lock().unwrap()[1].clone();
    assert!(pedido.ayudantes.is_none() && pedido.lecturas.is_empty() && !pedido.mensaje.contains("Recibos"));
    assert!(!mundo.delegacion.apagada.load(Ordering::SeqCst));
}

#[test]
fn rf_50_las_skills_llegan_como_carpetas_que_puede_leer() {
    let mundo = Mundo::nuevo();
    let raiz = PathBuf::from("/s");
    let skill = SkillDada {
        nombre: "Recibos".into(),
        detalle: "Escribe recibos".into(),
        carpeta: "/s/1".into(),
        raiz: raiz.clone(),
    };
    mundo.capacidades.skills.lock().unwrap().push(skill);
    let turno = |n: usize| {
        mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s".into())), Paso::Emite(EventoMotor::Fin)]);
        mundo.enviar("hola");
        esperar("el turno", || mundo.claude.registro.mensajes().len() == n && mundo.estado() == Estado::Listo);
        mundo.claude.registro.recibidos.lock().unwrap()[n - 1].clone()
    };
    let primero = turno(1);
    assert!(primero.mensaje.contains("- Recibos: Escribe recibos (/s/1)"), "{}", primero.mensaje);
    assert!(primero.mensaje.ends_with("Mensaje actual:\nhola") && primero.lecturas == [raiz.clone()]);
    // Ya lo sabe: no se repite, pero la sigue pudiendo leer.
    let segundo = turno(2);
    assert!(segundo.mensaje == "hola" && segundo.lecturas == [raiz], "{}", segundo.mensaje);
    mundo.capacidades.skills.lock().unwrap().clear();
    let tercero = turno(3);
    assert!(tercero.mensaje.contains("Ya no tienes las skills") && tercero.lecturas.is_empty());
}

#[test]
fn rf_70_el_navegador_pregunta_lo_que_de_verdad_va_a_hacer() {
    let mundo = Mundo::nuevo();
    mundo.navegador.ofrece.store(true, Ordering::SeqCst);
    let llave = en_turno(&mundo);
    let (hilos, hilo) = (mundo.hilos.clone(), mundo.hilo);
    assert_eq!(hilos.usar(hilo, "navegador_abrir", "{}"), Err("Falta la dirección".into()));
    let pide = thread::spawn(move || hilos.usar(hilo, "navegador_abrir", "x"));
    esperar("la pregunta", || !mundo.permisos.pendientes().unwrap().is_empty());
    let solicitud = mundo.permisos.pendientes().unwrap().remove(0);
    let accion = Accion::Navegar {
        paso: contratos::permisos::PasoWeb::Abrir,
        sitio: "ejemplo.com".into(),
        propio: false,
        que: "x".into(),
    };
    assert_eq!(solicitud.accion, accion);
    assert!(mundo.navegador.usadas.lock().unwrap().is_empty());
    mundo.permisos.resolver(solicitud.id, true).unwrap();
    assert_eq!(pide.join().unwrap(), Ok("la página".to_string().into()));
    assert_eq!(*mundo.navegador.usadas.lock().unwrap(), [(hilo, "navegador_abrir".into(), accion)]);
    assert!(mundo.capacidades.usadas.lock().unwrap().is_empty());
    llave.abrir();
    esperar("el fin", || mundo.navegador.terminados.lock().unwrap().contains(&hilo));

    // Apagado en Ajustes no se ofrece.
    let mut ajustes = nucleo::leer_ajustes(&mundo.base).unwrap();
    ajustes.navegador = false;
    nucleo::guardar_ajustes(&mundo.base, &ajustes).unwrap();
    esperar("el fin", || mundo.estado() == Estado::Listo);
    let llave = Llave::default();
    mundo.claude.guion(vec![Paso::Espera(llave.clone()), Paso::Emite(EventoMotor::Fin)]);
    mundo.enviar("sigue");
    esperar("el turno", || mundo.estado() == Estado::Trabajando);
    assert!(mundo.hilos.ofrecidas(hilo).is_empty());
    llave.abrir();
}

#[test]
fn rf_72_el_escritorio_viene_apagado_y_su_captura_llega_a_la_ia() {
    let mundo = Mundo::nuevo();
    let hilo = mundo.hilo;
    let ofrece = |mundo: &Mundo| mundo.hilos.ofrecidas(hilo).iter().any(|o| o.clave == "escritorio_ver");
    let mut ajustes = nucleo::leer_ajustes(&mundo.base).unwrap();
    ofrecer(&mundo, Ia::Claude);
    let llave = en_turno(&mundo);
    assert!(!ofrece(&mundo));
    llave.abrir();
    esperar("el fin", || mundo.estado() == Estado::Listo);

    ajustes.escritorio = true;
    nucleo::guardar_ajustes(&mundo.base, &ajustes).unwrap();
    let llave = en_turno(&mundo);
    assert!(ofrece(&mundo));
    *mundo.permisos.veredicto.lock().unwrap() = Veredicto::Permitir;
    let dicho = mundo.hilos.usar(hilo, "escritorio_ver", "{}").unwrap();
    assert_eq!((&*dicho.texto, dicho.imagenes.len()), ("la ventana", 1));
    let usadas = mundo.escritorio.usadas.lock().unwrap().clone();
    assert!(matches!(&usadas[..], [(de, _, Accion::Manejar { .. })] if *de == hilo));
    let antes = mundo.escritorio.terminados.lock().unwrap().len();
    mundo.hilos.detener(hilo).unwrap();
    esperar("que la suelte", || mundo.escritorio.terminados.lock().unwrap().len() > antes);
    llave.abrir();
}

#[test]
fn rf_92_una_extension_pregunta_lo_que_de_verdad_va_a_hacer() {
    let mundo = Mundo::nuevo();
    mundo.extensiones.ofrece.store(true, Ordering::SeqCst);
    let llave = en_turno(&mundo);
    let (hilos, hilo) = (mundo.hilos.clone(), mundo.hilo);
    assert_eq!(hilos.usar(hilo, "extension_docker_mover", "{}"), Err("Falta el contenedor".into()));
    let pide = thread::spawn(move || hilos.usar(hilo, "extension_docker_mover", "x"));
    esperar("la pregunta", || !mundo.permisos.pendientes().unwrap().is_empty());
    let solicitud = mundo.permisos.pendientes().unwrap().remove(0);
    let paso = contratos::permisos::PasoExtension::Cambiar;
    let accion = Accion::Extension { paso, donde: "Docker: web".into(), que: "x".into() };
    assert_eq!(solicitud.accion, accion);
    assert!(mundo.extensiones.usadas.lock().unwrap().is_empty());
    mundo.permisos.resolver(solicitud.id, true).unwrap();
    assert_eq!(pide.join().unwrap(), Ok(Dicho::from("Hecho.".to_string())));
    assert_eq!(*mundo.extensiones.usadas.lock().unwrap(), [("extension_docker_mover".into(), accion)]);
    assert!(mundo.capacidades.usadas.lock().unwrap().is_empty());
    llave.abrir();
}

#[test]
fn rf_77_lo_contestado_llega_a_la_ia_y_queda_sin_secretos() {
    use contratos::permisos::Pregunta;
    let mundo = Mundo::nuevo();
    let pregunta = Pregunta { titulo: "Color".into(), texto: "¿Cuál?".into(), opciones: Vec::new(), varias: false };
    let pide = |id: &str| {
        let accion = Accion::Preguntar { preguntas: vec![pregunta.clone()] };
        Paso::Emite(EventoMotor::Permiso(SolicitudPermiso { id: id.into(), accion }))
    };
    let llave = Llave::default();
    mundo.claude.guion(vec![pide("a"), pide("b"), Paso::Espera(llave.clone()), Paso::Emite(EventoMotor::Fin)]);
    mundo.enviar("hazlo");
    esperar("las preguntas", || mundo.permisos.pendientes().unwrap().len() == 2);
    let ids: Vec<i64> = mundo.permisos.pendientes().unwrap().iter().map(|s| s.id).collect();
    let dicho = vec![vec!["con ghp_aB3dE5fG7hI9jK1lM3nO5pQ7rS9tU1vW3xY5".to_string()]];
    mundo.permisos.contestar(ids[0], &dicho).unwrap();
    mundo.permisos.resolver(ids[1], false).unwrap();
    esperar("las respuestas", || mundo.claude.registro.respuestas.lock().unwrap().len() == 2);
    let respuestas = mundo.claude.registro.respuestas.lock().unwrap().clone();
    assert!(respuestas.contains(&("a".into(), Decision::Contestar(dicho))));
    assert!(
        respuestas.iter().any(|(id, d)| id == "b"
            && matches!(d, Decision::Negar { motivo } if motivo.starts_with("La persona no contestó")))
    );
    let guardado = mundo.hilos.historia(mundo.hilo, None, 100).unwrap().into_iter().find_map(|e| match e.contenido {
        Contenido::Contestado { respuestas, .. } => Some(respuestas),
        _ => None,
    });
    assert_eq!(guardado, Some(vec![vec!["con [secreto tapado]".to_string()]]));
    llave.abrir();
}

#[test]
fn rf_88_la_ia_recibe_los_nombres_y_lo_que_uso_llega_al_consumo() {
    let mundo = Mundo::nuevo();
    ofrecer(&mundo, Ia::Claude);
    let skill =
        SkillDada { nombre: "Recibos".into(), detalle: "x".into(), carpeta: "/s/1".into(), raiz: "/s/1".into() };
    mundo.capacidades.skills.lock().unwrap().push(skill.clone());
    let uso = UsoAnotado {
        clase: ClaseDeUso::Conector,
        nombre: "Tienda".into(),
        plugin: None,
        subagente: None,
        veces: 1,
        fallas: 0,
        herramientas: vec![("buscar".into(), 1)],
        tokens: None,
    };
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Uso(uso.clone())), Paso::Emite(EventoMotor::Fin)]);
    mundo.enviar("busca");
    esperar("la medición", || !mundo.consumo.0.lock().unwrap().is_empty());
    assert_eq!(mundo.consumo.0.lock().unwrap()[0].usos, Some(vec![uso]));
    let pedido = mundo.claude.registro.recibidos.lock().unwrap()[0].clone();
    assert_eq!(pedido.skills, [skill]);
    assert_eq!(pedido.ofrecidas.iter().map(|o| o.clave.as_str()).collect::<Vec<_>>(), [CLAVE]);
}

#[test]
fn rf_95_lo_que_detiene_el_filtro_se_pregunta_una_sola_vez() {
    let mundo = Mundo::nuevo();
    ofrecer(&mundo, Ia::Claude);
    assert!(mundo.hilos.filtrar(mundo.hilo, "ls").is_err(), "sin turno no procede nada");
    let (primera, segunda) = (Llave::default(), Llave::default());
    let despues = SolicitudPermiso {
        id: "suya".into(),
        accion: Accion::Ejecutar { comando: "git push".into(), carpeta: Some("/otra".into()) },
    };
    mundo.claude.guion(vec![
        Paso::Emite(EventoMotor::Sesion("s".into())),
        Paso::Espera(primera.clone()),
        Paso::Emite(EventoMotor::Permiso(despues)),
        Paso::Espera(segunda.clone()),
        Paso::Emite(EventoMotor::Fin),
    ]);
    mundo.enviar("publica");
    esperar("el turno", || !mundo.hilos.ofrecidas(mundo.hilo).is_empty());
    for pasa in ["", "ls"] {
        assert_eq!(mundo.hilos.filtrar(mundo.hilo, pasa), Ok(()));
    }
    let publica = || {
        let (hilos, hilo) = (mundo.hilos.clone(), mundo.hilo);
        thread::spawn(move || hilos.filtrar(hilo, "git push"))
    };
    let pide = publica();
    esperar("la pregunta", || !mundo.permisos.pendientes().unwrap().is_empty());
    assert_eq!(mundo.permisos.pendientes().unwrap()[0].motivo, "Publica");
    mundo.permisos.resolver(1, false).unwrap();
    assert!(pide.join().unwrap().unwrap_err().contains("No autorizado"));

    let pide = publica();
    esperar("otra pregunta", || !mundo.permisos.pendientes().unwrap().is_empty());
    mundo.permisos.resolver(2, true).unwrap();
    assert_eq!(pide.join().unwrap(), Ok(()));
    // La IA lo consulta otra vez por su cuenta: ya está contestado.
    primera.abrir();
    esperar("la respuesta", || !mundo.claude.registro.respuestas.lock().unwrap().is_empty());
    assert_eq!(mundo.claude.registro.respuestas.lock().unwrap()[0], ("suya".into(), Decision::Permitir));
    assert!(mundo.permisos.pendientes().unwrap().is_empty());

    // Si el turno acaba sin respuesta, no procede.
    let pide = publica();
    esperar("la última", || !mundo.permisos.pendientes().unwrap().is_empty());
    segunda.abrir();
    assert!(pide.join().unwrap().is_err());
}

#[test]
fn rf_122_un_conector_de_la_cuenta_pregunta_antes_de_cada_uso() {
    let mundo = Mundo::nuevo();
    let notas = DeCuenta { id: "a".into(), nombre: "Notas".into(), direccion: String::new(), listo: true };
    mundo.capacidades.de_cuenta.lock().unwrap().push((Ia::Claude, notas.clone()));
    *mundo.instrucciones.manda.lock().unwrap() = Manda::Encendido;
    let (primera, segunda) = (Llave::default(), Llave::default());
    let accion =
        |datos: &str| Accion::Conector { conector: "Notas".into(), herramienta: "buscar".into(), datos: datos.into() };
    let despues = SolicitudPermiso { id: "suya".into(), accion: accion("ayer") };
    mundo.claude.guion(vec![
        Paso::Emite(EventoMotor::Sesion("s".into())),
        Paso::Espera(primera.clone()),
        Paso::Emite(EventoMotor::Permiso(despues)),
        Paso::Espera(segunda.clone()),
        Paso::Emite(EventoMotor::Fin),
    ]);
    mundo.enviar("busca");
    esperar("el pedido", || !mundo.claude.registro.recibidos.lock().unwrap().is_empty());
    let pedido = mundo.claude.registro.recibidos.lock().unwrap()[0].clone();
    assert_eq!((pedido.de_cuenta, pedido.sin_archivos), (vec![notas], true));

    let usa = |datos: &str| {
        let (hilos, hilo, dicho) = (mundo.hilos.clone(), mundo.hilo, format!("notas {datos}"));
        thread::spawn(move || hilos.filtrar(hilo, &dicho))
    };
    let pide = usa("hoy");
    esperar("la pregunta", || !mundo.permisos.pendientes().unwrap().is_empty());
    let solicitud = mundo.permisos.pendientes().unwrap().remove(0);
    assert_eq!(solicitud.accion, accion("hoy"), "se ve lo que manda");
    mundo.permisos.resolver(solicitud.id, false).unwrap();
    assert!(pide.join().unwrap().unwrap_err().contains("No autorizado"));

    // La CLI lo consulta otra vez por su cuenta: ya está contestado.
    let pide = usa("ayer");
    esperar("otra pregunta", || !mundo.permisos.pendientes().unwrap().is_empty());
    mundo.permisos.resolver(2, true).unwrap();
    assert_eq!(pide.join().unwrap(), Ok(()));
    primera.abrir();
    esperar("la respuesta", || !mundo.claude.registro.respuestas.lock().unwrap().is_empty());
    assert_eq!(mundo.claude.registro.respuestas.lock().unwrap()[0], ("suya".into(), Decision::Permitir));

    // Con permiso de antes, no pregunta.
    *mundo.permisos.veredicto.lock().unwrap() = Veredicto::Permitir;
    assert_eq!(usa("mañana").join().unwrap(), Ok(()));
    segunda.abrir();
}
