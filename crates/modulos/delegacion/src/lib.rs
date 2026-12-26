//! La herramienta con la que una IA pide ayudantes. Ver el ADR 0016.

mod filtro;
mod herramientas;
mod puente;

pub use filtro::filtro;
pub use puente::puente;

use contratos::delegacion::*;
use contratos::motores::{Filtro, PorWeb, ServidorAyudantes};
use serde_json::{Value, json};
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Bytes de un mensaje, sin su salto de línea.
const MAXIMO: usize = 1 << 20;
const CONEXIONES: usize = 64;
/// El puente manda la llave nada más conectar: quien tarda más no es él, y ocupa un lugar.
const PLAZO_LLAVE: Duration = Duration::from_secs(2);
/// Para leer el mensaje y, aparte, para escribir la respuesta.
const PLAZO: Duration = Duration::from_secs(10);

/// Para qué sirve una llave.
#[derive(Clone, Copy, PartialEq)]
enum Para {
    Pedir(Alcance),
    /// Solo pregunta si algo procede (ADR 0045).
    Filtrar,
}

/// Sin `Debug`: lleva la llave.
struct Viva {
    hilo: i64,
    para: Para,
    llave: String,
    archivo: PathBuf,
}

#[derive(Default)]
struct Interno {
    /// Una por hilo para pedir y otra para filtrar.
    llaves: Mutex<Vec<Viva>>,
    ayudantes: OnceLock<Weak<dyn Ayudantes>>,
    apagado: AtomicBool,
    conexiones: AtomicUsize,
}

pub struct ModuloDelegacion {
    interno: Arc<Interno>,
    direccion: SocketAddr,
    carpeta: PathBuf,
    programa: PathBuf,
    archivos: AtomicU64,
    escucha: Option<JoinHandle<()>>,
}

impl ModuloDelegacion {
    /// `programa` es el que la CLI abre como puente: el propio de Malacate.
    pub fn abrir(datos: &Path, programa: PathBuf) -> io::Result<Self> {
        let carpeta = std::path::absolute(datos)?.join("llaves");
        preparar(&carpeta)?;
        let servidor = TcpListener::bind(("127.0.0.1", 0))?;
        let direccion = servidor.local_addr()?;
        let interno = Arc::new(Interno::default());
        let suyo = interno.clone();
        let escucha = thread::Builder::new().name("delegacion".into()).spawn(move || escuchar(&servidor, &suyo))?;
        let archivos = AtomicU64::new(0);
        Ok(Self { interno, direccion, carpeta, programa, archivos, escucha: Some(escucha) })
    }
}

/// Crea la carpeta de las llaves, solo de la persona, y quita las que quedaran.
fn preparar(carpeta: &Path) -> io::Result<()> {
    fs::create_dir_all(carpeta)?;
    // Por un enlace se borraría y se escribiría en otra parte.
    if !fs::symlink_metadata(carpeta)?.is_dir() {
        return Err(io::Error::other("la carpeta de las llaves es un enlace"));
    }
    #[cfg(unix)]
    fs::set_permissions(carpeta, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    for entrada in fs::read_dir(carpeta)? {
        let entrada = entrada?;
        // De un enlace se quita el enlace, no su destino.
        if !entrada.file_type()?.is_dir() {
            fs::remove_file(entrada.path())?;
        }
    }
    Ok(())
}

fn crear(archivo: &Path, texto: &str) -> io::Result<()> {
    let mut opciones = fs::OpenOptions::new();
    opciones.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opciones, 0o600);
    let mut nuevo = opciones.open(archivo)?;
    nuevo.write_all(texto.as_bytes()).inspect_err(|_| _ = fs::remove_file(archivo))
}

impl ModuloDelegacion {
    /// La anterior del hilo para lo mismo deja de servir.
    fn crear_llave(&self, hilo: i64, para: Para) -> Option<(PathBuf, String)> {
        let mut azar = [0; 32];
        getrandom::fill(&mut azar).ok()?;
        let llave: String = azar.iter().map(|b| format!("{b:02x}")).collect();
        let archivo = self.carpeta.join(format!("{hilo}-{}", self.archivos.fetch_add(1, Ordering::Relaxed)));
        archivo.to_str()?;
        crear(&archivo, &format!("{}\n{llave}\n", self.direccion.port())).ok()?;
        let misma = |v: &Viva| v.hilo == hilo && (v.para == Para::Filtrar) == (para == Para::Filtrar);
        self.interno.quitar(misma);
        self.interno.llaves().push(Viva { hilo, para, llave: llave.clone(), archivo: archivo.clone() });
        Some((archivo, llave))
    }
}

impl Delegacion for ModuloDelegacion {
    fn abrir(&self, hilo: i64, alcance: Alcance) -> Option<ServidorAyudantes> {
        self.interno.quitar(|v| v.hilo == hilo && v.para != Para::Filtrar);
        let (archivo, llave) = self.crear_llave(hilo, Para::Pedir(alcance))?;
        Some(ServidorAyudantes {
            nombre: "malacate".into(),
            programa: self.programa.clone(),
            argumentos: vec!["ayudantes".into(), archivo.to_string_lossy().into_owned()],
            llave: Some(archivo),
            web: Some(PorWeb { url: format!("http://127.0.0.1:{}/mcp", self.direccion.port()), llave }),
        })
    }

    fn filtro(&self, hilo: i64) -> Option<Filtro> {
        let (llave, _) = self.crear_llave(hilo, Para::Filtrar)?;
        let argumentos = vec!["filtro".into(), llave.to_string_lossy().into_owned()];
        Some(Filtro { programa: self.programa.clone(), argumentos, llave })
    }

    fn cerrar(&self, hilo: i64) {
        self.interno.quitar(|v| v.hilo == hilo);
    }

    fn conectar(&self, ayudantes: Weak<dyn Ayudantes>) {
        let _ = self.interno.ayudantes.set(ayudantes);
    }
}

impl Drop for ModuloDelegacion {
    fn drop(&mut self) {
        self.interno.apagado.store(true, Ordering::SeqCst);
        // Una conexión propia despierta a quien espera la siguiente.
        if TcpStream::connect_timeout(&self.direccion, Duration::from_secs(1)).is_ok()
            && let Some(escucha) = self.escucha.take()
        {
            let _ = escucha.join();
        }
        self.interno.quitar(|_| true);
    }
}

fn escuchar(servidor: &TcpListener, interno: &Arc<Interno>) {
    for conexion in servidor.incoming() {
        if interno.apagado.load(Ordering::SeqCst) {
            return;
        }
        // Sin descriptores libres fallaría sin parar.
        let Ok(conexion) = conexion else {
            thread::sleep(Duration::from_millis(100));
            continue;
        };
        if interno.conexiones.fetch_add(1, Ordering::SeqCst) >= CONEXIONES {
            interno.conexiones.fetch_sub(1, Ordering::SeqCst);
            continue;
        }
        let lugar = Lugar(interno.clone());
        // Si no hay hilo, se sueltan la conexión y su lugar.
        let _ = thread::Builder::new().spawn(move || lugar.0.atender(&conexion));
    }
}

/// Se devuelve aunque quien atiende se caiga.
struct Lugar(Arc<Interno>);

impl Drop for Lugar {
    fn drop(&mut self) {
        self.0.conexiones.fetch_sub(1, Ordering::SeqCst);
    }
}

/// El plazo es del total: un tiempo por lectura deja alargarlo mandando de a un byte.
struct ConPlazo<'a> {
    conexion: &'a TcpStream,
    hasta: Instant,
}

impl ConPlazo<'_> {
    fn queda(&self) -> io::Result<Duration> {
        let queda = self.hasta.saturating_duration_since(Instant::now());
        if queda.is_zero() { Err(io::ErrorKind::TimedOut.into()) } else { Ok(queda) }
    }
}

impl Read for ConPlazo<'_> {
    fn read(&mut self, destino: &mut [u8]) -> io::Result<usize> {
        self.conexion.set_read_timeout(Some(self.queda()?))?;
        self.conexion.read(destino)
    }
}

impl Write for ConPlazo<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.conexion.set_write_timeout(Some(self.queda()?))?;
        self.conexion.write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Una línea de hasta `maximo` bytes, sin su salto. `None` si no llegó completa.
fn linea(entrada: &mut impl BufRead, maximo: usize) -> Option<Vec<u8>> {
    let mut linea = Vec::new();
    entrada.take(maximo as u64 + 1).read_until(b'\n', &mut linea).ok()?;
    (linea.pop() == Some(b'\n')).then_some(linea)
}

impl Interno {
    fn llaves(&self) -> MutexGuard<'_, Vec<Viva>> {
        self.llaves.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn quitar(&self, cuales: impl Fn(&Viva) -> bool) {
        self.llaves().retain(|v| {
            let sale = cuales(v);
            if sale {
                let _ = fs::remove_file(&v.archivo);
            }
            !sale
        });
    }

    /// Quién es el dueño de una llave viva.
    fn dueno(&self, llave: &[u8]) -> Option<(i64, Para)> {
        // Se compara entera: el tiempo no dice cuánto se acertó.
        let igual = |viva: &str| {
            viva.len() == llave.len() && viva.bytes().zip(llave).fold(0, |resto, (a, b)| resto | (a ^ b)) == 0
        };
        self.llaves().iter().find(|v| igual(&v.llave)).map(|v| (v.hilo, v.para))
    }

    /// El puente ya lo leyó. Si siguiera ahí, un programa que lance otra IA podría usar esa llave. El filtro se abre de
    /// nuevo en cada acción: el suyo se queda hasta el final.
    fn quitar_archivo(&self, hilo: i64) {
        for viva in self.llaves().iter().filter(|v| v.hilo == hilo && v.para != Para::Filtrar) {
            let _ = fs::remove_file(&viva.archivo);
        }
    }

    /// Una conexión, un mensaje: la llave, el mensaje y, si toca, una línea de respuesta.
    fn atender(&self, conexion: &TcpStream) {
        let mut entrada = BufReader::new(ConPlazo { conexion, hasta: Instant::now() + PLAZO_LLAVE });
        let Some(primera) = linea(&mut entrada, 64) else { return };
        if primera.ends_with(b" HTTP/1.1\r") {
            return self.por_web(conexion, &mut entrada, &primera);
        }
        let Some(llave) = Some(primera).filter(|l| self.dueno(l).is_some()) else { return };
        entrada.get_mut().hasta = Instant::now() + PLAZO;
        let Some(mensaje) = linea(&mut entrada, MAXIMO) else { return };
        // Se mira otra vez: el turno pudo terminar mientras llegaba.
        let Some((hilo, para)) = self.dueno(&llave) else { return };
        let Some(respuesta) = self.contestar(hilo, para, &mensaje) else { return };
        let mut salida = ConPlazo { conexion, hasta: Instant::now() + PLAZO };
        let _ = salida.write_all(format!("{respuesta}\n").as_bytes());
    }

    fn contestar(&self, hilo: i64, para: Para, mensaje: &[u8]) -> Option<Value> {
        let ayudantes = self.ayudantes.get().and_then(Weak::upgrade);
        match para {
            Para::Pedir(alcance) => {
                self.quitar_archivo(hilo);
                herramientas::contestar(ayudantes.as_deref(), hilo, alcance, mensaje)
            }
            Para::Filtrar => {
                let dicho = std::str::from_utf8(mensaje).ok()?;
                let resultado = ayudantes?.filtrar(hilo, dicho);
                Some(resultado.map_or_else(|no| json!({"no": no}), |()| json!({"si": true})))
            }
        }
    }

    /// Lo mismo por HTTP: Codex encerrado en Windows no puede abrir el puente. Una petición por conexión.
    fn por_web(&self, conexion: &TcpStream, entrada: &mut BufReader<ConPlazo>, primera: &[u8]) {
        entrada.get_mut().hasta = Instant::now() + PLAZO;
        let (mut llave, mut largo) = (Vec::new(), 0);
        for _ in 0..100 {
            let Some(dicha) = linea(entrada, 8192) else { return };
            let dicha = String::from_utf8_lossy(&dicha).trim().to_string();
            if dicha.is_empty() {
                break;
            }
            let Some((nombre, valor)) = dicha.split_once(':') else { return };
            match nombre.to_lowercase().as_str() {
                "authorization" => llave = valor.trim().trim_start_matches("Bearer ").as_bytes().to_vec(),
                "content-length" => largo = valor.trim().parse().unwrap_or(usize::MAX),
                _ => {}
            }
        }
        let decir = |estado: &str, cuerpo: &str| {
            let mut salida = ConPlazo { conexion, hasta: Instant::now() + PLAZO };
            let tipo = "Content-Type: application/json\r\nConnection: close";
            let _ = write!(salida, "HTTP/1.1 {estado}\r\n{tipo}\r\nContent-Length: {}\r\n\r\n{cuerpo}", cuerpo.len());
        };
        let Some((hilo, para @ Para::Pedir(_))) = self.dueno(&llave) else { return decir("401 Unauthorized", "") };
        if !primera.starts_with(b"POST /mcp ") {
            return decir("405 Method Not Allowed", "");
        }
        if largo > MAXIMO {
            return decir("413 Content Too Large", "");
        }
        let mut mensaje = vec![0; largo];
        if entrada.read_exact(&mut mensaje).is_err() {
            return;
        }
        match self.contestar(hilo, para, &mensaje) {
            Some(respuesta) => decir("200 OK", &respuesta.to_string()),
            None => decir("202 Accepted", ""),
        }
    }
}

#[cfg(test)]
mod pruebas;
