//! SQLite: un archivo de la persona, abierto solo mientras dura cada consulta.

use crate::{CELDA, Pedido, recortar};
use contratos::bases::*;
use nucleo::rusqlite::fallible_iterator::FallibleIterator;
use nucleo::rusqlite::limits::Limit;
use nucleo::rusqlite::types::ValueRef;
use nucleo::rusqlite::{Batch, Connection, Error, ErrorCode, OpenFlags};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

fn entender(error: Error) -> ErrorBases {
    match error.sqlite_error_code() {
        Some(ErrorCode::NotADatabase) => ErrorBases::DatoInvalido("ruta".into()),
        _ => ErrorBases::Fallo(recortar(&nucleo::tapar(&error.to_string()), 400).0),
    }
}

/// Nunca crea el archivo. Para leer, SQLite mismo lo abre sin poder escribir, y sin sumar otros archivos.
fn abrir(ruta: &Path, lee: bool) -> Result<Connection, ErrorBases> {
    if !ruta.is_file() {
        return Err(ErrorBases::DatoInvalido("ruta".into()));
    }
    let modo = if lee { OpenFlags::SQLITE_OPEN_READ_ONLY } else { OpenFlags::SQLITE_OPEN_READ_WRITE };
    let conexion = Connection::open_with_flags(ruta, modo | OpenFlags::SQLITE_OPEN_NO_MUTEX).map_err(entender)?;
    conexion.busy_timeout(Duration::from_secs(5)).map_err(entender)?;
    if lee {
        conexion.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0).map_err(entender)?;
    }
    Ok(conexion)
}

pub fn consultar(ruta: &Path, pedido: &Pedido) -> Result<Filas, ErrorBases> {
    let conexion = abrir(ruta, pedido.lee)?;
    let corte = conexion.get_interrupt_handle();
    let acabo = AtomicBool::new(false);
    let hasta = Instant::now() + pedido.limite;
    let salida = thread::scope(|s| {
        s.spawn(|| {
            while !acabo.load(Ordering::SeqCst) {
                if pedido.detener.load(Ordering::SeqCst) || Instant::now() >= hasta {
                    corte.interrupt();
                }
                thread::sleep(Duration::from_millis(25));
            }
        });
        let salida = correr(&conexion, pedido);
        acabo.store(true, Ordering::SeqCst);
        salida
    });
    salida.map_err(|e| match e.sqlite_error_code() {
        Some(ErrorCode::OperationInterrupted) if pedido.detener.load(Ordering::SeqCst) => ErrorBases::Detenida,
        Some(ErrorCode::OperationInterrupted) => ErrorBases::Tarde,
        _ => entender(e),
    })
}

fn correr(conexion: &Connection, pedido: &Pedido) -> Result<Filas, Error> {
    let mut salida = Filas::default();
    let antes = conexion.total_changes();
    let mut ordenes = Batch::new(conexion, &pedido.texto);
    while let Some(mut orden) = ordenes.next()? {
        if orden.column_count() == 0 {
            orden.raw_execute()?;
            continue;
        }
        salida.columnas = orden.column_names().map(String::from).collect();
        salida.filas.clear();
        salida.cortado = false;
        let mut filas = orden.raw_query();
        while let Some(fila) = filas.next()? {
            if salida.filas.len() == pedido.tope {
                salida.cortado = true;
                if pedido.lee {
                    break;
                }
                continue;
            }
            let celda = |n| -> Result<(Option<String>, bool), Error> {
                let texto = match fila.get_ref(n)? {
                    ValueRef::Null => return Ok((None, false)),
                    ValueRef::Integer(n) => n.to_string(),
                    ValueRef::Real(n) => n.to_string(),
                    ValueRef::Text(t) => String::from_utf8_lossy(t).into_owned(),
                    ValueRef::Blob(b) => format!("({} bytes)", b.len()),
                };
                let (corta, cortada) = recortar(&texto, CELDA);
                Ok((Some(corta), cortada))
            };
            let celdas = (0..salida.columnas.len()).map(celda).collect::<Result<Vec<_>, _>>()?;
            salida.cortado |= celdas.iter().any(|(_, cortada)| *cortada);
            salida.filas.push(celdas.into_iter().map(|(texto, _)| texto).collect());
        }
    }
    salida.cambiadas = (!pedido.lee).then(|| conexion.total_changes() - antes);
    Ok(salida)
}

pub fn estructura(ruta: &Path) -> Result<Vec<Tabla>, ErrorBases> {
    let conexion = abrir(ruta, true)?;
    let leer = || -> Result<Vec<Tabla>, Error> {
        let mut tablas = conexion.prepare(
            "SELECT name, type FROM sqlite_schema WHERE type IN ('table', 'view') AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )?;
        let mut columnas = conexion.prepare("SELECT name, type FROM pragma_table_info(?1)")?;
        let tablas = tablas.query_map([], |f| Ok((f.get::<_, String>(0)?, f.get::<_, String>(1)?)))?;
        tablas
            .map(|t| {
                let (nombre, clase) = t?;
                let suyas = columnas.query_map([&nombre], |f| Ok(Columna { nombre: f.get(0)?, tipo: f.get(1)? }))?;
                let columnas = suyas.collect::<Result<_, _>>()?;
                Ok(Tabla { esquema: String::new(), nombre, vista: clase == "view", columnas })
            })
            .collect()
    };
    leer().map_err(entender)
}
