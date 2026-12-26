use contratos::credenciales::*;
use credenciales::ModuloCredenciales;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const MAESTRA: &str = "caballo grapa pila";
const CLAVE: &str = "Clave-De-Mentira-93";

fn secreto(texto: &str) -> Secreto {
    Secreto::nuevo(texto.into())
}

fn ficha(sitio: &str, clave: &str) -> PorGuardar {
    PorGuardar {
        id: None,
        sitio: sitio.into(),
        usuario: "yo@ejemplo.com".into(),
        nota: "la de pruebas".into(),
        clave: Some(secreto(clave)),
    }
}

fn abierto() -> (tempfile::TempDir, ModuloCredenciales) {
    let dir = tempfile::tempdir().unwrap();
    let banco = ModuloCredenciales::nuevo(dir.path());
    assert_eq!(banco.estado(), EstadoBanco::SinCrear);
    assert_eq!(banco.lista(), Err(ErrorCredenciales::SinCrear));
    banco.crear(secreto(MAESTRA)).unwrap();
    (dir, banco)
}

fn archivo(dir: &tempfile::TempDir) -> PathBuf {
    dir.path().join("credenciales.banco")
}

#[test]
fn rf_84_se_guarda_se_cierra_y_se_vuelve_a_abrir() {
    let (dir, banco) = abierto();
    let una = banco.guardar(ficha("ejemplo.com", CLAVE)).unwrap();
    assert_eq!(banco.crear(secreto(MAESTRA)), Err(ErrorCredenciales::YaExiste));
    banco.cerrar();
    assert_eq!((banco.estado(), banco.lista()), (EstadoBanco::Cerrado, Err(ErrorCredenciales::BancoCerrado)));

    let banco = ModuloCredenciales::nuevo(dir.path());
    assert_eq!(banco.abrir(secreto("caballo grapa pilA")), Err(ErrorCredenciales::NoAbre));
    assert_eq!(banco.estado(), EstadoBanco::Cerrado);
    banco.abrir(secreto(MAESTRA)).unwrap();
    assert_eq!(banco.lista().unwrap(), std::slice::from_ref(&una));

    let sin_clave = |sitio: &str| PorGuardar { id: Some(una.id.clone()), clave: None, ..ficha(sitio, "") };
    assert_eq!(banco.guardar(sin_clave("otro.com")), Err(ErrorCredenciales::FaltaClave), "no se muda sin escribirla");
    banco.guardar(PorGuardar { usuario: "otra".into(), ..sin_clave("ejemplo.com") }).unwrap();
    banco.elegir(1, "ejemplo.com", &una.id).unwrap();
    assert_eq!(
        banco.tomar(1, "ejemplo.com"),
        Some(Entrada { usuario: "otra".into(), clave: secreto(CLAVE) }),
        "al editar se queda la que tenía"
    );
    banco.borrar(&una.id).unwrap();
    assert_eq!(banco.borrar(&una.id), Err(ErrorCredenciales::NoEsta));
    banco.borrar_todo().unwrap();
    assert_eq!(banco.estado(), EstadoBanco::SinCrear);
}

#[test]
fn rf_84_en_el_archivo_no_se_ve_nada_y_nadie_mas_lo_lee() {
    let (dir, banco) = abierto();
    banco.guardar(ficha("ejemplo.com", CLAVE)).unwrap();
    let uno = fs::read(archivo(&dir)).unwrap();
    let todo = String::from_utf8_lossy(&uno).to_string();
    for visto in [CLAVE, "ejemplo", "yo@", "pruebas", MAESTRA, "sitio"] {
        assert!(!todo.contains(visto), "se ve {visto}");
    }
    let id = banco.lista().unwrap()[0].id.clone();
    banco.guardar(PorGuardar { id: Some(id), ..ficha("ejemplo.com", CLAVE) }).unwrap();
    let dos = fs::read(archivo(&dir)).unwrap();
    assert_eq!(uno[..32], dos[..32], "la sal es la misma");
    assert_ne!(uno[32..56], dos[32..56], "el número al azar nunca se repite");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1, "no quedan copias a medias");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(archivo(&dir)).unwrap().permissions().mode() & 0o777, 0o600);
    }
    assert_eq!(format!("{:?}", ficha("a.com", CLAVE).clave), "Some((secreto))");
}

#[test]
fn rf_84_un_archivo_cambiado_no_abre_ni_se_pisa() {
    let (dir, banco) = abierto();
    banco.guardar(ficha("ejemplo.com", CLAVE)).unwrap();
    let bueno = fs::read(archivo(&dir)).unwrap();
    // Un byte de la marca, de la sal, del número, del cifrado y del final.
    for i in [0, 20, 40, 60, bueno.len() - 1] {
        let mut malo = bueno.clone();
        malo[i] ^= 1;
        fs::write(archivo(&dir), &malo).unwrap();
        assert_eq!(banco.guardar(ficha("otro.com", CLAVE)), Err(ErrorCredenciales::BancoDanado), "byte {i}");
        assert_eq!(fs::read(archivo(&dir)).unwrap(), malo, "no se escribe encima");
    }
    banco.cerrar();
    for corto in [&b""[..], &bueno[..10], &bueno[..56]] {
        fs::write(archivo(&dir), corto).unwrap();
        assert!(banco.abrir(secreto(MAESTRA)).is_err());
    }
    fs::write(archivo(&dir), &bueno).unwrap();
    banco.abrir(secreto(MAESTRA)).unwrap();
}

#[test]
fn rf_84_la_maestra_se_cambia_y_la_vieja_deja_de_abrir() {
    let (_dir, banco) = abierto();
    banco.guardar(ficha("ejemplo.com", CLAVE)).unwrap();
    for debil in ["corta", "aaaaaaaaaaaaaaaa", "abababababababab", ""] {
        assert_eq!(banco.cambiar_maestra(secreto(MAESTRA), secreto(debil)), Err(ErrorCredenciales::MaestraDebil));
    }
    let nueva = "otra frase mucho mejor";
    assert_eq!(banco.cambiar_maestra(secreto("no era esta"), secreto(nueva)), Err(ErrorCredenciales::NoAbre));
    banco.cambiar_maestra(secreto(MAESTRA), secreto(nueva)).unwrap();
    banco.cerrar();
    assert_eq!(banco.abrir(secreto(MAESTRA)), Err(ErrorCredenciales::NoAbre));
    banco.abrir(secreto(nueva)).unwrap();
    assert_eq!(banco.lista().unwrap().len(), 1);
}

#[test]
fn rf_84_se_cierra_solo_sin_uso() {
    let dir = tempfile::tempdir().unwrap();
    // Cifrar tarda, y en un equipo ocupado pasa de medio segundo: el plazo tiene que ser holgado.
    let banco = ModuloCredenciales::con_plazo(dir.path(), Duration::from_secs(2));
    banco.crear(secreto(MAESTRA)).unwrap();
    let id = banco.guardar(ficha("ejemplo.com", CLAVE)).unwrap().id;
    let desde = Instant::now();
    while desde.elapsed() < Duration::from_millis(2_600) {
        banco.lista().expect("usarlo lo mantiene abierto");
        std::thread::sleep(Duration::from_millis(50));
    }
    banco.elegir(1, "ejemplo.com", &id).unwrap();
    std::thread::sleep(Duration::from_millis(2_300));
    assert_eq!(banco.estado(), EstadoBanco::Cerrado);
    assert_eq!(banco.tomar(1, "ejemplo.com"), None);
}

#[test]
fn rf_84_solo_se_entrega_lo_que_la_persona_eligio_una_vez_y_en_su_sitio() {
    let (_dir, banco) = abierto();
    let id = banco.guardar(ficha("ejemplo.com", CLAVE)).unwrap().id;
    assert_eq!(banco.tomar(1, "ejemplo.com"), None, "nadie eligió");
    for otro in ["www.ejemplo.com", "ejemplo.com.malo.com", "ejemplo.co", "ejemplo.com:8080", "EJEMPLO.com"] {
        assert_eq!(banco.elegir(1, otro, &id), Err(ErrorCredenciales::OtroSitio), "{otro}");
    }
    banco.elegir(1, "ejemplo.com", &id).unwrap();
    assert_eq!(banco.tomar(2, "ejemplo.com"), None, "es de otro hilo");
    assert_eq!(banco.tomar(1, "ejemplo.com").unwrap().clave, secreto(CLAVE));
    assert_eq!(banco.tomar(1, "ejemplo.com"), None, "vale una vez");
    banco.elegir(1, "ejemplo.com", &id).unwrap();
    assert_eq!(banco.tomar(1, "malo.com"), None);
    assert_eq!(banco.tomar(1, "ejemplo.com"), None, "un intento en otro sitio la gasta");
    banco.elegir(1, "ejemplo.com", &id).unwrap();
    banco.olvidar_eleccion(1);
    assert_eq!(banco.tomar(1, "ejemplo.com"), None);
}

#[test]
fn rf_84_en_sitios_de_dinero_no_se_usa() {
    let (_dir, banco) = abierto();
    for dinero in ["www.bbva.mx", "nu.com.mx", "paypal.com", "login.coinbase.com", "mibanco.com", "banorte.com"] {
        assert!(banco.es_de_dinero(dinero), "{dinero}");
        assert_eq!(banco.guardar(ficha(dinero, CLAVE)), Err(ErrorCredenciales::SitioDeDinero));
        assert_eq!(banco.elegir(1, dinero, "x"), Err(ErrorCredenciales::SitioDeDinero));
    }
    for normal in ["github.com", "ejemplo.com", "localhost:3000", "127.0.0.1:8080", "menu.com", "numero.mx", "hey.com"]
    {
        assert!(!banco.es_de_dinero(normal), "{normal}");
    }
    for malo in ["", "a b.com", "ejemplo.com/entrar"] {
        assert_eq!(banco.guardar(ficha(malo, CLAVE)), Err(ErrorCredenciales::SitioInvalido));
    }
    assert_eq!(banco.guardar(ficha("a.com", "")), Err(ErrorCredenciales::FaltaClave));
    assert_eq!(banco.guardar(ficha("a.com", &"x".repeat(1001))), Err(ErrorCredenciales::CampoLargo));
}
