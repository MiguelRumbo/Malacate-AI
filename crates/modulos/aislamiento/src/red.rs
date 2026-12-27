//! La única salida de lo encerrado: un proxy de Malacate que decide a dónde se llega. Adentro no hay otra red, así
//! que un programa que no lo use no sale.

use contratos::aislamiento::{Intento, Nivel};
use nucleo::ahora;
use std::collections::{HashMap, HashSet};
use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

const CABECERA: u64 = 16 * 1024;
const PARA_CONECTAR: Duration = Duration::from_secs(20);
const PARA_PEDIR: Duration = Duration::from_secs(30);
const CONEXIONES: usize = 256;
const INTENTOS: usize = 50;
/// Puertos de adentro que se enseñan afuera, para ver en el navegador lo que la IA levanta.
const ABIERTOS: usize = 16;
/// Con esto, el ayudante de adentro avisa que un programa escucha en ese puerto.
pub const PUERTO: &str = "MALACATE-PUERTO ";

/// Registros de librerías y de lenguajes: de ahí se baja, no se publica sin una clave.
const REGISTROS: &[&str] = &[
    "registry.npmjs.org",
    "registry.yarnpkg.com",
    "nodejs.org",
    "pypi.org",
    "files.pythonhosted.org",
    "crates.io",
    "index.crates.io",
    "static.crates.io",
    "static.rust-lang.org",
    "proxy.golang.org",
    "sum.golang.org",
    "repo.maven.apache.org",
    "repo1.maven.org",
    "plugins.gradle.org",
    "services.gradle.org",
    "rubygems.org",
    "packagist.org",
    "repo.packagist.org",
    "api.nuget.org",
];

pub trait Tubo: Read + Write + Send {
    fn otro(&self) -> io::Result<Box<dyn Tubo>>;
    fn cerrar(&self, lado: Shutdown);
    fn esperar(&self, cuanto: Option<Duration>);
}

macro_rules! tubo {
    ($tipo:ty) => {
        impl Tubo for $tipo {
            fn otro(&self) -> io::Result<Box<dyn Tubo>> {
                Ok(Box::new(self.try_clone()?))
            }
            fn cerrar(&self, lado: Shutdown) {
                let _ = self.shutdown(lado);
            }
            fn esperar(&self, cuanto: Option<Duration>) {
                let _ = self.set_read_timeout(cuanto);
            }
        }
    };
}
tubo!(TcpStream);
#[cfg(unix)]
tubo!(std::os::unix::net::UnixStream);

/// Pasa lo de un lado al otro hasta que los dos cierran.
pub fn unir(a: Box<dyn Tubo>, b: Box<dyn Tubo>) {
    let (Ok(mut a2), Ok(mut b2)) = (a.otro(), b.otro()) else { return };
    let (mut a, mut b) = (a, b);
    let ida = thread::spawn(move || {
        let _ = io::copy(&mut a2, &mut b2);
        b2.cerrar(Shutdown::Write);
    });
    let _ = io::copy(&mut b, &mut a);
    a.cerrar(Shutdown::Write);
    let _ = ida.join();
}

#[derive(Debug, Clone, Default)]
pub struct Reglas {
    /// Cualquier sitio público, o solo los de la lista.
    pub todo_internet: bool,
    pub sitios: Vec<String>,
    /// De este equipo.
    pub puertos: HashSet<u16>,
    /// Los servidores que la persona le puso a su IA: pueden estar en su red.
    pub servidores: Vec<(String, u16)>,
}

impl Reglas {
    pub fn de(nivel: Nivel, propios: &[&str], sitios: &[String], puertos: &[u16]) -> Self {
        let mut todos: Vec<String> = propios.iter().map(|s| s.to_string()).collect();
        if nivel != Nivel::SoloMirar {
            todos.extend(REGISTROS.iter().map(|s| s.to_string()));
            todos.extend(sitios.iter().cloned());
        }
        let puertos = if nivel == Nivel::SoloMirar { HashSet::new() } else { puertos.iter().copied().collect() };
        Self { todo_internet: nivel == Nivel::Protegido, sitios: todos, puertos, servidores: Vec::new() }
    }

    fn en_la_lista(&self, sitio: &str) -> bool {
        self.sitios.iter().any(|s| match s.strip_prefix('.') {
            Some(raiz) => sitio == raiz || sitio.ends_with(s.as_str()),
            None => sitio == s,
        })
    }

    /// A dónde se conecta. Lo que se revisa es la dirección, no el nombre: un sitio de fuera puede apuntar a casa.
    fn destino(&self, sitio: &str, puerto: u16) -> Result<Destino, &'static str> {
        let sitio = sitio.trim_matches(['[', ']']).trim_end_matches('.').to_lowercase();
        let directa: Option<IpAddr> = sitio.parse().ok();
        if sitio == "localhost" || directa.is_some_and(|d| normal(d).is_loopback()) {
            return if self.puertos.contains(&puerto) {
                Ok(Destino::Directo(vec![(Ipv4Addr::LOCALHOST, puerto).into(), (Ipv6Addr::LOCALHOST, puerto).into()]))
            } else {
                Err("es un programa de este equipo")
            };
        }
        let suyo = self.servidores.iter().any(|(s, p)| *s == sitio && *p == puerto);
        if !suyo && !self.todo_internet && !self.en_la_lista(&sitio) {
            return Err("no está entre los sitios permitidos");
        }
        let halladas: Vec<SocketAddr> =
            (sitio.as_str(), puerto).to_socket_addrs().map(Iterator::collect).unwrap_or_default();
        if !suyo && halladas.iter().any(|d| !es_publica(d.ip())) {
            return Err("apunta a este equipo o a tu red");
        }
        match proxy_del_equipo() {
            // Donde todo sale por un proxy, a veces solo él sabe traducir los nombres.
            Some(_) if halladas.is_empty() && !parece_publico(&sitio) => Err("apunta a este equipo o a tu red"),
            Some(proxy) => Ok(Destino::PorProxy(proxy, format!("{}:{puerto}", entre_corchetes(&sitio)))),
            None if halladas.is_empty() => Err("no existe"),
            None => Ok(Destino::Directo(halladas)),
        }
    }
}

fn entre_corchetes(sitio: &str) -> String {
    if sitio.contains(':') { format!("[{sitio}]") } else { sitio.into() }
}

fn parece_publico(sitio: &str) -> bool {
    let privados = ["local", "localhost", "internal", "lan", "home", "intranet", "corp", "arpa", "test"];
    sitio.rsplit_once('.').is_some_and(|(_, fin)| !privados.contains(&fin) && fin.chars().any(char::is_alphabetic))
}

fn normal(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(ip, IpAddr::V4),
        IpAddr::V4(_) => ip,
    }
}

pub fn es_publica(ip: IpAddr) -> bool {
    match normal(ip) {
        IpAddr::V4(v4) => {
            let [a, b, c, _] = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_multicast()
                || v4.is_broadcast()
                || v4.is_documentation()
                || a == 0
                || a >= 240
                || a == 100 && (64..128).contains(&b)
                || a == 192 && b == 0 && c == 0
                || a == 198 && (18..20).contains(&b))
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            // Solo lo que hoy se reparte en internet. Las que llevan una IPv4 dentro se revisan por ella.
            let por_v4 = match s {
                [0x64, 0xff9b, 0, 0, 0, 0, a, b] | [0x2002, a, b, ..] => Some((a, b)),
                _ => None,
            };
            match por_v4 {
                Some((a, b)) => es_publica(IpAddr::V4(Ipv4Addr::from((u32::from(a) << 16) | u32::from(b)))),
                None => {
                    s[0] & 0xe000 == 0x2000 && !(s[0] == 0x2001 && s[1] < 0x200) && !(s[0] == 0x2001 && s[1] == 0xdb8)
                }
            }
        }
    }
}

enum Destino {
    Directo(Vec<SocketAddr>),
    PorProxy(Proxy, String),
}

struct Proxy {
    donde: String,
    clave: Option<String>,
}

/// El que usa el equipo entero, como en algunas empresas.
fn proxy_del_equipo() -> Option<Proxy> {
    let dicho = ["HTTPS_PROXY", "https_proxy"].iter().find_map(|n| std::env::var(n).ok()).filter(|p| !p.is_empty())?;
    let resto = dicho.strip_prefix("http://").unwrap_or(&dicho).trim_end_matches('/');
    let (clave, donde) = match resto.rsplit_once('@') {
        Some((clave, donde)) => (Some(base64(clave.as_bytes())), donde),
        None => (None, resto),
    };
    (!donde.contains("://")).then(|| Proxy { donde: donde.into(), clave })
}

fn base64(datos: &[u8]) -> String {
    const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut salida = String::new();
    for trio in datos.chunks(3) {
        let n = trio.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - trio.len()));
        for i in 0..4 {
            salida.push(if i <= trio.len() { LETRAS[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    salida
}

impl Destino {
    fn conectar(&self) -> io::Result<TcpStream> {
        let varias = |lista: &[SocketAddr]| {
            let mut ultima = io::Error::other("sin dirección");
            for una in lista {
                match TcpStream::connect_timeout(una, PARA_CONECTAR) {
                    Ok(tubo) => return Ok(tubo),
                    Err(e) => ultima = e,
                }
            }
            Err(ultima)
        };
        match self {
            Self::Directo(lista) => varias(lista),
            Self::PorProxy(proxy, a_donde) => {
                let mut tubo = varias(&proxy.donde.to_socket_addrs()?.collect::<Vec<_>>())?;
                let clave =
                    proxy.clave.as_ref().map(|c| format!("Proxy-Authorization: Basic {c}\r\n")).unwrap_or_default();
                write!(tubo, "CONNECT {a_donde} HTTP/1.1\r\nHost: {a_donde}\r\n{clave}\r\n")?;
                let _ = tubo.set_read_timeout(Some(PARA_CONECTAR));
                let dicho = cabecera(&mut tubo)?;
                let _ = tubo.set_read_timeout(None);
                let bien = dicho.split_whitespace().nth(1).is_some_and(|c| c.starts_with('2'));
                if bien { Ok(tubo) } else { Err(io::Error::other("el proxy del equipo no lo dejó pasar")) }
            }
        }
    }
}

/// Letra por letra: lo que sigue a la cabecera ya no es de aquí.
fn cabecera(tubo: &mut (impl Read + ?Sized)) -> io::Result<String> {
    let (mut dicho, mut letra) = (Vec::new(), [0u8; 1]);
    while !dicho.ends_with(b"\r\n\r\n") {
        if dicho.len() as u64 >= CABECERA || tubo.read(&mut letra)? == 0 {
            return Err(io::Error::other("no es una petición"));
        }
        dicho.push(letra[0]);
    }
    String::from_utf8(dicho).map_err(|_| io::Error::other("no es una petición"))
}

/// Lo que se intentó y no se dejó, por proyecto. Vive mientras la app está abierta.
#[derive(Default)]
pub struct Registro(Mutex<HashMap<i64, Vec<Intento>>>);

impl Registro {
    pub fn anotar(&self, proyecto: i64, que: String) {
        let mut todos = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let suyos = todos.entry(proyecto).or_default();
        if let Some(viejo) = suyos.iter_mut().find(|i| i.que == que) {
            (viejo.veces, viejo.ultimo) = (viejo.veces + 1, ahora());
            return;
        }
        if suyos.len() >= INTENTOS {
            suyos.remove(0);
        }
        suyos.push(Intento { que, veces: 1, ultimo: ahora() });
    }

    pub fn de(&self, proyecto: i64) -> Vec<Intento> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).get(&proyecto).cloned().unwrap_or_default()
    }
}

pub type Anotar = dyn Fn(String) + Send + Sync;

struct Puerta {
    reglas: Reglas,
    anotar: Box<Anotar>,
    cerrada: AtomicBool,
    vivas: AtomicUsize,
    /// Conexiones de adentro que esperan a quien llegue de afuera, por puerto.
    abiertos: Mutex<HashMap<u16, SyncSender<Box<dyn Tubo>>>>,
}

/// Mientras vive, lo encerrado tiene salida.
pub struct Red {
    puerta: Arc<Puerta>,
    /// Con qué despertar a quien escucha, para que se entere de que se cerró.
    despertar: Box<dyn Fn() + Send>,
    #[cfg(unix)]
    carpeta: std::path::PathBuf,
}

impl Drop for Red {
    fn drop(&mut self) {
        self.puerta.cerrada.store(true, Ordering::SeqCst);
        self.puerta.abiertos.lock().unwrap_or_else(PoisonError::into_inner).clear();
        (self.despertar)();
        #[cfg(unix)]
        let _ = std::fs::remove_dir_all(&self.carpeta);
    }
}

fn puerta(reglas: Reglas, anotar: Box<Anotar>) -> Arc<Puerta> {
    Arc::new(Puerta {
        reglas,
        anotar,
        cerrada: AtomicBool::new(false),
        vivas: AtomicUsize::new(0),
        abiertos: Mutex::default(),
    })
}

impl Puerta {
    fn recibir(self: &Arc<Self>, tubo: Box<dyn Tubo>) {
        if self.vivas.fetch_add(1, Ordering::SeqCst) >= CONEXIONES {
            self.vivas.fetch_sub(1, Ordering::SeqCst);
            return;
        }
        let yo = self.clone();
        thread::spawn(move || {
            let _ = yo.atender(tubo);
            yo.vivas.fetch_sub(1, Ordering::SeqCst);
        });
    }

    fn atender(self: &Arc<Self>, mut tubo: Box<dyn Tubo>) -> io::Result<()> {
        tubo.esperar(Some(PARA_PEDIR));
        let pedido = cabecera(&mut *tubo)?;
        tubo.esperar(None);
        let primera = pedido.lines().next().unwrap_or_default();
        if let Some(puerto) = primera.strip_prefix(PUERTO) {
            return self.ofrecer(puerto.trim().parse().map_err(io::Error::other)?, tubo);
        }
        let mut partes = primera.split_whitespace();
        let (metodo, a_donde) = (partes.next().unwrap_or_default(), partes.next().unwrap_or_default());
        let tunel = metodo == "CONNECT";
        let (sitio, resto) = if tunel {
            (a_donde, String::new())
        } else {
            let sin = a_donde.strip_prefix("http://").ok_or_else(|| io::Error::other("no es una petición"))?;
            let corte = sin.find(['/', '?']).unwrap_or(sin.len());
            let ruta = if sin[corte..].starts_with('/') { sin[corte..].into() } else { format!("/{}", &sin[corte..]) };
            (&sin[..corte], ruta)
        };
        let sitio = sitio.rsplit_once('@').map_or(sitio, |(_, s)| s);
        let (nombre, puerto) = match sitio.rsplit_once(':').filter(|(n, _)| !n.contains(':') || n.ends_with(']')) {
            Some((nombre, puerto)) => (nombre, puerto.parse().map_err(io::Error::other)?),
            None => (sitio, if tunel { 443 } else { 80 }),
        };
        let destino = match self.reglas.destino(nombre, puerto) {
            Ok(destino) => destino,
            Err(por_que) => {
                (self.anotar)(format!("{nombre}:{puerto}"));
                let dice = format!("Malacate no dejó conectar con {nombre}:{puerto}: {por_que}.\n");
                write!(
                    tubo,
                    "HTTP/1.1 403 Bloqueado por Malacate\r\nContent-Type: text/plain; charset=utf-8\r\n\
                     Content-Length: {}\r\nConnection: close\r\n\r\n{dice}",
                    dice.len()
                )?;
                return Ok(());
            }
        };
        let mut afuera = match destino.conectar() {
            Ok(afuera) => afuera,
            Err(e) => {
                write!(tubo, "HTTP/1.1 502 Sin respuesta\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")?;
                return Err(e);
            }
        };
        if tunel {
            tubo.write_all(b"HTTP/1.1 200 Listo\r\n\r\n")?;
        } else {
            // Una petición por conexión: la siguiente podría ser para otro sitio.
            let version = partes.next().unwrap_or("HTTP/1.1");
            let demas = pedido.lines().skip(1).filter(|l| {
                let nombre = l.split(':').next().unwrap_or_default().to_lowercase();
                !l.is_empty() && !nombre.starts_with("proxy-") && nombre != "connection" && nombre != "keep-alive"
            });
            let demas: String = demas.flat_map(|l| [l, "\r\n"]).collect();
            write!(afuera, "{metodo} {resto} {version}\r\n{demas}Connection: close\r\n\r\n")?;
        }
        unir(tubo, Box::new(afuera));
        Ok(())
    }

    /// Un programa de adentro escucha en ese puerto: aquí se escucha en el mismo, solo para este equipo.
    fn ofrecer(self: &Arc<Self>, puerto: u16, tubo: Box<dyn Tubo>) -> io::Result<()> {
        if puerto < 1024 {
            return Ok(());
        }
        let mut abiertos = self.abiertos.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(esperan) = abiertos.get(&puerto) {
            let _ = esperan.try_send(tubo);
            return Ok(());
        }
        if abiertos.len() >= ABIERTOS || self.cerrada.load(Ordering::SeqCst) {
            return Ok(());
        }
        // Si otro programa ya lo usa, se queda como está.
        let escucha = TcpListener::bind((Ipv4Addr::LOCALHOST, puerto))?;
        escucha.set_nonblocking(true)?;
        let (enviar, esperan) = sync_channel(4);
        let _ = enviar.try_send(tubo);
        abiertos.insert(puerto, enviar);
        let yo = self.clone();
        thread::spawn(move || yo.ensenar(&escucha, &esperan));
        Ok(())
    }

    fn ensenar(&self, escucha: &TcpListener, esperan: &Receiver<Box<dyn Tubo>>) {
        while !self.cerrada.load(Ordering::SeqCst) {
            let Ok((llega, _)) = escucha.accept() else {
                thread::sleep(Duration::from_millis(50));
                continue;
            };
            let _ = llega.set_nonblocking(false);
            let Ok(mut adentro) = esperan.recv_timeout(Duration::from_secs(5)) else { continue };
            thread::spawn(move || {
                // Un byte le dice al ayudante de adentro que ya hay alguien.
                if adentro.write_all(b"!").is_ok() {
                    unir(adentro, Box::new(llega));
                }
            });
        }
    }
}

#[cfg(unix)]
impl Red {
    pub const ENCHUFE: &str = "salida";

    /// En una carpeta propia, que es lo único que se monta adentro.
    pub fn abrir(reglas: Reglas, anotar: Box<Anotar>) -> io::Result<Self> {
        use std::os::unix::net::{UnixListener, UnixStream};
        static VEZ: AtomicUsize = AtomicUsize::new(0);
        // La ruta de un enchufe no puede pasar de 108 letras.
        let corredor = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).filter(|c| c.is_dir());
        let vez = VEZ.fetch_add(1, Ordering::Relaxed);
        let nombre = format!("malacate-red-{}-{vez}-{:x}", std::process::id(), ahora());
        let carpeta = corredor.unwrap_or_else(std::env::temp_dir).join(nombre);
        nucleo::crear_carpeta(&carpeta)?;
        let enchufe = carpeta.join(Self::ENCHUFE);
        let escucha = UnixListener::bind(&enchufe)?;
        let puerta = puerta(reglas, anotar);
        let suya = puerta.clone();
        thread::spawn(move || {
            for tubo in escucha.incoming() {
                if suya.cerrada.load(Ordering::SeqCst) {
                    return;
                }
                if let Ok(tubo) = tubo {
                    suya.recibir(Box::new(tubo));
                }
            }
        });
        let despertar = Box::new(move || drop(UnixStream::connect(&enchufe)));
        Ok(Self { puerta, despertar, carpeta })
    }

    pub fn carpeta(&self) -> &std::path::Path {
        &self.carpeta
    }
}

#[cfg(windows)]
impl Red {
    /// En un puerto de este equipo: es lo único a lo que el encierro de Windows deja conectarse.
    pub fn abrir_en_puerto(reglas: Reglas, anotar: Box<Anotar>) -> io::Result<(Self, u16)> {
        let escucha = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let direccion = escucha.local_addr()?;
        let puerta = puerta(reglas, anotar);
        let suya = puerta.clone();
        thread::spawn(move || {
            for llega in escucha.incoming() {
                if suya.cerrada.load(Ordering::SeqCst) {
                    return;
                }
                if let Ok(llega) = llega {
                    suya.recibir(Box::new(llega));
                }
            }
        });
        let despertar = Box::new(move || drop(TcpStream::connect_timeout(&direccion, Duration::from_secs(1))));
        Ok((Self { puerta, despertar }, direccion.port()))
    }
}

#[cfg(unix)]
/// Desde adentro: `false` si se cerró sin que nadie llegara.
pub fn alguien_llego(tubo: &mut dyn Tubo) -> bool {
    tubo.read(&mut [0u8; 1]).is_ok_and(|n| n == 1)
}

#[cfg(unix)]
/// Pide un túnel por el proxy ya conectado.
pub fn tunel(tubo: Box<dyn Tubo>, a_donde: &str) -> io::Result<Box<dyn Tubo>> {
    let mut tubo = tubo;
    write!(tubo, "CONNECT {a_donde} HTTP/1.1\r\n\r\n")?;
    let dicho = cabecera(&mut *tubo)?;
    if dicho.split_whitespace().nth(1) == Some("200") { Ok(tubo) } else { Err(io::Error::other("no se dejó")) }
}
