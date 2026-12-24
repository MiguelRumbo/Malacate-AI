//! Lee `/proc` y `df`. Donde no existen, el dato queda en `None`.

use contratos::equipo::{Equipo, Uso};
use std::fs::read_to_string;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::thread::{available_parallelism, sleep};
use std::time::Duration;

/// Sin una lectura anterior no hay con qué comparar.
const PRIMERA: Duration = Duration::from_millis(200);

/// Tiempo ocupado y total desde que encendió la computadora.
type Tiempos = (u64, u64);

static ANTERIOR: Mutex<Option<Tiempos>> = Mutex::new(None);

/// La CPU es la de entre esta lectura y la anterior.
pub fn leer_equipo(datos: &Path) -> Equipo {
    Equipo {
        sistema: sistema(),
        nucleos: available_parallelism().map_or(1, |n| n.get() as u32),
        cpu: cpu(),
        memoria: read_to_string("/proc/meminfo").ok().and_then(|t| memoria(&t)),
        disco: disco(datos),
    }
}

fn sistema() -> String {
    let nombre = read_to_string("/etc/os-release")
        .ok()
        .and_then(|t| t.lines().find_map(|l| l.strip_prefix("NAME=")).map(|n| n.trim_matches('"').to_string()));
    nombre.unwrap_or_else(|| match std::env::consts::OS {
        "windows" => "Windows".into(),
        "macos" => "macOS".into(),
        otro => otro.into(),
    })
}

fn cpu() -> Option<f64> {
    let leer = || tiempos(&read_to_string("/proc/stat").ok()?);
    let mut anterior = crate::bloquear(&ANTERIOR);
    let antes = match *anterior {
        Some(antes) => antes,
        None => {
            let antes = leer()?;
            sleep(PRIMERA);
            antes
        }
    };
    let ahora = leer()?;
    *anterior = Some(ahora);
    porcentaje(antes, ahora)
}

fn tiempos(stat: &str) -> Option<Tiempos> {
    let campos: Vec<u64> =
        stat.lines().next()?.strip_prefix("cpu ")?.split_whitespace().map_while(|n| n.parse().ok()).collect();
    // Los dos últimos, de máquinas virtuales, ya van dentro de los primeros.
    let total: u64 = campos.iter().take(8).sum();
    let quieto = campos.get(3)? + campos.get(4)?;
    Some((total.checked_sub(quieto)?, total))
}

fn porcentaje(antes: Tiempos, ahora: Tiempos) -> Option<f64> {
    let total = ahora.1.checked_sub(antes.1).filter(|t| *t > 0)?;
    Some((ahora.0.saturating_sub(antes.0) as f64 * 100.0 / total as f64).min(100.0))
}

fn memoria(meminfo: &str) -> Option<Uso> {
    let kb = |cual: &str| {
        let linea = meminfo.lines().find_map(|l| l.strip_prefix(cual))?;
        linea.trim().strip_suffix("kB")?.trim().parse::<u64>().ok()
    };
    let (total, libre) = (kb("MemTotal:")?, kb("MemAvailable:")?);
    Some(Uso { usado: total.saturating_sub(libre) * 1024, total: total * 1024 })
}

fn disco(datos: &Path) -> Option<Uso> {
    if cfg!(windows) {
        return None;
    }
    let mut orden = Command::new("df");
    orden.args(["-Pk", "--"]).arg(datos).env("LC_ALL", "C").stdin(Stdio::null()).stderr(Stdio::null());
    libre(&String::from_utf8(orden.output().ok()?.stdout).ok()?)
}

/// La tercera columna es lo usado y la cuarta, lo que queda para la persona.
fn libre(df: &str) -> Option<Uso> {
    // El nombre del disco puede llevar espacios: se cuenta desde el porcentaje.
    let campos: Vec<&str> = df.lines().nth(1)?.split_whitespace().collect();
    let porciento = campos.iter().position(|c| c.strip_suffix('%').is_some_and(|n| n.parse::<u8>().is_ok()))?;
    let kb = |atras: usize| campos.get(porciento.checked_sub(atras)?)?.parse::<u64>().ok();
    let (usado, queda) = (kb(2)? * 1024, kb(1)? * 1024);
    Some(Uso { usado, total: usado + queda })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_66_lee_lo_que_informa_linux() {
        let antes = tiempos("cpu  100 0 50 800 50 0 0 0 9 9\ncpu0 1 2 3").unwrap();
        let ahora = tiempos("cpu  150 0 100 880 70 0 0 0 9 9\n").unwrap();
        assert_eq!((antes, ahora), ((150, 1000), (250, 1200)));
        assert_eq!(porcentaje(antes, ahora), Some(50.0));
        assert_eq!(porcentaje(ahora, ahora), None);
        assert_eq!(tiempos("otra cosa"), None);
        let uso = memoria("MemTotal:       1000 kB\nMemFree: 1 kB\nMemAvailable:    400 kB\n");
        assert_eq!(uso, Some(Uso { usado: 600 * 1024, total: 1000 * 1024 }));
        assert_eq!(memoria("MemTotal: 1000 kB"), None);
        let df = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/mi disco 1000 300 600 34% /casa 5%\n";
        assert_eq!(libre(df), Some(Uso { usado: 300 * 1024, total: 900 * 1024 }));
        assert_eq!(libre("solo encabezado"), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn rf_66_este_equipo_da_numeros_con_sentido() {
        let equipo = leer_equipo(Path::new("/"));
        assert!(equipo.nucleos > 0 && !equipo.sistema.is_empty());
        for uso in [equipo.memoria, equipo.disco].into_iter().flatten() {
            assert!(uso.usado <= uso.total && uso.total > 0, "{uso:?}");
        }
    }
}
