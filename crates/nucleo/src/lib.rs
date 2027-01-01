//! Base de datos, avisos, candado y reloj que comparten los módulos.

mod a_la_vez;
mod afuera;
mod ajustes;
mod avisos;
mod base;
mod cabecera;
mod candado;
mod carpetas;
mod comando;
mod equipo;
mod jsonc;
mod nombres;
mod nube;
mod plugins;
mod procesos;
mod programas;
mod registros;
mod respaldos;
mod secretos;
mod turnos;

pub use a_la_vez::a_la_vez;
pub use afuera::{abrir_afuera, se_puede_abrir};
pub use ajustes::{guardar_ajustes, leer_ajustes};
pub use avisos::Avisos;
pub use base::{Base, ErrorBase};
pub use cabecera::{cabecera, campo};
pub use candado::{Candado, ErrorCandado, candado};
pub use carpetas::{carpeta_de_trabajo, ruta_real};
pub use comando::{FalloComando, correr_comando};
pub use equipo::leer_equipo;
pub use jsonc::sin_comentarios;
pub use nombres::{es_credencial, es_protegida};
pub use nube::{de_la_nube, nube_leida, ver_en_la_nube};
pub use plugins::{
    Plugin, catalogos_de_claude, de_la_cuenta_de_claude, plugins_de_antigravity, plugins_de_claude, plugins_de_codex,
    plugins_de_copilot,
};
pub use procesos::{buscar_programa, colgar, cortar, cortar_grupo, en_su_grupo, sin_consola};
pub use programas::{Dicho, NoCorrio, correr_programa};
pub use registros::{cuando_fue, por_lineas};
pub use respaldos::{Limpieza, Respaldos};
pub use rusqlite;
pub use secretos::tapar;
pub use turnos::{DeQuien, Entrada, Turnos, pesado};

use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

/// Milisegundos Unix.
pub fn ahora() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

// Un pánico de otro hilo no debe tumbar la app entera.
fn bloquear<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Reemplaza el archivo entero o lo deja como estaba. Solo la persona puede leerlo.
pub fn escribir_privado(ruta: &Path, datos: &[u8]) -> io::Result<()> {
    if let Some(carpeta) = ruta.parent() {
        crear_carpeta(carpeta)?;
    }
    let nuevo = ruta.with_extension("nuevo");
    // Uno que quedó a medias pudo nacer con otro permiso.
    match std::fs::remove_file(&nuevo) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let mut archivo = abrir_privado(&nuevo)?;
    archivo.write_all(datos)?;
    archivo.sync_all()?;
    drop(archivo);
    std::fs::rename(&nuevo, ruta)
}

/// Solo la persona puede entrar.
pub fn crear_carpeta(carpeta: &Path) -> io::Result<()> {
    let mut constructor = DirBuilder::new();
    constructor.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut constructor, 0o700);
    constructor.create(carpeta)
}

// Nace ya privado: cambiar el modo después dejaría un momento en que otros lo leen.
fn abrir_privado(archivo: &Path) -> io::Result<File> {
    let mut opciones = OpenOptions::new();
    opciones.write(true).create(true).truncate(false);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opciones, 0o600);
    opciones.open(archivo)
}
