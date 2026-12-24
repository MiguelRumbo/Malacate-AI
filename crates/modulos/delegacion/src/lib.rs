//! La herramienta con la que una IA pide ayudantes. Ver el ADR 0016.

mod herramientas;
mod puente;

pub use puente::puente;

use contratos::delegacion::*;
use contratos::motores::ServidorAyudantes;
use std::collections::HashMap;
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
const CONEXIONES: usize = 32;
/// El puente manda la llave nada más conectar: quien tarda más no es él, y ocupa un lugar.
const PLAZO_LLAVE: Duration = Duration::from_secs(2);
/// Para leer el mensaje y, aparte, para escribir la respuesta.
const PLAZO: Duration = Duration::from_secs(10);

/// Sin `Debug`: lleva la llave.
struct Viva {
    llave: String,
    alcance: Alcance,
    archivo: PathBuf,
}

#[derive(Default)]
struct Interno {
    /// Por hilo.
    llaves: Mutex<HashMap<i64, Viva>>,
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

impl Delegacion for ModuloDelegacion {
    fn abrir(&self, hilo: i64, alcance: Alcance) -> Option<ServidorAyudantes> {
        self.cerrar(hilo);
        let mut azar = [0; 32];
        getrandom::fill(&mut azar).ok()?;
        let llave: String = azar.iter().map(|b| format!("{b:02x}")).collect();
        let archivo = self.carpeta.join(format!("{hilo}-{}", self.archivos.fetch_add(1, Ordering::Relaxed)));
        let argumentos = vec!["ayudantes".to_string(), archivo.to_str()?.to_string()];
        crear(&archivo, &format!("{}\n{llave}\n", self.direccion.port())).ok()?;
        let viva = Viva { llave, alcance, archivo: archivo.clone() };
        if let Some(anterior) = self.interno.llaves().insert(hilo, viva) {
            let _ = fs::remove_file(anterior.archivo);
        }
        let programa = self.programa.clone();
        Some(ServidorAyudantes { nombre: "malacate".into(), programa, argumentos, llave: Some(archivo) })
    }

    fn cerrar(&self, hilo: i64) {
        if let Some(viva) = self.interno.llaves().remove(&hilo) {
            let _ = fs::remove_file(viva.archivo);
        }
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
        for (_, viva) in self.interno.llaves().drain() {
            let _ = fs::remove_file(viva.archivo);
        }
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
    fn llaves(&self) -> MutexGuard<'_, HashMap<i64, Viva>> {
        self.llaves.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Quién es el dueño de una llave viva.
    fn dueno(&self, llave: &[u8]) -> Option<(i64, Alcance)> {
        // Se compara entera: el tiempo no dice cuánto se acertó.
        let igual = |viva: &str| {
            viva.len() == llave.len() && viva.bytes().zip(llave).fold(0, |resto, (a, b)| resto | (a ^ b)) == 0
        };
        self.llaves().iter().find(|(_, v)| igual(&v.llave)).map(|(hilo, v)| (*hilo, v.alcance))
    }

    /// El puente ya lo leyó. Si siguiera ahí, un programa que lance otra IA podría usar esa llave.
    fn quitar_archivo(&self, hilo: i64) {
        if let Some(viva) = self.llaves().get(&hilo) {
            let _ = fs::remove_file(&viva.archivo);
        }
    }

    /// Una conexión, un mensaje: la llave, el mensaje y, si toca, una línea de respuesta.
    fn atender(&self, conexion: &TcpStream) {
        let mut entrada = BufReader::new(ConPlazo { conexion, hasta: Instant::now() + PLAZO_LLAVE });
        let Some(llave) = linea(&mut entrada, 64).filter(|l| self.dueno(l).is_some()) else { return };
        entrada.get_mut().hasta = Instant::now() + PLAZO;
        let Some(mensaje) = linea(&mut entrada, MAXIMO) else { return };
        // Se mira otra vez: el turno pudo terminar mientras llegaba.
        let Some((hilo, alcance)) = self.dueno(&llave) else { return };
        self.quitar_archivo(hilo);
        let ayudantes = self.ayudantes.get().and_then(Weak::upgrade);
        let Some(respuesta) = herramientas::contestar(ayudantes.as_deref(), hilo, alcance, &mensaje) else { return };
        let mut salida = ConPlazo { conexion, hasta: Instant::now() + PLAZO };
        let _ = salida.write_all(format!("{respuesta}\n").as_bytes());
    }
}

#[cfg(test)]
mod pruebas;
