//! En su propio archivo: necesita fijar la zona horaria de todo el proceso.

use agenda::{Abierta, Manos, ModuloAgenda};
use contratos::agenda::*;
use contratos::hilos::ErrorHilos;
use contratos::permisos::Modo;
use nucleo::{Avisos, Base, guardar_ajustes, leer_ajustes};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

/// Este de Estados Unidos: el domingo 2027-03-14 adelanta una hora.
const ZONA: &str = "EST5EDT";
const MINUTO: i64 = 60_000;
const HORA: i64 = 60 * MINUTO;
const DIA: i64 = 24 * HORA;
/// Viernes 12 de marzo de 2027, 8:00.
const VIERNES: i64 = 1_804_856_400_000;

/// La prueba se vuelve a lanzar con la zona puesta: cambiarla aquí dentro no es seguro.
fn con_zona(prueba: &str) -> bool {
    if std::env::var("TZ").as_deref() == Ok(ZONA) {
        return true;
    }
    let yo = std::env::current_exe().unwrap();
    assert!(Command::new(yo).args(["--exact", prueba]).env("TZ", ZONA).status().unwrap().success());
    false
}

#[derive(Default)]
struct Falsas {
    empezados: Mutex<Vec<String>>,
    sigue: AtomicBool,
    falla: AtomicBool,
}

struct Prestadas(Arc<Falsas>);

impl Manos for Prestadas {
    fn empezar(&self, _: i64, _: &Programa, titulo: String) -> Result<Abierta, ComoFue> {
        if self.0.falla.load(Ordering::SeqCst) {
            return Err(ComoFue::Hilo(ErrorHilos::SinAgente));
        }
        let mut empezados = self.0.empezados.lock().unwrap();
        empezados.push(titulo);
        Ok(Abierta { hilo: Some(empezados.len() as i64), corrida: None })
    }
    fn sigue(&self, _: i64, _: &Abierta) -> bool {
        self.0.sigue.load(Ordering::SeqCst)
    }
}

struct Mesa {
    manos: Arc<Falsas>,
    reloj: Arc<AtomicI64>,
    base: Base,
    agenda: ModuloAgenda,
    _carpeta: tempfile::TempDir,
}

impl Mesa {
    fn nueva() -> Self {
        let carpeta = tempfile::tempdir().unwrap();
        let base = Base::abrir(&carpeta.path().join("d.db")).unwrap();
        let (manos, reloj) = (Arc::<Falsas>::default(), Arc::new(AtomicI64::new(VIERNES)));
        let agenda = abrir(&base, &manos, &reloj);
        Self { manos, reloj, base, agenda, _carpeta: carpeta }
    }
    fn a_las(&self, cuando: i64) {
        self.reloj.store(cuando, Ordering::SeqCst);
        self.agenda.revisar();
    }
    fn empezados(&self) -> Vec<String> {
        self.manos.empezados.lock().unwrap().clone()
    }
    fn como(&self, id: i64) -> Vec<ComoFue> {
        self.cita(id).veces.into_iter().map(|v| v.como).collect()
    }
    fn cita(&self, id: i64) -> Cita {
        self.agenda.todas().unwrap().into_iter().find(|c| c.id == id).unwrap()
    }
}

fn abrir(base: &Base, manos: &Arc<Falsas>, reloj: &Arc<AtomicI64>) -> ModuloAgenda {
    let hora = reloj.clone();
    let reloj = Box::new(move || hora.load(Ordering::SeqCst));
    ModuloAgenda::abrir(base.clone(), Avisos::default(), Box::new(Prestadas(manos.clone())), reloj).unwrap()
}

fn programa(cuando: Cuando, hora: u16) -> Programa {
    Programa {
        titulo: " Revisar  pendientes ".into(),
        objetivo: "Mira qué falta".into(),
        quien: Quien::Reparto,
        modo: Modo::Plan,
        repositorio: None,
        cuando,
        hora,
    }
}

#[test]
fn rf_76_empieza_a_su_hora_una_vez_y_solo_sus_dias() {
    if !con_zona("rf_76_empieza_a_su_hora_una_vez_y_solo_sus_dias") {
        return;
    }
    let mesa = Mesa::nueva();
    let cita = mesa.agenda.crear(1, &programa(Cuando::Dias(vec![5, 1, 5]), 9 * 60)).unwrap();
    assert_eq!(cita.programa.titulo, "Revisar pendientes");
    assert_eq!(cita.programa.cuando, Cuando::Dias(vec![1, 5]));
    assert_eq!(cita.sigue, Some(VIERNES + HORA));

    mesa.a_las(VIERNES + HORA - 1);
    assert!(mesa.empezados().is_empty());
    mesa.a_las(VIERNES + HORA);
    mesa.a_las(VIERNES + HORA + MINUTO);
    assert_eq!(mesa.empezados(), ["Revisar pendientes 12/03"]);
    let cita = mesa.cita(cita.id);
    assert_eq!(cita.veces, [Vez { cuando: VIERNES + HORA, como: ComoFue::Empezo, hilo: Some(1) }]);
    // El lunes a las 9 sigue siendo a las 9, aunque el domingo cambió el horario.
    assert_eq!(cita.sigue, Some(VIERNES + 3 * DIA));
    mesa.a_las(VIERNES + 3 * DIA);
    assert_eq!(mesa.empezados()[1..], ["Revisar pendientes 15/03"]);
}

#[test]
fn rf_76_si_estaba_cerrada_no_se_juntan_ni_empiezan_tarde() {
    if !con_zona("rf_76_si_estaba_cerrada_no_se_juntan_ni_empiezan_tarde") {
        return;
    }
    let mesa = Mesa::nueva();
    let id = mesa.agenda.crear(1, &programa(Cuando::Dias((0..7).collect()), 9 * 60)).unwrap().id;
    // Tres semanas después, a las 17:00: una sola nota y nada empieza.
    let despues = VIERNES + 21 * DIA - HORA;
    mesa.a_las(despues + 9 * HORA);
    assert!(mesa.empezados().is_empty());
    assert_eq!(mesa.como(id), [ComoFue::Cerrada]);
    // Al día siguiente se abre 40 minutos tarde: todavía vale.
    mesa.a_las(despues + DIA + HORA + 40 * MINUTO);
    assert_eq!(mesa.empezados(), ["Revisar pendientes 03/04"]);
}

#[test]
fn rf_76_no_empieza_otra_si_la_anterior_sigue() {
    if !con_zona("rf_76_no_empieza_otra_si_la_anterior_sigue") {
        return;
    }
    let mesa = Mesa::nueva();
    let id = mesa.agenda.crear(1, &programa(Cuando::Dias((0..7).collect()), 9 * 60)).unwrap().id;
    mesa.a_las(VIERNES + HORA);
    mesa.manos.sigue.store(true, Ordering::SeqCst);
    mesa.a_las(VIERNES + HORA + DIA);
    assert_eq!(mesa.agenda.empezar(id), Err(ErrorAgenda::YaVa));
    assert_eq!(mesa.como(id), [ComoFue::SigueOtra, ComoFue::Empezo]);
    mesa.manos.sigue.store(false, Ordering::SeqCst);
    let sigue = mesa.cita(id).sigue;
    assert_eq!(mesa.agenda.empezar(id).unwrap().sigue, sigue);
    assert_eq!(mesa.empezados().len(), 2);

    // Lo que no se pudo abrir se dice, y no se intenta otra vez.
    mesa.manos.falla.store(true, Ordering::SeqCst);
    mesa.a_las(VIERNES + 2 * DIA);
    mesa.a_las(VIERNES + 2 * DIA + MINUTO);
    assert_eq!(mesa.como(id)[..2], [ComoFue::Hilo(ErrorHilos::SinAgente), ComoFue::Empezo]);
}

#[test]
fn rf_76_apagada_no_empieza_nada() {
    if !con_zona("rf_76_apagada_no_empieza_nada") {
        return;
    }
    let mesa = Mesa::nueva();
    let id = mesa.agenda.crear(1, &programa(Cuando::Dias(vec![5, 6]), 9 * 60)).unwrap().id;
    assert_eq!(mesa.agenda.encender(id, false).unwrap().sigue, None);
    mesa.a_las(VIERNES + HORA);
    // Encenderla después no recupera lo que pasó.
    let sigue = mesa.agenda.encender(id, true).unwrap().sigue;
    assert_eq!(sigue, Some(VIERNES + HORA + DIA));
    mesa.a_las(VIERNES + 2 * HORA);
    assert!(mesa.empezados().is_empty() && mesa.como(id).is_empty());

    let apagar = contratos::ajustes::Ajustes { agenda: false, ..leer_ajustes(&mesa.base).unwrap() };
    guardar_ajustes(&mesa.base, &apagar).unwrap();
    assert_eq!(mesa.agenda.empezar(id), Err(ErrorAgenda::Apagada));
    mesa.a_las(VIERNES + HORA + DIA);
    assert_eq!((mesa.empezados().len(), mesa.como(id)), (0, vec![ComoFue::Apagada]));

    mesa.agenda.cerrar();
    guardar_ajustes(&mesa.base, &contratos::ajustes::Ajustes::default()).unwrap();
    mesa.a_las(VIERNES + HORA + 7 * DIA);
    assert!(mesa.empezados().is_empty());
}

#[test]
fn rf_76_una_de_una_sola_vez_se_apaga() {
    if !con_zona("rf_76_una_de_una_sola_vez_se_apaga") {
        return;
    }
    let mesa = Mesa::nueva();
    let de = |dia: &str, hora| programa(Cuando::Fecha(dia.into()), hora);
    assert_eq!(mesa.agenda.crear(1, &de("2027-03-12", 7 * 60)), Err(ErrorAgenda::YaPaso));
    let id = mesa.agenda.crear(1, &de("2027-03-14", 9 * 60)).unwrap().id;
    // Ya adelantada: el domingo tiene una hora menos.
    let domingo = VIERNES + 2 * DIA;
    assert_eq!(mesa.cita(id).sigue, Some(domingo));
    mesa.a_las(domingo);
    let cita = mesa.cita(id);
    assert_eq!((cita.encendida, cita.sigue, mesa.empezados().len()), (false, None, 1));
    assert_eq!(mesa.agenda.encender(id, true), Err(ErrorAgenda::YaPaso));
    // Cambiar solo el texto no la enciende; otra fecha, sí.
    assert!(!mesa.agenda.cambiar(id, &de("2027-03-14", 9 * 60)).unwrap().encendida);
    assert!(mesa.agenda.cambiar(id, &de("2027-03-20", 9 * 60)).unwrap().encendida);
    mesa.agenda.quitar(id).unwrap();
    assert_eq!(mesa.agenda.quitar(id), Err(ErrorAgenda::NoExiste));
}

#[test]
fn rf_76_solo_se_guarda_lo_que_tiene_sentido() {
    let mesa = Mesa::nueva();
    let bien = programa(Cuando::Dias(vec![1]), 9 * 60);
    let falla = |p: Programa| mesa.agenda.crear(1, &p).unwrap_err();
    assert_eq!(falla(Programa { titulo: " ".into(), ..bien.clone() }), ErrorAgenda::TextoVacio);
    assert_eq!(falla(Programa { objetivo: "x".repeat(8_001), ..bien.clone() }), ErrorAgenda::MuyLargo);
    assert_eq!(
        falla(Programa { objetivo: "usa --password=Xk39dkLmmq2".into(), ..bien.clone() }),
        ErrorAgenda::ConSecreto
    );
    assert_eq!(falla(Programa { modo: Modo::SinFreno, ..bien.clone() }), ErrorAgenda::SinFreno);
    assert_eq!(falla(Programa { hora: 24 * 60, ..bien.clone() }), ErrorAgenda::SinHora);
    for cuando in [
        Cuando::Dias(vec![]),
        Cuando::Dias(vec![7]),
        Cuando::Fecha("2027-02-30".into()),
        Cuando::Fecha("mañana".into()),
        Cuando::Fecha("now".into()),
    ] {
        assert_eq!(falla(Programa { cuando, ..bien.clone() }), ErrorAgenda::SinHora);
    }
}

#[test]
fn rf_76_si_la_app_se_corta_al_empezar_no_empieza_dos_veces() {
    if !con_zona("rf_76_si_la_app_se_corta_al_empezar_no_empieza_dos_veces") {
        return;
    }
    let mesa = Mesa::nueva();
    let id = mesa.agenda.crear(1, &programa(Cuando::Dias(vec![5]), 9 * 60)).unwrap().id;
    mesa.a_las(VIERNES + HORA);
    let empezando = r#"UPDATE citas_veces SET como = '{"tipo":"Empezando"}', hilo = NULL"#;
    mesa.base.con(|c| c.execute(empezando, [])).unwrap();
    let otra = abrir(&mesa.base, &mesa.manos, &mesa.reloj);
    otra.revisar();
    assert_eq!((mesa.empezados().len(), mesa.como(id)), (1, vec![ComoFue::Cortada]));
}
