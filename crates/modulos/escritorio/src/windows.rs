//! Windows. `xcap` mira la pantalla y `enigo` mueve el ratón y el teclado.

use crate::foto::Foto;
use crate::manejador::{Boton, EnPantalla, Gesto, Manejador, Marco, R};
use crate::teclas::Tecla;
use contratos::escritorio::ErrorEscritorio;
use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError};
use xcap::{Monitor, Window};

const SIN_VENTANA: u32 = 0x0800_0000;

#[derive(Default)]
pub struct DeWindows {
    manos: Mutex<Option<Enigo>>,
    /// Preguntar el nombre de un programa tarda.
    apps: Mutex<HashMap<u32, String>>,
}

fn de(error: impl std::fmt::Display) -> String {
    format!("Windows no lo permitió: {error}")
}

/// Una ventana entera, aunque otra la tape. El número es su manija.
pub fn fotografiar(id: u32) -> Option<Vec<u8>> {
    let suya = Window::all().ok()?.into_iter().find(|v| v.id().is_ok_and(|n| n == id))?;
    let imagen = suya.capture_image().ok()?;
    let rgb = imagen.as_raw().as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
    Foto { ancho: imagen.width(), alto: imagen.height(), rgb }.para_ver(LADO)
}

/// Una ventana de 1100 por 760 cabe entera.
const LADO: f64 = 1_600.0;

fn marco_de(m: &Monitor) -> R<Marco> {
    Ok(Marco {
        x: m.x().map_err(de)?,
        y: m.y().map_err(de)?,
        ancho: m.width().map_err(de)?,
        alto: m.height().map_err(de)?,
    })
}

fn tecla(tecla: Tecla) -> Key {
    match tecla {
        Tecla::Letra(l) => Key::Unicode(l.to_lowercase().next().unwrap_or(l)),
        Tecla::Numero(n) => [
            Key::Numpad0,
            Key::Numpad1,
            Key::Numpad2,
            Key::Numpad3,
            Key::Numpad4,
            Key::Numpad5,
            Key::Numpad6,
            Key::Numpad7,
            Key::Numpad8,
            Key::Numpad9,
        ][usize::from(n % 10)],
        Tecla::NumPunto => Key::Decimal,
        Tecla::NumMas => Key::Add,
        Tecla::NumMenos => Key::Subtract,
        Tecla::NumEnter | Tecla::Enter => Key::Return,
        Tecla::F(n) => [
            Key::F1,
            Key::F2,
            Key::F3,
            Key::F4,
            Key::F5,
            Key::F6,
            Key::F7,
            Key::F8,
            Key::F9,
            Key::F10,
            Key::F11,
            Key::F12,
        ][usize::from(n.clamp(1, 12) - 1)],
        Tecla::Ctrl => Key::Control,
        Tecla::Shift => Key::Shift,
        Tecla::Alt => Key::Alt,
        Tecla::Esc => Key::Escape,
        Tecla::Tab => Key::Tab,
        Tecla::Espacio => Key::Space,
        Tecla::Retroceso => Key::Backspace,
        Tecla::Supr => Key::Delete,
        Tecla::Insert => Key::Insert,
        Tecla::Inicio => Key::Home,
        Tecla::Fin => Key::End,
        Tecla::RePag => Key::PageUp,
        Tecla::AvPag => Key::PageDown,
        Tecla::Arriba => Key::UpArrow,
        Tecla::Abajo => Key::DownArrow,
        Tecla::Izquierda => Key::LeftArrow,
        Tecla::Derecha => Key::RightArrow,
    }
}

impl DeWindows {
    fn manos<T>(&self, que: impl FnOnce(&mut Enigo) -> enigo::InputResult<T>) -> R<T> {
        let mut manos = self.manos.lock().unwrap_or_else(PoisonError::into_inner);
        if manos.is_none() {
            *manos = Some(Enigo::new(&Settings::default()).map_err(de)?);
        }
        que(manos.as_mut().ok_or("Sin ratón")?).map_err(de)
    }

    fn app(&self, ventana: &Window, pid: u32) -> String {
        let mut apps = self.apps.lock().unwrap_or_else(PoisonError::into_inner);
        apps.entry(pid).or_insert_with(|| ventana.app_name().unwrap_or_default()).clone()
    }

    /// `None`: se cerró a la mitad.
    fn una(&self, v: &Window) -> Option<EnPantalla> {
        if v.is_minimized().ok()? {
            return None;
        }
        let marco = Marco { x: v.x().ok()?, y: v.y().ok()?, ancho: v.width().ok()?, alto: v.height().ok()? };
        let (id, pid) = (v.id().ok()?, v.pid().ok()?);
        let titulo = v.title().unwrap_or_default();
        let emergente = titulo.is_empty();
        let activa = v.is_focused().unwrap_or(false);
        Some(EnPantalla { id, pid, app: self.app(v, pid), titulo, marco, caja: marco, activa, emergente })
    }
}

impl Manejador for DeWindows {
    fn impedimento(&self) -> Option<ErrorEscritorio> {
        Monitor::all().err().map(|e| ErrorEscritorio::Fallo(de(e)))
    }

    fn pila(&self) -> R<Vec<EnPantalla>> {
        Ok(Window::all().map_err(de)?.iter().filter_map(|v| self.una(v)).collect())
    }

    fn activa(&self) -> R<Option<u32>> {
        let todas = Window::all().map_err(de)?;
        Ok(todas.iter().find(|v| v.is_focused().unwrap_or(false)).and_then(|v| v.id().ok()))
    }

    /// Windows solo deja pasar una ventana adelante a quien ya está ahí. Lo pide un programa del sistema, que sirve
    /// mientras Malacate sea la de adelante; si no, la IA le pide a la persona que la traiga.
    fn traer(&self, ventana: &EnPantalla) -> R<()> {
        let pide = format!("(New-Object -ComObject WScript.Shell).AppActivate({})", ventana.pid);
        let mut orden = Command::new("powershell.exe");
        orden.args(["-NoProfile", "-NonInteractive", "-Command", &pide]).creation_flags(SIN_VENTANA);
        orden.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        orden.status().map(|_| ()).map_err(de)
    }

    fn pantalla(&self) -> R<Marco> {
        let marcos = Monitor::all().map_err(de)?.iter().map(marco_de).collect::<R<Vec<_>>>()?;
        let junto = |a: Marco, b: Marco| {
            let (x, y) = (a.x.min(b.x), a.y.min(b.y));
            let derecha = (a.x + a.ancho as i32).max(b.x + b.ancho as i32);
            let abajo = (a.y + a.alto as i32).max(b.y + b.alto as i32);
            Marco { x, y, ancho: (derecha - x) as u32, alto: (abajo - y) as u32 }
        };
        marcos.into_iter().reduce(junto).ok_or("No hay ninguna pantalla".into())
    }

    fn foto(&self, marco: Marco) -> R<Foto> {
        let mut entera = Foto::lisa(marco.ancho, marco.alto, [0; 3]);
        for monitor in Monitor::all().map_err(de)? {
            let suyo = marco_de(&monitor)?;
            let Some(m) = suyo.cruce(&marco) else { continue };
            let (x, y) = ((m.x - suyo.x) as u32, (m.y - suyo.y) as u32);
            let imagen = monitor.capture_region(x, y, m.ancho, m.alto).map_err(de)?;
            if imagen.dimensions() != (m.ancho, m.alto) {
                return Err("La captura no mide lo que debía.".into());
            }
            let rgb = imagen.as_raw().as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
            let parte = Foto { ancho: m.ancho, alto: m.alto, rgb };
            entera.pegar(&parte, (m.x - marco.x) as u32, (m.y - marco.y) as u32);
        }
        Ok(entera)
    }

    fn raton(&self) -> R<(i32, i32)> {
        self.manos(|e| e.location())
    }

    fn gesto(&self, gesto: &Gesto) -> R<()> {
        let como = |apretar: bool| if apretar { Direction::Press } else { Direction::Release };
        self.manos(|e| match gesto {
            Gesto::Mover(x, y) => e.move_mouse(*x, *y, Coordinate::Abs),
            Gesto::Boton(boton, apretar) => {
                let cual = match boton {
                    Boton::Izquierdo => Button::Left,
                    Boton::Medio => Button::Middle,
                    Boton::Derecho => Button::Right,
                };
                e.button(cual, como(*apretar))
            }
            Gesto::Rueda { abajo, derecha } => {
                if *abajo != 0 {
                    e.scroll(*abajo, Axis::Vertical)?;
                }
                if *derecha != 0 {
                    e.scroll(*derecha, Axis::Horizontal)?;
                }
                Ok(())
            }
            Gesto::Tecla(t, apretar) => e.key(tecla(*t), como(*apretar)),
            Gesto::Texto(texto) => {
                // Un salto de línea se pulsa: como letra, muchos programas no lo toman.
                for (n, linea) in texto.split('\n').enumerate() {
                    if n > 0 {
                        e.key(Key::Return, Direction::Click)?;
                    }
                    if !linea.is_empty() {
                        e.text(linea)?;
                    }
                }
                Ok(())
            }
        })
    }
}
