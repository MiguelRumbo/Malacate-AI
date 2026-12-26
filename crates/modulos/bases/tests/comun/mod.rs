use bases::ModuloBases;
use contratos::bases::*;
use nucleo::Base;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[allow(dead_code)] // Cada archivo de pruebas usa una parte.
pub struct Mundo {
    pub carpeta: tempfile::TempDir,
    pub prendida: Arc<AtomicBool>,
    pub bases: Arc<ModuloBases>,
}

impl Mundo {
    pub fn nuevo() -> Self {
        let carpeta = tempfile::tempdir().unwrap();
        let datos = carpeta.path().join("datos");
        let base = Base::abrir(&datos.join("malacate.sqlite")).unwrap();
        let prendida = Arc::new(AtomicBool::new(true));
        let suya = prendida.clone();
        let bases = ModuloBases::abrir(base, &datos, Arc::new(move || suya.load(Ordering::SeqCst))).unwrap();
        Self { carpeta, prendida, bases: Arc::new(bases) }
    }

    pub fn guardar(&self, nombre: &str, donde: DondeBase, solo_lectura: bool) -> i64 {
        self.bases.guardar(None, &FichaBase { nombre: nombre.into(), donde, solo_lectura }).unwrap()
    }
}

#[allow(dead_code)]
pub fn archivo(ruta: PathBuf) -> DondeBase {
    DondeBase::Archivo { ruta }
}

pub fn celdas(filas: &Filas) -> Vec<Vec<&str>> {
    filas.filas.iter().map(|f| f.iter().map(|c| c.as_deref().unwrap_or("NULL")).collect()).collect()
}
