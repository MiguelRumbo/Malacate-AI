use consumo::ModuloConsumo;
use contratos::consumo::{Consumos, Filtro, InformeDeUsos, Medicion};
use contratos::motores::{ClaseDeUso, Consumo, Ia, UsoAnotado};
use contratos::permisos::Modo;
use nucleo::Base;
use tempfile::TempDir;

const DIC_24: i64 = 1_798_113_600_000;
const M: u64 = 1_000_000;

fn abrir(carpeta: &TempDir) -> ModuloConsumo {
    ModuloConsumo::abrir(Base::abrir(&carpeta.path().join("datos.db")).unwrap()).unwrap()
}

fn turno(turno: i64, proyecto: i64, hilo: i64, ia: Ia, usos: Option<Vec<UsoAnotado>>) -> Medicion {
    Medicion {
        turno,
        hilo,
        proyecto,
        ia,
        modelo: None,
        esfuerzo: None,
        modo: Modo::Auto,
        tarea: None,
        inicio: DIC_24 + turno,
        fin: DIC_24 + turno + 1,
        primer_texto: None,
        espera_permiso: 0,
        espera_cuota: 0,
        tokens: Vec::new(),
        usos,
    }
}

fn tokens(entrada: u64, salida: Option<u64>) -> Option<Vec<Consumo>> {
    let modelo = Some("claude-opus-5-6".into());
    Some(vec![Consumo { modelo, entrada_nueva: Some(entrada), salida, ..Consumo::default() }])
}

fn uso(clase: ClaseDeUso, nombre: &str, veces: u32, tokens: Option<Vec<Consumo>>) -> UsoAnotado {
    UsoAnotado {
        clase,
        nombre: nombre.into(),
        plugin: None,
        subagente: None,
        veces,
        fallas: 0,
        herramientas: Vec::new(),
        tokens,
    }
}

fn informe(turnos: &[Medicion], filtro: Filtro) -> InformeDeUsos {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    turnos.iter().for_each(|t| modulo.anotar(t).unwrap());
    modulo.usos(filtro).unwrap()
}

#[test]
fn rf_87_guardar_y_releer_deja_lo_mismo() {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    let mut conector = uso(ClaseDeUso::Conector, "Tienda", 3, tokens(5, Some(1)));
    conector.plugin = Some("caja".into());
    conector.subagente = Some("lector".into());
    conector.fallas = 1;
    conector.herramientas = vec![("buscar".into(), 2), ("apartar".into(), 1)];
    // Sin dato, sin respuestas y con respuestas son tres cosas distintas.
    let usos = vec![conector, uso(ClaseDeUso::Skill, "a", 1, None), uso(ClaseDeUso::Skill, "b", 1, Some(Vec::new()))];
    let mut m = turno(1, 1, 7, Ia::Claude, Some(usos));
    modulo.anotar(&m).unwrap();
    modulo.anotar(&m).unwrap();
    assert_eq!(modulo.mediciones(1).unwrap(), [m.clone()]);
    m.usos = Some(Vec::new());
    modulo.anotar(&m).unwrap();
    assert_eq!(modulo.mediciones(1).unwrap(), [m.clone()]);
    m.usos = None;
    modulo.anotar(&m).unwrap();
    assert_eq!(modulo.mediciones(1).unwrap(), [m]);
}

#[test]
fn rf_87_dice_cual_en_que_proyecto_y_quien() {
    let skill = |veces, entrada| uso(ClaseDeUso::Skill, "recibos", veces, tokens(entrada, Some(0)));
    let mut heredada = skill(0, M);
    heredada.subagente = Some("lector".into());
    heredada.tokens = tokens(M, None);
    let sin_dato = uso(ClaseDeUso::Skill, "recibos", 1, None);
    let turnos = [
        turno(1, 1, 7, Ia::Claude, Some(vec![skill(2, M), heredada])),
        turno(2, 1, 7, Ia::Claude, Some(vec![skill(1, 4 * M)])),
        turno(3, 2, 8, Ia::Antigravity, Some(vec![sin_dato, uso(ClaseDeUso::Conector, "Tienda", 9, None)])),
        turno(4, 2, 8, Ia::Codex, Some(Vec::new())),
        turno(5, 2, 8, Ia::Codex, None),
    ];
    let i = informe(&turnos, Filtro::default());
    assert_eq!((i.turnos, i.sin_anotar, i.precios.as_deref()), (5, 1, Some("2026-12-23")));
    assert_eq!(i.filas.iter().map(|f| f.nombre.as_str()).collect::<Vec<_>>(), ["recibos", "Tienda"]);
    let s = &i.filas[0].suma;
    // El turno 1 la trae dos veces, una por subagente: es un turno.
    assert_eq!((s.veces, s.turnos, s.sin_tokens, s.sin_salida), (4, 3, 1, 1));
    assert_eq!((s.entrada_nueva, s.cache_leida, s.salida), (Some(6 * M), None, Some(0)));
    assert_eq!((s.equivalente, s.sin_precio), (24_000_000, 0));
    let partes: Vec<_> = i.filas[0]
        .partes
        .iter()
        .map(|p| (p.proyecto, p.hilo, p.ia, p.subagente.as_deref(), p.suma.veces, p.suma.entrada_nueva))
        .collect();
    assert_eq!(
        partes,
        [
            (1, 7, Ia::Claude, None, 3, Some(5 * M)),
            (1, 7, Ia::Claude, Some("lector"), 0, Some(M)),
            (2, 8, Ia::Antigravity, None, 1, None),
        ]
    );
    // Lo que no se sabe no es cero.
    let tienda = &i.filas[1].suma;
    assert_eq!((tienda.veces, tienda.sin_tokens, tienda.entrada_nueva, tienda.equivalente), (9, 1, None, 0));

    let uno = informe(&turnos, Filtro { proyecto: Some(1), ..Filtro::default() });
    assert_eq!((uno.turnos, uno.filas.len(), uno.filas[0].suma.veces), (2, 1, 3));
}

#[test]
fn rf_87_las_herramientas_se_juntan_de_mas_a_menos_y_el_plugin_separa() {
    let conector = |plugin: Option<&str>, herramientas: &[(&str, u32)]| UsoAnotado {
        plugin: plugin.map(String::from),
        herramientas: herramientas.iter().map(|(h, n)| (h.to_string(), *n)).collect(),
        ..uso(ClaseDeUso::Conector, "Tienda", 1, None)
    };
    let i = informe(
        &[
            turno(1, 1, 7, Ia::Claude, Some(vec![conector(None, &[("a", 1), ("b", 1)])])),
            turno(2, 1, 7, Ia::Codex, Some(vec![conector(None, &[("b", 4)]), conector(Some("caja"), &[])])),
        ],
        Filtro::default(),
    );
    assert_eq!(i.filas[0].herramientas, [("b".to_string(), 5), ("a".to_string(), 1)]);
    assert_eq!((i.filas.len(), i.filas[1].plugin.as_deref()), (2, Some("caja")));
}

#[test]
fn rf_63_en_pausa_no_se_anota_y_borrar_no_deja_ninguna_fila() {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    let mut suyo = uso(ClaseDeUso::Conector, "Tienda", 1, tokens(5, Some(1)));
    suyo.herramientas = vec![("buscar".into(), 1)];
    modulo.anotar(&turno(1, 1, 7, Ia::Claude, Some(vec![suyo.clone()]))).unwrap();
    modulo.anotar(&turno(2, 2, 8, Ia::Claude, Some(vec![suyo.clone()]))).unwrap();
    modulo.pausar(1, true).unwrap();
    modulo.anotar(&turno(3, 1, 7, Ia::Claude, Some(vec![suyo]))).unwrap();
    assert_eq!(modulo.usos(Filtro::default()).unwrap().turnos, 2);
    let filas = |tabla: &str| -> i64 {
        let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
        base.con(|c| c.query_row(&format!("SELECT count(*) FROM {tabla}"), [], |f| f.get(0))).unwrap()
    };
    let todas = || ["consumo_usos", "consumo_uso_herramientas", "consumo_uso_tokens"].map(filas);
    assert_eq!(todas(), [2; 3]);
    modulo.borrar(Some(1)).unwrap();
    assert_eq!(todas(), [1; 3]);
    modulo.borrar(None).unwrap();
    assert_eq!(todas(), [0; 3]);
}
