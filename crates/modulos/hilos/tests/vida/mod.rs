//! Hilos propios: abrir, entregar, archivar y borrar.

use crate::comun::*;
use crate::reabrir;
use contratos::avisos::Aviso;
use contratos::hilos::*;
use contratos::motores::*;
use contratos::permisos::Veredicto;
use std::path::{Path, PathBuf};

fn sesion(id: &str) -> Paso {
    Paso::Emite(EventoMotor::Sesion(id.into()))
}

fn nuevo(titulo: &str, objetivo: &str) -> Nuevo {
    Nuevo { titulo: titulo.into(), envio: envio(objetivo) }
}

fn hilo(mundo: &Mundo, id: i64) -> Hilo {
    mundo.hilos.todos(1).unwrap().into_iter().find(|h| h.id == id).unwrap()
}

fn quieto(mundo: &Mundo, id: i64) {
    esperar("que acabe", || hilo(mundo, id).estado == Estado::Listo && mundo.hilos.cola(id).unwrap().is_empty());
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
    let con_codex = Nuevo { envio: Envio { ia: Some(Ia::Codex), ..envio("algo") }, titulo: "a".into() };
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
