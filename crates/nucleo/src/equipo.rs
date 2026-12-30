//! En Linux lee `/proc` y `df`; en Windows y macOS pregunta con `sysinfo` (ADR 0029). La tarjeta de video, con el
//! programa de NVIDIA o lo que informa AMD en Linux (ADR 0057). Lo que no se sabe queda en `None`.

use crate::{buscar_programa, correr_programa};
use contratos::equipo::{Equipo, Gpu, Uso};
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use std::thread::{available_parallelism, sleep};
use std::time::Duration;

/// Sin una lectura anterior no hay con qué comparar.
const PRIMERA: Duration = Duration::from_millis(200);

/// La CPU es la de entre esta lectura y la anterior.
pub fn leer_equipo(datos: &Path) -> Equipo {
    Equipo {
        sistema: sistema(),
        nucleos: available_parallelism().map_or(1, |n| n.get() as u32),
        cpu: propio::cpu(),
        gpu: nvidia().or_else(propio::gpu),
        memoria: propio::memoria(),
        disco: propio::disco(datos),
    }
}

fn nvidia() -> Option<Gpu> {
    let mut orden = Command::new(buscar_programa("nvidia-smi")?);
    orden.args(["--query-gpu=utilization.gpu,memory.used,memory.total", "--format=csv,noheader,nounits"]);
    let dicho = correr_programa(&mut orden, false, Duration::from_secs(2), 4096, None).ok()?;
    de_nvidia(&String::from_utf8(dicho.salida).ok()?)
}

/// Una línea por tarjeta: `42, 4798, 16376`, con la memoria en MB. Lo que no sabe lo dice con `[N/A]`.
fn de_nvidia(dicho: &str) -> Option<Gpu> {
    let tarjetas = dicho.lines().filter_map(|linea| {
        let mut campos = linea.split(',').map(|c| c.trim().parse::<u64>().ok());
        let uso = campos.next()??;
        let mut mb = || Some(campos.next()?? * 1024 * 1024);
        Some(Gpu {
            uso: uso.min(100) as f64,
            memoria: mb().zip(mb()).and_then(|(usado, total)| de_total(usado, total)),
        })
    });
    tarjetas.max_by(|a, b| a.uso.total_cmp(&b.uso))
}

fn de_total(usado: u64, total: u64) -> Option<Uso> {
    (total > 0).then_some(Uso { usado: usado.min(total), total })
}

fn sistema() -> String {
    let nombre = std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|t| t.lines().find_map(|l| l.strip_prefix("NAME=")).map(|n| n.trim_matches('"').to_string()));
    nombre.unwrap_or_else(|| match std::env::consts::OS {
        "windows" => "Windows".into(),
        "macos" => "macOS".into(),
        otro => otro.into(),
    })
}

#[cfg(target_os = "linux")]
mod propio {
    use super::{Gpu, Mutex, PRIMERA, Path, Uso, de_total, sleep};
    use std::fs::{read_dir, read_to_string};
    use std::process::{Command, Stdio};

    /// Tiempo ocupado y total desde que encendió la computadora.
    type Tiempos = (u64, u64);

    static ANTERIOR: Mutex<Option<Tiempos>> = Mutex::new(None);

    pub fn cpu() -> Option<f64> {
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

    /// Lo informa el controlador de AMD.
    pub fn gpu() -> Option<Gpu> {
        de_tarjetas(Path::new("/sys/class/drm"))
    }

    fn de_tarjetas(carpeta: &Path) -> Option<Gpu> {
        let tarjetas = read_dir(carpeta).ok()?.flatten().filter_map(|tarjeta| {
            let numero = |cual: &str| -> Option<u64> {
                read_to_string(tarjeta.path().join("device").join(cual)).ok()?.trim().parse().ok()
            };
            let memoria = numero("mem_info_vram_used").zip(numero("mem_info_vram_total"));
            let uso = numero("gpu_busy_percent")?.min(100) as f64;
            Some(Gpu { uso, memoria: memoria.and_then(|(usado, total)| de_total(usado, total)) })
        });
        tarjetas.max_by(|a, b| a.uso.total_cmp(&b.uso))
    }

    fn de_meminfo(meminfo: &str) -> Option<Uso> {
        let kb = |cual: &str| {
            let linea = meminfo.lines().find_map(|l| l.strip_prefix(cual))?;
            linea.trim().strip_suffix("kB")?.trim().parse::<u64>().ok()
        };
        let (total, libre) = (kb("MemTotal:")?, kb("MemAvailable:")?);
        Some(Uso { usado: total.saturating_sub(libre) * 1024, total: total * 1024 })
    }

    pub fn memoria() -> Option<Uso> {
        de_meminfo(&read_to_string("/proc/meminfo").ok()?)
    }

    pub fn disco(datos: &Path) -> Option<Uso> {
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
            let uso = de_meminfo("MemTotal:       1000 kB\nMemFree: 1 kB\nMemAvailable:    400 kB\n");
            assert_eq!(uso, Some(Uso { usado: 600 * 1024, total: 1000 * 1024 }));
            assert_eq!(de_meminfo("MemTotal: 1000 kB"), None);
            let df =
                "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/mi disco 1000 300 600 34% /casa 5%\n";
            assert_eq!(libre(df), Some(Uso { usado: 300 * 1024, total: 900 * 1024 }));
            assert_eq!(libre("solo encabezado"), None);
        }

        #[test]
        fn rf_66_lee_una_tarjeta_de_amd() {
            let carpeta = tempfile::tempdir().unwrap();
            assert_eq!(de_tarjetas(carpeta.path()), None);
            let suya = carpeta.path().join("card1/device");
            std::fs::create_dir_all(&suya).unwrap();
            std::fs::create_dir_all(carpeta.path().join("card0/device")).unwrap();
            for (cual, dice) in
                [("gpu_busy_percent", "37\n"), ("mem_info_vram_used", "5\n"), ("mem_info_vram_total", "8\n")]
            {
                std::fs::write(suya.join(cual), dice).unwrap();
            }
            let espera = Gpu { uso: 37.0, memoria: Some(Uso { usado: 5, total: 8 }) };
            assert_eq!(de_tarjetas(carpeta.path()), Some(espera));
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod propio {
    use super::{Gpu, Mutex, PRIMERA, Path, Uso, sleep};
    use sysinfo::{Disks, System};

    static ANTERIOR: Mutex<Option<System>> = Mutex::new(None);

    pub fn cpu() -> Option<f64> {
        let mut anterior = crate::bloquear(&ANTERIOR);
        if anterior.is_none() {
            let mut nuevo = System::new().ok()?;
            nuevo.refresh_cpu_usage();
            sleep(PRIMERA.max(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL));
            *anterior = Some(nuevo);
        }
        let sistema = anterior.as_mut()?;
        sistema.refresh_cpu_usage();
        let uso = f64::from(sistema.global_cpu_usage());
        uso.is_finite().then(|| uso.clamp(0.0, 100.0))
    }

    pub fn gpu() -> Option<Gpu> {
        None
    }

    pub fn memoria() -> Option<Uso> {
        let mut sistema = System::new().ok()?;
        sistema.refresh_memory();
        let total = sistema.total_memory();
        // macOS puede no decir cuánta está disponible.
        let usado = match sistema.available_memory() {
            0 => sistema.used_memory(),
            libre => total.saturating_sub(libre),
        };
        (total > 0).then_some(Uso { usado: usado.min(total), total })
    }

    /// El disco más de cerca: `C:` y una carpeta montada dentro pueden contener los datos.
    pub fn disco(datos: &Path) -> Option<Uso> {
        // Windows escribe `\\?\C:\…` en las rutas ya resueltas.
        let datos = datos.to_string_lossy();
        let datos = Path::new(datos.strip_prefix(r"\\?\").unwrap_or(&datos));
        let discos = Disks::new_with_refreshed_list().ok()?;
        let suyo = discos.iter().filter(|d| datos.starts_with(d.mount_point()));
        let suyo = suyo.max_by_key(|d| d.mount_point().components().count())?;
        let (total, libre) = (suyo.total_space(), suyo.available_space());
        (total > 0).then_some(Uso { usado: total.saturating_sub(libre), total })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_66_lee_lo_que_dice_nvidia() {
        let mb = 1024 * 1024;
        let memoria = |usado: u64, total: u64| Some(Uso { usado: usado * mb, total: total * mb });
        assert_eq!(de_nvidia("42, 4798, 16376\r\n"), Some(Gpu { uso: 42.0, memoria: memoria(4798, 16376) }));
        let dos = de_nvidia("3, 10, 100\n90, 20, 200\n");
        assert_eq!(dos, Some(Gpu { uso: 90.0, memoria: memoria(20, 200) }), "la que más trabaja");
        assert_eq!(de_nvidia("7, [N/A], [N/A]"), Some(Gpu { uso: 7.0, memoria: None }));
        assert_eq!(de_nvidia("NVIDIA-SMI has failed because it couldn't communicate"), None);
        assert_eq!(de_nvidia("[N/A], 1, 2"), None);
    }

    #[test]
    fn rf_66_este_equipo_da_numeros_con_sentido() {
        let aqui = std::env::current_dir().unwrap();
        let equipo = leer_equipo(&aqui);
        assert!(equipo.nucleos > 0 && !equipo.sistema.is_empty());
        assert!(equipo.cpu.is_none_or(|c| (0.0..=100.0).contains(&c)));
        assert!(equipo.gpu.is_none_or(|g| (0.0..=100.0).contains(&g.uso)));
        for uso in [equipo.memoria, equipo.disco] {
            assert!(uso.is_some_and(|u| u.usado <= u.total && u.total > 0), "{uso:?}");
        }
    }
}
