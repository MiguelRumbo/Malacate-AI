//! Lo aprobado de los archivos de IA, y la cuenta de quién los lee.

use crate::comun::*;
use contratos::hilos::*;
use contratos::instrucciones::{Como, Dado};
use contratos::motores::*;

fn turno(mundo: &Mundo, texto: &str, eventos: Vec<EventoMotor>) -> String {
    let pasos = [EventoMotor::Sesion("s".into())].into_iter().chain(eventos).chain([EventoMotor::Fin]);
    mundo.claude.guion(pasos.map(Paso::Emite).collect());
    let antes = mundo.claude.registro.recibidos.lock().unwrap().len();
    mundo.enviar(texto);
    esperar("el fin", || {
        mundo.claude.registro.recibidos.lock().unwrap().len() > antes && mundo.estado() == Estado::Listo
    });
    mundo.claude.registro.recibidos.lock().unwrap().last().unwrap().mensaje.clone()
}

#[test]
fn rf_86_lo_aprobado_llega_una_vez_y_cuando_cambia() {
    let mundo = Mundo::nuevo();
    let dado = |texto: &str| Some(Dado { texto: texto.into(), archivos: vec!["CLAUDE.md".into()] });
    *mundo.instrucciones.da.lock().unwrap() = dado("APROBADO: en español");
    let primero = turno(&mundo, "hola", vec![]);
    assert!(primero.contains("APROBADO: en español") && primero.ends_with("Mensaje actual:\nhola"), "{primero}");
    // La misma conversación ya lo tiene.
    assert_eq!(turno(&mundo, "sigue", vec![]), "sigue");
    *mundo.instrucciones.da.lock().unwrap() = dado("APROBADO: con pruebas");
    assert!(turno(&mundo, "otra", vec![]).contains("APROBADO: con pruebas"));
    *mundo.instrucciones.da.lock().unwrap() = None;
    assert!(turno(&mundo, "fin", vec![]).starts_with("Ya no vale nada"));
    let entregadas = mundo.instrucciones.anotadas.lock().unwrap().clone();
    let una = (Ia::Claude, Como::Entregada, vec!["CLAUDE.md".into()]);
    assert_eq!(entregadas, [una.clone(), una]);
}

#[test]
fn rf_87_cuenta_lo_que_la_ia_dice_que_leyo() {
    let mundo = Mundo::nuevo();
    let leyo = |ruta: &str, sola| EventoMotor::Leyo { rutas: vec![ruta.into()], sola };
    turno(&mundo, "hola", vec![leyo("CLAUDE.md", true), leyo("docs/a.md", false)]);
    let anotadas = mundo.instrucciones.anotadas.lock().unwrap().clone();
    let espera =
        [(Ia::Claude, Como::Sola, vec!["CLAUDE.md".into()]), (Ia::Claude, Como::Abierta, vec!["docs/a.md".into()])];
    assert_eq!(anotadas, espera);
}
