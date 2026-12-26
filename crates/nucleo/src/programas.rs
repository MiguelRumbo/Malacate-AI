//! Abrir un programa de la persona con hora límite, sin consola y sin que pueda preguntar.

use crate::{cortar, en_su_grupo};
use std::io::{PipeReader, Read};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

pub struct Dicho {
    pub codigo: i32,
    pub salida: Vec<u8>,
    pub errores: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoCorrio {
    NoAbre(String),
    Tarde,
    /// Lo pidió la persona.
    Detenido,
    Demasiado,
}

/// `juntas`: errores y salida en el orden en que salieron, todo en `salida`.
pub fn correr_programa(
    orden: &mut Command,
    juntas: bool,
    limite: Duration,
    tope: u64,
    detener: Option<&AtomicBool>,
) -> Result<Dicho, NoCorrio> {
    let no_abre = |e: std::io::Error| NoCorrio::NoAbre(e.to_string());
    let (de_salida, salida) = std::io::pipe().map_err(no_abre)?;
    let (de_errores, errores) = std::io::pipe().map_err(no_abre)?;
    let errores = if juntas {
        // Abierto, quien lee los errores esperaría hasta agotar su plazo.
        drop(errores);
        salida.try_clone().map_err(no_abre)?
    } else {
        errores
    };
    orden.stdin(Stdio::null()).stdout(salida).stderr(errores);
    let mut hijo = en_su_grupo(orden).spawn().map_err(no_abre)?;
    // El `Command` guarda su lado de los tubos: sin soltarlo, nunca se acabarían.
    orden.stdout(Stdio::null()).stderr(Stdio::null());
    let (salida, errores) = (leer(de_salida, tope), leer(de_errores, tope));
    let hasta = Instant::now() + limite;
    let codigo = loop {
        if detener.is_some_and(|d| d.load(Ordering::SeqCst)) {
            cortar(&mut hijo);
            return Err(NoCorrio::Detenido);
        }
        match hijo.try_wait() {
            Ok(Some(fin)) => break fin.code().unwrap_or(-1),
            Ok(None) if Instant::now() < hasta => thread::sleep(Duration::from_millis(15)),
            _ => {
                cortar(&mut hijo);
                return Err(NoCorrio::Tarde);
            }
        }
    };
    // Algo que dejó corriendo puede quedarse con los tubos: no se le espera.
    let queda = || Duration::from_secs(2);
    let salida = salida.recv_timeout(queda()).map_err(|_| NoCorrio::Tarde)?;
    let errores = errores.recv_timeout(queda()).unwrap_or_default();
    if salida.len() as u64 > tope {
        return Err(NoCorrio::Demasiado);
    }
    Ok(Dicho { codigo, salida, errores })
}

fn leer(tubo: PipeReader, tope: u64) -> Receiver<Vec<u8>> {
    let (enviar, recibir) = mpsc::channel();
    thread::spawn(move || {
        let mut tubo = tubo;
        let mut todo = Vec::new();
        let _ = tubo.by_ref().take(tope + 1).read_to_end(&mut todo);
        // Lo que sobra se lee y se tira: si no, el programa se quedaría esperando a que alguien lo lea.
        let _ = std::io::copy(&mut tubo, &mut std::io::sink());
        let _ = enviar.send(todo);
    });
    recibir
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::buscar_programa;

    fn dormido() -> Command {
        let mut orden = Command::new(if cfg!(windows) { "ping" } else { "sleep" });
        if cfg!(windows) {
            orden.args(["-n", "8", "127.0.0.1"]);
        } else {
            orden.arg("8");
        }
        orden
    }

    #[test]
    fn rf_93_encuentra_un_programa_y_lee_lo_que_dice() {
        let cargo = buscar_programa("cargo").unwrap();
        let mut orden = Command::new(cargo);
        let dicho = correr_programa(orden.arg("--version"), false, Duration::from_secs(20), 1000, None).unwrap();
        assert_eq!(dicho.codigo, 0);
        assert!(String::from_utf8_lossy(&dicho.salida).starts_with("cargo "));
        assert_eq!(buscar_programa("no-existe-ninguno-asi"), None);
    }

    #[test]
    fn rf_93_con_las_dos_salidas_juntas_no_espera_de_mas() {
        let antes = Instant::now();
        let mut orden = Command::new(buscar_programa("git").unwrap());
        let dicho = correr_programa(orden.arg("--version"), true, Duration::from_secs(20), 1000, None).unwrap();
        assert!(dicho.codigo == 0 && antes.elapsed() < Duration::from_millis(1500), "{:?}", antes.elapsed());
    }

    #[test]
    fn rf_93_no_espera_de_mas_y_se_puede_detener() {
        let antes = Instant::now();
        let tarde = correr_programa(&mut dormido(), true, Duration::from_millis(300), 1000, None);
        assert_eq!(tarde.err(), Some(NoCorrio::Tarde));
        let ya = AtomicBool::new(true);
        let detenido = correr_programa(&mut dormido(), true, Duration::from_secs(20), 1000, Some(&ya));
        assert_eq!(detenido.err(), Some(NoCorrio::Detenido));
        assert!(antes.elapsed() < Duration::from_secs(5));
    }
}
