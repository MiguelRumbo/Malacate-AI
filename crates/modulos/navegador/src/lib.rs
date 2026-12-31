//! La parte sin ventana de la vista previa (ADR 0021) y de las páginas que maneja una IA (ADR 0031). Las ventanas las
//! tiene el puente.

mod ia;

pub use ia::AVISOS;

use contratos::capacidades::Ofrecida;
use contratos::credenciales::Credenciales;
use contratos::navegador::*;
use contratos::permisos::Accion;
use serde_json::Value;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

/// Donde suelen escuchar Vite, Next, Astro, Angular, Django, Rails y parecidos.
const PUERTOS: [u16; 14] = [3000, 3001, 4000, 4173, 4200, 4321, 5000, 5173, 5174, 8000, 8080, 8081, 8888, 9000];
const ESPERA: Duration = Duration::from_millis(200);
const LARGO: usize = 2000;
const NOMBRE: usize = 200;
const GUION: &str = include_str!("guion.js");
/// Entrega lo señalado una sola vez.
const PREGUNTA: &str = "(() => { const v = window.__malacateVista; if (!v) return ''; \
    const e = v.elegido; v.elegido = null; return JSON.stringify({ senalando: !!v.senalando, elegido: e }); })()";

#[derive(Default)]
pub struct ModuloNavegador(ia::DeIa);

impl Navegador for ModuloNavegador {
    fn servidores(&self) -> Vec<u16> {
        let intentos = PUERTOS.map(|puerto| {
            thread::spawn(move || {
                let lugar = SocketAddr::from((Ipv4Addr::LOCALHOST, puerto));
                TcpStream::connect_timeout(&lugar, ESPERA).is_ok().then_some(puerto)
            })
        });
        intentos.into_iter().filter_map(|i| i.join().ok().flatten()).collect()
    }

    fn direccion(&self, texto: &str) -> Result<String, ErrorNavegador> {
        local(texto)
    }

    fn guion(&self, senalar: bool) -> String {
        GUION.replace("SENALAR", if senalar { "true" } else { "false" })
    }
    fn pregunta(&self) -> &'static str {
        PREGUNTA
    }

    fn entender(&self, contesta: &str) -> (bool, Option<(Senalado, Option<Recuadro>)>) {
        let leer = |t: &str| serde_json::from_str::<Value>(t).ok();
        // Según el sistema, el texto llega tal cual o entre comillas.
        let dato = match leer(contesta) {
            Some(Value::String(dentro)) => leer(&dentro),
            otro => otro,
        };
        let dato = dato.unwrap_or_default();
        let texto = |clave: &str, tope: usize| -> Option<String> {
            Some(dato["elegido"][clave].as_str()?.chars().take(tope).collect())
        };
        let senalado = || {
            let suyo = Senalado {
                pagina: texto("pagina", LARGO)?,
                selector: texto("selector", LARGO)?,
                nombre: texto("nombre", NOMBRE)?,
                html: texto("html", LARGO)?,
            };
            Some((suyo, recuadro(&dato["elegido"]["caja"])))
        };
        (dato["senalando"] == true, senalado())
    }

    fn conectar(&self, ventanas: Arc<dyn Ventanas>) {
        self.0.conectar(ventanas);
    }
    fn con_banco(&self, banco: Arc<dyn Credenciales>) {
        self.0.con_banco(banco);
    }
    fn sitio(&self, texto: &str) -> Option<String> {
        ia::sitio(texto)
    }
    fn empezar(&self, hilo: i64) -> Vec<Ofrecida> {
        self.0.empezar(hilo)
    }
    fn preparar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Accion, String> {
        self.0.preparar(hilo, clave, datos)
    }
    fn usar(&self, hilo: i64, clave: &str, datos: &str, permitida: &Accion) -> Result<String, String> {
        self.0.usar(hilo, clave, datos, permitida)
    }
    fn terminar(&self, hilo: i64) {
        self.0.terminar(hilo);
    }
    fn foto(&self, hilo: i64) -> Result<Vec<u8>, String> {
        self.0.foto(hilo)
    }
    fn deja_ir(&self, hilo: i64, direccion: &str) -> bool {
        self.0.deja_ir(hilo, direccion)
    }
    fn de_ia(&self, hilo: i64) -> Option<PaginaDeIa> {
        self.0.pagina(hilo)
    }
    fn tomar(&self, hilo: i64, tomada: bool) {
        self.0.tomar(hilo, tomada);
    }
    fn cerrar(&self, hilo: i64) {
        self.0.cerrar(hilo);
    }
}

/// Solo la parte que se ve, con un poco de aire alrededor. `None`: no hay nada que fotografiar.
fn recuadro(caja: &Value) -> Option<Recuadro> {
    const AIRE: f64 = 8.0;
    let medida = |n: usize| caja[n].as_f64().filter(|v| v.is_finite() && v.abs() < 100_000.0);
    let (x, y, ancho, alto) = (medida(0)?, medida(1)?, medida(2)?, medida(3)?);
    let (ventana, fondo) = (medida(4)?, medida(5)?);
    let (izquierda, arriba) = ((x - AIRE).max(0.0), (y - AIRE).max(0.0));
    let (derecha, abajo) = ((x + ancho + AIRE).min(ventana), (y + alto + AIRE).min(fondo));
    let se_ve = ventana >= 1.0 && derecha - izquierda >= 1.0 && abajo - arriba >= 1.0;
    se_ve.then_some(Recuadro { x: izquierda, y: arriba, ancho: derecha - izquierda, alto: abajo - arriba, ventana })
}

/// Entiende «3000», «localhost:3000/pagar» o la dirección completa. Solo de este equipo.
fn local(texto: &str) -> Result<String, ErrorNavegador> {
    let texto = texto.trim();
    if !texto.chars().all(|c| c.is_ascii_graphic()) || texto.is_empty() || texto.len() > LARGO {
        return Err(ErrorNavegador::Afuera);
    }
    let (esquema, resto) = match texto.split_once("://") {
        Some((e, r)) if e.eq_ignore_ascii_case("http") => ("http", r),
        Some((e, r)) if e.eq_ignore_ascii_case("https") => ("https", r),
        Some(_) => return Err(ErrorNavegador::Afuera),
        None => ("http", texto),
    };
    let corte = resto.find(['/', '?', '#']).unwrap_or(resto.len());
    let (lugar, ruta) = resto.split_at(corte);
    let lugar = if lugar.parse::<u16>().is_ok() { format!("localhost:{lugar}") } else { lugar.to_ascii_lowercase() };
    let (nombre, puerto) = lugar.rsplit_once(':').filter(|(n, _)| !n.ends_with(':')).unwrap_or((&lugar, ""));
    let suyo = matches!(nombre, "localhost" | "127.0.0.1" | "[::1]") || nombre_local(nombre);
    if !suyo || !(puerto.is_empty() && !lugar.ends_with(':') || puerto.parse::<u16>().is_ok_and(|p| p > 0)) {
        return Err(ErrorNavegador::Afuera);
    }
    // Una barra invertida la leen distinto cada navegador.
    if ruta.contains('\\') {
        return Err(ErrorNavegador::Afuera);
    }
    Ok(format!("{esquema}://{lugar}{}{ruta}", if ruta.starts_with('/') { "" } else { "/" }))
}

/// `tienda.localhost` siempre es este equipo.
fn nombre_local(nombre: &str) -> bool {
    nombre.strip_suffix(".localhost").is_some_and(|n| {
        !n.is_empty() && !n.starts_with('.') && n.chars().all(|c| c.is_ascii_alphanumeric() || "-.".contains(c))
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_46_solo_se_abren_paginas_de_este_equipo() {
        for (escrito, abre) in [
            ("3000", "http://localhost:3000/"),
            (" localhost:5173/pagar?a=1#b ", "http://localhost:5173/pagar?a=1#b"),
            ("HTTP://127.0.0.1:8080", "http://127.0.0.1:8080/"),
            ("https://LOCALHOST", "https://localhost/"),
            ("[::1]:3000/x", "http://[::1]:3000/x"),
            ("tienda.localhost:80?x", "http://tienda.localhost:80/?x"),
        ] {
            assert_eq!(local(escrito).as_deref(), Ok(abre), "{escrito}");
        }
        for escrito in [
            "",
            "ejemplo.test",
            "http://localhost.malo.test/",
            "http://localhost@malo.test/",
            "http://localhost:3000@malo.test/",
            "http://malo.test\\@localhost/",
            "localhost:3000\\@malo.test",
            "localhost:0",
            "localhost:",
            "localhost:99999",
            "file:///etc/passwd",
            "tauri://localhost/",
            "javascript:alert(1)",
            "data:text/html,x",
            "http://[::1/",
            "http://.localhost/",
            "http://192.168.1.1/",
            "localhost\n.malo.test",
        ] {
            assert_eq!(local(escrito), Err(ErrorNavegador::Afuera), "{escrito:?}");
        }
    }

    #[test]
    fn rf_46_lo_que_dice_la_pagina_llega_con_topes() {
        let elegido = serde_json::json!({"pagina": "http://localhost/", "selector": "#pagar", "nombre": "x".repeat(900),
            "html": "é".repeat(9000)});
        let dentro = serde_json::json!({"senalando": false, "elegido": elegido}).to_string();
        for contesta in [dentro.clone(), serde_json::to_string(&dentro).unwrap()] {
            let (senalando, s) = ModuloNavegador::default().entender(&contesta);
            let (s, caja) = s.unwrap();
            assert_eq!(caja, None);
            assert!(!senalando);
            assert_eq!((s.nombre.len(), s.html.chars().count(), s.selector.as_str()), (200, 2000, "#pagar"));
        }
        for basura in ["", "null", "\"\"", "{", r#"{"elegido":{"pagina":3}}"#, r#"{"senalando":"si"}"#] {
            assert_eq!(ModuloNavegador::default().entender(basura), (false, None), "{basura}");
        }
    }

    #[test]
    fn rf_46_solo_se_fotografia_lo_que_se_ve() {
        let caja = |n: [f64; 6]| recuadro(&serde_json::json!(n)).map(|r| (r.x, r.y, r.ancho, r.alto));
        assert_eq!(caja([100.0, 50.0, 200.0, 40.0, 1000.0, 700.0]), Some((92.0, 42.0, 216.0, 56.0)));
        assert_eq!(caja([-50.0, 680.0, 5000.0, 900.0, 1000.0, 700.0]), Some((0.0, 672.0, 1000.0, 28.0)));
        assert_eq!(caja([0.0, 900.0, 10.0, 10.0, 1000.0, 700.0]), None, "está más abajo");
        assert_eq!(caja([0.0, 0.0, 10.0, 10.0, 0.0, 0.0]), None);
        for mala in ["null", "[1,2,3]", r#"["a",0,1,1,9,9]"#, "[1e300,0,1,1,9,9]", r#"{"0":1}"#] {
            assert_eq!(recuadro(&serde_json::from_str(mala).unwrap()), None, "{mala}");
        }
    }

    #[test]
    fn rf_46_encuentra_una_pagina_que_ya_corre() {
        // Puede que otro programa ya lo tenga: para esta prueba da igual quién contesta.
        let _propio = std::net::TcpListener::bind("127.0.0.1:4173");
        assert!(ModuloNavegador::default().servidores().contains(&4173));
    }
}
