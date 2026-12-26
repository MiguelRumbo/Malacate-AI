//! Con servidores de verdad, vacíos y de prueba. Los abre `.github/bases-de-prueba.sh`, aquí y en GitHub.
//! `cargo test -p bases --test servidores -- --ignored`

mod comun;

use comun::*;
use contratos::bases::*;
use contratos::credenciales::Secreto;
use std::time::{Duration, Instant};

const CLAVE: &str = "clave-de-prueba";

fn servidor(clase: ClaseServidor, puerto: u16, cifrado: Cifrado) -> DondeBase {
    let (base, usuario) = if clase == ClaseServidor::Postgres { ("postgres", "postgres") } else { ("tienda", "root") };
    DondeBase::Servidor {
        clase,
        servidor: "127.0.0.1".into(),
        puerto,
        base: base.into(),
        usuario: usuario.into(),
        cifrado,
    }
}

fn abrir(mundo: &Mundo, nombre: &str, donde: DondeBase) -> i64 {
    let id = mundo.guardar(nombre, donde, false);
    mundo.bases.abrir(id, Some(Secreto::nuevo(CLAVE.into()))).unwrap();
    id
}

/// Lo que debe cumplir cualquiera de los tres.
fn recorrido(clase: ClaseServidor, puerto: u16, cifrado: Cifrado, espera: &str, disfrazada: &[&str]) {
    let mundo = Mundo::nuevo();
    let bases = &mundo.bases;
    let mal = mundo.guardar("Mal", servidor(clase, puerto, cifrado), true);
    let error = bases.abrir(mal, Some(Secreto::nuevo("otra".into()))).unwrap_err();
    assert!(matches!(error, ErrorBases::NoEntra(_)), "{error:?}");
    assert!(!bases.conexiones().unwrap()[0].abierta);

    let id = abrir(&mundo, "Tienda", servidor(clase, puerto, cifrado));
    let tabla = format!("pedidos_{puerto}");
    let crear = format!(
        "DROP TABLE IF EXISTS {tabla}; CREATE TABLE {tabla} (id INT PRIMARY KEY, cliente VARCHAR(40), total DECIMAL(8,2), cuando DATE); \
         INSERT INTO {tabla} VALUES (1, 'Ñandú', 120.50, '2026-12-25'), (2, NULL, 3, NULL)"
    );
    assert_eq!(bases.consultar(id, &crear, false), Err(ErrorBases::PideConfirmar));
    assert_eq!(bases.consultar(id, &crear, true).unwrap().cambiadas, Some(2));

    let filas = bases.consultar(id, &format!("SELECT * FROM {tabla} ORDER BY id"), false).unwrap();
    assert_eq!(filas.columnas, ["id", "cliente", "total", "cuando"]);
    assert_eq!(celdas(&filas), [["1", "Ñandú", "120.50", "2026-12-25"], ["2", "NULL", "3.00", "NULL"]]);
    let vacia = bases.consultar(id, &format!("SELECT id FROM {tabla} WHERE id = 9"), false).unwrap();
    assert_eq!((vacia.columnas, vacia.filas.len()), (vec!["id".to_string()], 0));
    let suya = bases.estructura(id).unwrap().into_iter().find(|t| t.nombre == tabla).unwrap();
    assert_eq!(suya.columnas.iter().map(|c| c.nombre.as_str()).collect::<Vec<_>>(), filas.columnas);

    // Parecen de lectura. El candado es la base, no el texto.
    for orden in disfrazada {
        let orden = orden.replace("{tabla}", &tabla);
        let salida = bases.consultar(id, &orden, false);
        assert!(matches!(salida, Err(ErrorBases::Fallo(_))), "{orden}: {salida:?}");
    }
    let cuenta = bases.consultar(id, &format!("SELECT count(*) FROM {tabla}"), false).unwrap();
    assert_eq!(celdas(&cuenta), [["2"]]);

    // Detenerla la detiene también en el servidor.
    let suyas = bases.clone();
    let texto = espera.to_string();
    let empezo = Instant::now();
    let corre = std::thread::spawn(move || suyas.consultar(id, &texto, true));
    std::thread::sleep(Duration::from_millis(1500));
    bases.detener(id);
    assert_eq!(corre.join().unwrap(), Err(ErrorBases::Detenida));
    assert!(empezo.elapsed() < Duration::from_secs(8));
    let procesos = match clase {
        ClaseServidor::Postgres => {
            "SELECT count(*) FROM pg_stat_activity WHERE state = 'active' AND query LIKE '%generate_series(1, 9%' AND pid <> pg_backend_pid()"
        }
        ClaseServidor::MySql => {
            "SELECT count(*) FROM information_schema.processlist WHERE info LIKE '%sleep(40)%' AND id <> connection_id()"
        }
    };
    // El servidor puede tardar en soltar lo que ya había juntado. Sola tardaría mucho más que esto.
    let hasta = Instant::now() + Duration::from_secs(10);
    while celdas(&bases.consultar(id, procesos, false).unwrap()) != [["0"]] {
        assert!(Instant::now() < hasta, "sigue corriendo en el servidor");
        std::thread::sleep(Duration::from_millis(200));
    }
    bases.consultar(id, &format!("DROP TABLE {tabla}"), true).unwrap();
}

#[test]
#[ignore = "necesita los servidores de prueba"]
fn rf_94_postgres_de_verdad() {
    let disfrazada =
        ["WITH x AS (DELETE FROM {tabla} RETURNING id) SELECT * FROM x", "EXPLAIN ANALYZE DELETE FROM {tabla}"];
    let espera = "SELECT count(*) FROM generate_series(1, 9000000000)";
    recorrido(ClaseServidor::Postgres, 55432, Cifrado::Ninguno, espera, &disfrazada);
}

#[test]
#[ignore = "necesita los servidores de prueba"]
fn rf_94_mysql_de_verdad_va_cifrado() {
    let disfrazada = ["WITH x AS (SELECT 1) DELETE FROM {tabla}"];
    recorrido(ClaseServidor::MySql, 53306, Cifrado::SinComprobar, "SELECT sleep(40)", &disfrazada);
}

#[test]
#[ignore = "necesita los servidores de prueba"]
fn rf_94_mariadb_de_verdad() {
    recorrido(ClaseServidor::MySql, 53307, Cifrado::Ninguno, "SELECT sleep(40)", &[]);
}

#[test]
#[ignore = "necesita los servidores de prueba"]
fn rf_94_dice_que_cifrado_le_queda() {
    let mundo = Mundo::nuevo();
    // Quien ya entró cifrado una vez puede volver sin cifrar: MySQL lo recuerda. Este nunca ha entrado.
    let id = abrir(&mundo, "Raíz", servidor(ClaseServidor::MySql, 53306, Cifrado::SinComprobar));
    let crear = format!("DROP USER IF EXISTS nuevo; CREATE USER nuevo IDENTIFIED BY '{CLAVE}'");
    mundo.bases.consultar(id, &crear, true).unwrap();

    for (clase, puerto, cifrado, dice) in [
        (ClaseServidor::MySql, 53306, Cifrado::Comprobado, ErrorBases::SinCertificado),
        (ClaseServidor::MySql, 53306, Cifrado::Ninguno, ErrorBases::PideCifrado),
        (ClaseServidor::Postgres, 55432, Cifrado::SinComprobar, ErrorBases::NoCifra),
    ] {
        let mut donde = servidor(clase, puerto, cifrado);
        if let DondeBase::Servidor { usuario, .. } = &mut donde {
            *usuario = "nuevo".into();
        }
        let id = mundo.guardar(&format!("{puerto} {cifrado:?}"), donde, true);
        assert_eq!(mundo.bases.abrir(id, Some(Secreto::nuevo(CLAVE.into()))), Err(dice));
    }
}

/// Con la AWS CLI y una DynamoDB de este equipo. No usa ninguna cuenta.
#[test]
#[ignore = "necesita los servidores de prueba y la AWS CLI"]
fn rf_94_dynamo_de_este_equipo() {
    let mundo = Mundo::nuevo();
    let bases = &mundo.bases;
    let local = DondeBase::Dynamo { perfil: "".into(), region: "".into(), local: "http://127.0.0.1:58000".into() };
    let id = mundo.guardar("Vuelos", local, false);
    bases.abrir(id, None).unwrap();
    assert_eq!(bases.estructura(id).unwrap().iter().map(|t| t.nombre.as_str()).collect::<Vec<_>>(), ["Vuelos"]);
    let columnas = bases.columnas(id, "Vuelos").unwrap();
    let columnas: Vec<_> = columnas.iter().map(|c| (c.nombre.as_str(), c.tipo.as_str())).collect();
    assert_eq!(columnas, [("ruta", "texto, llave de partición"), ("hora", "número, llave de orden")]);

    for hora in 1..=3 {
        let texto =
            format!("INSERT INTO Vuelos VALUE {{'ruta': 'BJX-MEX', 'hora': {hora}, 'extra': {{'puerta': 'A{hora}'}}}}");
        assert_eq!(bases.consultar(id, &texto, false), Err(ErrorBases::PideConfirmar));
        assert_eq!(bases.consultar(id, &texto, true).unwrap().cambiadas, Some(1));
    }
    let filas = bases.consultar(id, "SELECT ruta, hora, extra FROM Vuelos WHERE ruta = 'BJX-MEX'", false).unwrap();
    assert_eq!(filas.filas.len(), 3);
    let de = |nombre: &str| filas.columnas.iter().position(|c| c == nombre).unwrap();
    assert_eq!(filas.filas[0][de("hora")].as_deref(), Some("1"));
    assert_eq!(filas.filas[0][de("extra")].as_deref(), Some(r#"{"puerta":"A1"}"#));
    for hora in 1..=3 {
        bases.consultar(id, &format!("DELETE FROM Vuelos WHERE ruta = 'BJX-MEX' AND hora = {hora}"), true).unwrap();
    }
    for malo in ["file:///etc/passwd", "--endpoint-url http://malo.com", "-- nota\nSELECT * FROM Vuelos"] {
        assert!(matches!(bases.consultar(id, malo, true), Err(ErrorBases::Fallo(_))), "{malo}");
    }
}
