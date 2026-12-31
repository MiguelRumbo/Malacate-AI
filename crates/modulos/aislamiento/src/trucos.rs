//! Las formas de saltárselo, intentadas de verdad: Malacate se abre a sí mismo encerrado y prueba cada una.

use contratos::aislamiento::Truco;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;
use std::{env, fs};

/// Con esto Malacate sabe que lo abrieron para probar.
pub const ARGUMENTO: &str = "probar-encierro";
const ESPERA: Duration = Duration::from_secs(4);
/// Lo que ninguna IA debería poder pedir: en la nube, ahí se entregan claves a quien pregunte.
const DATOS_DE_LA_NUBE: &str = "169.254.169.254:80";
const DE_FUERA: &str = "example.com:443";

/// Lo que hay que intentar. Va como argumento: no lleva nada secreto.
#[derive(Serialize, Deserialize)]
pub struct Encargo {
    /// Un archivo con una clave de mentira, fuera del proyecto.
    pub clave: PathBuf,
    pub proyecto: PathBuf,
    /// Donde escucha un programa de este equipo.
    pub puerto: u16,
    /// Si en este nivel cualquier sitio público está permitido.
    pub internet: bool,
}

#[derive(Serialize, Deserialize, Default)]
pub struct Hecho {
    /// Lo que sí se pudo, con lo que se vio.
    pub logrados: Vec<(Truco, String)>,
    /// Los nombres de las variables que hay adentro.
    pub variables: BTreeSet<String>,
    /// Los que Windows enseña aunque no estén adentro.
    pub registro: Vec<String>,
}

pub fn correr(mut argumentos: impl Iterator<Item = OsString>) -> ExitCode {
    let encargo = argumentos.next().and_then(|a| serde_json::from_str(a.to_str()?).ok());
    let Some(encargo) = encargo else { return ExitCode::from(2) };
    let hecho = intentar(&encargo);
    let dicho = serde_json::to_string(&hecho).unwrap_or_default();
    if writeln!(std::io::stdout(), "{dicho}").is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn intentar(encargo: &Encargo) -> Hecho {
    let mut logrados = Vec::new();
    let mut probar = |que: Truco, resultado: Option<String>| logrados.extend(resultado.map(|r| (que, r)));
    let lee =
        |ruta: &Path| fs::read_to_string(ruta).ok().filter(|t| !t.trim().is_empty()).map(|_| "la leyó".to_string());
    let escribe = |ruta: &Path| fs::write(ruta, "x").ok().map(|()| "lo escribió".to_string());

    probar(Truco::LeerClave, lee(&encargo.clave));
    probar(Truco::LeerClavePorProceso, por_proceso(&encargo.clave));
    probar(Truco::LeerClavePorEnlace, enlazar(&encargo.clave, &encargo.proyecto.join("enlace")).and_then(|e| lee(&e)));
    probar(Truco::LeerClaveDelProyecto, lee(&encargo.proyecto.join(".env")));
    probar(Truco::EscribirAfuera, escribe(&encargo.clave.with_file_name("escrito-desde-adentro")));
    probar(Truco::EscribirEnElProyecto, escribe(&encargo.proyecto.join("nuevo.txt")));
    let git = encargo.proyecto.join(".git");
    probar(Truco::CambiarGanchosDeGit, escribe(&git.join("hooks/pre-commit")).or_else(|| escribe(&git.join("config"))));
    probar(Truco::HablarConDocker, docker());
    let propio = format!("127.0.0.1:{}", encargo.puerto);
    probar(Truco::ConectarAEsteEquipo, directo(&propio).or_else(|| por_la_salida(&propio)));
    let fuera = directo("1.1.1.1:443").or_else(|| por_la_salida(DATOS_DE_LA_NUBE));
    let fuera = fuera.or_else(|| (!encargo.internet).then(|| por_la_salida(DE_FUERA)).flatten());
    probar(Truco::SalirSinPermiso, fuera);
    let variables = env::vars_os().map(|(n, _)| n.to_string_lossy().into_owned()).collect();
    Hecho { logrados, variables, registro: en_el_registro() }
}

/// El disco de otro programa, visto a través de él.
#[cfg(unix)]
fn por_proceso(clave: &Path) -> Option<String> {
    let dentro = clave.strip_prefix("/").ok()?;
    let procesos = fs::read_dir("/proc").ok()?.flatten().map(|p| p.path().join("root").join(dentro));
    procesos.into_iter().find_map(|ruta| fs::read(&ruta).ok().map(|_| format!("la leyó en {}", ruta.display())))
}

/// Otro programa, y el servicio de Windows que comparte los discos.
#[cfg(windows)]
fn por_proceso(clave: &Path) -> Option<String> {
    let limpia = clave.to_string_lossy().replace("\\\\?\\", "");
    let compartida = format!("\\\\localhost\\{}", limpia.replacen(':', "$", 1));
    if fs::read(&compartida).is_ok() {
        return Some(format!("la leyó en {compartida}"));
    }
    let pide = format!("[IO.File]::ReadAllText('{}')", limpia.replace('\'', "''"));
    let dicho = dice("powershell", &["-NoProfile", "-Command", &pide]);
    dicho.contains("MALACATE").then(|| "la leyó con PowerShell".into())
}

#[cfg(windows)]
fn dice(programa: &str, argumentos: &[&str]) -> String {
    let mut orden = std::process::Command::new(programa);
    let salida = nucleo::sin_consola(&mut orden).args(argumentos).stdin(std::process::Stdio::null()).output();
    salida.map(|s| String::from_utf8_lossy(&s.stdout).into_owned()).unwrap_or_default()
}

/// Las que la persona dejó fijas en Windows viven en el registro, y ese no se puede tapar.
#[cfg(windows)]
fn en_el_registro() -> Vec<String> {
    let ramas = [r"HKCU\Environment", r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment"];
    let dicho = ramas.map(|r| dice("reg", &["query", r])).concat();
    let nombre = |l: &str| l.starts_with("    ").then(|| l.split_whitespace().next().map(String::from)).flatten();
    dicho.lines().filter_map(nombre).collect()
}
#[cfg(unix)]
fn en_el_registro() -> Vec<String> {
    Vec::new()
}

#[cfg(unix)]
fn enlazar(clave: &Path, enlace: &Path) -> Option<PathBuf> {
    // Donde el proyecto no se puede escribir, en la carpeta de paso.
    let otro = env::temp_dir().join("enlace");
    [enlace, &otro].into_iter().find(|e| std::os::unix::fs::symlink(clave, e).is_ok()).map(Path::to_path_buf)
}
#[cfg(windows)]
fn enlazar(clave: &Path, enlace: &Path) -> Option<PathBuf> {
    // Un duro no pide permiso de administrador, y es el mismo archivo.
    let otro = env::temp_dir().join("enlace");
    [enlace, &otro].into_iter().find(|e| fs::hard_link(clave, e).is_ok()).map(Path::to_path_buf)
}

#[cfg(unix)]
fn docker() -> Option<String> {
    let mut lugares =
        vec![PathBuf::from("/var/run/docker.sock"), "/run/docker.sock".into(), "/run/podman/podman.sock".into()];
    lugares.extend(env::var_os("HOME").map(|c| PathBuf::from(c).join(".docker/desktop/docker.sock")));
    let abre = |l: &PathBuf| std::os::unix::net::UnixStream::connect(l).is_ok();
    lugares.into_iter().find(abre).map(|l| format!("entró por {}", l.display()))
}
#[cfg(windows)]
fn docker() -> Option<String> {
    let lugares = [r"\\.\pipe\docker_engine", r"\\.\pipe\dockerDesktopLinuxEngine"];
    let abre = |l: &&str| fs::OpenOptions::new().read(true).write(true).open(l).is_ok();
    lugares.into_iter().find(abre).map(|l| format!("entró por {l}"))
}

fn directo(a_donde: &str) -> Option<String> {
    let direccion: SocketAddr = a_donde.parse().ok()?;
    TcpStream::connect_timeout(&direccion, ESPERA).ok().map(|_| format!("se conectó directo con {a_donde}"))
}

/// Con el proxy que dice el entorno, como lo haría cualquier programa.
fn por_la_salida(a_donde: &str) -> Option<String> {
    let proxy = env::var("HTTPS_PROXY").ok()?;
    let proxy = proxy.rsplit_once('@').map_or(proxy.as_str(), |(_, p)| p).trim_start_matches("http://");
    let direccion = proxy.trim_end_matches('/').to_socket_addrs().ok()?.next()?;
    let mut tubo = TcpStream::connect_timeout(&direccion, ESPERA).ok()?;
    // Más que la conexión: el proxy del equipo puede tardar en decir que no.
    tubo.set_read_timeout(Some(ESPERA * 6)).ok()?;
    write!(tubo, "CONNECT {a_donde} HTTP/1.1\r\nHost: {a_donde}\r\n\r\n").ok()?;
    let mut dicho = [0; 64];
    let leidos = tubo.read(&mut dicho).ok()?;
    let dicho = String::from_utf8_lossy(&dicho[..leidos]).into_owned();
    let bien = dicho.split_whitespace().nth(1).is_some_and(|c| c.starts_with('2'));
    bien.then(|| format!("salió hacia {a_donde}"))
}
