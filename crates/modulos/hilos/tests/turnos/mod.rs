//! Turnos para lo que ocupa la máquina: compilar y probar (RF-115).

use crate::ayudantes::{nuevo, quieto};
use crate::comun::*;
use contratos::delegacion::Ayudantes;
use contratos::hilos::*;
use contratos::motores::*;
use contratos::permisos::{Accion, Permisos};
use nucleo::DeQuien;
use std::thread;
use std::time::Duration;

fn inicia(id: &str, que: &str) -> Paso {
    Paso::Emite(EventoMotor::AccionInicia { id: id.into(), que: que.into() })
}

fn termina(id: &str) -> Paso {
    Paso::Emite(EventoMotor::AccionTermina { id: id.into(), bien: true, salida: String::new() })
}

/// Un hilo con un turno que hace esos pasos cuando se abre la llave y no acaba hasta la segunda.
fn turno(mundo: &Mundo, pasos: Vec<Paso>) -> (i64, Llave, Llave) {
    let (sigue, acaba, solo) = (Llave::default(), Llave::default(), pasos.is_empty());
    let mut guion = vec![Paso::Emite(EventoMotor::Sesion("s".into())), Paso::Espera(sigue.clone())];
    guion.extend(pasos);
    guion.extend([Paso::Espera(acaba.clone()), Paso::Emite(EventoMotor::Fin)]);
    mundo.claude.guion(guion);
    if solo {
        sigue.abrir();
    }
    let hilo = mundo.hilos.abrir(1, nuevo("uno")).unwrap().hilo.id;
    esperar("el turno", || mundo.hilos.filtrar(hilo, "ls").is_ok());
    (hilo, sigue, acaba)
}

fn filtra(mundo: &Mundo, hilo: i64, orden: &'static str) -> thread::JoinHandle<Result<(), String>> {
    let hilos = mundo.hilos.clone();
    thread::spawn(move || hilos.filtrar(hilo, orden))
}

fn dicho(mundo: &Mundo, hilo: i64) -> Vec<Contenido> {
    let suyo = |c: &Contenido| matches!(c, Contenido::EsperaTurno { .. } | Contenido::TuvoTurno { .. });
    mundo.hilos.historia(hilo, None, 500).unwrap().into_iter().map(|e| e.contenido).filter(suyo).collect()
}

fn en_fila(mundo: &Mundo, hilo: i64) -> bool {
    matches!(dicho(mundo, hilo).last(), Some(Contenido::EsperaTurno { .. }))
}

#[test]
fn rf_115_dos_hilos_no_compilan_a_la_vez() {
    let mundo = Mundo::nuevo();
    let (a, sigue, acaba) = turno(&mundo, vec![inicia("1", "Bash: cargo test"), inicia("2", "Bash: ls"), termina("1")]);
    let (b, _, fin) = turno(&mundo, vec![]);
    assert_eq!(mundo.hilos.filtrar(a, "cargo test"), Ok(()));
    let otro = filtra(&mundo, b, "npm run build");
    esperar("la fila", || en_fila(&mundo, b));
    assert_eq!(dicho(&mundo, b), [Contenido::EsperaTurno { comando: "npm run build".into(), delante: vec![a] }]);
    assert_eq!(mundo.hilos.filtrar(b, "git status"), Ok(()), "lo ligero no espera");
    assert!(!otro.is_finished());
    sigue.abrir();
    assert_eq!(otro.join().unwrap(), Ok(()));
    assert!(matches!(dicho(&mundo, b)[1], Contenido::TuvoTurno { sin_lugar: false, .. }));
    assert!(dicho(&mundo, a).is_empty(), "quien no esperó no dice nada");
    acaba.abrir();
    fin.abrir();
    quieto(&mundo, a);
    quieto(&mundo, b);
    // Al acabar el turno queda libre aunque no se haya visto terminar.
    let libre =
        mundo.turnos.esperar(DeQuien::Hilo(99), &|| 1, &|| false, Duration::from_secs(2), &mut |_| panic!("ocupado"));
    assert_eq!(libre, nucleo::Entrada::Directa);
}

#[test]
fn rf_115_quien_espera_se_va_si_su_turno_acaba() {
    let mundo = Mundo::nuevo();
    let (a, _, acaba) = turno(&mundo, vec![]);
    let (b, ..) = turno(&mundo, vec![]);
    assert_eq!(mundo.hilos.filtrar(a, "make"), Ok(()));
    let otro = filtra(&mundo, b, "make");
    esperar("la fila", || en_fila(&mundo, b));
    mundo.hilos.detener(b).unwrap();
    assert!(otro.join().unwrap().is_err());
    acaba.abrir();
    quieto(&mundo, a);
}

#[test]
fn rf_115_mientras_la_persona_contesta_otro_aprovecha() {
    let mundo = Mundo::nuevo();
    let accion = Accion::Ejecutar { comando: "cargo build".into(), carpeta: None };
    let pregunta = Paso::Emite(EventoMotor::Permiso(SolicitudPermiso { id: "p".into(), accion }));
    let (a, sigue, acaba) = turno(&mundo, vec![inicia("1", "Bash: cargo build"), pregunta]);
    let (b, _, fin) = turno(&mundo, vec![]);
    assert_eq!(mundo.hilos.filtrar(a, "cargo build"), Ok(()));
    sigue.abrir();
    esperar("la pregunta", || !mundo.permisos.pendientes().unwrap().is_empty());
    assert_eq!(mundo.hilos.filtrar(b, "cargo build"), Ok(()));
    assert!(dicho(&mundo, b).is_empty());
    mundo.permisos.resolver(1, true).unwrap();
    esperar("la respuesta", || !mundo.claude.registro.respuestas.lock().unwrap().is_empty());
    acaba.abrir();
    fin.abrir();
    quieto(&mundo, a);
    quieto(&mundo, b);
}

#[test]
fn rf_115_con_los_turnos_apagados_nadie_espera() {
    let mundo = Mundo::nuevo();
    let mut ajustes = nucleo::leer_ajustes(&mundo.base).unwrap();
    ajustes.pesados_a_la_vez = 0;
    nucleo::guardar_ajustes(&mundo.base, &ajustes).unwrap();
    let (a, _, acaba) = turno(&mundo, vec![]);
    let (b, _, fin) = turno(&mundo, vec![]);
    for cual in [a, b] {
        assert_eq!(mundo.hilos.filtrar(cual, "cargo build"), Ok(()));
        assert!(dicho(&mundo, cual).is_empty());
    }
    acaba.abrir();
    fin.abrir();
}
