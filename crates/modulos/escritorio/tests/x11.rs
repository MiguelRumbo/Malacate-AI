//! El ratón y el teclado de verdad, en una pantalla sin monitor (Xvfb), contra una app que cuenta lo que recibe.
#![cfg(target_os = "linux")]

use contratos::escritorio::Escritorio;
use contratos::motores::Ia;
use escritorio::ModuloEscritorio;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

const LADO: (u16, u16) = (400, 300);

struct Proceso(Child);

impl Drop for Proceso {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn lineas(proceso: &mut Child) -> Receiver<String> {
    let (enviar, recibe) = mpsc::channel();
    let salida = BufReader::new(proceso.stdout.take().unwrap());
    thread::spawn(move || salida.lines().map_while(Result::ok).try_for_each(|l| enviar.send(l)));
    recibe
}

/// Hace también de gestor de ventanas: Xvfb no trae uno.
#[test]
#[ignore = "la abre la otra prueba"]
fn falsa_app() {
    let (con, _) = x11rb::connect(None).unwrap();
    let pantalla = &con.setup().roots[0];
    let raiz = pantalla.root;
    let quien = ChangeWindowAttributesAux::new().event_mask(EventMask::SUBSTRUCTURE_REDIRECT);
    con.change_window_attributes(raiz, &quien).unwrap().check().unwrap();
    let atomo = |nombre: &str| con.intern_atom(false, nombre.as_bytes()).unwrap().reply().unwrap().atom;
    let (lista, activa) = (atomo("_NET_CLIENT_LIST_STACKING"), atomo("_NET_ACTIVE_WINDOW"));
    let (nombre, utf8) = (atomo("_NET_WM_NAME"), atomo("UTF8_STRING"));
    let oye = EventMask::KEY_PRESS | EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE | EventMask::POINTER_MOTION;
    let ventana = |x: i16, titulo: &str, color: u32| {
        let id = con.generate_id().unwrap();
        let como = CreateWindowAux::new().background_pixel(color).event_mask(oye);
        con.create_window(24, id, raiz, x, 60, LADO.0, LADO.1, 0, WindowClass::INPUT_OUTPUT, 0, &como).unwrap();
        con.change_property8(PropMode::REPLACE, id, AtomEnum::WM_CLASS, AtomEnum::STRING, b"falsa\0Falsa\0").unwrap();
        con.change_property8(PropMode::REPLACE, id, nombre, utf8, titulo.as_bytes()).unwrap();
        con.map_window(id).unwrap();
        id
    };
    let (una, otra) = (ventana(50, "Una ñ", 0x0033_6699), ventana(200, "Otra", 0x0099_3333));
    let adelante = |id: u32| {
        con.configure_window(id, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE)).unwrap();
        con.set_input_focus(InputFocus::PARENT, id, x11rb::CURRENT_TIME).unwrap();
        let atras = if id == una { otra } else { una };
        con.change_property32(PropMode::REPLACE, raiz, lista, AtomEnum::WINDOW, &[atras, id]).unwrap();
        con.change_property32(PropMode::REPLACE, raiz, activa, AtomEnum::WINDOW, &[id]).unwrap();
        con.sync().unwrap();
    };
    adelante(otra);
    println!("lista");
    let mut movio = 0;
    loop {
        match con.wait_for_event().unwrap() {
            Event::ClientMessage(m) if m.type_ == activa => adelante(m.window),
            Event::MotionNotify(_) => movio += 1,
            Event::ButtonPress(e) => {
                println!("aprieta {} en {},{} {}", e.detail, e.event_x, e.event_y, e.event == una);
                movio = 0;
            }
            Event::ButtonRelease(e) => {
                println!("suelta {} en {},{} movio {}", e.detail, e.event_x, e.event_y, movio > 5)
            }
            Event::KeyPress(e) => {
                let simbolos = con.get_keyboard_mapping(e.detail, 1).unwrap().reply().unwrap().keysyms;
                let cual = usize::from(e.state.contains(KeyButMask::SHIFT));
                println!("tecla {:x} ctrl {}", simbolos[cual], e.state.contains(KeyButMask::CONTROL));
            }
            _ => {}
        }
    }
}

fn hace(m: &ModuloEscritorio, cual: &str, datos: Value) -> Result<String, String> {
    let (clave, datos) = (format!("escritorio_{cual}"), datos.to_string());
    let accion = m.preparar(1, &clave, &datos)?;
    m.usar(1, &clave, &datos, &accion).map(|d| {
        assert_eq!(d.imagenes.len(), 1);
        d.texto
    })
}

#[test]
fn rf_72_en_una_pantalla_de_verdad() {
    let abre = |orden: &mut Command| orden.stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let opciones = ["-displayfd", "1", "-screen", "0", "800x600x24", "-nolisten", "tcp"];
    let Ok(mut xvfb) = abre(Command::new("Xvfb").args(opciones)) else {
        assert!(std::env::var_os("CI").is_none(), "falta Xvfb");
        return eprintln!("Sin Xvfb no se prueba el ratón de verdad.");
    };
    let dicho = lineas(&mut xvfb);
    let _xvfb = Proceso(xvfb);
    let espera = Duration::from_secs(20);
    let pantalla = format!(":{}", dicho.recv_timeout(espera).unwrap().trim());
    let yo = std::env::current_exe().unwrap();
    let mut app = Command::new(yo);
    app.args(["--ignored", "--exact", "falsa_app", "--nocapture"]).env("DISPLAY", &pantalla);
    let mut app = abre(&mut app).unwrap();
    let recibe = lineas(&mut app);
    let _app = Proceso(app);
    while !recibe.recv_timeout(espera).unwrap().ends_with("lista") {}
    let llego = |cuantas: usize| -> Vec<String> {
        (0..cuantas).map(|n| recibe.recv_timeout(espera).unwrap_or_else(|_| panic!("faltó la {n}"))).collect()
    };

    let m = ModuloEscritorio::en_pantalla(&pantalla);
    assert_eq!(m.empezar(1, Ia::Claude).len(), 7);
    let ventanas = m.ventanas().unwrap();
    let nombres: Vec<&str> = ventanas.iter().map(|v| v.titulo.as_str()).collect();
    assert_eq!((nombres, ventanas[1].app.as_str()), (vec!["Otra", "Una ñ"], "Falsa"));
    m.prestar(1, ventanas[1].id).unwrap();

    // Estaba detrás: la trae.
    let dice = hace(&m, "pedir", json!({"para": "probar"})).unwrap();
    assert!(dice.contains("Captura 1, de «Falsa: Una ñ»: 400 de ancho por 300 de alto"), "{dice}");
    assert!(!dice.contains("gris"), "{dice}");
    hace(&m, "pulsar", json!({"captura": 1, "x": 210, "y": 40, "boton": "derecho", "que": "x"})).unwrap();
    assert_eq!(llego(2), ["aprieta 3 en 210,40 true", "suelta 3 en 210,40 movio false"]);
    hace(&m, "arrastrar", json!({"captura": 2, "x": 10, "y": 20, "hasta_x": 300, "hasta_y": 200, "que": "x"})).unwrap();
    assert_eq!(llego(2), ["aprieta 1 en 10,20 true", "suelta 1 en 300,200 movio true"]);
    hace(&m, "mover", json!({"captura": 3, "x": 30, "y": 30, "rueda": 2, "que": "x"})).unwrap();
    assert!(llego(4).iter().all(|l| l.contains(" 5 en 30,30")));

    hace(&m, "teclas", json!({"captura": 4, "teclas": ["ctrl+s", "Enter", "arriba"], "que": "x"})).unwrap();
    assert_eq!(
        llego(4),
        ["tecla ffe3 ctrl false", "tecla 73 ctrl true", "tecla ff0d ctrl false", "tecla ff52 ctrl false"]
    );
    // Ninguna está en este teclado, salvo las dos primeras; la mayúscula lleva su Shift.
    hace(&m, "escribir", json!({"captura": 5, "texto": "aBñ€✓😀", "que": "x"})).unwrap();
    let teclas: Vec<String> = llego(7).iter().map(|l| l.split(' ').nth(1).unwrap().to_string()).collect();
    assert_eq!(teclas, ["61", "ffe1", "42", "f1", "10020ac", "1002713", "101f600"]);

    // La otra ya estaba abierta y no se prestó: adelante, se le quita el lugar antes de tocar nada.
    let otra = ModuloEscritorio::en_pantalla(&pantalla);
    otra.empezar(1, Ia::Claude);
    otra.prestar(1, ventanas[0].id).unwrap();
    hace(&otra, "pedir", json!({"para": "ponerse adelante"})).unwrap();
    hace(&m, "pulsar", json!({"captura": 6, "x": 350, "y": 250, "que": "x"})).unwrap();
    assert_eq!(llego(2)[0], "aprieta 1 en 350,250 true");
}
