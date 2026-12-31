//! La conversación no se para: lo que la persona escribe llega a la IA que trabaja, y el principal cuenta cada hilo que
//! acaba (RF-116).

use crate::ayudantes::*;
use crate::comun::*;
use crate::reabrir;
use contratos::delegacion::Ayudantes;
use contratos::hilos::*;
use contratos::motores::*;
use contratos::permisos::Modo;
use std::sync::atomic::Ordering;

fn admite(mundo: &Mundo) {
    mundo.claude.registro.admite.store(true, Ordering::SeqCst);
}

fn agregados(mundo: &Mundo) -> Vec<String> {
    mundo.claude.registro.agregados.lock().unwrap().clone()
}

fn inicios(mundo: &Mundo) -> usize {
    mundo.contenidos().iter().filter(|c| matches!(c, Contenido::Inicio { .. })).count()
}

/// Un turno que espera algo agregado y sigue.
fn que_toma(mundo: &Mundo) {
    mundo.claude.guion(vec![sesion("a"), texto("Voy."), Paso::Toma, texto("Con fecha."), fin()]);
    mundo.enviar("haz el recibo");
    esperar("la sesión", || mundo.hilos.filtrar(mundo.hilo, "ls").is_ok());
}

#[test]
fn rf_116_lo_que_escribe_llega_sin_cortar_el_turno() {
    let mundo = Mundo::nuevo();
    admite(&mundo);
    que_toma(&mundo);
    mundo.enviar("que lleve la fecha");
    quieto(&mundo, mundo.hilo);
    assert_eq!(agregados(&mundo), ["que lleve la fecha"]);
    assert_eq!((pedidos(&mundo), inicios(&mundo)), (1, 1), "un solo turno");
    let dicho: Vec<_> = mundo.contenidos().into_iter().filter(|c| !matches!(c, Contenido::Inicio { .. })).collect();
    assert_eq!(
        dicho,
        [
            Contenido::Mensaje("haz el recibo".into()),
            Contenido::Texto("Voy.".into()),
            Contenido::Agregado("que lleve la fecha".into()),
            Contenido::Texto("Con fecha.".into()),
            Contenido::Fin,
        ]
    );
    // La otra IA lo conoce, y se encuentra al buscar.
    assert_eq!(mundo.hilos.buscar("lleve la fecha").unwrap().len(), 1);
}

#[test]
fn rf_116_si_la_ia_no_lo_toma_le_toca_despues() {
    let mundo = Mundo::nuevo();
    let llave = ocupado(&mundo);
    mundo.enviar("uno");
    esperar("la sesión", || mundo.hilos.filtrar(mundo.hilo, "ls").is_ok());
    mundo.enviar("dos");
    llave.abrir();
    esperar("los dos", || inicios(&mundo) == 2);
    quieto(&mundo, mundo.hilo);

    // Lo recibió la CLI, pero el turno acabó antes de tomarlo.
    admite(&mundo);
    let llave = ocupado(&mundo);
    mundo.enviar("tres");
    let cuatro = mundo.enviar("cuatro");
    esperar("que se lo mande", || agregados(&mundo) == ["cuatro"]);
    assert_eq!(mundo.hilos.retirar(cuatro.id), Err(ErrorHilos::YaEnviado), "la IA ya lo tiene");
    llave.abrir();
    esperar("los cuatro", || inicios(&mundo) == 4);
    quieto(&mundo, mundo.hilo);
    assert!(!mundo.contenidos().iter().any(|c| matches!(c, Contenido::Agregado(_))));
}

#[test]
fn rf_116_lo_que_pide_otra_cosa_es_otro_turno() {
    let mundo = Mundo::nuevo();
    admite(&mundo);
    let llave = ocupado(&mundo);
    mundo.enviar("uno");
    esperar("la sesión", || mundo.hilos.filtrar(mundo.hilo, "ls").is_ok());
    for otro in [
        Envio { modo: Modo::Plan, ..envio("en otro modo") },
        Envio { modelo: Some("opus-9".into()), ia: Some(Ia::Claude), ..envio("con otro modelo") },
        envio("/compact"),
    ] {
        let va = mundo.hilos.enviar(mundo.hilo, otro).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(600));
        assert!(agregados(&mundo).is_empty());
        mundo.hilos.retirar(va.id).unwrap();
    }
    mundo.enviar("este sí");
    esperar("que se lo mande", || agregados(&mundo) == ["este sí"]);
    // Al detener, lo que no tomó se queda en la cola.
    mundo.hilos.detener(mundo.hilo).unwrap();
    assert_eq!(mundo.cola(), ["este sí"]);
    drop(llave);
}

#[test]
fn rf_116_lo_agregado_no_se_pierde_al_cerrar() {
    let mundo = Mundo::nuevo();
    admite(&mundo);
    let llave = Llave::default();
    mundo.claude.guion(vec![sesion("a"), Paso::Toma, Paso::Espera(llave.clone()), fin()]);
    mundo.enviar("uno");
    esperar("la sesión", || mundo.hilos.filtrar(mundo.hilo, "ls").is_ok());
    mundo.enviar("dos");
    esperar("que lo tome", || mundo.cola().is_empty() && mundo.contenidos().len() == 3);
    let (_base, _motor, hilos) = reabrir(&mundo);
    assert!(hilos.cola(mundo.hilo).unwrap().is_empty(), "no se manda dos veces");
    let historia = hilos.historia(mundo.hilo, None, 50).unwrap();
    assert!(historia.iter().any(|e| e.contenido == Contenido::Agregado("dos".into())));
    llave.abrir();
}

fn dicho_al_principal(mundo: &Mundo) -> Vec<String> {
    let retoma = |c| if let Contenido::Retoma(t) = c { Some(t) } else { None };
    mundo.contenidos().into_iter().filter_map(retoma).collect()
}

#[test]
fn rf_116_el_principal_cuenta_cada_hilo_que_acaba() {
    let mundo = Mundo::nuevo();
    let principal = dirige(&mundo);
    let (a, b) = (ocupado(&mundo), ocupado(&mundo));
    mundo.hilos.abrir_hilos(mundo.hilo, vec![parte("uno"), parte("dos")]).unwrap();
    principal.abrir();
    esperar("los tres", || pedidos(&mundo) == 3);
    // Mientras trabajan, el principal contesta.
    mundo.enviar("¿cómo van?");
    esperar("la respuesta", || pedidos(&mundo) == 4);
    quieto(&mundo, mundo.hilo);
    a.abrir();
    esperar("el primer aviso", || dicho_al_principal(&mundo).len() == 1);
    let dicho = &dicho_al_principal(&mundo)[0];
    assert!(dicho.contains("terminó") && dicho.contains("Faltan: «") && dicho.contains("aviso 1 de 5"), "{dicho}");
    quieto(&mundo, mundo.hilo);
    b.abrir();
    esperar("el último", || dicho_al_principal(&mundo).len() == 2);
    let dicho = &dicho_al_principal(&mundo)[1];
    assert!(dicho.contains("ya no trabaja ninguno") && dicho.matches("- Hilo").count() == 1, "{dicho}");
    quieto(&mundo, mundo.hilo);
}

#[test]
fn rf_116_si_la_persona_no_quiere_cuenta_al_final() {
    let mundo = Mundo::nuevo();
    al_final(&mundo);
    let principal = dirige(&mundo);
    let (a, b) = (ocupado(&mundo), ocupado(&mundo));
    mundo.hilos.abrir_hilos(mundo.hilo, vec![parte("uno"), parte("dos")]).unwrap();
    principal.abrir();
    esperar("los tres", || pedidos(&mundo) == 3);
    a.abrir();
    esperar("que acabe uno", || mundo.abiertas() == 1);
    mundo.dejar_leer();
    assert!(dicho_al_principal(&mundo).is_empty());
    b.abrir();
    esperar("el aviso", || dicho_al_principal(&mundo).len() == 1);
    assert_eq!(dicho_al_principal(&mundo)[0].matches("- Hilo").count(), 2);
    quieto(&mundo, mundo.hilo);
}
