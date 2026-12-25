//! Lo que cambia de un sistema a otro: mirar la pantalla y mover el ratón y el teclado. No decide nada.

use crate::{Foto, Tecla};
use contratos::escritorio::ErrorEscritorio;

pub type R<T> = Result<T, String>;

/// Un rectángulo de la pantalla, en puntos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Marco {
    pub x: i32,
    pub y: i32,
    pub ancho: u32,
    pub alto: u32,
}

impl Marco {
    pub fn tiene(&self, x: i32, y: i32) -> bool {
        let (dx, dy) = (i64::from(x) - i64::from(self.x), i64::from(y) - i64::from(self.y));
        (0..i64::from(self.ancho)).contains(&dx) && (0..i64::from(self.alto)).contains(&dy)
    }

    /// `None`: no se tocan.
    pub fn cruce(&self, otro: &Marco) -> Option<Marco> {
        let fin = |desde: i32, largo: u32| i64::from(desde) + i64::from(largo);
        let (x, y) = (self.x.max(otro.x), self.y.max(otro.y));
        let ancho = fin(self.x, self.ancho).min(fin(otro.x, otro.ancho)) - i64::from(x);
        let alto = fin(self.y, self.alto).min(fin(otro.y, otro.alto)) - i64::from(y);
        let (ancho, alto) = (u32::try_from(ancho).ok()?, u32::try_from(alto).ok()?);
        (ancho > 0 && alto > 0).then_some(Marco { x, y, ancho, alto })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnPantalla {
    pub id: u32,
    /// El programa de quien es.
    pub pid: u32,
    pub app: String,
    pub titulo: String,
    /// Lo de dentro: sin la barra del título, donde el sistema permite saberlo.
    pub marco: Marco,
    /// Todo lo que tapa.
    pub caja: Marco,
    /// Recibe el teclado.
    pub activa: bool,
    /// Un menú, una lista o un aviso: no es una ventana que se elija.
    pub emergente: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Boton {
    Izquierdo,
    Medio,
    Derecho,
}

/// Lo mínimo que se le pide al sistema. `true` es apretar y `false` soltar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gesto {
    Mover(i32, i32),
    Boton(Boton, bool),
    /// Pasos de la rueda: hacia abajo y hacia la derecha son positivos.
    Rueda {
        abajo: i32,
        derecha: i32,
    },
    Tecla(Tecla, bool),
    Texto(String),
}

pub trait Manejador: Send + Sync {
    /// Por qué este equipo no se puede manejar ahora.
    fn impedimento(&self) -> Option<ErrorEscritorio>;
    /// Lo que se ve ahora, de adelante hacia atrás. Sin lo minimizado ni lo de otro escritorio.
    fn pila(&self) -> R<Vec<EnPantalla>>;
    /// La que recibe el teclado. Se pregunta seguido: debe ser rápido.
    fn activa(&self) -> R<Option<u32>>;
    /// Pide ponerla adelante. Puede tardar o no lograrlo: se comprueba después.
    fn traer(&self, ventana: &EnPantalla) -> R<()>;
    /// La pantalla entera, con todos los monitores.
    fn pantalla(&self) -> R<Marco>;
    /// Lo que se ve en esa parte de la pantalla.
    fn foto(&self, marco: Marco) -> R<Foto>;
    fn raton(&self) -> R<(i32, i32)>;
    fn gesto(&self, gesto: &Gesto) -> R<()>;
}

#[cfg(not(any(target_os = "linux", windows)))]
pub struct Ninguno;

#[cfg(not(any(target_os = "linux", windows)))]
impl Manejador for Ninguno {
    fn impedimento(&self) -> Option<ErrorEscritorio> {
        Some(ErrorEscritorio::NoSePuede)
    }
    fn pila(&self) -> R<Vec<EnPantalla>> {
        Err(String::new())
    }
    fn activa(&self) -> R<Option<u32>> {
        Err(String::new())
    }
    fn traer(&self, _: &EnPantalla) -> R<()> {
        Err(String::new())
    }
    fn pantalla(&self) -> R<Marco> {
        Err(String::new())
    }
    fn foto(&self, _: Marco) -> R<Foto> {
        Err(String::new())
    }
    fn raton(&self) -> R<(i32, i32)> {
        Err(String::new())
    }
    fn gesto(&self, _: &Gesto) -> R<()> {
        Err(String::new())
    }
}
