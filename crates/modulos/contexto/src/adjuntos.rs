//! Los archivos que la persona da a las IAs: mirarlos, copiarlos y quitarlos.

use contratos::contexto::{Adjunto, Candidato, ErrorContexto, Origen};
use nucleo::{carpeta_de_trabajo, crear_carpeta, es_credencial, tapar};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Bytes.
const TOPE_ARCHIVO: u64 = 20 * 1024 * 1024;
const LARGO_ENLACE: usize = 2000;
/// Más líneas con secretos no le dicen nada nuevo a la persona.
const LINEAS: usize = 20;

/// Lo que se va a copiar.
pub struct Archivo {
    pub nombre: String,
    pub datos: Vec<u8>,
}

fn no(motivo: impl Into<String>) -> ErrorContexto {
    ErrorContexto::NoSePuede(motivo.into())
}

fn nombre(ruta: &Path) -> Result<String, ErrorContexto> {
    let nombre = ruta.file_name().and_then(|n| n.to_str());
    nombre.map(str::to_string).ok_or_else(|| no("Su nombre tiene caracteres que no puedo guardar."))
}

pub fn archivo(ruta: &Path) -> Result<Archivo, ErrorContexto> {
    let real = nucleo::ruta_real(ruta).map_err(|e| no(format!("No pude abrirlo: {e}.")))?;
    let elegido = nombre(ruta)?;
    if es_credencial(&elegido) || es_credencial(&nombre(&real)?) {
        return Err(no("Por su nombre, guarda contraseñas o llaves."));
    }
    // Abrir una tubería se quedaría esperando.
    if !real.is_file() {
        return Err(no("No es un archivo normal."));
    }
    let mut datos = Vec::new();
    let leido = fs::File::open(&real).and_then(|a| a.take(TOPE_ARCHIVO + 1).read_to_end(&mut datos));
    leido.map_err(|e| no(format!("No pude leerlo: {e}.")))?;
    if datos.len() as u64 > TOPE_ARCHIVO {
        return Err(no("Pesa más de 20 MB."));
    }
    Ok(Archivo { nombre: elegido, datos })
}

/// Nadie dice cuántos tokens ocupa un texto antes de enviarlo: 4 bytes por token es la cuenta usual.
pub fn tokens(bytes: usize) -> u32 {
    bytes.div_ceil(4) as u32
}

impl Archivo {
    pub fn texto(&self) -> Option<&str> {
        std::str::from_utf8(&self.datos).ok().filter(|t| !t.contains('\0'))
    }

    /// Líneas que parecen tener un secreto.
    pub fn secretos(&self) -> Vec<u32> {
        let Some(texto) = self.texto() else { return Vec::new() };
        let limpio = tapar(texto);
        if limpio == texto {
            return Vec::new();
        }
        let distinto = texto.bytes().zip(limpio.bytes()).take_while(|(a, b)| a == b).count();
        let primera = texto.as_bytes()[..distinto].iter().filter(|b| **b == b'\n').count();
        let sueltas = texto.lines().enumerate().skip(primera + 1).filter(|(_, l)| tapar(l) != *l).map(|(i, _)| i);
        std::iter::once(primera).chain(sueltas).take(LINEAS).map(|i| i as u32 + 1).collect()
    }
}

pub fn revisar(ruta: &Path, casa: &Path) -> Candidato {
    let visto = ruta.file_name().unwrap_or(ruta.as_os_str()).to_string_lossy().into_owned();
    let vacio = Candidato { nombre: visto, carpeta: ruta.is_dir(), tokens: None, secretos: Vec::new(), problema: None };
    if vacio.carpeta {
        return Candidato { problema: carpeta_de_trabajo(ruta, casa).err(), ..vacio };
    }
    match archivo(ruta) {
        Ok(a) => Candidato { tokens: a.texto().map(|t| tokens(t.len())), secretos: a.secretos(), ..vacio },
        Err(ErrorContexto::NoSePuede(motivo)) => Candidato { problema: Some(motivo), ..vacio },
        Err(otro) => Candidato { problema: Some(format!("{otro:?}")), ..vacio },
    }
}

/// Solo direcciones de internet, y sin contraseña dentro.
pub fn enlace(url: &str) -> Result<String, ErrorContexto> {
    let url = url.trim();
    let resto = url.strip_prefix("https://").or(url.strip_prefix("http://"));
    let servidor = resto.map(|r| r.split(['/', '?', '#']).next().unwrap_or_default()).unwrap_or_default();
    if servidor.is_empty() || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(no("Pega una dirección que empiece con https:// o http://."));
    }
    if url.len() > LARGO_ENLACE {
        return Err(ErrorContexto::MuyLargo);
    }
    if servidor.contains('@') || tapar(url) != url {
        return Err(no("Esa dirección lleva una contraseña o una llave. Pégala sin ella."));
    }
    Ok(url.into())
}

/// La carpeta de un adjunto: solo contiene ese archivo, para que leer uno no enseñe el nombre de otro.
pub fn carpeta(raiz: &Path, a: &Adjunto) -> PathBuf {
    raiz.join(a.proyecto.to_string()).join(a.id.to_string())
}

pub fn copiar(raiz: &Path, a: &Adjunto, datos: &[u8]) -> Result<(), ErrorContexto> {
    let carpeta = carpeta(raiz, a);
    let guardar = || {
        crear_carpeta(&carpeta)?;
        let archivo = fs::File::create(carpeta.join(&a.nombre))?;
        std::io::Write::write_all(&mut &archivo, datos)?;
        archivo.sync_all()
    };
    guardar().map_err(|e| no(format!("No pude guardar la copia: {e}.")))
}

/// Dónde lo lee una IA. `None` si ya no está o es un enlace.
pub fn ruta(raiz: &Path, a: &Adjunto) -> Option<PathBuf> {
    match &a.origen {
        Origen::Archivo => nucleo::ruta_real(carpeta(raiz, a).join(&a.nombre)).ok(),
        Origen::Carpeta { ruta } => nucleo::ruta_real(ruta).ok().filter(|r| r.is_dir()),
        Origen::Enlace { .. } => None,
    }
}

/// `None` si no es texto o ya no está.
pub fn contenido(raiz: &Path, a: &Adjunto) -> Option<String> {
    let datos = fs::read(ruta(raiz, a).filter(|r| r.is_file())?).ok()?;
    String::from_utf8(datos).ok()
}
