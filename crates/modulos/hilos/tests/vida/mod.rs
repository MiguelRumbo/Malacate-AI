//! Hilos propios: abrir, entregar, archivar y borrar.

use crate::comun::*;
use crate::reabrir;
use contratos::ajustes::Ajustes;
use contratos::avisos::Aviso;
use contratos::hilos::*;
use contratos::motores::*;
use contratos::permisos::Veredicto;
use std::path::{Path, PathBuf};

fn sesion(id: &str) -> Paso {
    Paso::Emite(EventoMotor::Sesion(id.into()))
}

fn nuevo(titulo: &str, objetivo: &str) -> Nuevo {
    Nuevo {
        agente: None,
        ciego: false,
        ensaya: None,
        despues_de: Vec::new(),
        pull: None,
        desde: None,
        repositorio: None,
        titulo: titulo.into(),
        envio: envio(objetivo),
    }
}

fn hilo(mundo: &Mundo, id: i64) -> Hilo {
    mundo.hilos.todos(1).unwrap().into_iter().find(|h| h.id == id).unwrap()
}

fn quieto(mundo: &Mundo, id: i64) {
    esperar("que acabe", || mundo.hilos.cola(id).unwrap().is_empty() && hilo(mundo, id).estado == Estado::Listo);
}

/// Un hilo que ya respondió «Listo» y dejó `hecho.txt`.
fn trabajado(mundo: &Mundo, titulo: &str) -> Hilo {
    *mundo.permisos.veredicto.lock().unwrap() = Veredicto::Permitir;
    let pasos = vec![sesion("h1"), Paso::Pide("hecho.txt"), Paso::Respuestas, texto("Listo"), fin()];
    mundo.claude.guion(pasos);
    let abierto = mundo.hilos.abrir(1, nuevo(titulo, "haz el pago")).unwrap().hilo;
    quieto(mundo, abierto.id);
    hilo(mundo, abierto.id)
}

fn copia(hilo: &Hilo) -> PathBuf {
    hilo.copia.clone().unwrap()
}

fn entregas(hilos: &dyn Hilos, principal: i64) -> Vec<Entrega> {
    let eventos = hilos.historia(principal, None, 500).unwrap();
    let entrega = |e: Evento| if let Contenido::Entrega(e) = e.contenido { Some(e) } else { None };
    eventos.into_iter().filter_map(entrega).collect()
}

#[test]
fn rf_31_abrir_crea_su_copia_y_trabaja_ahi() {
    let mundo = Mundo::nuevo();
    let abierto = mundo.hilos.abrir(1, nuevo(" Pago con tarjeta ", "haz el pago")).unwrap();
    assert_eq!((abierto.sin_guardar, abierto.con_lfs), (2, false));
    let suya = mundo.carpeta.path().join("Malacate/prueba/pago-con-tarjeta");
    assert_eq!(copia(&abierto.hilo), suya);
    assert_eq!(abierto.hilo.titulo.as_deref(), Some("Pago con tarjeta"));
    quieto(&mundo, abierto.hilo.id);
    let recibidos = mundo.claude.registro.recibidos.lock().unwrap();
    assert_eq!((recibidos[0].carpeta.as_path(), recibidos[0].mensaje.as_str()), (suya.as_path(), "haz el pago"));
}

#[test]
fn rf_31_lo_que_no_se_puede_abrir_no_deja_copia() {
    let mundo = Mundo::nuevo();
    let falla = |n: Nuevo| mundo.hilos.abrir(1, n).unwrap_err();
    assert_eq!(falla(nuevo("  ", "algo")), ErrorHilos::TextoVacio);
    assert_eq!(falla(nuevo("a", " ")), ErrorHilos::TextoVacio);
    // RF-11: la lista de IAs también vale para un hilo nuevo.
    let con_codex = Nuevo {
        agente: None,
        ciego: false,
        ensaya: None,
        despues_de: Vec::new(),
        pull: None,
        desde: None,
        repositorio: None,
        envio: Envio { ia: Some(Ia::Codex), ..envio("algo") },
        titulo: "a".into(),
    };
    assert_eq!(falla(con_codex), ErrorHilos::IaNoPermitida);
    assert!(!mundo.carpeta.path().join("Malacate").exists());
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 1);
}

#[test]
fn rf_33_recibe_objetivo_decisiones_y_memoria_no_la_charla() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![sesion("s1"), texto("hola"), fin()]);
    mundo.enviar("una charla privada");
    esperar("el principal", || mundo.claude.registro.mensajes().len() == 1 && mundo.estado() == Estado::Listo);
    mundo.contexto.decisiones.lock().unwrap().push("usa pesos".into());
    let h = mundo.hilos.abrir(1, nuevo("Pago", "haz el pago")).unwrap().hilo;
    quieto(&mundo, h.id);

    let armados = mundo.contexto.armados.lock().unwrap();
    let material = armados.last().unwrap();
    assert!(material.historia.is_empty() && material.objetivo.is_none(), "{material:?}");
    assert_eq!(mundo.claude.registro.mensajes()[1], "PAQUETE 1\n\nMensaje actual:\nhaz el pago");
    assert_eq!(mundo.claude.registro.recibidos.lock().unwrap()[1].sesion_previa, None);
}

#[test]
fn rf_34_la_entrega_llega_al_principal_con_sus_archivos() {
    let mundo = Mundo::nuevo();
    let h = trabajado(&mundo, "Pago");
    mundo.hilos.terminar(h.id).unwrap();
    mundo.hilos.terminar(h.id).unwrap();
    let esperada = Entrega {
        hilo: h.id,
        titulo: "Pago".into(),
        ia: Ia::Claude,
        resumen: "Listo".into(),
        archivos: vec!["hecho.txt".into()],
        total: Some(1),
        rama: None,
    };
    assert_eq!(entregas(&*mundo.hilos, mundo.hilo), std::slice::from_ref(&esperada));
    assert_eq!(hilo(&mundo, h.id).situacion, Situacion::Terminado);

    let (_base, _nuevo, hilos) = reabrir(&mundo);
    hilos.terminar(h.id).unwrap();
    assert_eq!(entregas(&hilos, mundo.hilo), [esperada]);
}

#[test]
fn rf_34_la_ia_del_principal_se_entera_una_sola_vez() {
    let mundo = Mundo::nuevo();
    let manda = |texto: &str, van: usize| {
        mundo.claude.guion(vec![sesion("s1"), fin()]);
        mundo.enviar(texto);
        esperar(texto, || mundo.claude.registro.mensajes().len() == van && mundo.estado() == Estado::Listo);
    };
    manda("hola", 1);
    let h = trabajado(&mundo, "Pago");
    mundo.hilos.terminar(h.id).unwrap();
    manda("¿cómo va?", 3);
    manda("gracias", 4);

    let mensajes = mundo.claude.registro.mensajes();
    assert_eq!(mensajes[2..], ["PAQUETE 1\n\nMensaje actual:\n¿cómo va?", "gracias"]);
    let armados = mundo.contexto.armados.lock().unwrap();
    let turno = &armados[0].historia[0][0];
    assert_eq!(
        (armados[0].historia.len(), turno.quien, turno.hizo.as_slice()),
        (1, Some(Ia::Claude), &["Cambió hecho.txt".to_string()][..])
    );
    assert!(turno.dijo.contains("«Pago»") && turno.dijo.ends_with("Listo"), "{}", turno.dijo);
}

#[test]
fn rf_34_sin_trabajo_no_hay_nada_que_entregar() {
    let mundo = Mundo::nuevo();
    let copia = mundo.carpeta.path().join("retomada");
    mundo.git.1.lock().unwrap().push(copia.clone());
    let h = mundo.hilos.de_copia(1, &copia).unwrap();
    assert_eq!(mundo.hilos.terminar(h.id), Err(ErrorHilos::NadaQueEntregar));
    assert_eq!(mundo.hilos.terminar(mundo.hilo), Err(ErrorHilos::EsPrincipal));
    // Una copia retomada no sabe de qué punto nació: no se inventa el número.
    mundo.hilos.enviar(h.id, envio("sigue")).unwrap();
    quieto(&mundo, h.id);
    mundo.hilos.terminar(h.id).unwrap();
    let entrega = entregas(&*mundo.hilos, mundo.hilo).remove(0);
    assert_eq!((entrega.titulo.as_str(), entrega.total, entrega.resumen.as_str()), ("retomada", None, ""));
}

#[test]
fn rf_138_cambiar_el_nombre_no_mueve_su_carpeta() {
    let mundo = Mundo::nuevo();
    let suyo = trabajado(&mundo, "Pago");
    mundo.hilos.nombrar(suyo.id, "  Pago con tarjeta  ").unwrap();
    let despues = hilo(&mundo, suyo.id);
    assert_eq!(despues.titulo.as_deref(), Some("Pago con tarjeta"));
    assert_eq!(despues.copia, suyo.copia);
    assert_eq!(mundo.hilos.nombrar(suyo.id, "  "), Err(ErrorHilos::TextoVacio));
    let principal = mundo.hilos.principal(1).unwrap().id;
    assert_eq!(mundo.hilos.nombrar(principal, "Otro"), Err(ErrorHilos::EsPrincipal));
}

#[test]
fn rf_36_archivar_no_toca_la_carpeta_y_escribirle_lo_abre() {
    let mundo = Mundo::nuevo();
    let h = trabajado(&mundo, "Pago");
    mundo.hilos.archivar(h.id).unwrap();
    assert_eq!(hilo(&mundo, h.id).situacion, Situacion::Archivado);
    assert!(copia(&h).join("hecho.txt").exists());
    mundo.hilos.restaurar(h.id).unwrap();
    assert_eq!(hilo(&mundo, h.id).situacion, Situacion::Abierto);

    mundo.hilos.archivar(h.id).unwrap();
    let avisos = mundo.avisos.escuchar();
    mundo.hilos.enviar(h.id, envio("otra cosa")).unwrap();
    assert_eq!(hilo(&mundo, h.id).situacion, Situacion::Abierto);
    let aviso = avisos.try_iter().find_map(|a| if let Aviso::Hilo(h) = a { Some(h.situacion) } else { None });
    assert_eq!(aviso, Some(Situacion::Abierto));
    assert_eq!(mundo.hilos.archivar(mundo.hilo), Err(ErrorHilos::EsPrincipal));
}

#[test]
fn rf_43_borrar_va_a_la_papelera_y_vuelve() {
    let mundo = Mundo::nuevo();
    let h = trabajado(&mundo, "Pago");
    let guardada = mundo.carpeta.path().join(format!("Malacate/.papelera/{}", h.id));
    mundo.hilos.borrar(h.id).unwrap();
    assert!(!copia(&h).exists() && guardada.join("hecho.txt").exists());
    assert_eq!(mundo.hilos.entorno(h.id).unwrap().carpeta, guardada);

    let en_papelera = Err(ErrorHilos::EnPapelera);
    assert_eq!(mundo.hilos.enviar(h.id, envio("sigue")).map(drop), en_papelera);
    assert_eq!(mundo.hilos.borrar(h.id), en_papelera);
    assert_eq!(mundo.hilos.archivar(h.id), en_papelera);
    assert_eq!(mundo.hilos.terminar(h.id), en_papelera);
    assert_eq!(mundo.hilos.de_copia(1, &guardada).map(drop), en_papelera);
    assert!(mundo.hilos.cola(h.id).unwrap().is_empty());

    mundo.hilos.restaurar(h.id).unwrap();
    assert_eq!(hilo(&mundo, h.id).situacion, Situacion::Abierto);
    assert!(copia(&h).join("hecho.txt").exists() && !guardada.exists());
}

#[test]
fn rf_36_vaciar_solo_borra_lo_que_esta_en_la_papelera() {
    let mundo = Mundo::nuevo();
    let h = trabajado(&mundo, "Pago");
    for id in [h.id, mundo.hilo] {
        assert_eq!(mundo.hilos.vaciar(id), Err(ErrorHilos::FueraDePapelera));
    }
    assert!(copia(&h).join("hecho.txt").exists());
    mundo.hilos.borrar(h.id).unwrap();
    mundo.hilos.vaciar(h.id).unwrap();
    assert!(mundo.hilos.todos(1).unwrap().iter().all(|otro| otro.id != h.id));
    assert!(!mundo.carpeta.path().join(format!("Malacate/.papelera/{}", h.id)).exists());
    assert!(!mundo.hilos.historia(h.id, None, 10).unwrap().is_empty(), "la conversación se queda");
    assert_eq!(mundo.hilos.restaurar(h.id), Err(ErrorHilos::NoExiste));
}

#[test]
fn rf_36_borrar_con_un_turno_en_marcha_devuelve_ocupado() {
    let mundo = Mundo::nuevo();
    let llave = Llave::default();
    mundo.claude.guion(vec![Paso::Espera(llave.clone()), fin()]);
    let h = mundo.hilos.abrir(1, nuevo("Pago", "haz el pago")).unwrap().hilo;
    for intento in [mundo.hilos.borrar(h.id), mundo.hilos.archivar(h.id), mundo.hilos.terminar(h.id)] {
        assert_eq!(intento, Err(ErrorHilos::Ocupado));
    }
    llave.abrir();
    quieto(&mundo, h.id);
    mundo.hilos.borrar(h.id).unwrap();
}

#[test]
fn rf_36_si_no_se_puede_mover_el_hilo_queda_como_estaba() {
    let mundo = Mundo::nuevo();
    let h = trabajado(&mundo, "Pago");
    mundo.hilos.archivar(h.id).unwrap();
    // Un archivo donde iría la papelera de este hilo.
    let destino = mundo.carpeta.path().join(format!("Malacate/.papelera/{}", h.id));
    std::fs::create_dir_all(destino.parent().unwrap()).unwrap();
    std::fs::write(&destino, "estorbo").unwrap();
    assert!(matches!(mundo.hilos.borrar(h.id), Err(ErrorHilos::Git(_))));
    assert_eq!(hilo(&mundo, h.id).situacion, Situacion::Archivado);
    assert!(copia(&h).join("hecho.txt").exists());
}

#[test]
fn rf_43_un_cierre_a_media_mudanza_se_repara() {
    let anotado = |mundo: &Mundo, h: &Hilo| {
        let sql = "UPDATE hilos SET situacion = '\"EnPapelera\"' WHERE id = ?1";
        mundo.base.con(|c| c.execute(sql, [h.id])).unwrap();
    };
    // Se anotó y no se alcanzó a mover.
    let mundo = Mundo::nuevo();
    let h = trabajado(&mundo, "Pago");
    anotado(&mundo, &h);
    mundo.hilos.restaurar(h.id).unwrap();
    assert!(copia(&h).join("hecho.txt").exists());
    anotado(&mundo, &h);
    mundo.hilos.vaciar(h.id).unwrap();
    assert!(!copia(&h).exists());

    // Se borró la carpeta y no se alcanzó a anotar.
    let mundo = Mundo::nuevo();
    let h = trabajado(&mundo, "Pago");
    std::fs::remove_dir_all(copia(&h)).unwrap();
    mundo.git.1.lock().unwrap().clear();
    anotado(&mundo, &h);
    mundo.hilos.vaciar(h.id).unwrap();
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 1);
    assert!(Path::new(mundo.carpeta.path()).exists());
}

/// `cuantos` hilos que no acaban hasta abrir su llave.
fn ocupados(mundo: &Mundo, cuantos: usize) -> Vec<(i64, Llave)> {
    let uno = |n| {
        let llave = Llave::default();
        mundo.claude.guion(vec![sesion("h"), Paso::Espera(llave.clone()), fin()]);
        let id = mundo.hilos.abrir(1, nuevo(&format!("ocupado {n}"), "trabaja")).unwrap().hilo.id;
        esperar("que trabaje", || mundo.abiertas() == n);
        (id, llave)
    };
    (1..=cuantos).map(uno).collect()
}

fn en_fila(mundo: &Mundo, objetivo: &str) -> i64 {
    let id = mundo.hilos.abrir(1, nuevo(objetivo, objetivo)).unwrap().hilo.id;
    esperar("que espere lugar", || hilo(mundo, id).estado == Estado::EsperaLugar);
    id
}

fn a_la_vez(mundo: &Mundo, hilos_a_la_vez: u8) {
    nucleo::guardar_ajustes(&mundo.base, &Ajustes { hilos_a_la_vez, ..Ajustes::default() }).unwrap();
}

#[test]
fn rf_32_lo_que_excede_espera_y_sale_en_orden() {
    let mundo = Mundo::nuevo();
    let trabajan = ocupados(&mundo, 3);
    let (cuatro, cinco) = (en_fila(&mundo, "cuatro"), en_fila(&mundo, "cinco"));
    // El principal no espera.
    mundo.enviar("hola");
    esperar("el principal", || mundo.claude.registro.mensajes().len() == 4 && mundo.estado() == Estado::Listo);
    assert_eq!(mundo.abiertas(), 3);
    assert_eq!(mundo.hilos.borrar(cuatro), Err(ErrorHilos::Ocupado));

    let llave = Llave::default();
    mundo.claude.guion(vec![Paso::Espera(llave.clone()), fin()]);
    trabajan[1].1.abrir();
    esperar("el cuarto", || hilo(&mundo, cuatro).estado == Estado::Trabajando);
    esperar("que abra su IA", || mundo.abiertas() == 3);
    mundo.dejar_leer();
    assert_eq!((hilo(&mundo, cinco).estado, mundo.abiertas()), (Estado::EsperaLugar, 3));
    llave.abrir();
    quieto(&mundo, cinco);
    assert_eq!(mundo.claude.registro.mensajes()[4..], ["cuatro", "cinco"]);
    trabajan.iter().for_each(|(_, llave)| llave.abrir());
    mundo.hilos.cerrar();
}

#[test]
fn rf_32_esperar_cuota_suelta_el_lugar() {
    let mundo = Mundo::nuevo();
    a_la_vez(&mundo, 1);
    let agotada = EventoMotor::Limite { reinicio: Some(nucleo::ahora() / 1000 + 3600), detalle: "agotada".into() };
    mundo.claude.guion(vec![sesion("h"), Paso::Emite(agotada)]);
    let uno = mundo.hilos.abrir(1, nuevo("uno", "uno")).unwrap().hilo.id;
    esperar("la cuota", || matches!(hilo(&mundo, uno).estado, Estado::EsperaCuota { .. }));
    mundo.proyectos.ias(vec![Ia::Claude, Ia::Codex]);
    let con_codex = Nuevo {
        agente: None,
        ciego: false,
        ensaya: None,
        despues_de: Vec::new(),
        pull: None,
        desde: None,
        repositorio: None,
        titulo: "dos".into(),
        envio: Envio { ia: Some(Ia::Codex), ..envio("dos") },
    };
    let dos = mundo.hilos.abrir(1, con_codex).unwrap().hilo.id;
    quieto(&mundo, dos);
    mundo.hilos.cerrar();
}

#[test]
fn rf_32_bajar_el_tope_no_detiene_a_nadie() {
    let mundo = Mundo::nuevo();
    let trabajan = ocupados(&mundo, 2);
    a_la_vez(&mundo, 1);
    let tres = en_fila(&mundo, "tres");
    assert_eq!(mundo.abiertas(), 2);
    trabajan[0].1.abrir();
    quieto(&mundo, trabajan[0].0);
    mundo.dejar_leer();
    assert_eq!(hilo(&mundo, tres).estado, Estado::EsperaLugar, "todavía trabaja uno y cabe uno");
    trabajan[1].1.abrir();
    quieto(&mundo, tres);
}

#[test]
fn rf_32_dos_hilos_que_terminan_juntos_no_pasan_el_tope() {
    let mundo = Mundo::nuevo();
    let trabajan = ocupados(&mundo, 3);
    let esperan: Vec<i64> = (0..5).map(|n| en_fila(&mundo, &format!("espera {n}"))).collect();
    let llaves: Vec<Llave> = (0..5).map(|_| Llave::default()).collect();
    llaves.iter().for_each(|l| mundo.claude.guion(vec![Paso::Espera(l.clone()), fin()]));
    trabajan[0].1.abrir();
    trabajan[1].1.abrir();
    esperar("dos más", || mundo.claude.registro.mensajes().len() == 5);
    mundo.dejar_leer();
    assert_eq!((mundo.abiertas(), mundo.claude.registro.mensajes().len()), (3, 5));
    trabajan[2].1.abrir();
    llaves.iter().for_each(Llave::abrir);
    esperan.iter().for_each(|id| quieto(&mundo, *id));
}

#[test]
fn rf_32_quien_espera_se_puede_detener_o_retirar() {
    let mundo = Mundo::nuevo();
    let trabajan = ocupados(&mundo, 3);
    let (cuatro, cinco, seis) = (en_fila(&mundo, "cuatro"), en_fila(&mundo, "cinco"), en_fila(&mundo, "seis"));
    mundo.hilos.detener(cuatro).unwrap();
    assert_eq!(hilo(&mundo, cuatro).estado, Estado::Interrumpido(Motivo::Detenido));
    mundo.hilos.retirar(mundo.hilos.cola(cinco).unwrap()[0].id).unwrap();
    quieto(&mundo, cinco);
    trabajan[0].1.abrir();
    quieto(&mundo, seis);
    // Lo detenido no se perdió.
    mundo.continuar(cuatro, None);
    quieto(&mundo, cuatro);
    assert_eq!(mundo.claude.registro.mensajes()[3..], ["seis", "cuatro"]);
    trabajan.iter().for_each(|(_, llave)| llave.abrir());
}

#[test]
fn rf_24_al_reabrir_la_espera_de_lugar_sigue() {
    let mundo = Mundo::nuevo();
    a_la_vez(&mundo, 1);
    ocupados(&mundo, 1);
    let (dos, tres) = (en_fila(&mundo, "dos"), en_fila(&mundo, "tres"));
    let (_base, nuevo, hilos) = reabrir(&mundo);
    let listo = |id| hilos.todos(1).unwrap().iter().any(|h| h.id == id && h.estado == Estado::Listo);
    esperar("los dos", || listo(dos) && listo(tres));
    assert_eq!(nuevo.registro.mensajes(), ["dos", "tres"]);
    mundo.hilos.cerrar();
    // Cerrar no los saca de la fila.
    assert_eq!(hilo(&mundo, tres).estado, Estado::EsperaLugar);
}

#[test]
fn rf_36_nunca_mueve_una_carpeta_donde_empieza_un_turno() {
    let mundo = Mundo::nuevo();
    for n in 0..40 {
        let llave = Llave::default();
        mundo.claude.guion(vec![Paso::Espera(llave.clone()), fin()]);
        let h = mundo.hilos.abrir(1, nuevo(&format!("hilo {n}"), "trabaja")).unwrap().hilo;
        // Desde antes de que salga el mensaje hasta que ya trabaja.
        while mundo.abiertas() == 0 {
            assert_eq!(mundo.hilos.borrar(h.id), Err(ErrorHilos::Ocupado));
            std::thread::sleep(std::time::Duration::from_micros(50));
        }
        llave.abrir();
        quieto(&mundo, h.id);
    }
}

#[test]
fn rf_61_un_hilo_ciego_no_sale_por_ningun_lado_hasta_descubrirlo() {
    let mundo = Mundo::nuevo();
    mundo.proyectos.ias(vec![Ia::Claude, Ia::Codex]);
    let avisos = mundo.avisos.escuchar();
    *mundo.permisos.veredicto.lock().unwrap() = Veredicto::Permitir;
    let limite = Paso::Emite(EventoMotor::Limite { reinicio: None, detalle: "sin cuota".into() });
    mundo.claude.guion(vec![Paso::Pide("nuevo.txt"), Paso::Respuestas, limite]);
    let pedido = Nuevo {
        ciego: true,
        ensaya: None,
        despues_de: Vec::new(),
        pull: None,
        desde: None,
        envio: Envio { ia: Some(Ia::Claude), ..envio("haz el pago") },
        ..nuevo("Pago", "haz el pago")
    };
    let id = mundo.hilos.abrir(1, pedido).unwrap().hilo.id;
    let suyo = || mundo.hilos.ciegos(1).unwrap().into_iter().find(|h| h.id == id).unwrap();
    // Se quedó sin cuota: ni lo sigue otra IA ni espera.
    esperar("que pare", || matches!(suyo().estado, Estado::Interrumpido(Motivo::SinCuota { .. })));
    assert!(mundo.codex.registro.mensajes().is_empty());
    assert_eq!(mundo.claude.registro.recibidos.lock().unwrap()[0].ayudantes, None);
    let ver = |hilos: &dyn Hilos| {
        assert!(hilos.todos(1).unwrap().iter().all(|h| h.id != id));
        assert!(hilos.resultados(1).unwrap().is_empty());
    };
    ver(&*mundo.hilos);
    let vistos: Vec<Aviso> = avisos.try_iter().collect();
    assert!(vistos.contains(&Aviso::Comparacion { proyecto: 1 }));
    let de_hilo = |a: &&Aviso| !matches!(a, Aviso::Comparacion { .. } | Aviso::Aprendido { .. });
    assert_eq!(vistos.iter().find(de_hilo), None);

    ver(&reabrir(&mundo).2);
    let avisos = mundo.avisos.escuchar();
    let hilo = mundo.hilos.descubrir(id, " Pago ").unwrap();
    assert_eq!((hilo.titulo.as_deref(), hilo.ia), (Some("Pago"), Some(Ia::Claude)));
    assert_eq!(avisos.try_recv().unwrap(), Aviso::Hilo(hilo.clone()));
    assert_eq!(mundo.hilos.todos(1).unwrap().into_iter().find(|h| h.id == id), Some(hilo));
    assert!(mundo.hilos.ciegos(1).unwrap().is_empty());
}

#[test]
fn rf_40_juntar_va_a_la_carpeta_del_proyecto_y_espera_a_la_ia() {
    let mundo = Mundo::nuevo();
    assert_eq!(mundo.hilos.juntar(mundo.hilo), Err(ErrorHilos::EsPrincipal));
    let h = trabajado(&mundo, "Pago");
    let j = mundo.hilos.juntar(h.id).unwrap();
    assert!(j.rama.starts_with("Pago en ") && j.choca[0] == h.copia.clone().unwrap().display().to_string(), "{j:?}");
    assert_eq!(hilo(&mundo, h.id).situacion, Situacion::Abierto);
    mundo.hilos.borrar(h.id).unwrap();
    assert_eq!(mundo.hilos.juntar(h.id), Err(ErrorHilos::EnPapelera));
}

#[test]
fn rf_31_dice_como_instalar_lo_que_le_falta_a_la_copia() {
    let mundo = Mundo::nuevo();
    let h = trabajado(&mundo, "Pago");
    let instalar = || mundo.hilos.entorno(h.id).unwrap().instalar;
    assert_eq!(instalar(), None, "nada que instalar");
    assert_eq!(mundo.hilos.entorno(mundo.hilo).unwrap().instalar, None);
    // El doble dice que cambió todo lo que hay: una IA pudo escribir ese archivo.
    std::fs::write(copia(&h).join("package-lock.json"), "{}").unwrap();
    assert_eq!(instalar(), None);
    mundo.git.5.store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(instalar().as_deref(), Some("npm ci --ignore-scripts"));
    std::fs::create_dir(copia(&h).join("node_modules")).unwrap();
    assert_eq!(instalar(), None);
}

#[test]
fn rf_34_un_hilo_lee_la_copia_de_otro_y_quien_compara_a_ciegas_no() {
    let mundo = Mundo::nuevo();
    let pago = trabajado(&mundo, "Pago");
    let lecturas = |nuevo: Nuevo| {
        let van = mundo.claude.registro.mensajes().len();
        mundo.claude.guion(vec![sesion("h2"), texto("hola"), fin()]);
        mundo.hilos.abrir(1, nuevo).unwrap();
        esperar("que le llegue", || mundo.claude.registro.mensajes().len() > van);
        mundo.claude.registro.recibidos.lock().unwrap().last().unwrap().lecturas.clone()
    };
    let suya = nucleo::ruta_real(copia(&pago)).unwrap();
    assert!(lecturas(nuevo("Correo", "avisa")).contains(&suya));
    assert!(!lecturas(Nuevo { ciego: true, ..nuevo("A ciegas", "avisa") }).contains(&suya));
    mundo.hilos.borrar(pago.id).unwrap();
    assert!(!lecturas(nuevo("Otro", "avisa")).contains(&suya));
}

fn preparaciones(mundo: &Mundo, id: i64) -> Vec<Contenido> {
    let eventos = mundo.hilos.historia(id, None, 500).unwrap().into_iter().map(|e| e.contenido);
    eventos.filter(|c| matches!(c, Contenido::Prepara(_) | Contenido::Preparada { .. })).collect()
}

#[test]
fn rf_109_la_copia_se_prepara_una_vez_y_antes_que_la_ia() {
    let mundo = Mundo::nuevo();
    let orden = "echo si>listo.txt";
    mundo.proyectos.0.lock().unwrap().reglas.preparar = orden.into();
    let suyo = trabajado(&mundo, "Pago");
    assert!(copia(&suyo).join("listo.txt").exists());
    let listo = vec![Contenido::Prepara(orden.into()), Contenido::Preparada { falla: None }];
    assert_eq!(preparaciones(&mundo, suyo.id), listo);
    let creados = mundo.hilos.historia(suyo.id, None, 500).unwrap();
    let suyos = |c: &Contenido| matches!(c, Contenido::Creados(c) if c.contains(&"listo.txt".to_string()));
    assert!(!creados.iter().any(|e| suyos(&e.contenido)), "no lo hizo la IA");

    mundo.claude.guion(vec![sesion("h1"), texto("Va"), fin()]);
    mundo.hilos.enviar(suyo.id, envio("sigue")).unwrap();
    quieto(&mundo, suyo.id);
    assert_eq!(preparaciones(&mundo, suyo.id), listo);
    // El chat principal trabaja en la carpeta de la persona.
    mundo.claude.guion(vec![sesion("p1"), texto("Va"), fin()]);
    mundo.enviar("hola");
    esperar("el principal", || mundo.estado() == Estado::Listo && mundo.hilos.cola(mundo.hilo).unwrap().is_empty());
    assert!(preparaciones(&mundo, mundo.hilo).is_empty());
}

#[test]
fn rf_109_si_falla_el_hilo_sigue_y_la_ia_lo_sabe() {
    let mundo = Mundo::nuevo();
    mundo.proyectos.0.lock().unwrap().reglas.preparar = "echo sin red&& exit 3".into();
    let suyo = trabajado(&mundo, "Pago");
    let dicho = preparaciones(&mundo, suyo.id);
    assert!(matches!(&dicho[1], Contenido::Preparada { falla: Some(f) } if f == "sin red"), "{dicho:?}");
    let recibido = mundo.claude.registro.mensajes().last().unwrap().clone();
    assert!(recibido.starts_with("haz el pago") && recibido.contains("> sin red"), "{recibido}");
}

#[test]
fn rf_109_lo_de_un_pull_request_no_corre_solo() {
    let mundo = Mundo::nuevo();
    mundo.proyectos.0.lock().unwrap().reglas.preparar = "echo si>listo.txt".into();
    mundo.claude.guion(vec![sesion("h1"), texto("Va"), fin()]);
    let abierto = mundo.hilos.abrir(1, Nuevo { pull: Some(7), ..nuevo("Revisar", "mira") }).unwrap().hilo;
    quieto(&mundo, abierto.id);
    assert!(preparaciones(&mundo, abierto.id).is_empty() && !copia(&abierto).join("listo.txt").exists());
}

#[test]
fn rf_110_malacate_le_cuenta_lo_de_github_solo_si_esta_libre() {
    let mundo = Mundo::nuevo();
    let suyo = trabajado(&mundo, "Pago");
    mundo.claude.guion(vec![sesion("h1"), texto("Arreglado"), fin()]);
    mundo.hilos.avisar_de_github(suyo.id, "Falló la prueba").unwrap();
    quieto(&mundo, suyo.id);
    let historia = mundo.hilos.historia(suyo.id, None, 500).unwrap();
    assert!(historia.iter().any(|e| e.contenido == Contenido::DeGitHub("Falló la prueba".into())));
    assert_eq!(mundo.hilos.avisar_de_github(mundo.hilo, "x"), Err(ErrorHilos::NoExiste), "el principal no");
    mundo.hilos.archivar(suyo.id).unwrap();
    mundo.hilos.borrar(suyo.id).unwrap();
    assert_eq!(mundo.hilos.avisar_de_github(suyo.id, "x"), Err(ErrorHilos::EnPapelera));
}
