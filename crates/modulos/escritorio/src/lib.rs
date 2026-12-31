//! Una IA usa la ventana de otra app que la persona le prestó. Aquí se decide qué se puede; quien mueve el ratón y el
//! teclado es un `Manejador` por sistema. Ver el ADR 0039.

mod foto;
mod ia;
#[cfg(target_os = "linux")]
mod linux;
mod manejador;
mod teclas;
#[cfg(windows)]
mod windows;

pub use foto::Foto;
pub use manejador::{Boton, EnPantalla, Gesto, Manejador, Marco};
pub use teclas::Tecla;
#[cfg(windows)]
pub use windows::fotografiar;

use contratos::capacidades::Ofrecida;
use contratos::delegacion::Dicho;
use contratos::escritorio::*;
use contratos::motores::Ia;
use contratos::permisos::Accion;

pub struct ModuloEscritorio(ia::DeIa);

impl ModuloEscritorio {
    /// Con el manejador de este sistema.
    pub fn nuevo() -> Self {
        #[cfg(target_os = "linux")]
        return Self::con(Box::new(linux::EquisOnce::default()));
        #[cfg(windows)]
        return Self::con(Box::new(windows::DeWindows::default()));
        #[cfg(not(any(target_os = "linux", windows)))]
        Self::con(Box::new(manejador::Ninguno))
    }

    /// Con esa pantalla de X11, como `:99`, sin mirar cómo es la sesión.
    #[cfg(target_os = "linux")]
    pub fn en_pantalla(nombre: &str) -> Self {
        Self::con(Box::new(linux::EquisOnce::en(nombre)))
    }

    pub fn con(manejador: Box<dyn Manejador>) -> Self {
        Self(ia::DeIa::nueva(manejador))
    }
}

impl Escritorio for ModuloEscritorio {
    fn ventanas(&self) -> Result<Vec<VentanaAbierta>, ErrorEscritorio> {
        self.0.ventanas()
    }
    fn prestar(&self, hilo: i64, ventana: u32) -> Result<(), ErrorEscritorio> {
        self.0.prestar(hilo, ventana)
    }
    fn quitar(&self, hilo: i64) {
        self.0.quitar(hilo);
    }
    fn empezar(&self, hilo: i64, ia: Ia) -> Vec<Ofrecida> {
        self.0.empezar(hilo, ia)
    }
    fn preparar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Accion, String> {
        self.0.preparar(hilo, clave, datos)
    }
    fn usar(&self, hilo: i64, clave: &str, datos: &str, permitida: &Accion) -> Result<Dicho, String> {
        self.0.usar(hilo, clave, datos, permitida)
    }
    fn terminar(&self, hilo: i64) {
        self.0.terminar(hilo);
    }
    fn de_ia(&self, hilo: i64) -> Option<EscritorioDeIa> {
        self.0.estado(hilo)
    }
    fn recorte(&self, hilo: i64) -> Option<Vec<u8>> {
        self.0.recorte(hilo)
    }
    fn tomar(&self, hilo: i64, tomada: bool) {
        self.0.tomar(hilo, tomada);
    }
}
