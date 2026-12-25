//! Conexiones a bases de datos de la persona (ADR 0044). La contraseña solo vive en la memoria, y lo que «solo lee»
//! corre de forma que la base misma no deje cambiar nada.

mod archivo;
mod dynamo;
mod ia;
mod leer;
mod servidor;

use contratos::bases::*;
use contratos::credenciales::Secreto;
use contratos::extensiones::{AccesoIa, Encendida};
use nucleo::rusqlite::{self, OptionalExtension, Row};
use nucleo::{Base, ErrorBase, ruta_real, tapar};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const PASOS: &[&str] = &["CREATE TABLE bases_conexiones (
    id INTEGER PRIMARY KEY AUTOINCREMENT, nombre TEXT NOT NULL UNIQUE COLLATE NOCASE,
    donde TEXT NOT NULL, solo_lectura INTEGER NOT NULL, ia INTEGER NOT NULL DEFAULT 0)"];
const NOMBRE: usize = 60;
const DATO: usize = 255;
const TEXTO: usize = 256 * 1024;
const FILAS: usize = 500;
const CELDA: usize = 5_000;
const PARA_LEER: Duration = Duration::from_secs(60);
/// Cortar un cambio a medias lo deshace: se le da más tiempo, y la persona lo puede detener.
const PARA_CAMBIAR: Duration = Duration::from_secs(10 * 60);

type R<T> = Result<T, ErrorBases>;

struct Pedido {
    texto: String,
    lee: bool,
    tope: usize,
    limite: Duration,
    detener: Arc<AtomicBool>,
}

impl Pedido {
    fn para_leer(texto: &str) -> Self {
        Self { texto: texto.into(), lee: true, tope: FILAS, limite: PARA_LEER, detener: Arc::default() }
    }
}

/// `true`: se cortó.
fn recortar(texto: &str, letras: usize) -> (String, bool) {
    match texto.char_indices().nth(letras) {
        Some((donde, _)) => (format!("{}…", &texto[..donde]), true),
        None => (texto.into(), false),
    }
}

pub struct ModuloBases {
    base: Base,
    encendida: Encendida,
    /// Donde Malacate guarda lo suyo: ahí no se abre nada.
    datos: PathBuf,
    abiertas: Mutex<HashMap<i64, Option<Arc<Secreto>>>>,
    corriendo: Mutex<Vec<(i64, Arc<AtomicBool>)>>,
}

fn bloquear<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn de_base(error: ErrorBase) -> ErrorBases {
    ErrorBases::Base(error.to_string())
}

fn leer_fila(fila: &Row<'_>) -> rusqlite::Result<(i64, FichaBase, AccesoIa)> {
    let donde: String = fila.get(2)?;
    let donde = serde_json::from_str(&donde)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(2, rusqlite::types::Type::Text, Box::new(e)))?;
    let ia = match fila.get(4)? {
        1 => AccesoIa::Leer,
        2 => AccesoIa::Cambiar,
        _ => AccesoIa::Nada,
    };
    Ok((fila.get(0)?, FichaBase { nombre: fila.get(1)?, donde, solo_lectura: fila.get(3)? }, ia))
}

const CAMPOS: &str = "id, nombre, donde, solo_lectura, ia";

fn mal<T>(cual: &str) -> R<T> {
    Err(ErrorBases::DatoInvalido(cual.into()))
}

fn revisar(ficha: &FichaBase, datos: &Path) -> R<FichaBase> {
    let nombre = ficha.nombre.trim();
    if nombre.is_empty() {
        return Err(ErrorBases::NombreVacio);
    }
    if nombre.chars().count() > NOMBRE {
        return Err(ErrorBases::MuyLargo);
    }
    if nombre.chars().any(char::is_control) || tapar(nombre) != nombre {
        return mal("nombre");
    }
    let mut ficha = FichaBase { nombre: nombre.into(), ..ficha.clone() };
    match &mut ficha.donde {
        DondeBase::Servidor { servidor, puerto, base, usuario, .. } => {
            for dato in [&mut *servidor, &mut *base, &mut *usuario] {
                *dato = dato.trim().into();
                if dato.len() > DATO {
                    return Err(ErrorBases::MuyLargo);
                }
            }
            // Ni una dirección completa, que podría traer la contraseña, ni un enchufe del sistema.
            let vale = |c: char| c.is_ascii_alphanumeric() || ".-_:".contains(c);
            if servidor.is_empty() || !servidor.chars().all(vale) {
                return mal("servidor");
            }
            if *puerto == 0 {
                return mal("puerto");
            }
            if usuario.is_empty() || usuario.contains('\0') {
                return mal("usuario");
            }
            if base.contains('\0') {
                return mal("base");
            }
        }
        DondeBase::Archivo { ruta } => {
            let real = ruta_real(&*ruta).ok().filter(|r| ruta.is_absolute() && r.is_file());
            *ruta = real.ok_or(ErrorBases::DatoInvalido("ruta".into()))?;
            if ruta.starts_with(datos) {
                return Err(ErrorBases::DeMalacate);
            }
        }
        DondeBase::Dynamo { perfil, region, local } => {
            for dato in [&mut *perfil, &mut *region, &mut *local] {
                *dato = dato.trim().into();
            }
            if !dynamo::perfil_valido(perfil) {
                return mal("perfil");
            }
            if !dynamo::region_valida(region) {
                return mal("region");
            }
            if !dynamo::local_valida(local) {
                return mal("local");
            }
        }
    }
    Ok(ficha)
}

impl ModuloBases {
    pub fn abrir(base: Base, datos: &Path, encendida: Encendida) -> Result<Self, String> {
        base.migrar("bases", PASOS).map_err(|e| e.to_string())?;
        let datos = ruta_real(datos).unwrap_or(datos.into());
        Ok(Self { base, encendida, datos, abiertas: Mutex::default(), corriendo: Mutex::default() })
    }

    fn prendida(&self) -> R<()> {
        if (self.encendida)() { Ok(()) } else { Err(ErrorBases::Apagada) }
    }

    fn una(&self, id: i64) -> R<(FichaBase, AccesoIa)> {
        let leer = format!("SELECT {CAMPOS} FROM bases_conexiones WHERE id = ?1");
        let fila = self.base.con(|c| c.query_row(&leer, [id], leer_fila).optional()).map_err(de_base)?;
        fila.map(|(_, ficha, ia)| (ficha, ia)).ok_or(ErrorBases::NoExiste)
    }

    /// A dónde lleva y con qué contraseña, si la persona ya la abrió.
    fn sesion(&self, id: i64) -> R<(FichaBase, Option<Arc<Secreto>>)> {
        self.prendida()?;
        let (ficha, _) = self.una(id)?;
        let clave = bloquear(&self.abiertas).get(&id).cloned().ok_or(ErrorBases::Cerrada)?;
        // Pudo cambiar en el disco desde que se guardó: por ejemplo, un enlace que ahora lleva a otro lado.
        Ok((revisar(&ficha, &self.datos)?, clave))
    }

    fn correr(&self, id: i64, pedido: &Pedido) -> R<Filas> {
        let (ficha, clave) = self.sesion(id)?;
        bloquear(&self.corriendo).push((id, pedido.detener.clone()));
        let empezo = Instant::now();
        let salida = match &ficha.donde {
            DondeBase::Servidor { .. } => {
                servidor::consultar(&ficha.donde, clave.as_deref().map(Secreto::leer), pedido)
            }
            DondeBase::Archivo { ruta } => archivo::consultar(ruta, pedido),
            DondeBase::Dynamo { .. } => dynamo::consultar(&ficha.donde, pedido),
        };
        bloquear(&self.corriendo).retain(|(_, d)| !Arc::ptr_eq(d, &pedido.detener));
        salida.map(|filas| Filas { tardo: empezo.elapsed().as_millis() as u64, ..filas })
    }

    /// Decide si se puede y cómo. `confirmada`: la persona dijo que sí a cambiar.
    fn pedido(&self, id: i64, texto: &str, confirmada: bool) -> R<Pedido> {
        self.prendida()?;
        if texto.trim().is_empty() {
            return Err(ErrorBases::ConsultaVacia);
        }
        if texto.len() > TEXTO {
            return Err(ErrorBases::MuyLargo);
        }
        let (ficha, _) = self.una(id)?;
        if leer::solo_lee(texto) {
            return Ok(Pedido::para_leer(texto));
        }
        if ficha.solo_lectura {
            let junta = leer::varias(texto) && texto.split(';').all(|p| p.trim().is_empty() || leer::solo_lee(p));
            return Err(if junta { ErrorBases::UnaALaVez } else { ErrorBases::SoloLectura });
        }
        if !confirmada {
            return Err(ErrorBases::PideConfirmar);
        }
        Ok(Pedido { lee: false, limite: PARA_CAMBIAR, ..Pedido::para_leer(texto) })
    }
}

impl Bases for ModuloBases {
    fn conexiones(&self) -> R<Vec<Conexion>> {
        self.prendida()?;
        let leer = format!("SELECT {CAMPOS} FROM bases_conexiones ORDER BY nombre");
        let filas = self.base.con(|c| c.prepare(&leer)?.query_map([], leer_fila)?.collect::<Result<Vec<_>, _>>());
        let abiertas = bloquear(&self.abiertas);
        let una = |(id, ficha, ia)| Conexion { id, ficha, ia, abierta: abiertas.contains_key(&id) };
        Ok(filas.map_err(de_base)?.into_iter().map(una).collect())
    }

    fn guardar(&self, id: Option<i64>, ficha: &FichaBase) -> R<i64> {
        self.prendida()?;
        let ficha = revisar(ficha, &self.datos)?;
        let donde = serde_json::to_string(&ficha.donde).map_err(|e| ErrorBases::Base(e.to_string()))?;
        let otra = "SELECT EXISTS (SELECT 1 FROM bases_conexiones WHERE nombre = ?1 AND id IS NOT ?2)";
        if self.base.con(|c| c.query_row(otra, (&ficha.nombre, id), |f| f.get(0))).map_err(de_base)? {
            return Err(ErrorBases::YaEsta);
        }
        let Some(id) = id else {
            let crear = "INSERT INTO bases_conexiones (nombre, donde, solo_lectura) VALUES (?1, ?2, ?3)";
            return self
                .base
                .con(|c| c.execute(crear, (&ficha.nombre, donde, ficha.solo_lectura)).map(|_| c.last_insert_rowid()))
                .map_err(de_base);
        };
        let (antes, ia) = self.una(id)?;
        let mueve = antes.donde != ficha.donde;
        let ia = match ia {
            // La persona prestó otra base, no esta.
            _ if mueve => AccesoIa::Nada,
            AccesoIa::Cambiar if ficha.solo_lectura => AccesoIa::Leer,
            igual => igual,
        };
        if mueve {
            self.cerrar(id)?;
        }
        let cambiar = "UPDATE bases_conexiones SET nombre = ?1, donde = ?2, solo_lectura = ?3, ia = ?4 WHERE id = ?5";
        let datos = (&ficha.nombre, donde, ficha.solo_lectura, ia as i64, id);
        self.base.con(|c| c.execute(cambiar, datos)).map_err(de_base)?;
        Ok(id)
    }

    fn quitar(&self, id: i64) -> R<()> {
        self.cerrar(id)?;
        let quitadas = self.base.con(|c| c.execute("DELETE FROM bases_conexiones WHERE id = ?1", [id]));
        if quitadas.map_err(de_base)? == 0 { Err(ErrorBases::NoExiste) } else { Ok(()) }
    }

    fn prestar(&self, id: i64, acceso: AccesoIa) -> R<()> {
        self.prendida()?;
        if self.una(id)?.0.solo_lectura && acceso == AccesoIa::Cambiar {
            return Err(ErrorBases::SoloLectura);
        }
        let guardar = "UPDATE bases_conexiones SET ia = ?1 WHERE id = ?2";
        self.base.con(|c| c.execute(guardar, (acceso as i64, id))).map(drop).map_err(de_base)
    }

    fn abrir(&self, id: i64, clave: Option<Secreto>) -> R<()> {
        self.prendida()?;
        let ficha = revisar(&self.una(id)?.0, &self.datos)?;
        let clave = clave.filter(|c| !c.leer().is_empty()).map(Arc::new);
        match &ficha.donde {
            DondeBase::Servidor { .. } => {
                let probar = Pedido::para_leer("SELECT 1");
                servidor::consultar(&ficha.donde, clave.as_deref().map(Secreto::leer), &probar).map(drop)?;
            }
            DondeBase::Archivo { ruta } => archivo::estructura(ruta).map(drop)?,
            DondeBase::Dynamo { .. } => dynamo::probar(&ficha.donde)?,
        }
        // Mientras se probaba pudo cambiar a dónde lleva: esta contraseña no es para allá.
        self.prendida()?;
        if self.una(id)?.0.donde != ficha.donde {
            return Err(ErrorBases::Cerrada);
        }
        bloquear(&self.abiertas).insert(id, clave);
        Ok(())
    }

    fn cerrar(&self, id: i64) -> R<()> {
        self.prendida()?;
        self.detener(id);
        bloquear(&self.abiertas).remove(&id);
        Ok(())
    }

    fn estructura(&self, id: i64) -> R<Vec<Tabla>> {
        let (ficha, clave) = self.sesion(id)?;
        match &ficha.donde {
            DondeBase::Servidor { .. } => servidor::estructura(&ficha.donde, clave.as_deref().map(Secreto::leer)),
            DondeBase::Archivo { ruta } => archivo::estructura(ruta),
            DondeBase::Dynamo { .. } => dynamo::estructura(&ficha.donde),
        }
    }

    fn columnas(&self, id: i64, tabla: &str) -> R<Vec<Columna>> {
        let (ficha, _) = self.sesion(id)?;
        if let DondeBase::Dynamo { .. } = &ficha.donde {
            return dynamo::columnas(&ficha.donde, tabla);
        }
        let suya = self.estructura(id)?.into_iter().find(|t| t.nombre == tabla);
        suya.map(|t| t.columnas).ok_or(ErrorBases::NoExiste)
    }

    fn consultar(&self, id: i64, texto: &str, confirmada: bool) -> R<Filas> {
        self.correr(id, &self.pedido(id, texto, confirmada)?)
    }

    fn detener(&self, id: i64) {
        let corriendo = bloquear(&self.corriendo);
        corriendo.iter().filter(|(de, _)| *de == id).for_each(|(_, d)| d.store(true, Ordering::SeqCst));
    }

    fn perfiles(&self) -> R<Vec<String>> {
        self.prendida()?;
        dynamo::perfiles()
    }
}
