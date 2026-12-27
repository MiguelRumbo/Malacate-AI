use consumo::ModuloConsumo;
use contratos::consumo::{Consumos, Filtro, Informe, Medicion, Por, Suma};
use contratos::motores::{Consumo, Ia};
use contratos::permisos::Modo;
use contratos::reparto::Tarea;
use nucleo::Base;
use tempfile::TempDir;

/// Mediodía UTC: la misma fecha en casi cualquier zona.
const DIC_01: i64 = 1_796_126_400_000;
const DIC_24: i64 = 1_798_113_600_000;
const FEB_01: i64 = 1_801_483_200_000;
const M: u64 = 1_000_000;

fn abrir(carpeta: &TempDir) -> ModuloConsumo {
    ModuloConsumo::abrir(Base::abrir(&carpeta.path().join("datos.db")).unwrap()).unwrap()
}

fn medicion(turno: i64, ia: Ia, inicio: i64, tokens: Vec<Consumo>) -> Medicion {
    Medicion {
        turno,
        hilo: 7,
        proyecto: 1,
        ia,
        modelo: None,
        esfuerzo: None,
        modo: Modo::Auto,
        tarea: None,
        inicio,
        fin: inicio + 10_000,
        primer_texto: None,
        espera_permiso: 0,
        espera_cuota: 0,
        tokens,
        usos: None,
    }
}

/// Entrada nueva, caché leída, caché escrita y salida.
fn tokens(modelo: &str, [nueva, leida, escrita, salida]: [u64; 4]) -> Consumo {
    Consumo {
        modelo: Some(modelo.into()),
        entrada_nueva: Some(nueva),
        cache_leida: Some(leida),
        cache_escrita: Some(escrita),
        salida: Some(salida),
        razonamiento: None,
    }
}

fn informe_de(turnos: &[Medicion], por: Por) -> Informe {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    for turno in turnos {
        modulo.anotar(turno).unwrap();
    }
    modulo.informe(Filtro::default(), por).unwrap()
}

fn total(turno: Medicion) -> Suma {
    informe_de(&[turno], Por::Ia).total
}

#[test]
fn rf_58_usa_el_precio_de_la_fecha_del_turno() {
    let neon = |inicio| medicion(1, Ia::Antigravity, inicio, vec![tokens("gemini-4-neon-high", [M, M, M, M])]);
    let antes = total(neon(DIC_24));
    assert_eq!((antes.equivalente, antes.sin_precio, antes.estimado), (18_150_000, 1, false));
    let despues = total(neon(FEB_01));
    assert_eq!((despues.equivalente, despues.sin_precio, despues.estimado), (21_900_000, 0, false));
    // Antes de la primera lista: se usa esa y se dice que es un supuesto.
    let viejo = total(neon(DIC_01));
    assert_eq!((viejo.equivalente, viejo.estimado), (18_150_000, true));
    assert_eq!(informe_de(&[neon(FEB_01)], Por::Ia).precios.as_deref(), Some("2026-12-23"));
}

#[test]
fn rf_58_solo_con_totales_se_usa_el_tramo_bajo() {
    let turno = |ia, modelo| total(medicion(1, ia, DIC_24, vec![tokens(modelo, [M, 0, 0, M])]));
    let astra = turno(Ia::Codex, "gpt-6.3-astra");
    assert_eq!((astra.equivalente, astra.estimado), (48_000_000, true));
    let sonnet = turno(Ia::Claude, "claude-sonnet-5-6");
    assert_eq!((sonnet.equivalente, sonnet.estimado), (12_000_000, false));
    // Con fecha de versión o contexto de un millón sigue siendo el mismo modelo.
    assert_eq!(turno(Ia::Claude, "claude-haiku-5-5-20261001").equivalente, 600_000);
    assert_eq!(turno(Ia::Claude, "claude-opus-5-6[1m]").equivalente, 24_000_000);
    // Antigravity no publica precio: lo de Anthropic es solo una referencia.
    let prestado = turno(Ia::Antigravity, "claude-opus-5-5");
    assert_eq!((prestado.equivalente, prestado.estimado), (24_000_000, true));
}

#[test]
fn rf_58_con_opencode_y_copilot() {
    let turno = |ia, modelo| total(medicion(1, ia, DIC_24, vec![tokens(modelo, [M, 0, 0, M])]));
    // Lo que trabaja en este equipo no cuesta, y no es que falte su precio.
    for local in ["ollama/qwen3:8b", "lmstudio/gemma", "llama.cpp/x"] {
        let suma = turno(Ia::OpenCode, local);
        assert_eq!((suma.equivalente, suma.sin_precio, suma.estimado), (0, 0, false), "{local}");
        assert_eq!(suma.entrada_nueva, Some(M));
    }
    // Los que Ollama presta desde internet sí cuestan, y no se sabe cuánto.
    for ajeno in ["ollama/kimi-k2:cloud", "ollama/gpt-oss:120b-cloud", "openrouter/deepseek/deepseek-v4"] {
        assert_eq!(turno(Ia::OpenCode, ajeno).sin_precio, 1, "{ajeno}");
    }
    for (ia, modelo) in [(Ia::OpenCode, "openrouter/anthropic/claude-sonnet-5-6"), (Ia::Copilot, "claude-sonnet-5.6")] {
        let suma = turno(ia, modelo);
        assert_eq!((suma.equivalente, suma.estimado), (12_000_000, true), "{modelo}");
    }
}

#[test]
fn rf_58_dice_que_quedo_sin_precio() {
    for modelo in ["opus", "claude-sonnet-5-5", "gpt-6.3", "claude-opus-5-6-rapido", "gemini-4-hydrogen"] {
        let suma = total(medicion(1, Ia::Claude, DIC_24, vec![tokens(modelo, [M, 0, 0, M])]));
        assert_eq!((suma.equivalente, suma.ahorro_cache, suma.sin_precio), (0, 0, 1), "{modelo}");
        assert_eq!(suma.entrada_nueva, Some(M), "{modelo}");
    }
    // Un turno cuenta una vez, aunque le falten dos modelos; lo que sí tiene precio se suma.
    let lineas = [("claude-sonnet-5-6", M), ("otro", M), ("uno-mas", M)];
    let lineas = lineas.iter().map(|(modelo, n)| tokens(modelo, [*n, 0, 0, 0])).collect();
    let mezcla = informe_de(&[medicion(1, Ia::Claude, DIC_24, lineas)], Por::Ia);
    assert_eq!((mezcla.total.equivalente, mezcla.total.sin_precio, mezcla.total.turnos), (2_000_000, 1, 1));
    assert_eq!(
        informe_de(&[medicion(1, Ia::Claude, DIC_24, vec![tokens("otro", [1, 0, 0, 0])])], Por::Ia).precios,
        None
    );
}

#[test]
fn rf_58_el_efecto_de_la_cache_puede_ser_negativo() {
    let sonnet = |partes| total(medicion(1, Ia::Claude, DIC_24, vec![tokens("claude-sonnet-5-6", partes)]));
    let escribir = sonnet([0, 0, M, 0]);
    assert_eq!((escribir.equivalente, escribir.ahorro_cache, escribir.estimado), (2_500_000, -500_000, true));
    let leer = sonnet([0, M, 0, 0]);
    assert_eq!((leer.equivalente, leer.ahorro_cache, leer.estimado), (100_000, 1_900_000, false));
}

#[test]
fn lo_que_la_ia_no_informo_no_es_cero() {
    let nada = medicion(1, Ia::Claude, DIC_24, vec![]);
    let hueco = medicion(2, Ia::Claude, DIC_24, vec![Consumo::default()]);
    let suma = informe_de(&[nada, hueco], Por::Ia).total;
    assert_eq!((suma.turnos, suma.sin_tokens, suma.sin_precio), (2, 2, 0));
    assert_eq!((suma.entrada_nueva, suma.salida), (None, None));

    // Antigravity no dice cuánta caché escribe: ese hueco no se vuelve cero, ni borra lo que otra IA sí dijo.
    let parte = Consumo { cache_escrita: None, ..tokens("gemini-4-neon", [5, 6, 0, 7]) };
    let suya = medicion(3, Ia::Antigravity, DIC_24, vec![parte]);
    let otra = medicion(4, Ia::Claude, DIC_24, vec![tokens("claude-opus-5-6", [1, 1, 9, 1])]);
    let informe = informe_de(&[suya, otra], Por::Ia);
    assert_eq!(informe.total.cache_escrita, Some(9));
    let fila = informe.filas.iter().find(|f| f.clave.as_deref() == Some("Antigravity")).unwrap();
    assert_eq!((fila.suma.entrada_nueva, fila.suma.cache_escrita), (Some(5), None));
}

#[test]
fn rf_62_el_filtro_acota_proyecto_hilo_y_tiempo() {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    for (turno, proyecto, hilo, inicio) in [(1, 1, 1, 100), (2, 1, 2, 200), (3, 2, 3, 300)] {
        modulo.anotar(&Medicion { proyecto, hilo, ..medicion(turno, Ia::Claude, inicio, vec![]) }).unwrap();
    }
    let turnos = |filtro| modulo.informe(filtro, Por::Ia).unwrap().total.turnos;
    assert_eq!(turnos(Filtro::default()), 3);
    assert_eq!(turnos(Filtro { proyecto: Some(1), ..Filtro::default() }), 2);
    assert_eq!(turnos(Filtro { hilo: Some(2), ..Filtro::default() }), 1);
    assert_eq!(turnos(Filtro { desde: Some(200), hasta: Some(300), ..Filtro::default() }), 1);
}

#[test]
fn rf_59_dos_ias_a_la_vez_cuentan_una_vez_en_el_reloj() {
    let turno = |n, ia, inicio, fin| Medicion { fin, ..medicion(n, ia, inicio, vec![]) };
    let informe = informe_de(
        &[
            Medicion { espera_permiso: 20_000, ..turno(1, Ia::Claude, 0, 100_000) },
            turno(2, Ia::Codex, 50_000, 150_000),
            turno(3, Ia::Codex, 60_000, 70_000),
            turno(4, Ia::Claude, 200_000, 210_000),
        ],
        Por::Ia,
    );
    let t = &informe.total;
    assert_eq!((t.trabajo, t.espera_permiso, t.reloj), (200_000, 20_000, 160_000));
    let relojes: Vec<_> = informe.filas.iter().map(|f| (f.clave.as_deref(), f.suma.reloj)).collect();
    assert!(relojes.contains(&(Some("Claude"), 110_000)) && relojes.contains(&(Some("Codex"), 100_000)));
}

#[test]
fn rf_62_las_filas_van_en_orden_y_la_clave_es_el_modelo_que_respondio() {
    let mut pedido = medicion(1, Ia::Claude, DIC_24, vec![tokens("chico", [1, 0, 0, 0])]);
    pedido.modelo = Some("alias".into());
    let mut mudo = medicion(2, Ia::Codex, DIC_24, vec![Consumo { salida: Some(9), ..Consumo::default() }]);
    mudo.modelo = Some("pedido".into());
    mudo.tarea = Some(Tarea::Implementar);
    let filas =
        |por| informe_de(&[pedido.clone(), mudo.clone()], por).filas.into_iter().map(|f| f.clave).collect::<Vec<_>>();
    let texto = |claves: &[&str]| claves.iter().map(|c| Some(c.to_string())).collect::<Vec<_>>();
    assert_eq!(filas(Por::Modelo), texto(&["pedido", "chico"]));
    assert_eq!(filas(Por::Tarea), [Some("Implementar".into()), None]);
    assert_eq!(filas(Por::Proyecto), texto(&["1"]));
    assert_eq!(filas(Por::Hilo), texto(&["7"]));
    assert_eq!(filas(Por::Esfuerzo), [None]);
}

#[test]
fn rf_62_exportar_no_lleva_nombres_ni_rutas() {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    let lineas = vec![tokens("=HIPERVINCULO(\"a\",b)", [5, 0, 0, 0]), tokens("claude-sonnet-5-6", [0, 0, M, 0])];
    let mut turno = medicion(1, Ia::Claude, DIC_24, lineas);
    turno.esfuerzo = Some("@SUM".into());
    turno.tarea = Some(Tarea::Documentar);
    modulo.anotar(&turno).unwrap();
    for (n, esfuerzo) in ["+1", "-1", "\t1", "\r1", "x;=1"].iter().enumerate() {
        let mut otro = medicion(2 + n as i64, Ia::Codex, DIC_24 + 1 + n as i64, vec![]);
        otro.esfuerzo = Some((*esfuerzo).into());
        modulo.anotar(&otro).unwrap();
    }
    let csv = modulo.exportar(Filtro::default()).unwrap();
    let lineas: Vec<&str> = csv.split("\r\n").collect();
    assert!(lineas[0].trim_start_matches('\u{feff}').starts_with("Proyecto,Hilo,Turno,Inicio,"), "{csv}");
    assert!(lineas[1].starts_with("1,7,1,2026-12-24 "), "{csv}");
    assert!(lineas[1].contains(",Claude,\"'=HIPERVINCULO(\"\"a\"\",b)\",'@SUM,Auto,Documentar,5,"), "{csv}");
    assert!(lineas[2].contains(",claude-sonnet-5-6,"), "{csv}");
    assert!(lineas[2].contains(",2.500000,-0.500000,"), "{csv}");
    for peligro in [",'+1,", ",'-1,", ",\"'\t1\",", ",\"'\r1\",", ",\"x;=1\","] {
        assert!(csv.contains(peligro), "{peligro:?} en {csv}");
    }
    assert_eq!(lineas.iter().filter(|l| !l.is_empty()).count(), 8, "{csv}");
    // Los tiempos van una vez por turno, para poder sumarlos.
    let columnas = lineas[0].split(',').count();
    assert!(lineas[2].ends_with(",,,,,no") && columnas > 10, "{csv}");
    let nadie = Filtro { proyecto: Some(9), ..Filtro::default() };
    assert_eq!(modulo.exportar(nadie).unwrap().split("\r\n").filter(|l| !l.is_empty()).count(), 1);
}

#[test]
fn rf_63_en_pausa_no_se_guarda_nada() {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    assert!(!modulo.en_pausa(1).unwrap());
    modulo.pausar(1, true).unwrap();
    modulo.pausar(1, true).unwrap();
    let turno = medicion(1, Ia::Claude, DIC_24, vec![tokens("x", [1, 0, 0, 0])]);
    modulo.anotar(&turno).unwrap();
    modulo.anotar(&Medicion { proyecto: 2, ..medicion(2, Ia::Claude, DIC_24, vec![]) }).unwrap();
    drop(modulo);
    let modulo = abrir(&carpeta);
    assert!(modulo.en_pausa(1).unwrap() && !modulo.en_pausa(2).unwrap());
    assert!(modulo.mediciones(1).unwrap().is_empty());
    assert_eq!(modulo.mediciones(2).unwrap().len(), 1);
    modulo.pausar(1, false).unwrap();
    modulo.anotar(&turno).unwrap();
    assert_eq!(modulo.mediciones(1).unwrap(), [turno]);
}

#[test]
fn rf_63_al_borrar_no_queda_ninguna_fila() {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
    let turno = |n, proyecto| Medicion { proyecto, ..medicion(n, Ia::Claude, DIC_24, vec![tokens("x", [1, 0, 0, 0])]) };
    for (n, proyecto) in [(1, 1), (2, 1), (3, 2)] {
        modulo.anotar(&turno(n, proyecto)).unwrap();
    }
    let filas = |tabla: &str| -> i64 {
        let consulta = format!("SELECT COUNT(*) FROM {tabla}");
        base.con(|c| c.query_row(&consulta, [], |f| f.get(0))).unwrap()
    };
    modulo.pausar(1, true).unwrap();
    modulo.borrar(Some(1)).unwrap();
    assert_eq!((filas("consumo_turnos"), filas("consumo_tokens")), (1, 1));
    assert!(modulo.en_pausa(1).unwrap());
    modulo.pausar(1, false).unwrap();
    // Un turno borrado no vuelve.
    modulo.anotar(&turno(1, 1)).unwrap();
    assert!(modulo.mediciones(1).unwrap().is_empty());
    modulo.borrar(None).unwrap();
    assert_eq!((filas("consumo_turnos"), filas("consumo_tokens")), (0, 0));
    modulo.anotar(&turno(3, 2)).unwrap();
    assert_eq!(filas("consumo_turnos"), 0);
}

#[test]
fn rf_62_un_informe_con_veinte_mil_turnos_no_hace_esperar() {
    let carpeta = TempDir::new().unwrap();
    let modulo = abrir(&carpeta);
    let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
    base.con(|c| {
        c.execute_batch(
            "BEGIN;
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000)
             INSERT INTO consumo_turnos (turno, hilo, proyecto, ia, modo, inicio, fin, espera_permiso, espera_cuota)
             SELECT i, i % 40, 1, 'Claude', 'Auto', 1798113600000 + i * 600000, 1798113600000 + i * 600000 + 5000, 0, 0
             FROM n;
             INSERT INTO consumo_tokens (turno, orden, modelo, entrada_nueva, salida)
             SELECT turno, 0, 'claude-sonnet-5-6', 1000, 100 FROM consumo_turnos;
             COMMIT;",
        )
    })
    .unwrap();
    let empezo = std::time::Instant::now();
    let informe = modulo.informe(Filtro::default(), Por::Dia).unwrap();
    // Sin optimizar y en una máquina ocupada tiene que sobrar.
    assert!(empezo.elapsed().as_millis() < 900, "{:?}", empezo.elapsed());
    assert_eq!((informe.total.turnos, informe.total.equivalente), (20_000, 60_000_000));
}
