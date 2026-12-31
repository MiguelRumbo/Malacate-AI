//! El recorrido de los cambios, con fotos de antes y después (RF-117).

use crate::ayudantes::*;
use crate::comun::*;
use contratos::delegacion::Ayudantes;
use contratos::hilos::*;
use contratos::motores::EventoMotor;
use contratos::permisos::{Modo, Veredicto};
use std::sync::atomic::Ordering;

const JSON: &str = r#"{"resumen":"Ya se paga con tarjeta.","pasos":[{"titulo":"El botón","porque":"No había","archivos":[{"ruta":"pago.rs","desde":1,"hasta":9}],"captura":"Pago"}],"probar":["Paga"],"cuidado":[]}"#;

fn navega(mundo: &Mundo) {
    mundo.navegador.fotografia.store(true, Ordering::SeqCst);
    *mundo.permisos.veredicto.lock().unwrap() = Veredicto::Permitir;
}

#[test]
fn rf_117_las_fotos_quedan_en_el_hilo_por_nombre() {
    let mundo = Mundo::nuevo();
    navega(&mundo);
    let llave = ocupado(&mundo);
    mundo.enviar("cambia el botón");
    esperar("el turno", || !mundo.hilos.ofrecidas(mundo.hilo).is_empty());
    let toma = |nombre: &str, momento: &str| {
        let datos = serde_json::json!({"nombre": nombre, "momento": momento}).to_string();
        mundo.hilos.usar(mundo.hilo, "navegador_capturar", &datos).map(|_| ())
    };
    for (nombre, momento) in [("Pago", "antes"), (" pago ", "despues"), ("Pago", "despues"), ("Inicio", "despues")] {
        toma(nombre, momento).unwrap();
    }
    llave.abrir();
    quieto(&mundo, mundo.hilo);
    let hay = mundo.hilos.capturas(mundo.hilo).unwrap();
    let vistas: Vec<_> = hay.iter().map(|c| (c.nombre.as_str(), c.antes)).collect();
    assert_eq!(vistas, [("Inicio", false), ("Pago", true), ("Pago", false)], "la última de cada una");
    assert!(mundo.hilos.imagen(hay[1].imagen).unwrap().starts_with(b"\x89PNG"));
}

#[test]
fn rf_117_la_ia_del_hilo_cuenta_sus_cambios_y_solo_lee() {
    let mundo = Mundo::nuevo();
    assert_eq!(mundo.hilos.recorrido(mundo.hilo), Ok(None));
    mundo.git.cambia(&["pago.rs", "cobro.rs"]);
    let con_formato = Paso::Emite(EventoMotor::ConFormato(JSON.into()));
    mundo.claude.guion(vec![sesion("a"), texto("Leo."), con_formato, fin()]);
    mundo.hilos.pedir_recorrido(mundo.hilo).unwrap();
    quieto(&mundo, mundo.hilo);
    let pedido = pedido(&mundo, 0);
    assert_eq!((pedido.modo, pedido.formato.is_some()), (Modo::Plan, true));
    assert!(pedido.mensaje.contains("- pago.rs (") && pedido.mensaje.contains("No hay capturas"), "{}", pedido.mensaje);
    // En la conversación se ve corto.
    assert_eq!(mundo.contenidos()[0], Contenido::Mensaje("Cuéntame el recorrido de los cambios.".into()));
    let hecho = mundo.hilos.recorrido(mundo.hilo).unwrap().unwrap();
    assert_eq!((hecho.recorrido.pasos[0].titulo.as_str(), hecho.viejo), ("El botón", false));

    mundo.enviar("cambia algo más");
    quieto(&mundo, mundo.hilo);
    assert!(mundo.hilos.recorrido(mundo.hilo).unwrap().unwrap().viejo);
}

#[test]
fn rf_117_sin_cambios_no_gasta_un_mensaje() {
    let mundo = Mundo::nuevo();
    // Todo está guardado en Git.
    mundo.git.6.lock().unwrap().push(("pago.rs".into(), contratos::git::Detalle::Binario, false));
    assert_eq!(mundo.hilos.pedir_recorrido(mundo.hilo).map(|_| ()), Err(ErrorHilos::NadaQueContar));
}

#[test]
fn rf_117_la_que_no_sabe_de_formatos_lo_dice_en_su_texto() {
    let mundo = Mundo::nuevo();
    mundo.git.cambia(&["pago.rs"]);
    let (uno, dos) = JSON.split_at(40);
    mundo.claude.guion(vec![sesion("a"), texto(&format!("```json\n{uno}")), texto(&format!("{dos}\n```")), fin()]);
    mundo.hilos.pedir_recorrido(mundo.hilo).unwrap();
    quieto(&mundo, mundo.hilo);
    assert!(mundo.hilos.recorrido(mundo.hilo).unwrap().is_some());
    assert!(!mundo.contenidos().iter().any(|c| matches!(c, Contenido::Texto(_))));
}
