use crate::{abrir_privado, bloquear, crear_carpeta};
use rusqlite::{Connection, OptionalExtension};
use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Antes = Box<dyn FnOnce(&Connection) -> Result<(), ErrorBase> + Send>;

#[derive(Clone)]
pub struct Base(Arc<Mutex<Connection>>, Arc<Mutex<Option<Antes>>>);

#[derive(Debug, Clone, PartialEq)]
pub enum ErrorBase {
    /// La guardó una versión más nueva de la app.
    MasNueva {
        modulo: String,
    },
    Sql(String),
    Archivo(String),
}

impl fmt::Display for ErrorBase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MasNueva { modulo } => write!(f, "los datos de «{modulo}» son de una versión más nueva de la app"),
            Self::Sql(causa) => write!(f, "error en la base de datos: {causa}"),
            Self::Archivo(causa) => write!(f, "no se pudo abrir la base de datos: {causa}"),
        }
    }
}

impl std::error::Error for ErrorBase {}

impl From<rusqlite::Error> for ErrorBase {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error.to_string())
    }
}

impl Base {
    pub fn abrir(archivo: &Path) -> Result<Base, ErrorBase> {
        if let Some(carpeta) = archivo.parent() {
            crear_carpeta(carpeta).map_err(|e| ErrorBase::Archivo(e.to_string()))?;
        }
        // SQLite copia el modo de este archivo a los -wal y -shm.
        abrir_privado(archivo).map_err(|e| ErrorBase::Archivo(e.to_string()))?;
        let conexion = Connection::open(archivo)?;
        conexion.busy_timeout(Duration::from_secs(5))?;
        conexion.pragma_update(None, "journal_mode", "WAL")?;
        conexion.pragma_update(None, "foreign_keys", "ON")?;
        conexion.pragma_update(None, "synchronous", "FULL")?;
        // Lo borrado o tapado no queda en el archivo; del `-wal` lo quita `limpiar`.
        conexion.pragma_update(None, "secure_delete", "ON")?;
        Ok(Base(Arc::new(Mutex::new(conexion)), Arc::default()))
    }

    /// Se corre una vez, justo antes del primer paso que cambie datos que ya existían. Si falla, no se cambia nada.
    pub fn antes_de_cambiar(&self, hacer: impl FnOnce(&Connection) -> Result<(), ErrorBase> + Send + 'static) {
        *bloquear(&self.1) = Some(Box::new(hacer));
    }

    /// Aplica los pasos que falten. La posición de cada paso es su versión: solo se agregan al final.
    pub fn migrar(&self, modulo: &str, pasos: &[&str]) -> Result<(), ErrorBase> {
        let mut conexion = bloquear(&self.0);
        conexion.execute_batch("CREATE TABLE IF NOT EXISTS migraciones (modulo TEXT PRIMARY KEY, version INTEGER)")?;
        let version: u32 = conexion
            .query_row("SELECT version FROM migraciones WHERE modulo = ?1", [modulo], |fila| fila.get(0))
            .optional()?
            .unwrap_or(0);
        let version = version as usize;
        if version > pasos.len() {
            return Err(ErrorBase::MasNueva { modulo: modulo.into() });
        }
        if (1..pasos.len()).contains(&version)
            && let Some(antes) = bloquear(&self.1).take()
        {
            antes(&conexion)?;
        }
        for (indice, paso) in pasos.iter().enumerate().skip(version) {
            let cambio = conexion.transaction()?;
            cambio.execute_batch(paso)?;
            cambio.execute("INSERT OR REPLACE INTO migraciones VALUES (?1, ?2)", (modulo, indice as i64 + 1))?;
            cambio.commit()?;
        }
        Ok(())
    }

    /// Vacía el `-wal`, donde sigue escrito lo que se acaba de borrar o tapar.
    pub fn limpiar(&self) -> Result<(), ErrorBase> {
        self.con(|c| c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(())))
    }

    pub fn con<T>(&self, f: impl FnOnce(&mut Connection) -> rusqlite::Result<T>) -> Result<T, ErrorBase> {
        Ok(f(&mut bloquear(&self.0))?)
    }
}
