//! Hilos que empiezan cuando acaban otros: RF-114.

use crate::ayudantes::*;
use crate::comun::*;
use crate::reabrir;
use contratos::delegacion::{Ayudantes, ErrorDelegar};
use contratos::hilos::*;
use contratos::motores::Ia;

fn tras(titulo: &str, anteriores: &[&str]) -> Parte {
    let despues_de = anteriores.iter().map(|a| Tras::Parte(a.to_string())).collect();
    Parte { despues_de, ..con_archivos(titulo, "src/pago.rs") }
}

fn llamado(hilos: &hilos::ModuloHilos, titulo: &str) -> Option<Hilo> {
    hilos.todos(1).unwrap().into_iter().find(|h| h.titulo.as_deref() == Some(titulo))
}

fn esperan(hilos: &hilos::ModuloHilos) -> Vec<(String, Option<Parado>)> {
    hilos.encadenados(1).unwrap().into_iter().map(|e| (e.titulo, e.parado)).collect()
}

fn ultimo(mundo: &Mundo) -> String {
    mundo.claude.registro.mensajes().last().unwrap().clone()
}

#[test]
fn rf_114_cada_parte_empieza_cuando_acaba_la_anterior() {
    let mundo = Mundo::nuevo();
    al_final(&mundo);
    let principal = dirige(&mundo);
    let (a, b, c) = (ocupado(&mundo), ocupado(&mundo), ocupado(&mundo));
    // Cambian el mismo archivo, pero no a la vez. El título se reconoce aunque se escriba distinto.
    let partes = vec![tras("tres", &["dos"]), tras("uno", &[]), tras("dos", &[" UNO "])];
    let hecho = mundo.hilos.abrir_hilos(mundo.hilo, partes).unwrap().unwrap();
    assert_eq!((hecho.abiertos.len(), hecho.esperan.len(), hecho.fallas.len()), (1, 2, 0));
    assert_eq!(esperan(&mundo.hilos), [("dos".into(), None), ("tres".into(), None)]);
    assert_eq!(mundo.hilos.ver_hilos(mundo.hilo).unwrap().esperan.len(), 2);
    principal.abrir();
    quieto(&mundo, mundo.hilo);

    let uno = llamado(&mundo.hilos, "uno").unwrap();
    a.abrir();
    esperar("el segundo", || llamado(&mundo.hilos, "dos").is_some());
    esperar("su mensaje", || pedidos(&mundo) == 3);
    let dos = llamado(&mundo.hilos, "dos").unwrap();
    assert_eq!((dos.dirigido, dos.propuesta), (true, uno.propuesta));
    let dicho = ultimo(&mundo);
    assert!(dicho.contains("haz esto") && dicho.contains("Hilo ") && dicho.contains("«uno»:\n> hecho"), "{dicho}");
    assert_eq!(esperan(&mundo.hilos), [("tres".into(), None)]);
    assert_eq!(retomas(&mundo), 0, "faltan dos");

    b.abrir();
    esperar("el tercero", || llamado(&mundo.hilos, "tres").is_some());
    assert_eq!(retomas(&mundo), 0, "falta uno");
    c.abrir();
    esperar("que siga", || retomas(&mundo) == 1);
    quieto(&mundo, mundo.hilo);
    assert_eq!((retomas(&mundo), pedidos(&mundo)), (1, 5));
    assert!(esperan(&mundo.hilos).is_empty());
}

#[test]
fn rf_114_si_el_anterior_no_termina_espera_y_se_dice() {
    let mundo = Mundo::nuevo();
    let principal = dirige(&mundo);
    mundo.claude.guion(vec![sesion("a"), falla()]);
    mundo.hilos.abrir_hilos(mundo.hilo, vec![tras("uno", &[]), tras("dos", &["uno"])]).unwrap();
    let uno = llamado(&mundo.hilos, "uno").unwrap().id;
    esperar("que falle", || matches!(hilo(&mundo.hilos, uno).estado, Estado::Interrumpido(_)));
    principal.abrir();
    esperar("que siga", || retomas(&mundo) == 1);
    quieto(&mundo, mundo.hilo);
    assert!(ultimo(&mundo).contains("- «dos», que esperaba su turno: no empezó"), "{}", ultimo(&mundo));
    assert_eq!(esperan(&mundo.hilos), [("dos".into(), Some(Parado::SeDetuvo(uno)))]);
    // Lo termina: el otro empieza solo.
    mundo.continuar(uno, None);
    esperar("el segundo", || llamado(&mundo.hilos, "dos").is_some());
}

#[test]
fn rf_114_un_plan_que_no_se_puede_seguir_se_rechaza_entero() {
    let mundo = Mundo::nuevo();
    let _principal = dirige(&mundo);
    let malos: [(Vec<Parte>, &str); 5] = [
        (vec![tras("uno", &["dos"]), tras("dos", &["uno"])], "se esperan entre sí"),
        (vec![tras("uno", &["uno"])], "se esperan entre sí"),
        (vec![tras("uno", &["nadie"])], "«nadie»"),
        (vec![tras("uno", &[]), tras("Uno", &[]), tras("dos", &["uno"])], "mismo título"),
        (vec![Parte { despues_de: vec![Tras::Hilo(99)], ..parte("uno") }], "hilo 99"),
    ];
    for (partes, por) in malos {
        let dicho = mundo.hilos.abrir_hilos(mundo.hilo, partes);
        assert!(matches!(&dicho, Err(ErrorDelegar::Invalido(m)) if m.contains(por)), "{por}: {dicho:?}");
    }
    let juntos = mundo.hilos.abrir_hilos(mundo.hilo, vec![tras("uno", &[]), tras("dos", &[]), tras("tres", &["uno"])]);
    assert!(matches!(juntos, Err(ErrorDelegar::Invalido(m)) if m.contains("«uno» y «dos»")));
    assert_eq!((mundo.hilos.todos(1).unwrap().len(), esperan(&mundo.hilos).len()), (1, 0));
}

#[test]
fn rf_114_la_persona_encadena_abre_antes_y_quita() {
    let mundo = Mundo::nuevo();
    let llave = ocupado(&mundo);
    let uno = mundo.hilos.abrir(1, nuevo("uno")).unwrap().hilo.id;
    let despues = |titulo: &str, despues_de| mundo.hilos.encadenar(1, Nuevo { despues_de, ..nuevo(titulo) });
    let dos = despues("dos", vec![Tras::Hilo(uno)]).unwrap();
    let tres = despues("tres", vec![Tras::Encadenado(dos.id), Tras::Hilo(uno)]).unwrap();
    assert_eq!((dos.parado.clone(), dos.dirigido, dos.objetivo.as_str()), (None, false, "haz esto"));
    for malos in [vec![], vec![Tras::Hilo(99)], vec![Tras::Hilo(mundo.hilo)], vec![Tras::Encadenado(9)]] {
        assert_eq!(despues("malo", malos).unwrap_err(), ErrorHilos::SinAnterior);
    }
    // Sin esperar: el tercero lo sigue esperando a él, ya como hilo.
    let abierto = mundo.hilos.abrir_encadenado(dos.id).unwrap().hilo;
    assert!(!abierto.dirigido);
    let suyo = mundo.hilos.encadenados(1).unwrap().remove(0);
    assert_eq!((suyo.id, suyo.tras), (tres.id, vec![Tras::Hilo(abierto.id), Tras::Hilo(uno)]));
    mundo.hilos.quitar_encadenado(tres.id).unwrap();
    assert_eq!(mundo.hilos.quitar_encadenado(tres.id), Err(ErrorHilos::NoExiste));
    assert_eq!(mundo.hilos.abrir_encadenado(tres.id).unwrap_err(), ErrorHilos::NoExiste);
    llave.abrir();
    quieto(&mundo, uno);
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 3);
    // Uno que ya acabó no hace esperar.
    despues("cuatro", vec![Tras::Hilo(uno)]).unwrap();
    esperar("que empiece", || llamado(&mundo.hilos, "cuatro").is_some());
}

#[test]
fn rf_114_sigue_esperando_al_cerrar_y_abrir_la_app() {
    let mundo = Mundo::nuevo();
    let _llave = ocupado(&mundo);
    let uno = mundo.hilos.abrir(1, nuevo("uno")).unwrap().hilo.id;
    esperar("en marcha", || mundo.abiertas() == 1);
    mundo.hilos.encadenar(1, Nuevo { despues_de: vec![Tras::Hilo(uno)], ..nuevo("dos") }).unwrap();
    let (_, _, hilos) = reabrir(&mundo);
    assert_eq!(esperan(&hilos), [("dos".into(), Some(Parado::SeDetuvo(uno)))]);
    esperar("que suelte", || hilos.continuar(uno, Some(Ia::Claude)).is_ok());
    esperar("que empiece", || llamado(&hilos, "dos").is_some());
    esperar("que salga de la espera", || esperan(&hilos).is_empty());
}

#[test]
fn rf_114_lo_que_choca_no_empieza_y_detener_al_principal_los_para() {
    let mundo = Mundo::nuevo();
    let _principal = dirige(&mundo);
    let _ocupados = [ocupado(&mundo), ocupado(&mundo)];
    let partes = vec![parte("uno"), parte("dos"), tras("tres", &["uno", "dos"])];
    mundo.hilos.abrir_hilos(mundo.hilo, partes).unwrap();
    mundo.hilos.detener(mundo.hilo).unwrap();
    let suyo = mundo.hilos.encadenados(1).unwrap().remove(0);
    assert_eq!(suyo.parado, Some(Parado::Detenido));
    let antes = std::fs::read_dir(mundo.carpeta.path().join("Malacate/prueba")).unwrap().count();
    // El doble siempre dice que chocan.
    assert!(matches!(mundo.hilos.abrir_encadenado(suyo.id), Err(ErrorHilos::Git(_))));
    let choca = &esperan(&mundo.hilos)[0].1;
    assert!(matches!(choca, Some(Parado::Choca(a)) if a.len() == 1), "{choca:?}");
    let ahora = std::fs::read_dir(mundo.carpeta.path().join("Malacate/prueba")).unwrap().count();
    assert_eq!((antes, ahora, mundo.hilos.todos(1).unwrap().len()), (2, 2, 3), "no deja una copia a medias");
}
