//! Lo que puede hacer una IA en la ventana que le prestaron, paso a paso. Ver el ADR 0039.

use crate::foto::Foto;
use crate::manejador::{Boton, EnPantalla, Gesto, Manejador, Marco, R};
use crate::teclas::{Tecla, combinacion, delicada};
use contratos::capacidades::Ofrecida;
use contratos::delegacion::{Dicho, ESPERA_MAXIMA};
use contratos::escritorio::{ErrorEscritorio, EscritorioDeIa, VentanaAbierta};
use contratos::motores::Ia;
use contratos::permisos::{Accion, PasoEscritorio};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::sleep;
use std::time::{Duration, Instant};

const CONECTOR: &str = "Escritorio de Malacate";
const PREFIJO: &str = "escritorio_";
/// Una captura más vieja ya no dice cómo está la ventana.
const CADUCA: Duration = Duration::from_secs(120);
/// Que la ventana llegue adelante.
const LLEGAR: Duration = Duration::from_millis(2500);
/// Lo que tarda un programa en empezar a cambiar: antes, una foto quieta es la de siempre.
const REACCION: Duration = Duration::from_millis(400);
/// Cuánto se espera, como mucho, a que deje de moverse.
const CALMA: Duration = Duration::from_millis(1500);
/// La persona soltó el ratón, y cuánto se le espera.
const QUIETO: Duration = Duration::from_millis(500);
/// Quien lo mueve todo este rato lo está usando: se le deja el control.
const LO_USA: Duration = Duration::from_secs(1);
const PACIENCIA: Duration = Duration::from_secs(60);
const MUESTRA: Duration = Duration::from_millis(12);
/// Lado de lo que se compara donde se va a pulsar, y cuánto puede haber cambiado.
const ZONA: u32 = 48;
const CAMBIO: f64 = 0.35;
const CAMBIO_ENTERA: f64 = 0.5;
const TEXTO: usize = 5_000;
/// Letras seguidas entre una revisión y otra.
const TROZO: usize = 40;
const TECLAS: usize = 30;
const QUE: usize = 300;
const RUEDA: i64 = 20;

const MALACATE: &str = "malacate";
/// No se prestan: una terminal hace cualquier cosa sin pasar por los permisos, y las otras guardan llaves o cambian el
/// equipo.
const NO_SE_PRESTAN: [&str; 50] = [
    MALACATE,
    "terminal",
    "konsole",
    "xterm",
    "alacritty",
    "kitty",
    "wezterm",
    "ghostty",
    "tilix",
    "terminator",
    "powershell",
    "cmd.exe",
    "command prompt",
    "símbolo del sistema",
    "conhost",
    "console window host",
    "putty",
    "1password",
    "bitwarden",
    "keepass",
    "proton pass",
    "protonpass",
    "seahorse",
    "dashlane",
    "lastpass",
    "nordpass",
    "enpass",
    "authenticator",
    "kwallet",
    "control-center",
    "systemsettings",
    "control panel",
    "panel de control",
    "configuración",
    "ajustes",
    "settings",
    "regedit",
    "registry editor",
    "editor del registro",
    "task manager",
    "administrador de tareas",
    "system-monitor",
    "gparted",
    "gnome-disks",
    "polkit",
    "windows security",
    "seguridad de windows",
    "credential",
    "remote desktop",
    "escritorio remoto",
];
const NAVEGADORES: [&str; 12] = [
    "firefox",
    "chrome",
    "chromium",
    "edge",
    "brave",
    "opera",
    "vivaldi",
    "safari",
    "librewolf",
    "zen browser",
    "tor browser",
    "epiphany",
];
/// Cómo empieza una palabra que suena a algo que no se deshace. Sin acentos.
const DELICADO: [&str; 24] = [
    "borra",
    "elimin",
    "delet",
    "remov",
    "descart",
    "discard",
    "vaci",
    "enviar",
    "envia",
    "envio",
    "send",
    "compra",
    "buy",
    "pagar",
    "pago",
    "pay",
    "checkout",
    "public",
    "publish",
    "sobrescri",
    "overwrit",
    "desinstal",
    "uninstal",
    "transfer",
];
const DE_LA_PERSONA: [&str; 12] =
    ["contrasen", "password", "passcode", "pin", "nip", "cvv", "cvc", "otp", "token", "2fa", "tarjeta", "secret"];

const SIN_VENTANA: &str = "No tienes ninguna ventana. Pide una con «pedir».";
const SE_CERRO: &str = "Esa ventana se cerró. Si la necesitas, pide otra con «pedir».";
const LA_TOMO: &str = "La persona movió el ratón y tiene el control. No se terminó el paso. Vuelve a mirar con «ver»: \
                       esperará a que te lo devuelva.";
const SE_ACABO: &str = "El turno se detuvo. No se terminó el paso.";

struct Prestada {
    id: u32,
    pid: u32,
    app: String,
    titulo: String,
    /// Las otras que el mismo programa ya tenía abiertas: esas no se prestaron. Las que abra después, como un diálogo,
    /// sí cuentan.
    ajenas: HashSet<u32>,
}

impl Prestada {
    fn es_suya(&self, v: &EnPantalla) -> bool {
        v.pid == self.pid && !self.ajenas.contains(&v.id)
    }

    fn nombre(&self) -> String {
        format!("{}: {}", self.app, self.titulo)
    }
}

/// Lo último que vio la IA. Sirve para un solo paso.
struct Visto {
    numero: u64,
    cuando: Instant,
    ventana: u32,
    marco: Marco,
    /// La parte de la pantalla que se fotografió, y su foto sin achicar.
    region: Marco,
    foto: Foto,
    escala: f64,
}

impl Visto {
    /// De un punto de la imagen a uno de la pantalla.
    fn en_pantalla(&self, (x, y): (f64, f64)) -> R<(i32, i32)> {
        let lleva = |n: f64, desde: i32| desde + (n / self.escala).floor() as i32;
        let punto = (lleva(x, self.region.x), lleva(y, self.region.y));
        if x < 0.0 || y < 0.0 || !self.region.tiene(punto.0, punto.1) {
            return Err(format!("El punto {x}, {y} queda fuera de la captura."));
        }
        Ok(punto)
    }

    fn cerca(&self, (x, y): (i32, i32), ancho: u32, alto: u32) -> Marco {
        let marco = Marco { x: x - ancho as i32 / 2, y: y - alto as i32 / 2, ancho, alto };
        marco.cruce(&self.region).unwrap_or(self.region)
    }

    fn parte(&self, marco: Marco) -> Foto {
        self.foto.parte(Marco { x: marco.x - self.region.x, y: marco.y - self.region.y, ..marco })
    }
}

#[derive(Default)]
struct Mesa {
    /// Hay un turno que la puede usar.
    activa: bool,
    /// En este turno ya usó el escritorio: los otros hilos esperan.
    usando: bool,
    tomada: bool,
    ia: Option<Ia>,
    prestada: Option<Prestada>,
    visto: Option<Visto>,
    capturas: u64,
    /// Dónde quedó el ratón tras el último paso. Si ya no está ahí, lo movió la persona.
    puntero: Option<(i32, i32)>,
    ultimo: Option<String>,
    recorte: Option<Vec<u8>>,
    /// Cuántos recortes ha habido: así la pantalla sabe que hay otro.
    recortes: i64,
}

pub struct DeIa {
    manejador: Box<dyn Manejador>,
    mesas: Mutex<HashMap<i64, Mesa>>,
    cambio: Condvar,
    /// Un paso a la vez en todo el equipo.
    manos: Mutex<()>,
}

enum Paso {
    Pulsar { en: (f64, f64), boton: Boton, veces: u64, con: Vec<Tecla> },
    Arrastrar { desde: (f64, f64), hasta: (f64, f64), boton: Boton, con: Vec<Tecla> },
    Mover { en: (f64, f64) },
    Rueda { en: (f64, f64), abajo: i32, derecha: i32, con: Vec<Tecla> },
    Teclas { cuales: Vec<Vec<Tecla>>, en: Option<(f64, f64)> },
    Escribir { texto: String },
}

impl Paso {
    fn principal(&self) -> Option<(f64, f64)> {
        match self {
            Paso::Pulsar { en, .. } | Paso::Mover { en } | Paso::Rueda { en, .. } => Some(*en),
            Paso::Arrastrar { desde, .. } => Some(*desde),
            Paso::Teclas { en, .. } => *en,
            Paso::Escribir { .. } => None,
        }
    }

    fn de_teclado(&self) -> bool {
        matches!(self, Paso::Teclas { .. } | Paso::Escribir { .. })
    }
}

fn una_linea(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// En minúsculas y sin acentos, por palabras.
fn palabras(texto: &str) -> Vec<String> {
    let llana = |c: char| match c {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' | 'ü' => 'u',
        'ñ' => 'n',
        c => c,
    };
    let texto: String = texto.to_lowercase().chars().map(llana).collect();
    texto.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).map(String::from).collect()
}

fn suena_a(texto: &str, lista: &[&str]) -> bool {
    palabras(texto)
        .iter()
        .any(|p| lista.iter().any(|inicio| if inicio.len() < 4 { p == inicio } else { p.starts_with(inicio) }))
}

fn se_presta(v: &EnPantalla) -> bool {
    let (app, titulo) = (v.app.to_lowercase(), v.titulo.to_lowercase());
    !v.emergente
        && v.pid != std::process::id()
        && !v.titulo.trim().is_empty()
        && v.marco.ancho >= 80
        && v.marco.alto >= 60
        // El título lo escribe cada app: por él solo se descarta si es el nombre entero.
        && !NO_SE_PRESTAN.iter().any(|n| app.contains(n) || titulo == *n)
}

fn numero(datos: &Value, clave: &str) -> R<f64> {
    let n = datos[clave].as_f64().filter(|n| n.is_finite() && n.abs() < 100_000.0);
    n.ok_or_else(|| format!("Falta «{clave}»: un punto de la captura."))
}

fn punto(datos: &Value, x: &str, y: &str) -> R<(f64, f64)> {
    Ok((numero(datos, x)?, numero(datos, y)?))
}

fn entero(datos: &Value, clave: &str, tope: i64) -> i32 {
    datos[clave].as_i64().unwrap_or(0).clamp(-tope, tope) as i32
}

/// `None`: no es de las que hacen algo.
fn leer_paso(cual: &str, datos: &Value) -> R<Option<Paso>> {
    let boton = match datos["boton"].as_str().unwrap_or("izquierdo") {
        "izquierdo" => Boton::Izquierdo,
        "medio" => Boton::Medio,
        "derecho" => Boton::Derecho,
        _ => return Err("«boton» es izquierdo, medio o derecho.".into()),
    };
    let con = || -> R<Vec<Tecla>> {
        let Some(texto) = datos["con"].as_str().filter(|t| !t.trim().is_empty()) else { return Ok(Vec::new()) };
        // Se lee como una combinación que acaba en una letra cualquiera.
        let mut teclas = combinacion(&format!("{texto}+a")).map_err(|_| "«con» es ctrl, shift o alt.".to_string())?;
        teclas.pop();
        Ok(teclas)
    };
    Ok(Some(match cual {
        "pulsar" => {
            let veces = datos["veces"].as_u64().unwrap_or(1).clamp(1, 3);
            Paso::Pulsar { en: punto(datos, "x", "y")?, boton, veces, con: con()? }
        }
        "arrastrar" => {
            let (desde, hasta) = (punto(datos, "x", "y")?, punto(datos, "hasta_x", "hasta_y")?);
            Paso::Arrastrar { desde, hasta, boton, con: con()? }
        }
        "mover" => {
            let (abajo, derecha) = (entero(datos, "rueda", RUEDA), entero(datos, "rueda_derecha", RUEDA));
            let en = punto(datos, "x", "y")?;
            if (abajo, derecha) == (0, 0) {
                Paso::Mover { en }
            } else {
                Paso::Rueda { en, abajo, derecha, con: con()? }
            }
        }
        "teclas" => {
            let lista = datos["teclas"].as_array().filter(|l| (1..=TECLAS).contains(&l.len()));
            let lista = lista.ok_or(format!("Falta «teclas»: de 1 a {TECLAS}, en orden."))?;
            let cuales = lista.iter().map(|t| combinacion(t.as_str().unwrap_or_default())).collect::<R<_>>()?;
            let en = if datos["x"].is_null() { None } else { Some(punto(datos, "x", "y")?) };
            Paso::Teclas { cuales, en }
        }
        "escribir" => {
            let texto = datos["texto"].as_str().filter(|t| !t.is_empty() && t.chars().count() <= TEXTO);
            let texto = texto.ok_or(format!("Falta «texto», de hasta {TEXTO} letras."))?;
            if texto.chars().any(|c| c.is_control() && !['\n', '\t'].contains(&c)) {
                return Err("«texto» lleva algo que no se escribe con el teclado.".into());
            }
            Paso::Escribir { texto: texto.into() }
        }
        _ => return Ok(None),
    }))
}

/// Lo que se manda de verdad, aparte de lo que la IA dice que hace.
fn hechos(paso: &Paso, datos: &Value) -> String {
    let con = datos["con"].as_str().filter(|c| !c.trim().is_empty()).map(|c| format!(" con {}", una_linea(c)));
    let con = con.unwrap_or_default();
    let boton = |b: &Boton| match b {
        Boton::Izquierdo => "",
        Boton::Medio => " con el botón de en medio",
        Boton::Derecho => " con el botón derecho",
    };
    match paso {
        Paso::Pulsar { en: (x, y), boton: b, veces, .. } => {
            let veces = if *veces > 1 { format!(" {veces} veces") } else { String::new() };
            format!("Pulsa{veces} en {x}, {y}{}{con}", boton(b))
        }
        Paso::Arrastrar { desde, hasta, boton: b, .. } => {
            format!("Arrastra de {}, {} a {}, {}{}{con}", desde.0, desde.1, hasta.0, hasta.1, boton(b))
        }
        Paso::Mover { en: (x, y) } => format!("Lleva el ratón a {x}, {y}"),
        Paso::Rueda { en: (x, y), abajo, derecha, .. } => format!("Gira la rueda en {x}, {y}: {abajo}, {derecha}{con}"),
        Paso::Teclas { .. } => {
            let cuales = datos["teclas"].as_array().into_iter().flatten().filter_map(Value::as_str);
            format!("Teclas: {}", cuales.map(una_linea).collect::<Vec<_>>().join("  "))
        }
        Paso::Escribir { texto } => format!("Escribe: {texto}"),
    }
}

/// Las teclas y los botones apretados. Al acabar, haya salido bien o no, no queda ninguno.
struct Manos<'a> {
    de: &'a DeIa,
    hilo: i64,
    apretado: Vec<Gesto>,
}

impl Drop for Manos<'_> {
    fn drop(&mut self) {
        for gesto in std::mem::take(&mut self.apretado).iter().rev() {
            let _ = self.de.manejador.gesto(gesto);
        }
    }
}

impl Manos<'_> {
    fn gesto(&self, gesto: &Gesto) -> R<()> {
        self.de.sigue(self.hilo)?;
        self.de.manejador.gesto(gesto)
    }

    fn apretar(&mut self, apretar: Gesto, soltar: Gesto) -> R<()> {
        // Primero se apunta: si falla a medias, se suelta igual.
        self.apretado.push(soltar);
        self.gesto(&apretar)
    }

    fn soltar(&mut self) -> R<()> {
        self.apretado.pop().map_or(Ok(()), |g| self.de.manejador.gesto(&g))
    }

    fn con(&mut self, teclas: &[Tecla]) -> R<()> {
        teclas.iter().try_for_each(|t| self.apretar(Gesto::Tecla(*t, true), Gesto::Tecla(*t, false)))
    }

    /// Un programa puede saltar el ratón una vez, como Blender al arrastrar; una mano lo mueve seguido.
    fn pausa(&self, cuanto: Duration) -> R<()> {
        let hasta = Instant::now() + cuanto;
        let (mut antes, mut seguidas) = (self.de.manejador.raton()?, 0);
        while Instant::now() < hasta {
            sleep(MUESTRA);
            self.de.sigue(self.hilo)?;
            let ahora = self.de.manejador.raton()?;
            seguidas = if ahora == antes { 0 } else { seguidas + 1 };
            antes = ahora;
            if seguidas >= 2 {
                self.de.tomar(self.hilo, true);
                return Err(LA_TOMO.into());
            }
        }
        Ok(())
    }

    fn llevar(&self, (x, y): (i32, i32)) -> R<()> {
        self.gesto(&Gesto::Mover(x, y))?;
        // El programa resalta lo que tiene debajo antes de que se pulse.
        self.pausa(Duration::from_millis(60))?;
        let (a, b) = self.de.manejador.raton()?;
        if (a - x).abs() > 2 || (b - y).abs() > 2 {
            return Err("El ratón no llegó a ese punto. No se pulsó nada.".into());
        }
        Ok(())
    }

    fn pulsar(&mut self, boton: Boton, veces: u64) -> R<()> {
        for vez in 0..veces {
            if vez > 0 {
                self.pausa(Duration::from_millis(50))?;
            }
            self.apretar(Gesto::Boton(boton, true), Gesto::Boton(boton, false))?;
            self.pausa(Duration::from_millis(30))?;
            self.soltar()?;
        }
        Ok(())
    }

    fn arrastrar(&mut self, boton: Boton, desde: (i32, i32), hasta: (i32, i32)) -> R<()> {
        self.apretar(Gesto::Boton(boton, true), Gesto::Boton(boton, false))?;
        self.pausa(Duration::from_millis(60))?;
        let lejos = f64::from(hasta.0 - desde.0).hypot(f64::from(hasta.1 - desde.1));
        // Menos de un segundo por largo que sea: así detener llega a tiempo.
        let pasos = (lejos / 12.0).clamp(8.0, 60.0) as i32;
        for n in 1..=pasos {
            let va = |a: i32, b: i32| a + ((b - a) * n) / pasos;
            self.gesto(&Gesto::Mover(va(desde.0, hasta.0), va(desde.1, hasta.1)))?;
            sleep(Duration::from_millis(12));
        }
        self.pausa(Duration::from_millis(80))?;
        self.soltar()
    }

    fn combinacion(&mut self, teclas: &[Tecla]) -> R<()> {
        self.con(teclas)?;
        sleep(Duration::from_millis(15));
        while !self.apretado.is_empty() {
            self.soltar()?;
        }
        self.pausa(Duration::from_millis(45))
    }
}

impl DeIa {
    pub fn nueva(manejador: Box<dyn Manejador>) -> Self {
        Self { manejador, mesas: Mutex::default(), cambio: Condvar::new(), manos: Mutex::new(()) }
    }

    fn mesas(&self) -> MutexGuard<'_, HashMap<i64, Mesa>> {
        self.mesas.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn ventanas(&self) -> Result<Vec<VentanaAbierta>, ErrorEscritorio> {
        if let Some(por) = self.manejador.impedimento() {
            return Err(por);
        }
        let pila = self.manejador.pila().map_err(ErrorEscritorio::Fallo)?;
        let abierta = |v: EnPantalla| {
            let app = v.app.to_lowercase();
            let con_sesiones = NAVEGADORES.iter().any(|n| app.contains(n));
            VentanaAbierta { id: v.id, app: v.app, titulo: v.titulo, con_sesiones }
        };
        Ok(pila.into_iter().filter(se_presta).map(abierta).collect())
    }

    pub fn prestar(&self, hilo: i64, ventana: u32) -> Result<(), ErrorEscritorio> {
        let pila = self.manejador.pila().map_err(ErrorEscritorio::Fallo)?;
        let suya = pila.iter().find(|v| v.id == ventana && se_presta(v)).ok_or(ErrorEscritorio::NoEsta)?;
        let otras = pila.iter().filter(|v| v.pid == suya.pid && v.id != ventana && !v.emergente);
        let prestada = Prestada {
            id: ventana,
            pid: suya.pid,
            app: una_linea(&suya.app),
            titulo: una_linea(&suya.titulo),
            ajenas: otras.map(|v| v.id).collect(),
        };
        let mut mesas = self.mesas();
        let mesa = mesas.entry(hilo).or_default();
        (mesa.prestada, mesa.visto, mesa.recorte, mesa.ultimo) = (Some(prestada), None, None, None);
        Ok(())
    }

    pub fn quitar(&self, hilo: i64) {
        if let Some(mesa) = self.mesas().get_mut(&hilo) {
            (mesa.prestada, mesa.visto, mesa.recorte, mesa.ultimo, mesa.tomada) = Default::default();
        }
        self.cambio.notify_all();
    }

    pub fn empezar(&self, hilo: i64, ia: Ia) -> Vec<Ofrecida> {
        if self.manejador.impedimento().is_some() {
            return Vec::new();
        }
        {
            let mut mesas = self.mesas();
            let mesa = mesas.entry(hilo).or_default();
            (mesa.activa, mesa.visto) = (true, None);
            // Lo que se ve va a esa empresa: a otra se le vuelve a preguntar.
            if mesa.ia.replace(ia) != Some(ia) {
                mesa.prestada = None;
            }
        }
        herramientas()
    }

    pub fn terminar(&self, hilo: i64) {
        if let Some(mesa) = self.mesas().get_mut(&hilo) {
            (mesa.activa, mesa.usando) = (false, false);
        }
        self.cambio.notify_all();
    }

    pub fn tomar(&self, hilo: i64, tomada: bool) {
        if let Some(mesa) = self.mesas().get_mut(&hilo) {
            mesa.tomada = tomada;
            // Lo que haya hecho la persona no lo vio la IA.
            mesa.visto = None;
        }
        self.cambio.notify_all();
    }

    pub fn estado(&self, hilo: i64) -> Option<EscritorioDeIa> {
        let mesas = self.mesas();
        let mesa = mesas.get(&hilo)?;
        let p = mesa.prestada.as_ref()?;
        Some(EscritorioDeIa {
            app: p.app.clone(),
            titulo: p.titulo.clone(),
            tomada: mesa.tomada,
            ultimo: mesa.ultimo.clone(),
            recorte: mesa.recorte.as_ref().map(|_| mesa.recortes),
        })
    }

    pub fn recorte(&self, hilo: i64) -> Option<Vec<u8>> {
        self.mesas().get(&hilo)?.recorte.clone()
    }

    fn sigue(&self, hilo: i64) -> R<()> {
        match self.mesas().get(&hilo) {
            Some(m) if m.activa && m.prestada.is_some() && !m.tomada => Ok(()),
            Some(m) if m.activa && m.tomada => Err(LA_TOMO.into()),
            _ => Err(SE_ACABO.into()),
        }
    }

    /// Espera a que la persona devuelva el control. Si el turno termina, ya no toca nada.
    fn esperar_control(&self, hilo: i64) -> R<()> {
        let hasta = Instant::now() + ESPERA_MAXIMA / 2;
        let mut mesas = self.mesas();
        loop {
            match mesas.get(&hilo) {
                Some(m) if m.activa && !m.tomada => break,
                Some(m) if m.activa => {}
                _ => return Err("El escritorio ya no está disponible. Sigue sin él.".into()),
            }
            let queda = hasta.saturating_duration_since(Instant::now());
            if queda.is_zero() {
                return Err("La persona tiene el control. Dile qué te falta y termina tu turno.".into());
            }
            mesas = self.cambio.wait_timeout(mesas, queda).unwrap_or_else(PoisonError::into_inner).0;
        }
        if mesas.iter().any(|(otro, m)| *otro != hilo && m.activa && m.usando) {
            return Err("Otro hilo está usando el ratón y el teclado. Sigue sin ellos o inténtalo más tarde.".into());
        }
        Ok(())
    }

    pub fn preparar(&self, hilo: i64, clave: &str, datos: &str) -> R<Accion> {
        self.esperar_control(hilo)?;
        let datos: Value = serde_json::from_str(datos).unwrap_or_default();
        let accion = self.accion(hilo, clave, &datos)?;
        let cual = clave.strip_prefix(PREFIJO).unwrap_or_default();
        if let Some(paso) = leer_paso(cual, &datos)? {
            let mut mesas = self.mesas();
            let mesa = mesas.get_mut(&hilo).ok_or(SIN_VENTANA)?;
            let visto = mesa.visto.as_ref().ok_or(SIN_VENTANA)?;
            if visto.cuando.elapsed() > CADUCA {
                return Err("Esa captura ya es vieja. Mira otra vez con «ver».".into());
            }
            let recorte = match paso.principal() {
                Some(en) => {
                    let punto = visto.en_pantalla(en)?;
                    let cerca = visto.cerca(punto, 260, 150);
                    let mut foto = visto.parte(cerca);
                    foto.senalar(punto.0 - cerca.x, punto.1 - cerca.y);
                    foto.para_ver(260.0)
                }
                None => visto.foto.para_ver(640.0),
            };
            mesa.recorte = recorte;
            mesa.recortes += 1;
        }
        Ok(accion)
    }

    fn accion(&self, hilo: i64, clave: &str, datos: &Value) -> R<Accion> {
        let cual = clave.strip_prefix(PREFIJO).unwrap_or_default();
        let corta = |clave: &str| {
            let texto = una_linea(datos[clave].as_str().unwrap_or_default());
            let bien = !texto.is_empty() && texto.chars().count() <= QUE;
            bien.then_some(texto).ok_or(format!("Falta «{clave}», en una frase de hasta {QUE} letras."))
        };
        if cual == "pedir" {
            let que = corta("para")?;
            return Ok(Accion::Manejar { paso: PasoEscritorio::Pedir, ventana: String::new(), delicado: false, que });
        }
        let ventana = self.mesas().get(&hilo).and_then(|m| Some(m.prestada.as_ref()?.nombre())).ok_or(SIN_VENTANA)?;
        if cual == "ver" {
            let que = "Mira la ventana".into();
            return Ok(Accion::Manejar { paso: PasoEscritorio::Ver, ventana, delicado: false, que });
        }
        let paso = leer_paso(cual, datos)?.ok_or("No existe esa herramienta")?;
        let dice = corta("que")?;
        self.es_la_ultima(hilo, datos)?;
        if paso.de_teclado() && suena_a(&dice, &DE_LA_PERSONA) {
            return Err("Contraseñas, códigos y tarjetas los escribe la persona: pídele que tome el control.".into());
        }
        let teclas_delicadas = matches!(&paso, Paso::Teclas { cuales, .. } if cuales.iter().any(|c| delicada(c)));
        let solo_mueve = matches!(paso, Paso::Mover { .. } | Paso::Rueda { .. });
        let delicado = !solo_mueve && (datos["delicado"] == true || teclas_delicadas || suena_a(&dice, &DELICADO));
        let tipo = if paso.de_teclado() { PasoEscritorio::Teclado } else { PasoEscritorio::Raton };
        Ok(Accion::Manejar { paso: tipo, ventana, delicado, que: format!("{dice}\n{}", hechos(&paso, datos)) })
    }

    fn es_la_ultima(&self, hilo: i64, datos: &Value) -> R<()> {
        let ultima = self.mesas().get(&hilo).and_then(|m| m.visto.as_ref().map(|v| v.numero));
        match (ultima, datos["captura"].as_u64()) {
            (Some(ultima), Some(suya)) if ultima == suya => Ok(()),
            _ => Err("«captura» debe ser el número de la última que recibiste. Si no la tienes, usa «ver».".into()),
        }
    }

    pub fn usar(&self, hilo: i64, clave: &str, datos: &str, permitida: &Accion) -> R<Dicho> {
        // La persona pudo tomar el control mientras decidía.
        self.esperar_control(hilo)?;
        let datos: Value = serde_json::from_str(datos).unwrap_or_default();
        if self.accion(hilo, clave, &datos)? != *permitida {
            return Err("Algo cambió mientras se decidía. No se hizo nada: mira otra vez con «ver».".into());
        }
        let _uno_a_la_vez = self.manos.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(mesa) = self.mesas().get_mut(&hilo) {
            mesa.usando = true;
        }
        match clave.strip_prefix(PREFIJO).unwrap_or_default() {
            "pedir" => {
                if self.mesas().get(&hilo).is_none_or(|m| m.prestada.is_none()) {
                    return Err("La persona no eligió ninguna ventana. Pregúntale antes de volver a pedir.".into());
                }
                self.raton_libre(hilo)?;
                self.ver(hilo, None, "La persona te prestó esta ventana.")
            }
            "ver" => {
                self.raton_libre(hilo)?;
                let zona = self.zona(hilo, &datos["zona"])?;
                self.ver(hilo, zona, "")
            }
            cual => {
                let paso = leer_paso(cual, &datos)?.ok_or("No existe esa herramienta")?;
                let Accion::Manejar { que, .. } = permitida else { return Err("No es del escritorio".into()) };
                let nota = self.hacer(hilo, &paso, que)?;
                sleep(REACCION);
                self.ver(hilo, None, &nota)
            }
        }
    }

    /// Un trozo de la última captura, para verlo con más detalle.
    fn zona(&self, hilo: i64, zona: &Value) -> R<Option<Marco>> {
        if zona.is_null() {
            return Ok(None);
        }
        let n: Vec<f64> = zona.as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
        let [x, y, ancho, alto] = n[..] else {
            return Err("«zona» lleva cuatro números: x, y, ancho y alto.".into());
        };
        let mesas = self.mesas();
        let visto = mesas.get(&hilo).and_then(|m| m.visto.as_ref()).ok_or("Primero mira la ventana completa.")?;
        let (a, b) = visto.en_pantalla((x, y))?;
        let mide = |n: f64| (n / visto.escala).clamp(20.0, 20_000.0) as u32;
        Ok(Marco { x: a, y: b, ancho: mide(ancho), alto: mide(alto) }.cruce(&visto.region))
    }

    /// Mientras la persona mueve el ratón no se lo quita.
    fn raton_libre(&self, hilo: i64) -> R<()> {
        let mut antes = self.manejador.raton()?;
        if self.mesas().get(&hilo).is_some_and(|m| m.puntero == Some(antes)) {
            return Ok(());
        }
        let (hasta, mut quieto) = (Instant::now() + PACIENCIA, Instant::now());
        let mut desde = None;
        while quieto.elapsed() < QUIETO {
            sleep(Duration::from_millis(50));
            self.sigue(hilo)?;
            let ahora = self.manejador.raton()?;
            if ahora != antes {
                (antes, quieto) = (ahora, Instant::now());
                if desde.get_or_insert(quieto).elapsed() >= LO_USA {
                    self.tomar(hilo, true);
                    return Err(LA_TOMO.into());
                }
            }
            if Instant::now() > hasta {
                return Err("La persona está usando el ratón. Espera e inténtalo de nuevo.".into());
            }
        }
        Ok(())
    }

    /// La que se ve ahora: la prestada, o el diálogo que abrió encima.
    fn suya<'p>(&self, hilo: i64, pila: &'p [EnPantalla]) -> R<&'p EnPantalla> {
        let mut mesas = self.mesas();
        let mesa = mesas.get_mut(&hilo).ok_or(SIN_VENTANA)?;
        let prestada = mesa.prestada.as_ref().ok_or(SIN_VENTANA)?;
        let encontrada = pila.iter().find(|v| prestada.es_suya(v) && !v.emergente);
        // Con la principal se va el permiso, aunque quede otra del mismo programa.
        if encontrada.is_none() || !pila.iter().any(|v| v.id == prestada.id) {
            (mesa.prestada, mesa.visto) = (None, None);
            return Err(SE_CERRO.into());
        }
        encontrada.ok_or(SE_CERRO.into())
    }

    /// La trae adelante y vuelve cuando recibe el teclado.
    fn adelante(&self, hilo: i64) -> R<(EnPantalla, Vec<EnPantalla>)> {
        let hasta = Instant::now() + LLEGAR;
        let mut pedida = None;
        loop {
            let pila = self.manejador.pila()?;
            let suya = self.suya(hilo, &pila)?.clone();
            if suya.activa {
                return Ok((suya, pila));
            }
            if Instant::now() > hasta {
                return Err(
                    "No pude poner la ventana adelante. Pídele a la persona que lo haga y vuelve a mirar.".into()
                );
            }
            if pedida != Some(suya.id) {
                self.manejador.traer(&suya)?;
                pedida = Some(suya.id);
            }
            sleep(Duration::from_millis(60));
            self.sigue(hilo)?;
        }
    }

    /// Lo que está encima de esa ventana y no se prestó.
    fn encima(&self, hilo: i64, suya: &EnPantalla, pila: &[EnPantalla]) -> Vec<Marco> {
        let mesas = self.mesas();
        let Some(prestada) = mesas.get(&hilo).and_then(|m| m.prestada.as_ref()) else { return vec![suya.caja] };
        let tapan = pila.iter().take_while(|v| v.id != suya.id).filter(|v| !prestada.es_suya(v));
        tapan.map(|v| v.caja).collect()
    }

    fn fotografiar(&self, region: Marco, tapan: &[Marco]) -> R<Foto> {
        let mut foto = self.manejador.foto(region)?;
        for m in tapan {
            foto.tapar(Marco { x: m.x.saturating_sub(region.x), y: m.y.saturating_sub(region.y), ..*m });
        }
        Ok(foto)
    }

    fn ver(&self, hilo: i64, zona: Option<Marco>, nota: &str) -> R<Dicho> {
        let hasta = Instant::now() + CALMA;
        let (mut anterior, mut quietas): (Option<Foto>, _) = (None, 0);
        let (suya, region, foto, tapada) = loop {
            let (suya, pila) = self.adelante(hilo)?;
            let entera =
                suya.marco.cruce(&self.manejador.pantalla()?).ok_or("La ventana está fuera de la pantalla.")?;
            // Si se movió, la zona pedida ya es otra cosa.
            let region = zona.and_then(|z| z.cruce(&entera)).unwrap_or(entera);
            let tapan = self.encima(hilo, &suya, &pila);
            let foto = self.fotografiar(region, &tapan)?;
            quietas = if anterior.as_ref().is_some_and(|a| a.cambio(&foto) < 0.002) { quietas + 1 } else { 0 };
            if quietas == 2 || Instant::now() > hasta {
                let tapada = tapan.iter().any(|m| m.cruce(&region).is_some());
                break (suya, region, foto, tapada);
            }
            anterior = Some(foto);
            sleep(Duration::from_millis(120));
            self.sigue(hilo)?;
        };
        let (imagen, ancho, alto, escala) = foto.para_ia()?;
        let puntero = self.manejador.raton()?;
        let mut mesas = self.mesas();
        let mesa = mesas.get_mut(&hilo).ok_or(SIN_VENTANA)?;
        mesa.capturas += 1;
        let numero = mesa.capturas;
        mesa.puntero = Some(puntero);
        mesa.recorte = foto.para_ver(640.0);
        mesa.recortes += 1;
        let (ventana, marco) = (suya.id, suya.marco);
        mesa.visto = Some(Visto { numero, cuando: Instant::now(), ventana, marco, region, foto, escala });
        let mut texto = String::new();
        if !nota.is_empty() {
            texto.push_str(&format!("{nota}\n"));
        }
        texto.push_str(&format!(
            "Captura {numero}, de «{}: {}»: {ancho} de ancho por {alto} de alto. Las coordenadas se cuentan en esta \
             imagen, desde su esquina de arriba a la izquierda. Sirve para un solo paso.",
            una_linea(&suya.app),
            una_linea(&suya.titulo)
        ));
        if tapada {
            texto.push_str(" Lo gris es otra ventana que está encima: ahí no se puede.");
        }
        Ok(Dicho { texto, imagenes: vec![imagen] })
    }

    /// Que la pantalla siga siendo la que vio la IA. Devuelve los puntos, ya de la pantalla.
    fn vigente(&self, hilo: i64, paso: &Paso, suya: &EnPantalla, pila: &[EnPantalla]) -> R<Vec<(i32, i32)>> {
        const CAMBIO_ALGO: &str = "La ventana cambió desde esa captura. No se hizo nada: mira otra vez con «ver».";
        let tapan = self.encima(hilo, suya, pila);
        let mut puntos: Vec<(f64, f64)> = paso.principal().into_iter().collect();
        if let Paso::Arrastrar { hasta, .. } = paso {
            puntos.push(*hasta);
        }
        // Lo que se compara: dónde se pulsa, o toda si se escribe. Mover el ratón no necesita nada.
        let (puntos, region, antes, tope) = {
            let mesas = self.mesas();
            let visto = mesas.get(&hilo).and_then(|m| m.visto.as_ref()).ok_or(CAMBIO_ALGO)?;
            if (visto.ventana, visto.marco) != (suya.id, suya.marco) {
                return Err(CAMBIO_ALGO.into());
            }
            let puntos = puntos.into_iter().map(|p| visto.en_pantalla(p)).collect::<R<Vec<_>>>()?;
            let (region, tope) = match (paso, puntos.first()) {
                (Paso::Pulsar { .. } | Paso::Arrastrar { .. }, Some(p)) => (visto.cerca(*p, ZONA, ZONA), CAMBIO),
                _ => (visto.region, CAMBIO_ENTERA),
            };
            (puntos, region, visto.parte(region), tope)
        };
        if puntos.iter().any(|(x, y)| tapan.iter().any(|m| m.tiene(*x, *y))) {
            return Err("Ahí hay otra ventana encima. No se hizo nada.".into());
        }
        let solo_mueve = matches!(paso, Paso::Mover { .. } | Paso::Rueda { .. });
        if !solo_mueve && self.fotografiar(region, &tapan)?.cambio(&antes) > tope {
            return Err(CAMBIO_ALGO.into());
        }
        Ok(puntos)
    }

    /// Lo que hay que decirle a la IA además de la captura.
    fn hacer(&self, hilo: i64, paso: &Paso, que: &str) -> R<String> {
        self.raton_libre(hilo)?;
        let (suya, pila) = self.adelante(hilo)?;
        let puntos = self.vigente(hilo, paso, &suya, &pila)?;
        if let Some(mesa) = self.mesas().get_mut(&hilo) {
            // Desde aquí la captura ya no vale, salga bien o no.
            mesa.visto = None;
            mesa.ultimo = Some(que.lines().next().unwrap_or_default().to_string());
        }
        let mut manos = Manos { de: self, hilo, apretado: Vec::new() };
        if let Some(p) = puntos.first() {
            manos.llevar(*p)?;
        }
        match paso {
            Paso::Mover { .. } => {}
            Paso::Pulsar { boton, veces, con, .. } => {
                manos.con(con)?;
                manos.pulsar(*boton, *veces)?;
            }
            Paso::Arrastrar { boton, con, .. } => {
                let [desde, hasta] = puntos[..] else { return Err("Faltan puntos".into()) };
                manos.con(con)?;
                manos.arrastrar(*boton, desde, hasta)?;
            }
            Paso::Rueda { abajo, derecha, con, .. } => {
                manos.con(con)?;
                for (n, gesto) in [(*abajo, true), (*derecha, false)] {
                    for _ in 0..n.abs() {
                        let uno = n.signum();
                        let (abajo, derecha) = if gesto { (uno, 0) } else { (0, uno) };
                        manos.gesto(&Gesto::Rueda { abajo, derecha })?;
                        sleep(Duration::from_millis(20));
                    }
                }
                manos.pausa(Duration::from_millis(40))?;
            }
            Paso::Teclas { cuales, .. } => {
                for (n, teclas) in cuales.iter().enumerate() {
                    manos.combinacion(teclas)?;
                    if n + 1 < cuales.len() && !self.la_misma(hilo, &suya)? {
                        return Ok(format!(
                            "Se abrió otra ventana tras la tecla {} de {}. Las que faltaban no se pulsaron.",
                            n + 1,
                            cuales.len()
                        ));
                    }
                }
            }
            Paso::Escribir { texto } => {
                let letras: Vec<char> = texto.chars().collect();
                for (n, trozo) in letras.chunks(TROZO).enumerate() {
                    if n > 0 && !self.la_misma(hilo, &suya)? {
                        return Ok(format!("Se abrió otra ventana: solo se escribieron {} letras.", n * TROZO));
                    }
                    manos.gesto(&Gesto::Texto(trozo.iter().collect()))?;
                    manos.pausa(Duration::from_millis(40))?;
                }
            }
        }
        Ok(String::new())
    }

    /// El teclado sigue yendo a esa ventana. `false`: ahora va a un diálogo suyo. Si va a otro programa, es un error.
    fn la_misma(&self, hilo: i64, suya: &EnPantalla) -> R<bool> {
        let Some(activa) = self.manejador.activa()?.filter(|a| *a != suya.id) else { return Ok(true) };
        let pila = self.manejador.pila()?;
        let es_suya = {
            let mesas = self.mesas();
            let prestada = mesas.get(&hilo).and_then(|m| m.prestada.as_ref());
            prestada.is_some_and(|p| pila.iter().any(|v| v.id == activa && p.es_suya(v)))
        };
        if es_suya {
            return Ok(false);
        }
        Err("Otra ventana pasó adelante a la mitad. No se terminó el paso: mira otra vez con «ver».".into())
    }
}

fn herramientas() -> Vec<Ofrecida> {
    let texto = |que: &str| json!({"type": "string", "description": que});
    let numero = |que: &str| json!({"type": "number", "description": que});
    let herramienta = |nombre: &str, detalle: &str, propiedades: Value, faltan: &[&str]| Ofrecida {
        clave: format!("{PREFIJO}{nombre}"),
        conector: CONECTOR.into(),
        herramienta: nombre.into(),
        detalle: detalle.into(),
        entrada: json!({"type": "object", "properties": propiedades, "required": faltan}).to_string(),
    };
    // Lo que llevan todos los pasos.
    let paso = |mut suyas: Value| {
        suyas["captura"] = json!({"type": "integer", "description": "El número de la última captura"});
        suyas["que"] = texto("Qué vas a tocar y para qué, en una frase que la persona entienda");
        suyas["delicado"] = json!({"type": "boolean", "description": "true si borra, envía, publica, compra o no se \
            puede deshacer: la persona lo aprueba"});
        suyas
    };
    let con = texto("Teclas que se mantienen: «ctrl», «shift», «alt» o «ctrl+shift»");
    let boton = json!({"type": "string", "enum": ["izquierdo", "medio", "derecho"]});
    vec![
        herramienta(
            "pedir",
            "Pide a la persona que te preste la ventana de una app ya abierta en su equipo, para verla y usarla con \
             ratón y teclado. Ella elige cuál. Si la app tiene un conector o se maneja con un comando, usa eso primero: \
             es más rápido y exacto. Si no está abierta, ábrela antes con un comando. Solo se pide una vez por ventana. \
             Devuelve una captura.",
            json!({"para": texto("Qué app necesitas y para qué, en una frase")}),
            &["para"],
        ),
        herramienta(
            "ver",
            "Una captura nueva de la ventana prestada. Cada paso ya devuelve una: úsala solo si algo cambió por su \
             cuenta o el programa seguía trabajando, o con «zona» para leer de cerca lo que se ve chico.",
            json!({"zona": {"type": "array", "items": {"type": "number"}, "minItems": 4, "maxItems": 4,
                "description": "x, y, ancho y alto en la última captura"}}),
            &[],
        ),
        herramienta(
            "pulsar",
            "Pulsa en un punto de la última captura y devuelve la siguiente.",
            paso(json!({"x": numero("Desde la izquierda"), "y": numero("Desde arriba"), "boton": boton, "con": con,
                "veces": {"type": "integer", "minimum": 1, "maximum": 3, "description": "2 para doble clic"}})),
            &["captura", "x", "y", "que"],
        ),
        herramienta(
            "arrastrar",
            "Aprieta en un punto, lleva el ratón a otro y suelta.",
            paso(json!({"x": numero("Dónde empieza"), "y": numero("Dónde empieza"), "hasta_x": numero("Dónde acaba"),
                "hasta_y": numero("Dónde acaba"), "boton": boton, "con": con})),
            &["captura", "x", "y", "hasta_x", "hasta_y", "que"],
        ),
        herramienta(
            "mover",
            "Lleva el ratón a un punto sin pulsar, y gira la rueda si se lo pides.",
            paso(json!({"x": numero("Desde la izquierda"), "y": numero("Desde arriba"), "con": con,
                "rueda": {"type": "integer", "description": "Pasos hacia abajo; negativo, hacia arriba"},
                "rueda_derecha": {"type": "integer", "description": "Pasos hacia la derecha"}})),
            &["captura", "x", "y", "que"],
        ),
        herramienta(
            "teclas",
            "Pulsa teclas o combinaciones, una tras otra: [\"ctrl+s\"], [\"g\", \"x\", \"2\", \"Enter\"]. Con «x» y «y» \
             lleva antes el ratón ahí: en programas como Blender, el atajo va a la parte que tiene el ratón encima.",
            paso(json!({"teclas": {"type": "array", "items": {"type": "string"}, "minItems": 1, "maxItems": TECLAS,
                "description": "Una letra, Enter, Esc, Tab, Supr, Retroceso, arriba, abajo, F1 a F12, num0 a num9…"},
                "x": numero("Opcional"), "y": numero("Opcional")})),
            &["captura", "teclas", "que"],
        ),
        herramienta(
            "escribir",
            "Escribe un texto donde esté el cursor. Una línea nueva pulsa Enter. Nunca contraseñas, códigos ni \
             tarjetas: eso lo escribe la persona.",
            paso(json!({"texto": texto("Tal cual")})),
            &["captura", "texto", "que"],
        ),
    ]
}

#[cfg(test)]
mod pruebas;
