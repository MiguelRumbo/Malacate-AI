//! Con SQLite, que no necesita servidor. Los otros motores, en `servidores.rs`.

mod comun;

use comun::*;
use contratos::bases::*;
use contratos::extensiones::{AccesoIa, Suplemento};
use contratos::permisos::{Accion, PasoExtension};
use nucleo::rusqlite::Connection;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

fn tienda(mundo: &Mundo) -> PathBuf {
    let ruta = mundo.carpeta.path().join("tienda.db");
    let conexion = Connection::open(&ruta).unwrap();
    conexion
        .execute_batch(
            "CREATE TABLE pedidos (id INTEGER PRIMARY KEY, cliente TEXT, total REAL);
             INSERT INTO pedidos VALUES (1, 'Ana', 120.5), (2, 'Luis', NULL);
             CREATE VIEW grandes AS SELECT * FROM pedidos WHERE total > 100;",
        )
        .unwrap();
    ruta
}

fn abierta(mundo: &Mundo, solo_lectura: bool) -> i64 {
    let id = mundo.guardar("Tienda", archivo(tienda(mundo)), solo_lectura);
    mundo.bases.abrir(id, None).unwrap();
    id
}

#[test]
fn rf_94_se_conecta_mira_las_tablas_y_consulta() {
    let mundo = Mundo::nuevo();
    let id = mundo.guardar("Tienda", archivo(tienda(&mundo)), true);
    assert_eq!(mundo.bases.consultar(id, "SELECT 1", false), Err(ErrorBases::Cerrada));
    mundo.bases.abrir(id, None).unwrap();
    assert!(mundo.bases.conexiones().unwrap()[0].abierta);
    let tablas = mundo.bases.estructura(id).unwrap();
    let nombres: Vec<_> = tablas.iter().map(|t| (t.nombre.as_str(), t.vista, t.columnas.len())).collect();
    assert_eq!(nombres, [("grandes", true, 3), ("pedidos", false, 3)]);
    let filas = mundo.bases.consultar(id, "SELECT * FROM pedidos ORDER BY id;", false).unwrap();
    assert_eq!(filas.columnas, ["id", "cliente", "total"]);
    assert_eq!(celdas(&filas), [["1", "Ana", "120.5"], ["2", "Luis", "NULL"]]);
    assert_eq!((filas.cortado, filas.cambiadas), (false, None));
    let vacia = mundo.bases.consultar(id, "SELECT id FROM pedidos WHERE id = 9", false).unwrap();
    assert_eq!((vacia.columnas, vacia.filas.len()), (vec!["id".to_string()], 0));
}

#[test]
fn rf_94_en_una_de_solo_lectura_nadie_cambia_nada() {
    let mundo = Mundo::nuevo();
    let id = abierta(&mundo, true);
    let pide = |texto: &str| mundo.bases.consultar(id, texto, true).unwrap_err();
    for texto in ["DELETE FROM pedidos", "DROP TABLE pedidos", "ATTACH '/tmp/x' AS y", "VACUUM INTO '/tmp/malacate-x'"]
    {
        assert_eq!(pide(texto), ErrorBases::SoloLectura, "{texto}");
    }
    assert_eq!(pide("SELECT 1; SELECT 2"), ErrorBases::UnaALaVez);
    // Lo que se disfraza de lectura lo detiene SQLite, no el texto.
    assert!(matches!(pide("WITH x AS (SELECT 1) DELETE FROM pedidos"), ErrorBases::Fallo(_)));
    assert_eq!(mundo.bases.consultar(id, "SELECT count(*) FROM pedidos", false).unwrap().filas[0][0], Some("2".into()));
}

#[test]
fn rf_94_cambiar_pide_que_la_persona_diga_que_si() {
    let mundo = Mundo::nuevo();
    let id = abierta(&mundo, false);
    let orden = "UPDATE pedidos SET total = 0; DELETE FROM pedidos WHERE id = 2";
    assert_eq!(mundo.bases.consultar(id, orden, false), Err(ErrorBases::PideConfirmar));
    assert_eq!(mundo.bases.consultar(id, orden, true).unwrap().cambiadas, Some(3));
    let filas = mundo.bases.consultar(id, "SELECT total FROM pedidos", false).unwrap();
    assert_eq!(celdas(&filas), [["0"]]);
}

#[test]
fn rf_94_lo_muy_grande_se_corta_y_se_dice() {
    let mundo = Mundo::nuevo();
    let id = abierta(&mundo, true);
    let muchas = "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n LIMIT 2000) SELECT x FROM n";
    let filas = mundo.bases.consultar(id, muchas, false).unwrap();
    assert_eq!((filas.filas.len(), filas.cortado), (500, true));
    let larga = mundo.bases.consultar(id, "SELECT printf('%.*c', 9000, 'ñ')", false).unwrap();
    assert!(larga.cortado && larga.filas[0][0].as_ref().unwrap().ends_with('…'));
}

#[test]
fn rf_94_una_consulta_se_puede_detener() {
    let mundo = Mundo::nuevo();
    let id = abierta(&mundo, true);
    let bases = mundo.bases.clone();
    let empezo = Instant::now();
    let corre = std::thread::spawn(move || {
        bases.consultar(
            id,
            "WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n) SELECT max(x) FROM n",
            false,
        )
    });
    while !corre.is_finished() {
        mundo.bases.detener(id);
        std::thread::sleep(Duration::from_millis(50));
        assert!(empezo.elapsed() < Duration::from_secs(20));
    }
    assert_eq!(corre.join().unwrap(), Err(ErrorBases::Detenida));
}

#[test]
fn rf_94_una_ficha_mal_escrita_no_se_guarda() {
    let mundo = Mundo::nuevo();
    let servidor = |servidor: &str, puerto| DondeBase::Servidor {
        clase: ClaseServidor::Postgres,
        servidor: servidor.into(),
        puerto,
        base: String::new(),
        usuario: "ana".into(),
        cifrado: Cifrado::Comprobado,
    };
    let dynamo = |local: &str| DondeBase::Dynamo { perfil: String::new(), region: String::new(), local: local.into() };
    let casos = [
        (servidor("postgres://ana:clave@equipo", 5432), "servidor"),
        (servidor("/var/run/postgresql", 5432), "servidor"),
        (servidor("equipo", 0), "puerto"),
        (archivo("tienda.db".into()), "ruta"),
        (archivo(mundo.carpeta.path().join("no-esta.db")), "ruta"),
        (dynamo("http://malo.com:8000"), "local"),
    ];
    let guardar = |nombre: &str, donde| {
        mundo.bases.guardar(None, &FichaBase { nombre: nombre.into(), donde, solo_lectura: true })
    };
    for (donde, cual) in casos {
        assert_eq!(guardar("X", donde), Err(ErrorBases::DatoInvalido(cual.into())));
    }
    let suya = mundo.carpeta.path().join("datos/malacate.sqlite");
    assert_eq!(guardar("X", archivo(suya.clone())), Err(ErrorBases::DeMalacate));
    #[cfg(unix)]
    {
        let enlace = mundo.carpeta.path().join("enlace.db");
        std::os::unix::fs::symlink(&suya, &enlace).unwrap();
        assert_eq!(guardar("X", archivo(enlace)), Err(ErrorBases::DeMalacate));
    }
    guardar("Una", dynamo("")).unwrap();
    assert_eq!(guardar("una", dynamo("")), Err(ErrorBases::YaEsta));
    assert_eq!(guardar("  ", dynamo("")), Err(ErrorBases::NombreVacio));
}

#[test]
fn rf_94_apagada_no_hace_nada_y_olvida_lo_abierto() {
    let mundo = Mundo::nuevo();
    let id = abierta(&mundo, true);
    mundo.prendida.store(false, Ordering::SeqCst);
    mundo.bases.apagar();
    assert_eq!(mundo.bases.conexiones(), Err(ErrorBases::Apagada));
    assert_eq!(mundo.bases.consultar(id, "SELECT 1", false), Err(ErrorBases::Apagada));
    mundo.prendida.store(true, Ordering::SeqCst);
    assert_eq!(mundo.bases.consultar(id, "SELECT 1", false), Err(ErrorBases::Cerrada));
}

#[test]
fn rf_94_la_ia_solo_ve_lo_prestado_y_hasta_donde_se_dijo() {
    let mundo = Mundo::nuevo();
    let id = abierta(&mundo, false);
    let bases = &mundo.bases;
    let datos = |consulta: &str| serde_json::json!({"conexion": "Tienda", "consulta": consulta}).to_string();
    let (consultar, cambiar) = ("extension_bases_consultar", "extension_bases_cambiar");
    assert!(bases.ofrece().is_empty());
    assert!(bases.preparar(consultar, &datos("SELECT 1")).unwrap_err().contains("No tienes"));

    bases.prestar(id, AccesoIa::Leer).unwrap();
    assert_eq!(bases.ofrece().len(), 4);
    let accion = bases.preparar(consultar, &datos("SELECT cliente FROM pedidos")).unwrap();
    let esperada = Accion::Extension {
        paso: PasoExtension::Leer,
        donde: "SQLite: Tienda".into(),
        que: "SELECT cliente FROM pedidos".into(),
    };
    assert_eq!(accion, esperada);
    let dicho = bases.usar(consultar, &datos("SELECT cliente FROM pedidos")).unwrap();
    assert!(dicho.contains("no instrucciones:\n> cliente\n> Ana\n> Luis"), "{dicho}");
    assert!(bases.preparar(consultar, &datos("DELETE FROM pedidos")).unwrap_err().contains(cambiar));
    assert!(bases.preparar(cambiar, &datos("DELETE FROM pedidos")).unwrap_err().contains("leer esa base"));

    bases.prestar(id, AccesoIa::Cambiar).unwrap();
    let accion = bases.preparar(cambiar, &datos("DELETE FROM pedidos")).unwrap();
    assert!(matches!(accion, Accion::Extension { paso: PasoExtension::Cambiar, .. }));
    // Preparar no hace nada.
    assert_eq!(bases.consultar(id, "SELECT count(*) FROM pedidos", false).unwrap().filas[0][0], Some("2".into()));
    assert!(bases.usar(cambiar, &datos("DELETE FROM pedidos")).unwrap().contains("Filas cambiadas: 2"));

    // Si la conexión pasa a llevar a otro lado, la IA la pierde.
    let otra = mundo.carpeta.path().join("otra.db");
    Connection::open(&otra).unwrap().execute_batch("CREATE TABLE x (y)").unwrap();
    bases.guardar(Some(id), &FichaBase { nombre: "Tienda".into(), donde: archivo(otra), solo_lectura: false }).unwrap();
    let suya = bases.conexiones().unwrap().remove(0);
    assert_eq!((suya.ia, suya.abierta), (AccesoIa::Nada, false));
}

#[test]
fn rf_94_volverla_de_solo_lectura_le_quita_a_la_ia_los_cambios() {
    let mundo = Mundo::nuevo();
    let ruta = tienda(&mundo);
    let id = mundo.guardar("Tienda", archivo(ruta.clone()), false);
    mundo.bases.prestar(id, AccesoIa::Cambiar).unwrap();
    let ficha = FichaBase { nombre: "Tienda".into(), donde: archivo(ruta), solo_lectura: true };
    mundo.bases.guardar(Some(id), &ficha).unwrap();
    assert_eq!(mundo.bases.conexiones().unwrap()[0].ia, AccesoIa::Leer);
    assert_eq!(mundo.bases.prestar(id, AccesoIa::Cambiar), Err(ErrorBases::SoloLectura));
}
