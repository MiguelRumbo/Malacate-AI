//! Con Docker de verdad y contenedores que la propia prueba crea y quita.
//! `cargo test -p docker -- --ignored`

use contratos::docker::*;
use contratos::extensiones::{AccesoIa, Suplemento};
use contratos::permisos::{Accion, PasoExtension};
use docker::ModuloDocker;
use nucleo::Base;
use serde_json::json;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const IMAGEN: &str = "alpine:3.22";

/// Se quita al acabar, aunque la prueba falle.
struct Prueba(String);

impl Prueba {
    fn nueva(nombre: &str, mas: &[&str], orden: &str) -> Self {
        let nombre = format!("malacate-prueba-{nombre}-{}", std::process::id());
        let mut docker = Command::new("docker");
        docker.args(["run", "-d", "--name", &nombre]).args(mas).args([IMAGEN, "sh", "-c", orden]);
        assert!(docker.output().unwrap().status.success());
        Self(nombre)
    }
}

impl Drop for Prueba {
    fn drop(&mut self) {
        let _ = Command::new("docker").args(["rm", "--force", &self.0]).output();
    }
}

fn abrir(carpeta: &tempfile::TempDir) -> (ModuloDocker, Arc<AtomicBool>) {
    let base = Base::abrir(&carpeta.path().join("malacate.sqlite")).unwrap();
    let prendida = Arc::new(AtomicBool::new(true));
    let suya = prendida.clone();
    (ModuloDocker::abrir(base, Arc::new(move || suya.load(Ordering::SeqCst))).unwrap(), prendida)
}

fn de(modulo: &ModuloDocker, nombre: &str) -> Option<Contenedor> {
    modulo.contenedores().unwrap().into_iter().find(|c| c.nombre == nombre)
}

#[test]
fn rf_93_apagada_ni_siquiera_busca_docker() {
    let carpeta = tempfile::tempdir().unwrap();
    let (modulo, prendida) = abrir(&carpeta);
    prendida.store(false, Ordering::SeqCst);
    assert_eq!(modulo.estado(), Err(ErrorDocker::Apagada));
    assert_eq!(modulo.contenedores(), Err(ErrorDocker::Apagada));
    assert_eq!(modulo.mover(&"a".repeat(64), OrdenDocker::Quitar), Err(ErrorDocker::Apagada));
    assert_eq!(modulo.correr(&"a".repeat(64), "ls"), Err(ErrorDocker::Apagada));
}

#[test]
#[ignore = "necesita Docker"]
fn rf_93_se_administra_un_contenedor_de_principio_a_fin() {
    let carpeta = tempfile::tempdir().unwrap();
    let (modulo, _) = abrir(&carpeta);
    assert!(matches!(modulo.estado().unwrap(), EstadoDocker::Listo { remoto: None, .. }));
    let etiqueta = "com.docker.compose.project=tienda";
    // Docker lleva cada salida por su lado: sin la espera, a veces llegan al revés.
    let orden = "echo hola; sleep 0.2; echo falla >&2; trap 'exit 0' TERM; while true; do sleep 0.2; done";
    let prueba = Prueba::nueva("vida", &["--label", etiqueta, "-p", "127.0.0.1::80"], orden);
    let suyo = de(&modulo, &prueba.0).unwrap();
    assert_eq!((suyo.marcha, suyo.imagen.as_str(), suyo.grupo.as_deref()), (Marcha::Corriendo, IMAGEN, Some("tienda")));
    assert!(suyo.puertos.contains("->80/tcp") && suyo.detalle.starts_with("Up"), "{suyo:?}");

    std::thread::sleep(std::time::Duration::from_millis(500));
    assert_eq!(modulo.registros(&suyo.id, 100).unwrap(), "hola\nfalla\n");
    let salida = modulo.correr(&suyo.id, "echo $((2 + 3)); sleep 0.2; echo mal >&2; exit 4").unwrap();
    assert_eq!(salida, SalidaDocker { codigo: 4, texto: "5\nmal\n".into() });
    assert!(modulo.medidas().unwrap().iter().any(|m| m.id == suyo.id && m.cpu.ends_with('%')));

    let marcha = |orden| {
        modulo.mover(&suyo.id, orden).unwrap();
        de(&modulo, &prueba.0).map(|c| c.marcha)
    };
    assert_eq!(marcha(OrdenDocker::Pausar), Some(Marcha::Pausado));
    assert_eq!(marcha(OrdenDocker::Seguir), Some(Marcha::Corriendo));
    assert_eq!(marcha(OrdenDocker::Reiniciar), Some(Marcha::Corriendo));
    assert_eq!(modulo.mover(&suyo.id, OrdenDocker::Quitar), Err(ErrorDocker::EnMarcha));
    assert_eq!(marcha(OrdenDocker::Detener), Some(Marcha::Detenido));
    assert!(matches!(modulo.correr(&suyo.id, "ls"), Err(ErrorDocker::Fallo(que)) if que.contains("not running")));
    assert!(modulo.quitar_imagen(IMAGEN).is_err());
    assert_eq!(marcha(OrdenDocker::Encender), Some(Marcha::Corriendo));
    assert_eq!(marcha(OrdenDocker::Detener), Some(Marcha::Detenido));
    assert_eq!(marcha(OrdenDocker::Quitar), None);
    assert_eq!(modulo.registros(&suyo.id, 1), Err(ErrorDocker::NoExiste));
    assert!(modulo.imagenes().unwrap().iter().any(|i| i.nombre.as_deref() == Some(IMAGEN)));
}

#[test]
#[ignore = "necesita Docker"]
fn rf_93_la_ia_solo_toca_el_que_se_le_presto() {
    let carpeta = tempfile::tempdir().unwrap();
    let (modulo, _) = abrir(&carpeta);
    let prueba = Prueba::nueva("ia", &[], "echo 'token=ghp_aB3dE5fG7hI9jK1lM3nO5pQ7rS9tU1vW3xY5'; exec sleep 300");
    let ajeno = Prueba::nueva("ajeno", &[], "exec sleep 300");
    let id = de(&modulo, &prueba.0).unwrap().id;
    let datos = json!({"contenedor": prueba.0, "comando": "touch /x"}).to_string();
    assert!(modulo.ofrece().is_empty());
    assert!(modulo.preparar("extension_docker_registros", &datos).is_err());

    modulo.prestar(&id, AccesoIa::Leer).unwrap();
    assert_eq!(modulo.ofrece().len(), 4);
    let lista = modulo.usar("extension_docker_ver", "{}").unwrap();
    assert!(lista.contains(&prueba.0) && !lista.contains(&ajeno.0), "{lista}");
    std::thread::sleep(std::time::Duration::from_millis(500));
    let registros = modulo.usar("extension_docker_registros", &datos).unwrap();
    assert!(registros.contains("[secreto tapado]") && !registros.contains("ghp_"), "{registros}");
    assert!(modulo.preparar("extension_docker_ejecutar", &datos).unwrap_err().contains("no cambiarlo"));

    modulo.prestar(&id, AccesoIa::Cambiar).unwrap();
    let accion = modulo.preparar("extension_docker_ejecutar", &datos).unwrap();
    let donde = format!("Docker: {}", prueba.0);
    assert_eq!(accion, Accion::Extension { paso: PasoExtension::Cambiar, donde, que: "touch /x".into() });
    assert_ne!(modulo.correr(&id, "test -e /x").unwrap().codigo, 0, "preparar no hace nada");
    modulo.usar("extension_docker_ejecutar", &datos).unwrap();
    assert_eq!(modulo.correr(&id, "test -e /x").unwrap().codigo, 0);
    let ajenos = json!({"contenedor": ajeno.0, "comando": "ls"}).to_string();
    assert!(modulo.preparar("extension_docker_ejecutar", &ajenos).unwrap_err().contains("No tienes"));
    modulo.prestar(&id, AccesoIa::Nada).unwrap();
    assert!(modulo.ofrece().is_empty());
}
