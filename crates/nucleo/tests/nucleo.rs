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
    use contratos::ajustes::{Ajustes, Apariencia, Fondo};
    let carpeta = tempfile::tempdir().unwrap();
    let archivo = carpeta.path().join("a.db");
    let base = Base::abrir(&archivo).unwrap();
    assert_eq!(
        nucleo::leer_ajustes(&base).unwrap(),
        Ajustes {
            apariencia: Apariencia::Sistema,
            fondo: Fondo::Tejido,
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
            nube: false,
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
            fondo: Fondo::Tejido,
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
            nube: false,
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
            fondo: Fondo::Liso,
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
            nube: true,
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
            fondo: Fondo::Liso,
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
            nube: true,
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
