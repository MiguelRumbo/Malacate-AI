use crate::{ErrorBase, abrir_privado, ahora, bloquear, crear_carpeta};
use contratos::respaldos::{ClaseRespaldo, Respaldo};
use rusqlite::{Connection, OpenFlags};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const CLASES: [(ClaseRespaldo, &str); 4] = [
    (ClaseRespaldo::Diario, "diario"),
    (ClaseRespaldo::Actualizar, "actualizar"),
    (ClaseRespaldo::Volver, "volver"),
    (ClaseRespaldo::Pedido, "pedido"),
];
/// Cuántos se guardan de cada clase. Los diarios cubren una semana.
const DIARIOS: usize = 7;
const DE_LAS_DEMAS: usize = 3;
/// Menos de un día: quien abre la app cada mañana no siempre lo hace a la misma hora.
const CADA: i64 = 20 * 60 * 60 * 1000;
const BASE: &str = "malacate.sqlite";
const PENDIENTE: &str = "volver-a";

/// Lo que se quita de cada copia, como los secretos que esperan su turno en un mensaje.
pub type Limpieza = fn(&Connection) -> rusqlite::Result<()>;

/// La base de Malacate dentro de su carpeta de datos, y sus copias al lado.
#[derive(Clone)]
pub struct Respaldos {
    datos: PathBuf,
    limpieza: Limpieza,
    /// Una copia a la vez: comparten el archivo a medias.
    turno: Arc<Mutex<()>>,
}

fn archivo(e: impl std::fmt::Display) -> ErrorBase {
    ErrorBase::Archivo(e.to_string())
}

impl Respaldos {
    pub fn de(datos: &Path, limpieza: Limpieza) -> Self {
        Self { datos: datos.into(), limpieza, turno: Arc::default() }
    }

    pub fn base(&self) -> PathBuf {
        self.datos.join(BASE)
    }

    fn carpeta(&self) -> PathBuf {
        self.datos.join("respaldos")
    }

    /// Del más nuevo al más viejo. Lo que no hizo Malacate no se lista ni se toca.
    pub fn listar(&self) -> Vec<Respaldo> {
        let suyo = |e: fs::DirEntry| {
            let nombre = e.file_name().into_string().ok()?;
            let (cuando, clase) = nombre.strip_suffix(".sqlite")?.split_once('-')?;
            let clase = CLASES.iter().find(|(_, n)| *n == clase)?.0;
            let datos = e.metadata().ok().filter(fs::Metadata::is_file)?;
            Some(Respaldo { cuando: cuando.parse().ok()?, clase, tamano: datos.len(), nombre })
        };
        let carpeta = fs::read_dir(self.carpeta()).into_iter().flatten().flatten();
        let mut todos: Vec<_> = carpeta.filter_map(suyo).collect();
        todos.sort_unstable_by_key(|r| std::cmp::Reverse(r.cuando));
        todos
    }

    /// Solo uno de la lista: el nombre viene de la pantalla.
    pub fn ruta(&self, nombre: &str) -> Result<PathBuf, ErrorBase> {
        let suyo = self.listar().into_iter().find(|r| r.nombre == nombre);
        suyo.map(|r| self.carpeta().join(r.nombre)).ok_or_else(|| archivo("ese respaldo ya no está"))
    }

    /// El del día, si ya toca.
    pub fn diario(&self) -> Result<(), ErrorBase> {
        let ultimo = self.listar().into_iter().find(|r| r.clase == ClaseRespaldo::Diario).map(|r| r.cuando);
        // Uno del futuro es de cuando el reloj estaba mal: no cuenta.
        if ultimo.is_some_and(|u| (0..CADA).contains(&(ahora() - u))) {
            return Ok(());
        }
        self.hacer(ClaseRespaldo::Diario).map(drop)
    }

    /// Lee con su propia conexión: la ventana sigue respondiendo mientras copia.
    pub fn hacer(&self, clase: ClaseRespaldo) -> Result<Respaldo, ErrorBase> {
        let conexion = Connection::open_with_flags(self.base(), OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        conexion.busy_timeout(Duration::from_secs(5))?;
        self.copiar(&conexion, clase)
    }

    /// La copia no aparece en la lista hasta estar completa y revisada.
    pub fn copiar(&self, conexion: &Connection, clase: ClaseRespaldo) -> Result<Respaldo, ErrorBase> {
        let _turno = bloquear(&self.turno);
        let carpeta = self.carpeta();
        crear_carpeta(&carpeta).map_err(archivo)?;
        let a_medias = carpeta.join("a-medias");
        let copiar = || -> Result<PathBuf, ErrorBase> {
            let _ = fs::remove_file(&a_medias);
            abrir_privado(&a_medias).map_err(archivo)?;
            conexion.execute("VACUUM INTO ?1", [a_medias.to_str().ok_or_else(|| archivo("la ruta no es legible"))?])?;
            let copia = Connection::open(&a_medias)?;
            copia.pragma_update(None, "journal_mode", "MEMORY")?;
            copia.pragma_update(None, "secure_delete", "ON")?;
            (self.limpieza)(&copia)?;
            let sana: String = copia.query_row("PRAGMA quick_check(1)", [], |f| f.get(0))?;
            if sana != "ok" {
                return Err(ErrorBase::Sql(sana));
            }
            copia.close().map_err(|(_, e)| e)?;
            abrir_privado(&a_medias).and_then(|a| a.sync_all()).map_err(archivo)?;
            // Dos en el mismo milisegundo se pisarían.
            let nombre = CLASES.iter().find(|(c, _)| *c == clase).map_or("", |(_, n)| n);
            let libre = (ahora()..).map(|t| carpeta.join(format!("{t}-{nombre}.sqlite"))).find(|r| !r.exists());
            let libre = libre.unwrap_or_default();
            fs::rename(&a_medias, &libre).map_err(archivo)?;
            Ok(libre)
        };
        let nuevo = copiar().inspect_err(|_| drop(fs::remove_file(&a_medias)))?;
        self.quitar_viejos(clase);
        let nuevo = nuevo.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        self.listar().into_iter().find(|r| r.nombre == nuevo).ok_or_else(|| archivo("el respaldo no quedó guardado"))
    }

    fn quitar_viejos(&self, clase: ClaseRespaldo) {
        let guardar = if clase == ClaseRespaldo::Diario { DIARIOS } else { DE_LAS_DEMAS };
        for viejo in self.listar().into_iter().filter(|r| r.clase == clase).skip(guardar) {
            let _ = fs::remove_file(self.carpeta().join(viejo.nombre));
        }
    }

    pub fn borrar(&self, nombre: &str) -> Result<(), ErrorBase> {
        fs::remove_file(self.ruta(nombre)?).map_err(archivo)
    }

    /// Queda pedido: el cambio se hace al abrir, antes de que nadie use la base.
    pub fn pedir_volver(&self, nombre: &str) -> Result<(), ErrorBase> {
        self.ruta(nombre)?;
        let pedido = self.datos.join(PENDIENTE);
        abrir_privado(&pedido).and_then(|a| a.set_len(0)).and_then(|()| fs::write(&pedido, nombre)).map_err(archivo)
    }

    /// Si la app se corta a la mitad, la próxima vez empieza de nuevo: el pedido se borra al final.
    pub fn volver_si_se_pidio(&self) -> Result<(), ErrorBase> {
        let pedido = self.datos.join(PENDIENTE);
        let Ok(nombre) = fs::read_to_string(&pedido) else { return Ok(()) };
        let Ok(elegido) = self.ruta(&nombre) else { return fs::remove_file(&pedido).map_err(archivo) };
        let base = self.base();
        let nueva = self.datos.join("malacate.nueva");
        let _ = fs::remove_file(&nueva);
        abrir_privado(&nueva).map_err(archivo)?;
        fs::copy(&elegido, &nueva).and_then(|_| abrir_privado(&nueva)?.sync_all()).map_err(archivo)?;
        // Lo de ahora también se guarda. Una base dañada no se deja copiar: se aparta tal cual.
        if base.exists() && self.hacer(ClaseRespaldo::Volver).is_err() {
            let aparte = self.carpeta().join(format!("danada-{}", ahora()));
            crear_carpeta(&aparte).map_err(archivo)?;
            for resto in ["", "-wal", "-shm"] {
                let _ = fs::copy(self.datos.join(format!("{BASE}{resto}")), aparte.join(format!("{BASE}{resto}")));
            }
        }
        // Con el `-wal` de la otra, SQLite mezclaría las dos.
        for resto in ["-wal", "-shm"] {
            match fs::remove_file(self.datos.join(format!("{BASE}{resto}"))) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(archivo(e)),
                _ => {}
            }
        }
        fs::rename(&nueva, &base).map_err(archivo)?;
        fs::remove_file(&pedido).map_err(archivo)
    }
}
