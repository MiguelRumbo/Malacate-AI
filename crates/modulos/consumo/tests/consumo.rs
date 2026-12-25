use consumo::ModuloConsumo;
use contratos::consumo::{Consumos, Medicion};
use contratos::motores::{Consumo, Ia};
use contratos::permisos::Modo;
use nucleo::Base;
use tempfile::TempDir;

fn abrir(carpeta: &TempDir) -> ModuloConsumo {
    ModuloConsumo::abrir(Base::abrir(&carpeta.path().join("datos.db")).unwrap()).unwrap()
}

fn medicion(turno: i64) -> Medicion {
    Medicion {
        turno,
        hilo: 7,
        proyecto: 1,
        ia: Ia::Claude,
        modelo: Some("pedido".into()),
        esfuerzo: None,
        modo: Modo::Auto,
        tarea: None,
        inicio: 1_000,
        fin: 5_000,
        primer_texto: Some(200),
        espera_permiso: 1_500,
        espera_cuota: 300,
        tokens: vec![tokens("grande", Some(10))],
        usos: None,
    }
}

fn tokens(modelo: &str, entrada: Option<u64>) -> Consumo {
    Consumo { modelo: Some(modelo.into()), entrada_nueva: entrada, salida: Some(3), ..Consumo::default() }
}

fn anotar_y_leer(medicion: &Medicion) -> Medicion {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    modulo.anotar(medicion).unwrap();
    modulo.mediciones(medicion.proyecto).unwrap().remove(0)
}

#[test]
fn anotar_dos_veces_deja_lo_mismo() {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    modulo.anotar(&medicion(1)).unwrap();
    modulo.anotar(&medicion(1)).unwrap();
    assert_eq!(modulo.mediciones(1).unwrap(), [medicion(1)]);
}

#[test]
fn corregir_con_menos_modelos_no_deja_filas_viejas() {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    let mut turno = medicion(1);
    turno.tokens = vec![tokens("zeta", Some(1)), tokens("alfa", Some(2))];
    modulo.anotar(&turno).unwrap();
    // Dos modelos, en el orden recibido y no alfabético.
    assert_eq!(modulo.mediciones(1).unwrap(), [turno.clone()]);
    turno.tokens.remove(0);
    modulo.anotar(&turno).unwrap();
    assert_eq!(modulo.mediciones(1).unwrap(), [turno.clone()]);
    turno.tokens.clear();
    modulo.anotar(&turno).unwrap();
    assert_eq!(modulo.mediciones(1).unwrap(), [turno]);
}

#[test]
fn dato_ausente_no_es_cero() {
    let mut turno = medicion(1);
    turno.tokens = vec![Consumo { entrada_nueva: Some(0), ..Consumo::default() }];
    turno.modelo = None;
    turno.primer_texto = None;
    assert_eq!(anotar_y_leer(&turno), turno);
}

#[test]
fn lo_que_no_cabe_queda_como_no_informado() {
    let mut turno = medicion(1);
    turno.tokens = vec![tokens("grande", Some(u64::MAX))];
    assert_eq!(anotar_y_leer(&turno).tokens[0].entrada_nueva, None);
}

#[test]
fn orden_por_inicio_y_turno_sin_mezclar_proyectos() {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    for (turno, proyecto, inicio) in [(3, 1, 2_000), (2, 1, 1_000), (1, 1, 2_000), (4, 2, 0)] {
        modulo.anotar(&Medicion { proyecto, inicio, ..medicion(turno) }).unwrap();
    }
    let turnos = |p| modulo.mediciones(p).unwrap().iter().map(|m| m.turno).collect::<Vec<_>>();
    assert_eq!(turnos(1), [2, 1, 3]);
    assert_eq!(turnos(2), [4]);
    assert!(turnos(3).is_empty());
}

#[test]
fn trabajo_mas_espera_de_permiso_es_la_duracion() {
    let guardada = anotar_y_leer(&medicion(1));
    assert_eq!(guardada.trabajo() + guardada.espera_permiso, guardada.fin - guardada.inicio);
}

#[test]
fn reloj_hacia_atras_se_ajusta() {
    let guardada = anotar_y_leer(&Medicion { inicio: 5_000, fin: 1_000, ..medicion(1) });
    assert_eq!((guardada.inicio, guardada.fin), (5_000, 5_000));
    assert_eq!((guardada.espera_permiso, guardada.primer_texto, guardada.trabajo()), (0, Some(0), 0));
}

#[test]
fn esperas_fuera_de_rango_se_ajustan() {
    let turno = Medicion { espera_permiso: 9_000, espera_cuota: -5, primer_texto: Some(-1), ..medicion(1) };
    let guardada = anotar_y_leer(&turno);
    assert_eq!((guardada.espera_permiso, guardada.espera_cuota, guardada.primer_texto), (4_000, 0, Some(0)));
    assert_eq!(anotar_y_leer(&Medicion { espera_permiso: -5, ..medicion(1) }).espera_permiso, 0);
}

#[test]
fn sobrevive_a_reabrir_la_base() {
    let carpeta = TempDir::new().unwrap();
    abrir(&carpeta).anotar(&medicion(1)).unwrap();
    assert_eq!(abrir(&carpeta).mediciones(1).unwrap(), [medicion(1)]);
}
