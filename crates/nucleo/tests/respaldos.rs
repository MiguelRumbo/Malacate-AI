use contratos::respaldos::ClaseRespaldo;
use nucleo::rusqlite::Connection;
use nucleo::{Base, ErrorBase, Respaldos};
use std::fs;
use std::path::Path;

fn sin_limpiar(_: &Connection) -> nucleo::rusqlite::Result<()> {
    Ok(())
}

fn con_datos(datos: &Path) -> (Base, Respaldos) {
    let respaldos = Respaldos::de(datos, sin_limpiar);
    let base = Base::abrir(&respaldos.base()).unwrap();
    base.migrar("m", &["CREATE TABLE cosas (nombre TEXT)"]).unwrap();
    (base, respaldos)
}

fn poner(base: &Base, nombre: &str) {
    base.con(|c| c.execute("INSERT INTO cosas VALUES (?1)", [nombre])).unwrap();
}

fn nombres(base: &Base) -> Vec<String> {
    base.con(|c| c.prepare("SELECT nombre FROM cosas ORDER BY rowid")?.query_map([], |f| f.get(0))?.collect()).unwrap()
}

#[test]
fn rf_83_se_vuelve_a_un_respaldo_y_lo_de_ahora_se_guarda() {
    let dir = tempfile::tempdir().unwrap();
    let (base, respaldos) = con_datos(dir.path());
    poner(&base, "ayer");
    let uno = respaldos.hacer(ClaseRespaldo::Pedido).unwrap();
    poner(&base, "hoy");
    respaldos.pedir_volver(&uno.nombre).unwrap();
    assert_eq!(nombres(&base), ["ayer", "hoy"], "no cambia nada hasta volver a abrir");
    // Como si la app se hubiera cortado: el `-wal` se queda con lo último.
    std::mem::forget(base);

    respaldos.volver_si_se_pidio().unwrap();
    let base = Base::abrir(&respaldos.base()).unwrap();
    assert_eq!(nombres(&base), ["ayer"]);
    drop(base);
    let otro = respaldos.listar().into_iter().find(|r| r.clase == ClaseRespaldo::Volver).unwrap();
    respaldos.volver_si_se_pidio().unwrap();
    respaldos.pedir_volver(&otro.nombre).unwrap();
    respaldos.volver_si_se_pidio().unwrap();
    assert_eq!(nombres(&Base::abrir(&respaldos.base()).unwrap()), ["ayer", "hoy"], "de regreso no se perdió nada");
}

#[test]
fn rf_83_una_base_danada_se_aparta_y_se_vuelve_al_respaldo() {
    let dir = tempfile::tempdir().unwrap();
    let (base, respaldos) = con_datos(dir.path());
    poner(&base, "ayer");
    let uno = respaldos.hacer(ClaseRespaldo::Diario).unwrap();
    drop(base);
    fs::write(respaldos.base(), "esto no es una base").unwrap();
    assert!(Base::abrir(&respaldos.base()).is_err());
    respaldos.pedir_volver(&uno.nombre).unwrap();
    respaldos.volver_si_se_pidio().unwrap();
    assert_eq!(nombres(&Base::abrir(&respaldos.base()).unwrap()), ["ayer"]);
    let aparte = fs::read_dir(dir.path().join("respaldos")).unwrap().flatten();
    let aparte = aparte.map(|e| e.path()).find(|p| p.is_dir()).unwrap();
    assert_eq!(fs::read_to_string(aparte.join("malacate.sqlite")).unwrap(), "esto no es una base");
}

#[test]
fn rf_83_uno_al_dia_y_solo_los_ultimos_siete() {
    let dir = tempfile::tempdir().unwrap();
    let (base, respaldos) = con_datos(dir.path());
    respaldos.diario().unwrap();
    respaldos.diario().unwrap();
    assert_eq!(respaldos.listar().len(), 1, "el del día ya estaba");
    let carpeta = dir.path().join("respaldos");
    for n in 1..=9 {
        fs::write(carpeta.join(format!("{n}-diario.sqlite")), "").unwrap();
    }
    fs::write(carpeta.join("mio.sqlite"), "").unwrap();
    fs::write(carpeta.join("99999999999999-diario.sqlite"), "").unwrap();
    respaldos.diario().unwrap();
    let diarios = respaldos.listar();
    assert_eq!(diarios.len(), 7);
    assert!(diarios.iter().filter(|r| r.tamano > 0).count() == 2, "uno con fecha del futuro no cuenta como el de hoy");
    assert!(carpeta.join("mio.sqlite").exists(), "lo que no hizo Malacate no se toca");
    drop(base);
}

#[test]
fn rf_83_antes_de_actualizar_se_guarda_uno_y_si_no_se_puede_no_se_cambia_nada() {
    let dir = tempfile::tempdir().unwrap();
    let (base, respaldos) = con_datos(dir.path());
    poner(&base, "ayer");
    drop(base);
    let pasos = ["CREATE TABLE cosas (nombre TEXT)", "ALTER TABLE cosas ADD COLUMN nota TEXT"];

    let base = Base::abrir(&respaldos.base()).unwrap();
    base.antes_de_cambiar(|_| Err(ErrorBase::Archivo("disco lleno".into())));
    assert!(base.migrar("m", &pasos).is_err());
    assert!(base.con(|c| c.execute("UPDATE cosas SET nota = ''", [])).is_err(), "sigue como estaba");
    drop(base);

    let base = Base::abrir(&respaldos.base()).unwrap();
    let suyos = respaldos.clone();
    base.antes_de_cambiar(move |c| suyos.copiar(c, ClaseRespaldo::Actualizar).map(drop));
    base.migrar("otro", &["CREATE TABLE otras (n)"]).unwrap();
    assert!(respaldos.listar().is_empty(), "un módulo nuevo no cambia lo que había");
    base.migrar("m", &pasos).unwrap();
    let antes = respaldos.ruta(&respaldos.listar()[0].nombre).unwrap();
    let columnas = "SELECT count(*) FROM pragma_table_info('cosas')";
    assert_eq!(Connection::open(antes).unwrap().query_row(columnas, [], |f| f.get::<_, i64>(0)).unwrap(), 1);
}

#[test]
fn rf_83_solo_se_vuelve_a_uno_de_la_lista() {
    let dir = tempfile::tempdir().unwrap();
    let (_base, respaldos) = con_datos(dir.path());
    for ajeno in ["../malacate.sqlite", "/etc/passwd", "1-diario.sqlite", "", "a-medias"] {
        assert!(respaldos.pedir_volver(ajeno).is_err() && respaldos.borrar(ajeno).is_err());
    }
    assert!(respaldos.base().exists());
    // El pedido se escribió, pero el respaldo se borró antes de abrir: se sigue con lo de ahora.
    fs::write(dir.path().join("volver-a"), "1-diario.sqlite").unwrap();
    respaldos.volver_si_se_pidio().unwrap();
    assert!(respaldos.base().exists() && !dir.path().join("volver-a").exists());
}

#[cfg(unix)]
#[test]
fn rf_83_nadie_mas_puede_leer_un_respaldo() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let (_base, respaldos) = con_datos(dir.path());
    let uno = respaldos.hacer(ClaseRespaldo::Diario).unwrap();
    let ruta = respaldos.ruta(&uno.nombre).unwrap();
    assert_eq!(fs::metadata(&ruta).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(fs::metadata(ruta.parent().unwrap()).unwrap().permissions().mode() & 0o777, 0o700);
}
