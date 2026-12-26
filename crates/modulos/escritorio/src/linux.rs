//! Linux con X11. En Wayland una app no puede mirar ni manejar a otra: ahí se dice y no se intenta.

use crate::foto::Foto;
use crate::manejador::{Boton, EnPantalla, Gesto, Manejador, Marco, R};
use crate::teclas::Tecla;
use contratos::escritorio::ErrorEscritorio;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::sleep;
use std::time::Duration;
use x11rb::connection::Connection;
use x11rb::protocol::res::{self, ClientIdMask, ClientIdSpec};
use x11rb::protocol::shape::{self, SK};
use x11rb::protocol::xkb::{self, ID};
use x11rb::protocol::xproto::*;
use x11rb::protocol::xtest;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

x11rb::atom_manager! {
    Atomos: DeAtomos {
        _NET_CLIENT_LIST_STACKING,
        _NET_ACTIVE_WINDOW,
        _NET_WM_NAME,
        _NET_WM_PID,
        _NET_WM_STATE,
        _NET_WM_STATE_HIDDEN,
        _NET_WM_DESKTOP,
        _NET_CURRENT_DESKTOP,
        UTF8_STRING,
    }
}

/// En todos los escritorios.
const EN_TODOS: u32 = u32::MAX;
/// Lo que tardan los programas en enterarse de que una tecla cambió de letra.
const CAMBIO_DE_TECLAS: Duration = Duration::from_millis(60);
/// Teclas sin uso que se prestan a la vez para letras que el teclado no tiene.
const PRESTADAS: usize = 8;
const VACIA: u32 = 0;

struct Equis {
    con: RustConnection,
    raiz: Window,
    atomos: Atomos,
    xkb: bool,
}

/// Se conecta al usarse y otra vez si la conexión se pierde.
#[derive(Default)]
pub struct EquisOnce {
    guardada: Mutex<Option<Arc<Equis>>>,
    /// `None`: la de la sesión.
    pantalla: Option<String>,
}

struct Teclado {
    primera: u8,
    por_tecla: usize,
    simbolos: Vec<u32>,
    /// Cuál de los idiomas del teclado está puesto.
    grupo: usize,
    mayusculas: bool,
    numeros: bool,
}

impl Teclado {
    fn de(&self, tecla: usize) -> &[u32] {
        &self.simbolos[tecla * self.por_tecla..(tecla + 1) * self.por_tecla]
    }

    /// La tecla que da ese símbolo, y si hay que mantener Shift.
    fn busca(&self, simbolo: u32) -> Option<(u8, bool)> {
        let base = if self.por_tecla >= (self.grupo + 1) * 2 { self.grupo * 2 } else { 0 };
        let teclas = 0..self.simbolos.len() / self.por_tecla;
        [false, true].into_iter().find_map(|shift| {
            let donde = base + usize::from(shift);
            let es = |t: &usize| self.de(*t).get(donde) == Some(&simbolo);
            teclas.clone().find(es).map(|t| (self.primera + t as u8, shift))
        })
    }

    fn libres(&self) -> Vec<u8> {
        let teclas = (0..self.simbolos.len() / self.por_tecla).rev();
        teclas.filter(|t| self.de(*t).iter().all(|s| *s == VACIA)).map(|t| self.primera + t as u8).collect()
    }
}

/// El símbolo de X11 de una letra.
fn de_letra(letra: char) -> u32 {
    match letra {
        '\n' => 0xff0d,
        '\t' => 0xff09,
        ' '..='~' | '\u{a0}'..='\u{ff}' => letra as u32,
        otra => 0x0100_0000 | otra as u32,
    }
}

fn simbolo(tecla: Tecla) -> u32 {
    match tecla {
        Tecla::Letra(l) => de_letra(l),
        Tecla::Numero(n) => 0xffb0 + u32::from(n),
        Tecla::NumPunto => 0xffae,
        Tecla::NumMas => 0xffab,
        Tecla::NumMenos => 0xffad,
        Tecla::NumEnter => 0xff8d,
        Tecla::F(n) => 0xffbd + u32::from(n),
        Tecla::Ctrl => 0xffe3,
        Tecla::Shift => 0xffe1,
        Tecla::Alt => 0xffe9,
        Tecla::Enter => 0xff0d,
        Tecla::Esc => 0xff1b,
        Tecla::Tab => 0xff09,
        Tecla::Espacio => 0x20,
        Tecla::Retroceso => 0xff08,
        Tecla::Supr => 0xffff,
        Tecla::Insert => 0xff63,
        Tecla::Inicio => 0xff50,
        Tecla::Izquierda => 0xff51,
        Tecla::Arriba => 0xff52,
        Tecla::Derecha => 0xff53,
        Tecla::Abajo => 0xff54,
        Tecla::RePag => 0xff55,
        Tecla::AvPag => 0xff56,
        Tecla::Fin => 0xff57,
    }
}

fn de_x(error: impl std::fmt::Display) -> String {
    format!("La pantalla no contestó: {error}")
}

impl Equis {
    fn abrir(pantalla: Option<&str>) -> R<Self> {
        let (con, cual) = x11rb::connect(pantalla).map_err(de_x)?;
        let raiz = con.setup().roots[cual].root;
        let atomos = Atomos::new(&con).map_err(de_x)?.reply().map_err(de_x)?;
        xtest::get_version(&con, 2, 2).map_err(de_x)?.reply().map_err(|_| "Falta la extensión XTEST".to_string())?;
        let xkb = xkb::use_extension(&con, 1, 0).map_err(de_x)?.reply().is_ok_and(|r| r.supported);
        Ok(Self { con, raiz, atomos, xkb })
    }

    fn numeros(&self, ventana: Window, atomo: Atom, tipo: impl Into<Atom>) -> Vec<u32> {
        let pide = self.con.get_property(false, ventana, atomo, tipo, 0, 4096).ok();
        let dice = pide.and_then(|p| p.reply().ok());
        dice.and_then(|r| r.value32().map(Iterator::collect)).unwrap_or_default()
    }

    fn texto(&self, ventana: Window, atomo: Atom, tipo: impl Into<Atom>) -> String {
        let pide = self.con.get_property(false, ventana, atomo, tipo, 0, 1024).ok();
        let dice = pide.and_then(|p| p.reply().ok()).map(|r| r.value).unwrap_or_default();
        String::from_utf8_lossy(&dice).into_owned()
    }

    /// Lo dice el servidor, no la ventana: así una no se hace pasar por otra.
    fn pid(&self, ventana: Window) -> u32 {
        let pide = [ClientIdSpec { client: ventana, mask: ClientIdMask::LOCAL_CLIENT_PID }];
        let dice = res::query_client_ids(&self.con, &pide).ok().and_then(|p| p.reply().ok());
        let suyo = dice.and_then(|r| r.ids.iter().find_map(|i| i.value.first().copied())).filter(|p| *p != 0);
        suyo.or_else(|| self.numeros(ventana, self.atomos._NET_WM_PID, AtomEnum::CARDINAL).first().copied())
            .unwrap_or(0)
    }

    fn marco(&self, ventana: Window) -> Option<Marco> {
        let mide = self.con.get_geometry(ventana).ok()?.reply().ok()?;
        let donde = self.con.translate_coordinates(ventana, self.raiz, 0, 0).ok()?.reply().ok()?;
        let (x, y) = (i32::from(donde.dst_x), i32::from(donde.dst_y));
        Some(Marco { x, y, ancho: mide.width.into(), alto: mide.height.into() })
    }

    /// La que cuelga de la pantalla: el marco que le puso el gestor de ventanas, o ella misma.
    fn de_arriba(&self, mut ventana: Window) -> Option<Window> {
        for _ in 0..16 {
            let padre = self.con.query_tree(ventana).ok()?.reply().ok()?.parent;
            if padre == self.raiz {
                return Some(ventana);
            }
            ventana = padre;
        }
        None
    }

    fn se_ve(&self, ventana: Window) -> Option<bool> {
        let dice = self.con.get_window_attributes(ventana).ok()?.reply().ok()?;
        Some(dice.map_state == MapState::VIEWABLE && dice.class == WindowClass::INPUT_OUTPUT)
    }

    /// Los adornos de algunos escritorios cubren todo y dejan pasar el ratón.
    fn deja_pasar(&self, ventana: Window) -> bool {
        let dice = shape::get_rectangles(&self.con, ventana, SK::INPUT).ok().and_then(|p| p.reply().ok());
        dice.is_some_and(|r| r.rectangles.is_empty())
    }

    fn activa(&self) -> Option<u32> {
        let dice = self.numeros(self.raiz, self.atomos._NET_ACTIVE_WINDOW, AtomEnum::WINDOW);
        dice.first().copied().filter(|v| *v != 0)
    }

    fn pila(&self) -> R<Vec<EnPantalla>> {
        let a = &self.atomos;
        let activa = self.activa();
        let aqui = self.numeros(self.raiz, a._NET_CURRENT_DESKTOP, AtomEnum::CARDINAL).first().copied();
        let clientes = self.numeros(self.raiz, a._NET_CLIENT_LIST_STACKING, AtomEnum::WINDOW);
        let marcos: HashMap<Window, Window> = clientes.iter().filter_map(|c| Some((self.de_arriba(*c)?, *c))).collect();
        let hijas = self.con.query_tree(self.raiz).map_err(de_x)?.reply().map_err(de_x)?.children;
        let mut pila = Vec::new();
        for arriba in hijas.into_iter().rev() {
            // Una que se cierra a la mitad no es un fallo: ya no está.
            if self.se_ve(arriba) != Some(true) {
                continue;
            }
            let Some(caja) = self.marco(arriba) else { continue };
            let cliente = marcos.get(&arriba).copied();
            let id = cliente.unwrap_or(arriba);
            if cliente.is_some() {
                let escritorio = self.numeros(id, a._NET_WM_DESKTOP, AtomEnum::CARDINAL).first().copied();
                let de_otro = escritorio.is_some_and(|e| e != EN_TODOS && aqui.is_some_and(|aqui| aqui != e));
                let estados = self.numeros(id, a._NET_WM_STATE, AtomEnum::ATOM);
                if de_otro || estados.contains(&a._NET_WM_STATE_HIDDEN) || self.se_ve(id) != Some(true) {
                    continue;
                }
            } else if caja.ancho < 2 || caja.alto < 2 || self.deja_pasar(arriba) {
                continue;
            }
            let Some(marco) = self.marco(id) else { continue };
            let clase = self.texto(id, AtomEnum::WM_CLASS.into(), AtomEnum::STRING);
            let app = clase.split('\0').rfind(|p| !p.is_empty()).unwrap_or_default().to_string();
            let titulo = Some(self.texto(id, a._NET_WM_NAME, a.UTF8_STRING)).filter(|t| !t.is_empty());
            let titulo = titulo.unwrap_or_else(|| self.texto(id, AtomEnum::WM_NAME.into(), AtomEnum::ANY));
            let emergente = cliente.is_none();
            pila.push(EnPantalla {
                id,
                pid: self.pid(id),
                app,
                titulo,
                marco,
                caja,
                activa: activa == Some(id),
                emergente,
            });
        }
        Ok(pila)
    }

    fn foto(&self, m: Marco) -> R<Foto> {
        let (x, y) = (i16::try_from(m.x).map_err(de_x)?, i16::try_from(m.y).map_err(de_x)?);
        let (ancho, alto) = (u16::try_from(m.ancho).map_err(de_x)?, u16::try_from(m.alto).map_err(de_x)?);
        let pide = self.con.get_image(ImageFormat::Z_PIXMAP, self.raiz, x, y, ancho, alto, !0).map_err(de_x)?;
        let dice = pide.reply().map_err(de_x)?;
        let puntos = m.ancho as usize * m.alto as usize;
        let menor = self.con.setup().image_byte_order == ImageOrder::LSB_FIRST;
        if !(24..=32).contains(&dice.depth) || dice.data.len() != puntos * 4 || !menor {
            return Err("Esta pantalla usa colores que Malacate no sabe leer.".into());
        }
        let rgb = dice.data.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0]]).collect();
        Ok(Foto { ancho: m.ancho, alto: m.alto, rgb })
    }

    fn teclado(&self) -> R<Teclado> {
        let (primera, ultima) = (self.con.setup().min_keycode, self.con.setup().max_keycode);
        let pide = self.con.get_keyboard_mapping(primera, ultima - primera + 1).map_err(de_x)?;
        let dice = pide.reply().map_err(de_x)?;
        let candados = self.con.query_pointer(self.raiz).map_err(de_x)?.reply().map_err(de_x)?.mask;
        let estado = self.xkb.then(|| xkb::get_state(&self.con, ID::USE_CORE_KBD.into()).ok()?.reply().ok()).flatten();
        Ok(Teclado {
            primera,
            por_tecla: usize::from(dice.keysyms_per_keycode).max(1),
            simbolos: dice.keysyms,
            grupo: estado.map_or(0, |e| usize::from(u8::from(e.group))),
            mayusculas: candados.contains(KeyButMask::LOCK),
            numeros: candados.contains(KeyButMask::MOD2),
        })
    }

    fn falso(&self, tipo: u8, detalle: u8, x: i32, y: i32) -> R<()> {
        let (x, y) = (i16::try_from(x).map_err(de_x)?, i16::try_from(y).map_err(de_x)?);
        xtest::fake_input(&self.con, tipo, detalle, x11rb::CURRENT_TIME, self.raiz, x, y, 0).map_err(de_x)?;
        self.con.flush().map_err(de_x)
    }

    fn tecla(&self, codigo: u8, apretar: bool) -> R<()> {
        self.falso(if apretar { KEY_PRESS_EVENT } else { KEY_RELEASE_EVENT }, codigo, 0, 0)
    }

    fn poner(&self, tecla: u8, por_tecla: usize, simbolo: u32) -> R<()> {
        let suyos = vec![simbolo; por_tecla];
        self.con.change_keyboard_mapping(1, tecla, por_tecla as u8, &suyos).map_err(de_x)?;
        Ok(())
    }

    /// Las letras que el teclado no tiene se ponen un momento en teclas sin uso.
    fn texto_escrito(&self, texto: &str) -> R<()> {
        let teclado = self.teclado()?;
        let shift = teclado.busca(simbolo(Tecla::Shift)).ok_or("El teclado no tiene Shift")?.0;
        let faltan = |c: &char| teclado.busca(de_letra(*c)).is_none();
        let letras: Vec<char> = texto.chars().collect();
        let mut desde = 0;
        while desde < letras.len() {
            // Hasta donde alcancen las teclas sin uso.
            let (mut nuevas, mut hasta) = (Vec::<char>::new(), desde);
            while hasta < letras.len() {
                let c = letras[hasta];
                if faltan(&c) && !nuevas.contains(&c) {
                    if nuevas.len() == PRESTADAS {
                        break;
                    }
                    nuevas.push(c);
                }
                hasta += 1;
            }
            let libres = teclado.libres();
            if nuevas.len() > libres.len() {
                return Err(format!("El teclado no puede escribir «{}».", nuevas[0]));
            }
            let suyas: HashMap<char, u8> = nuevas.into_iter().zip(libres).collect();
            let escrito = self.con_prestadas(&suyas, teclado.por_tecla, || {
                for c in &letras[desde..hasta] {
                    let (codigo, mut arriba) = match suyas.get(c) {
                        Some(codigo) => (*codigo, false),
                        None => teclado.busca(de_letra(*c)).ok_or("Falta una tecla")?,
                    };
                    if teclado.mayusculas && c.is_alphabetic() && !suyas.contains_key(c) {
                        arriba = !arriba;
                    }
                    if arriba {
                        self.tecla(shift, true)?;
                    }
                    let bien = self.tecla(codigo, true).and_then(|()| self.tecla(codigo, false));
                    if arriba {
                        self.tecla(shift, false)?;
                    }
                    bien?;
                    sleep(Duration::from_millis(2));
                }
                Ok(())
            });
            escrito?;
            desde = hasta;
        }
        Ok(())
    }

    fn con_prestadas(&self, suyas: &HashMap<char, u8>, por_tecla: usize, que: impl FnOnce() -> R<()>) -> R<()> {
        if suyas.is_empty() {
            return que();
        }
        let puestas = suyas.iter().try_for_each(|(c, tecla)| self.poner(*tecla, por_tecla, de_letra(*c)));
        let hecho = puestas.and_then(|()| self.con.sync().map_err(de_x)).and_then(|()| {
            sleep(CAMBIO_DE_TECLAS);
            que()
        });
        // El programa lee la letra al atender la tecla: si se quita antes, no la ve.
        sleep(CAMBIO_DE_TECLAS);
        for tecla in suyas.values().collect::<HashSet<_>>() {
            self.poner(*tecla, por_tecla, VACIA)?;
        }
        self.con.sync().map_err(de_x)?;
        hecho
    }

    fn gesto(&self, gesto: &Gesto) -> R<()> {
        match gesto {
            Gesto::Mover(x, y) => self.falso(MOTION_NOTIFY_EVENT, 0, *x, *y)?,
            Gesto::Boton(boton, apretar) => {
                let cual = match boton {
                    Boton::Izquierdo => 1,
                    Boton::Medio => 2,
                    Boton::Derecho => 3,
                };
                self.falso(if *apretar { BUTTON_PRESS_EVENT } else { BUTTON_RELEASE_EVENT }, cual, 0, 0)?;
            }
            Gesto::Rueda { abajo, derecha } => {
                // En X11 cada paso de la rueda es pulsar un botón.
                for (cuanto, menos, mas) in [(*abajo, 4, 5), (*derecha, 6, 7)] {
                    let boton = if cuanto > 0 { mas } else { menos };
                    for _ in 0..cuanto.abs() {
                        self.falso(BUTTON_PRESS_EVENT, boton, 0, 0)?;
                        self.falso(BUTTON_RELEASE_EVENT, boton, 0, 0)?;
                    }
                }
            }
            Gesto::Tecla(tecla, apretar) => {
                let teclado = self.teclado()?;
                let pedido = match tecla {
                    Tecla::Letra(l) => Tecla::Letra(l.to_lowercase().next().unwrap_or(*l)),
                    otra => *otra,
                };
                let de_numeros = matches!(tecla, Tecla::Numero(_) | Tecla::NumPunto);
                let suya = teclado.busca(simbolo(pedido)).filter(|(_, shift)| !shift || !de_numeros || teclado.numeros);
                let falta = || format!("Este teclado no tiene la tecla {tecla:?}, o Bloq Num está apagado.");
                let (codigo, shift) = suya.ok_or_else(falta)?;
                // El signo de arriba de una tecla, como «:». Los números de Bloq Num no llevan Shift.
                let shift = shift && !de_numeros;
                let de_shift = teclado.busca(simbolo(Tecla::Shift)).filter(|_| shift);
                if let Some((s, _)) = de_shift.filter(|_| *apretar) {
                    self.tecla(s, true)?;
                }
                self.tecla(codigo, *apretar)?;
                if let Some((s, _)) = de_shift.filter(|_| !*apretar) {
                    self.tecla(s, false)?;
                }
            }
            Gesto::Texto(texto) => self.texto_escrito(texto)?,
        }
        self.con.sync().map_err(de_x)
    }
}

impl EquisOnce {
    pub fn en(pantalla: &str) -> Self {
        Self { pantalla: Some(pantalla.into()), ..Self::default() }
    }

    fn con<T>(&self, que: impl Fn(&Equis) -> R<T>) -> R<T> {
        let suya = {
            let mut guardada = self.guardada.lock().unwrap_or_else(PoisonError::into_inner);
            match &*guardada {
                Some(equis) => equis.clone(),
                None => guardada.insert(Arc::new(Equis::abrir(self.pantalla.as_deref())?)).clone(),
            }
        };
        let hecho = que(&suya);
        // Si la conexión murió, la próxima vez se abre otra.
        if hecho.is_err() && suya.con.get_input_focus().ok().is_none_or(|p| p.reply().is_err()) {
            *self.guardada.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
        hecho
    }
}

impl Manejador for EquisOnce {
    fn impedimento(&self) -> Option<ErrorEscritorio> {
        let hay = |variable: &str| std::env::var_os(variable).is_some_and(|v| !v.is_empty());
        let de_wayland = std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t == "wayland") || hay("WAYLAND_DISPLAY");
        if self.pantalla.is_none() && de_wayland {
            return Some(ErrorEscritorio::Wayland);
        }
        let gestor =
            self.con(|e| Ok(!e.numeros(e.raiz, e.atomos._NET_CLIENT_LIST_STACKING, AtomEnum::WINDOW).is_empty()));
        match gestor {
            Ok(true) => None,
            Ok(false) => Some(ErrorEscritorio::NoSePuede),
            Err(por) => Some(ErrorEscritorio::Fallo(por)),
        }
    }
    fn pila(&self) -> R<Vec<EnPantalla>> {
        self.con(Equis::pila)
    }
    fn activa(&self) -> R<Option<u32>> {
        self.con(|e| Ok(e.activa()))
    }
    fn traer(&self, ventana: &EnPantalla) -> R<()> {
        self.con(|e| {
            // 2: lo pide quien maneja las ventanas, y el gestor hace caso.
            let datos = [2, x11rb::CURRENT_TIME, 0, 0, 0];
            let aviso = ClientMessageEvent::new(32, ventana.id, e.atomos._NET_ACTIVE_WINDOW, datos);
            let quien = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
            e.con.send_event(false, e.raiz, quien, aviso).map_err(de_x)?;
            e.con.sync().map_err(de_x)
        })
    }
    fn pantalla(&self) -> R<Marco> {
        self.con(|e| e.marco(e.raiz).ok_or("La pantalla no contestó.".into()))
    }
    fn foto(&self, marco: Marco) -> R<Foto> {
        self.con(|e| e.foto(marco))
    }
    fn raton(&self) -> R<(i32, i32)> {
        self.con(|e| {
            let dice = e.con.query_pointer(e.raiz).map_err(de_x)?.reply().map_err(de_x)?;
            Ok((dice.root_x.into(), dice.root_y.into()))
        })
    }
    fn gesto(&self, gesto: &Gesto) -> R<()> {
        self.con(|e| e.gesto(gesto))
    }
}
