use contratos::capacidades::Ofrecida;
use contratos::extensiones::*;
use contratos::permisos::{Accion, PasoExtension};
use extensiones::ModuloExtensiones;
use nucleo::Base;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Doble {
    lugar: Mutex<String>,
    usos: AtomicUsize,
    apagados: AtomicUsize,
}

impl Suplemento for Doble {
    fn ofrece(&self) -> Vec<Ofrecida> {
        let suya = Ofrecida {
            clave: "extension_docker_ver".into(),
            conector: "Docker".into(),
            herramienta: "ver".into(),
            detalle: String::new(),
            entrada: "{}".into(),
        };
        vec![suya]
    }
    fn preparar(&self, _: &str, datos: &str) -> Result<Accion, String> {
        let donde = self.lugar.lock().unwrap().clone();
        Ok(Accion::Extension { paso: PasoExtension::Cambiar, donde, que: datos.into() })
    }
    fn usar(&self, _: &str, _: &str) -> Result<String, String> {
        self.usos.fetch_add(1, Ordering::SeqCst);
        Ok("hecho".into())
    }
    fn apagar(&self) {
        self.apagados.fetch_add(1, Ordering::SeqCst);
    }
}

fn abrir(carpeta: &tempfile::TempDir) -> (ModuloExtensiones, Arc<Doble>) {
    let base = Base::abrir(&carpeta.path().join("malacate.sqlite")).unwrap();
    let modulo = ModuloExtensiones::abrir(base).unwrap();
    let doble = Arc::new(Doble::default());
    modulo.conectar(vec![(Extension::Docker, doble.clone())]);
    (modulo, doble)
}

#[test]
fn rf_92_vienen_apagadas_y_se_recuerda_cual_se_prendio() {
    let carpeta = tempfile::tempdir().unwrap();
    let (modulo, _) = abrir(&carpeta);
    assert!(modulo.lista().unwrap().iter().all(|e| !e.encendida));
    assert_eq!(modulo.lista().unwrap().len(), Extension::TODAS.len());
    let interruptor = modulo.interruptor(Extension::Docker);
    assert!(!interruptor());
    modulo.poner(Extension::Docker, true).unwrap();
    assert!(interruptor() && !modulo.interruptor(Extension::Bases)());
    drop(modulo);
    let (modulo, _) = abrir(&carpeta);
    let prendidas: Vec<_> = modulo.lista().unwrap().into_iter().filter(|e| e.encendida).map(|e| e.cual).collect();
    assert_eq!(prendidas, [Extension::Docker]);
}

#[test]
fn rf_92_apagada_no_ofrece_nada_ni_a_medio_turno() {
    let carpeta = tempfile::tempdir().unwrap();
    let (modulo, doble) = abrir(&carpeta);
    assert!(modulo.ofrecidas().is_empty());
    modulo.poner(Extension::Docker, true).unwrap();
    assert_eq!(modulo.ofrecidas().len(), 1);
    let accion = modulo.preparar("extension_docker_ver", "x").unwrap();
    modulo.poner(Extension::Docker, false).unwrap();
    assert!(modulo.ofrecidas().is_empty() && modulo.preparar("extension_docker_ver", "x").is_err());
    assert!(modulo.usar("extension_docker_ver", "x", &accion).is_err());
    assert_eq!((doble.usos.load(Ordering::SeqCst), doble.apagados.load(Ordering::SeqCst)), (0, 1));
}

#[test]
fn rf_92_si_cambio_mientras_la_persona_decidia_no_hace_nada() {
    let carpeta = tempfile::tempdir().unwrap();
    let (modulo, doble) = abrir(&carpeta);
    modulo.poner(Extension::Docker, true).unwrap();
    let accion = modulo.preparar("extension_docker_ver", "x").unwrap();
    *doble.lugar.lock().unwrap() = "otro".into();
    assert!(modulo.usar("extension_docker_ver", "x", &accion).unwrap_err().contains("cambió"));
    assert_eq!(doble.usos.load(Ordering::SeqCst), 0);
    let accion = modulo.preparar("extension_docker_ver", "x").unwrap();
    assert_eq!(modulo.usar("extension_docker_ver", "x", &accion), Ok("hecho".into()));
}
