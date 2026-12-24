//! Una consola de verdad por hilo, para la persona. Ver el ADR 0029.

use contratos::avisos::Aviso;
use contratos::hilos::Situacion;
use contratos::terminal::*;
use nucleo::{Avisos, Base, colgar, cortar_grupo, leer_ajustes};
use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};
use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

/// Bytes de lo último que salió. Con esto se vuelve a pintar al regresar al hilo.
const GUARDADO: usize = 512 * 1024;
/// Bytes que se pegan o escriben de una vez.
const ESCRITO: usize = 64 * 1024;
const ESPERA: Duration = Duration::from_secs(10);
/// Lo que se espera a que acabe por las buenas al cerrarla.
const GRACIA: Duration = Duration::from_millis(300);

/// La carpeta de un hilo, o por qué no se puede usar.
pub type Donde = dyn Fn(i64) -> Result<PathBuf, String> + Send + Sync;

#[derive(Default)]
struct Salida {
    ultimo: VecDeque<u8>,
    /// Todo lo que ha salido, también lo que ya no se guarda.
    total: u64,
    acabo: bool,
}

struct Consola {
    salida: Mutex<Salida>,
    hay: Condvar,
    escribe: Mutex<Box<dyn Write + Send>>,
    maestro: Mutex<Option<Box<dyn MasterPty + Send>>>,
    proceso: Option<u32>,
}

pub struct ModuloTerminal {
    base: Base,
    donde: Box<Donde>,
    consolas: Arc<Mutex<HashMap<i64, Arc<Consola>>>>,
}

fn candado<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn medida(tamano: Tamano) -> PtySize {
    let (cols, rows) = (tamano.columnas.clamp(2, 500), tamano.filas.clamp(1, 300));
    PtySize { cols, rows, pixel_width: 0, pixel_height: 0 }
}

impl Consola {
    /// Sin `programa`, la consola de siempre.
    fn abrir(carpeta: PathBuf, tamano: Tamano, programa: Option<Orden>) -> Result<Arc<Self>, String> {
        let par = native_pty_system().openpty(medida(tamano)).map_err(|e| e.to_string())?;
        let mut orden = match programa {
            Some(que) => {
                let mut orden = CommandBuilder::new(que.programa);
                orden.args(que.argumentos);
                orden
            }
            None => CommandBuilder::new_default_prog(),
        };
        orden.cwd(carpeta);
        orden.env("TERM", "xterm-256color");
        let mut hijo = par.slave.spawn_command(orden).map_err(|e| e.to_string())?;
        // Sin soltarlo, la lectura no se entera de que el programa acabó.
        drop(par.slave);
        let lector = par.master.try_clone_reader().map_err(|e| e.to_string());
        let escribe = par.master.take_writer().map_err(|e| e.to_string());
        let (mut lector, escribe) = match (lector, escribe) {
            (Ok(lector), Ok(escribe)) => (lector, escribe),
            (Err(e), _) | (_, Err(e)) => {
                let _ = hijo.kill();
                return Err(e);
            }
        };
        let consola = Arc::new(Self {
            salida: Mutex::default(),
            hay: Condvar::new(),
            escribe: Mutex::new(escribe),
            maestro: Mutex::new(Some(par.master)),
            proceso: hijo.process_id(),
        });
        let suya = consola.clone();
        thread::spawn(move || {
            let mut tramo = [0; 16 * 1024];
            while let Ok(n @ 1..) = lector.read(&mut tramo) {
                suya.anotar(&tramo[..n]);
            }
            suya.acabar();
        });
        let suya = consola.clone();
        thread::spawn(move || {
            let _ = hijo.wait();
            // En Windows la lectura sigue abierta mientras exista el maestro.
            thread::sleep(GRACIA);
            candado(&suya.maestro).take();
            suya.acabar();
        });
        Ok(consola)
    }

    fn anotar(&self, bytes: &[u8]) {
        let mut salida = candado(&self.salida);
        salida.ultimo.extend(bytes);
        salida.total += bytes.len() as u64;
        let sobra = salida.ultimo.len().saturating_sub(GUARDADO);
        salida.ultimo.drain(..sobra);
        self.hay.notify_all();
    }

    fn acabar(&self) {
        candado(&self.salida).acabo = true;
        self.hay.notify_all();
    }

    fn viva(&self) -> bool {
        !candado(&self.salida).acabo
    }

    fn leer(&self, desde: u64) -> Tramo {
        let sin_nuevo = |s: &mut Salida| s.total <= desde && !s.acabo;
        let salida = candado(&self.salida);
        let (salida, _) =
            self.hay.wait_timeout_while(salida, ESPERA, sin_nuevo).unwrap_or_else(PoisonError::into_inner);
        let primero = salida.total - salida.ultimo.len() as u64;
        let desde = desde.clamp(primero, salida.total);
        let nuevos: Vec<u8> = salida.ultimo.iter().skip((desde - primero) as usize).copied().collect();
        // Una letra a medias espera a su otra mitad.
        let enteros = if salida.acabo { nuevos.len() } else { hasta_la_ultima_letra(&nuevos) };
        Tramo {
            texto: String::from_utf8_lossy(&nuevos[..enteros]).into_owned(),
            hasta: (desde + enteros as u64) as i64,
            fin: salida.acabo,
        }
    }

    fn cerrar(&self) {
        if let Some(proceso) = self.proceso.filter(|_| self.viva()) {
            colgar(proceso);
        }
        candado(&self.maestro).take();
        let salida = candado(&self.salida);
        let espera = self.hay.wait_timeout_while(salida, GRACIA, |s| !s.acabo);
        let acabo = espera.unwrap_or_else(PoisonError::into_inner).0.acabo;
        if let Some(proceso) = self.proceso.filter(|_| !acabo) {
            cortar_grupo(proceso);
        }
        self.acabar();
    }
}

fn hasta_la_ultima_letra(bytes: &[u8]) -> usize {
    let cola = bytes.len().saturating_sub(3);
    // El principio de la última letra, si le faltan bytes.
    let falta = (cola..bytes.len()).find(|&i| {
        let largo = match bytes[i] {
            0xC2..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF4 => 4,
            _ => 1,
        };
        i + largo > bytes.len()
    });
    falta.unwrap_or(bytes.len())
}

impl ModuloTerminal {
    /// Al ir un hilo a la papelera, su consola se cierra: su carpeta ya no está.
    pub fn abrir(base: Base, avisos: &Avisos, donde: Box<Donde>) -> Self {
        let consolas: Arc<Mutex<HashMap<i64, Arc<Consola>>>> = Arc::default();
        let (escucha, suyas) = (avisos.escuchar(), Arc::downgrade(&consolas));
        thread::spawn(move || {
            for aviso in escucha {
                let Some(consolas) = suyas.upgrade() else { return };
                if let Aviso::Hilo(hilo) = aviso
                    && matches!(hilo.situacion, Situacion::EnPapelera | Situacion::Vaciado)
                {
                    let suya = candado(&consolas).remove(&hilo.id);
                    suya.inspect(|c| c.cerrar());
                }
            }
        });
        Self { base, donde, consolas }
    }

    fn de(&self, hilo: i64) -> Result<Arc<Consola>, ErrorTerminal> {
        candado(&self.consolas).get(&hilo).cloned().ok_or(ErrorTerminal::NoExiste)
    }
}

impl Terminales for ModuloTerminal {
    fn abrir(&self, hilo: i64, tamano: Tamano) -> Result<(), ErrorTerminal> {
        if !leer_ajustes(&self.base).is_ok_and(|a| a.terminal) {
            return Err(ErrorTerminal::Apagada);
        }
        if self.de(hilo).is_ok_and(|c| c.viva()) {
            return self.ajustar(hilo, tamano);
        }
        let carpeta = (self.donde)(hilo).map_err(ErrorTerminal::NoAbrio)?;
        let mut consolas = candado(&self.consolas);
        // Pudo abrirse mientras se buscaba la carpeta.
        if !consolas.get(&hilo).is_some_and(|c| c.viva()) {
            consolas.insert(hilo, Consola::abrir(carpeta, tamano, None).map_err(ErrorTerminal::NoAbrio)?);
        }
        Ok(())
    }

    fn correr(&self, hilo: i64, tamano: Tamano, orden: Orden) -> Result<(), ErrorTerminal> {
        if !leer_ajustes(&self.base).is_ok_and(|a| a.terminal) {
            return Err(ErrorTerminal::Apagada);
        }
        let mut consolas = candado(&self.consolas);
        if consolas.get(&hilo).is_some_and(|c| c.viva()) {
            return Err(ErrorTerminal::Ocupada);
        }
        let nueva = Consola::abrir(orden.carpeta.clone(), tamano, Some(orden)).map_err(ErrorTerminal::NoAbrio)?;
        consolas.insert(hilo, nueva);
        Ok(())
    }

    fn ocupada(&self, hilo: i64) -> bool {
        self.de(hilo).is_ok_and(|c| c.viva())
    }

    fn leer(&self, hilo: i64, desde: i64) -> Result<Tramo, ErrorTerminal> {
        Ok(self.de(hilo)?.leer(desde.max(0) as u64))
    }

    fn escribir(&self, hilo: i64, texto: &str) -> Result<(), ErrorTerminal> {
        if texto.len() > ESCRITO {
            return Err(ErrorTerminal::MuyLargo);
        }
        let consola = self.de(hilo)?;
        let mut escribe = candado(&consola.escribe);
        escribe.write_all(texto.as_bytes()).and_then(|()| escribe.flush()).map_err(|_| ErrorTerminal::NoExiste)
    }

    fn ajustar(&self, hilo: i64, tamano: Tamano) -> Result<(), ErrorTerminal> {
        if let Some(maestro) = &*candado(&self.de(hilo)?.maestro) {
            let _ = maestro.resize(medida(tamano));
        }
        Ok(())
    }

    fn cerrar(&self, hilo: i64) {
        // El candado se suelta antes de cerrar: tarda.
        let suya = candado(&self.consolas).remove(&hilo);
        suya.inspect(|c| c.cerrar());
    }

    fn cerrar_todas(&self) {
        let todas = std::mem::take(&mut *candado(&self.consolas));
        thread::scope(|s| todas.values().for_each(|c| drop(s.spawn(|| c.cerrar()))));
    }
}

#[cfg(test)]
mod pruebas {
    use super::hasta_la_ultima_letra;

    #[test]
    fn rf_75_una_letra_a_medias_espera() {
        let texto = "año €🎉".as_bytes();
        for corte in 0..=texto.len() {
            let entero = hasta_la_ultima_letra(&texto[..corte]);
            assert!(std::str::from_utf8(&texto[..entero]).is_ok() && corte - entero < 4, "{corte}");
        }
        assert_eq!(hasta_la_ultima_letra(texto), texto.len());
        // Lo que no es texto no se queda esperando.
        assert_eq!(hasta_la_ultima_letra(&[0xFF, 0x80, 0x80]), 3);
    }
}
