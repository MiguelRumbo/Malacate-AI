use contratos::avisos::Aviso;
use nucleo::{Avisos, Base, ErrorBase, ErrorCandado, candado, rusqlite};
use std::fs;

const UNO: &str = "CREATE TABLE cosas (nombre TEXT)";
const DOS: &str = "ALTER TABLE cosas ADD COLUMN nota TEXT";

fn contar(base: &Base, sql: &str) -> i64 {
    base.con(|c| c.query_row(sql, [], |f| f.get(0))).unwrap()
}

fn insertar(base: &Base) {
    base.con(|c| c.execute("INSERT INTO cosas (nombre) VALUES ('a')", [])).unwrap();
}

#[test]
fn rnf_12_abre_una_base_anterior() {
    let dir = tempfile::tempdir().unwrap();
    let archivo = dir.path().join("malacate.db");
    let base = Base::abrir(&archivo).unwrap();
    base.migrar("m", &[UNO]).unwrap();
    insertar(&base);
    drop(base);

    let base = Base::abrir(&archivo).unwrap();
    base.migrar("m", &[UNO, DOS]).unwrap();
    base.migrar("m", &[UNO, DOS]).unwrap();
    assert_eq!(contar(&base, "SELECT count(nombre) FROM cosas"), 1);
    assert_eq!(contar(&base, "SELECT count(nota) FROM cosas"), 0);
}

#[test]
fn no_abre_una_base_mas_nueva() {
    let dir = tempfile::tempdir().unwrap();
    let archivo = dir.path().join("malacate.db");
    let base = Base::abrir(&archivo).unwrap();
    base.migrar("m", &[UNO, DOS]).unwrap();
    drop(base);
    let antes = fs::read(&archivo).unwrap();

    let base = Base::abrir(&archivo).unwrap();
    let error = base.migrar("m", &[UNO]).unwrap_err();
    assert_eq!(error, ErrorBase::MasNueva { modulo: "m".into() });
    drop(base);
    assert_eq!(fs::read(&archivo).unwrap(), antes);
}

#[test]
fn un_paso_que_falla_no_deja_nada_a_medias() {
    let dir = tempfile::tempdir().unwrap();
    let base = Base::abrir(&dir.path().join("malacate.db")).unwrap();
    let malo = "CREATE TABLE otras (x); INSERT INTO no_existe VALUES (1)";
    let error = base.migrar("m", &[UNO, malo]).unwrap_err();
    assert!(matches!(error, ErrorBase::Sql(_)), "{error:?}");
    assert_eq!(contar(&base, "SELECT count(*) FROM sqlite_master WHERE name = 'otras'"), 0);
    assert_eq!(contar(&base, "SELECT version FROM migraciones"), 1);
}

#[cfg(unix)]
#[test]
fn la_base_es_solo_de_la_persona() {
    use std::os::unix::fs::PermissionsExt;
    let modo = |p: &std::path::Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let dir = tempfile::tempdir().unwrap();
    let carpeta = dir.path().join("datos");
    let base = Base::abrir(&carpeta.join("malacate.db")).unwrap();
    base.migrar("m", &[UNO]).unwrap();
    assert_eq!(modo(&carpeta), 0o700);
    for nombre in ["malacate.db", "malacate.db-wal", "malacate.db-shm"] {
        assert_eq!(modo(&carpeta.join(nombre)), 0o600, "{nombre}");
    }

    let otra = dir.path().join("antes_de_la_base");
    let _candado = candado(&otra).unwrap();
    assert_eq!(modo(&otra), 0o700);
    assert_eq!(modo(&otra.join("candado")), 0o600);
}

#[test]
fn la_base_queda_protegida_ante_cortes() {
    let dir = tempfile::tempdir().unwrap();
    let base = Base::abrir(&dir.path().join("malacate.db")).unwrap();
    let diario: String = base.con(|c| c.query_row("PRAGMA journal_mode", [], |f| f.get(0))).unwrap();
    assert_eq!(diario, "wal");
    assert_eq!(contar(&base, "PRAGMA foreign_keys"), 1);
    assert_eq!(contar(&base, "PRAGMA synchronous"), 2);
    assert_eq!(contar(&base, "PRAGMA busy_timeout"), 5000);
}

#[test]
fn un_panico_no_tumba_la_base() {
    let dir = tempfile::tempdir().unwrap();
    let base = Base::abrir(&dir.path().join("malacate.db")).unwrap();
    let copia = base.clone();
    let hilo = std::thread::spawn(move || {
        let _ = copia.con(|_| -> rusqlite::Result<()> { panic!("a propósito") });
    });
    assert!(hilo.join().is_err());
    assert_eq!(contar(&base, "SELECT 1"), 1);
}

#[test]
fn la_segunda_app_no_entra() {
    let dir = tempfile::tempdir().unwrap();
    let primero = candado(dir.path()).unwrap();
    assert_eq!(candado(dir.path()).unwrap_err(), ErrorCandado::YaAbierta);
    drop(primero);
    candado(dir.path()).unwrap();
}

#[test]
fn un_oyente_cerrado_no_estorba() {
    let avisos = Avisos::default();
    let avisos_clon = avisos.clone();
    let cerrado = avisos.escuchar();
    let abierto = avisos.escuchar();
    drop(cerrado);
    avisos_clon.publicar(Aviso::HiloCola { hilo: 1 });
    avisos.publicar(Aviso::HiloCola { hilo: 2 });
    let llegados: Vec<_> = abierto.try_iter().collect();
    assert_eq!(llegados, [Aviso::HiloCola { hilo: 1 }, Aviso::HiloCola { hilo: 2 }]);
}

#[test]
fn ahora_va_en_milisegundos() {
    assert!(nucleo::ahora() > 1_700_000_000_000);
}

#[test]
fn rf_29_un_ajuste_sigue_ahi_al_abrir_otra_vez() {
    use contratos::ajustes::{Ajustes, Apariencia, Fondo, Hora, Vidrio};
    let carpeta = tempfile::tempdir().unwrap();
    let archivo = carpeta.path().join("a.db");
    let base = Base::abrir(&archivo).unwrap();
    assert_eq!(
        nucleo::leer_ajustes(&base).unwrap(),
        Ajustes {
            apariencia: Apariencia::Sistema,
            fondo: Fondo::Sierra,
            hora: None,
            vidrio: Vidrio::Translucido,
            vidrio_solo: true,
            hilos_a_la_vez: 3,
            ayudantes: true,
            github: true,
            vista: true,
            comparar: true,
            pipelines: true,
            capacidades: true,
            terminal: true,
            agenda: true,
            navegador: true,
            escritorio: false,
            buscar_versiones: true,
            avisar: true,
            segundo_plano: true,
            contar_cada_hilo: true,
            pesados_a_la_vez: 1,
        }
    );
    nucleo::guardar_ajustes(
        &base,
        &Ajustes {
            apariencia: Apariencia::Clara,
            fondo: Fondo::Sierra,
            hora: None,
            vidrio: Vidrio::Translucido,
            vidrio_solo: true,
            hilos_a_la_vez: 5,
            ayudantes: true,
            github: true,
            vista: true,
            comparar: true,
            pipelines: true,
            capacidades: true,
            terminal: true,
            agenda: true,
            navegador: true,
            escritorio: false,
            buscar_versiones: true,
            avisar: true,
            segundo_plano: true,
            contar_cada_hilo: true,
            pesados_a_la_vez: 1,
        },
    )
    .unwrap();
    nucleo::guardar_ajustes(
        &base,
        &Ajustes {
            apariencia: Apariencia::Oscura,
            fondo: Fondo::Ninguno,
            hora: Some(Hora::Noche),
            vidrio: Vidrio::Denso,
            vidrio_solo: false,
            hilos_a_la_vez: 200,
            ayudantes: false,
            github: false,
            vista: false,
            comparar: false,
            pipelines: false,
            capacidades: false,
            terminal: false,
            agenda: false,
            navegador: false,
            escritorio: true,
            buscar_versiones: false,
            avisar: false,
            segundo_plano: false,
            contar_cada_hilo: false,
            pesados_a_la_vez: 9,
        },
    )
    .unwrap();
    drop(base);
    let base = Base::abrir(&archivo).unwrap();
    assert_eq!(
        nucleo::leer_ajustes(&base).unwrap(),
        Ajustes {
            apariencia: Apariencia::Oscura,
            fondo: Fondo::Ninguno,
            hora: Some(Hora::Noche),
            vidrio: Vidrio::Denso,
            vidrio_solo: false,
            hilos_a_la_vez: 8,
            ayudantes: false,
            github: false,
            vista: false,
            comparar: false,
            pipelines: false,
            capacidades: false,
            terminal: false,
            agenda: false,
            navegador: false,
            escritorio: true,
            buscar_versiones: false,
            avisar: false,
            segundo_plano: false,
            contar_cada_hilo: false,
            pesados_a_la_vez: 4,
        }
    );
    base.con(|c| c.execute("UPDATE ajustes SET valor = 'morada'", [])).unwrap();
    assert_eq!(nucleo::leer_ajustes(&base).unwrap(), Ajustes::default());
}

/// Los datos de la 0.4.0 llegan con lo que la persona tenía: nada se enciende solo.
#[test]
fn rf_137_los_ajustes_de_la_0_4_0_llegan_igual() {
    use contratos::ajustes::{Ajustes, Fondo};
    let carpeta = tempfile::tempdir().unwrap();
    let base = Base::abrir(&carpeta.path().join("a.db")).unwrap();
    nucleo::leer_ajustes(&base).unwrap();
    let poner = |clave: &str, valor: &str| {
        base.con(|c| c.execute("INSERT OR REPLACE INTO ajustes VALUES (?1, ?2)", [clave, valor]).map(drop)).unwrap()
    };
    for (clave, valor) in [("fondo", "liso"), ("hilos_a_la_vez", "5"), ("pesados_a_la_vez", "0"), ("nube", "true")] {
        poner(clave, valor);
    }
    for clave in ["ayudantes", "github", "navegador", "capacidades", "avisar", "segundo_plano", "contar_cada_hilo"] {
        poner(clave, "false");
    }
    let espera = Ajustes {
        fondo: Fondo::Ninguno,
        hilos_a_la_vez: 5,
        pesados_a_la_vez: 0,
        ayudantes: false,
        github: false,
        navegador: false,
        capacidades: false,
        avisar: false,
        segundo_plano: false,
        contar_cada_hilo: false,
        ..Ajustes::default()
    };
    assert_eq!(nucleo::leer_ajustes(&base).unwrap(), espera);
    nucleo::guardar_ajustes(&base, &espera).unwrap();
    assert_eq!(nucleo::leer_ajustes(&base).unwrap(), espera);
    poner("fondo", "tejido");
    assert_eq!(nucleo::leer_ajustes(&base).unwrap().fondo, Fondo::Sierra, "el tejido ya no existe");
}

#[test]
fn rf_71_lo_que_quedo_en_la_nube_se_cuenta_una_vez() {
    let carpeta = tempfile::tempdir().unwrap();
    let base = Base::abrir(&carpeta.path().join("a.db")).unwrap();
    assert_eq!(nucleo::de_la_nube(&base).unwrap(), None, "sin datos de antes no hay nada que decir");
    base.con(|c| {
        c.execute_batch(
            "CREATE TABLE nube_mandados (id INTEGER PRIMARY KEY, proyecto INTEGER, hilo INTEGER, ia TEXT, encargo TEXT,
                rama TEXT, enlace TEXT, cuando INTEGER);
             INSERT INTO nube_mandados VALUES (1, 1, 1, '\"Codex\"', 'Traducir', 'hilo/a', NULL, 10);
             INSERT INTO nube_mandados VALUES (2, 1, 2, '\"Claude\"', 'Probar', 'hilo/b', 'https://malo.test/x', 20);",
        )
    })
    .unwrap();
    let dicho = nucleo::de_la_nube(&base).unwrap().unwrap();
    assert!(!dicho.encendida);
    assert_eq!(dicho.mandados.iter().map(|m| (m.id, m.con_enlace)).collect::<Vec<_>>(), [(2, true), (1, false)]);
    assert!(nucleo::ver_en_la_nube(&base, 1).is_err() && nucleo::ver_en_la_nube(&base, 2).is_err(), "solo sus sitios");
    nucleo::nube_leida(&base).unwrap();
    assert_eq!(nucleo::de_la_nube(&base).unwrap(), None);
    let siguen: i64 = base.con(|c| c.query_row("SELECT count(*) FROM nube_mandados", [], |f| f.get(0))).unwrap();
    assert_eq!(siguen, 2, "no se borran");
}
