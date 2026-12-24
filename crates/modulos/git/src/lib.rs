//! Lee el repositorio de la persona sin ejecutar nada de él.

use contratos::git::{ErrorGit, EstadoGit, Git};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

const LIMITE: Duration = Duration::from_secs(10);
/// Unos cien mil cambios. Más allá se rechaza antes que contar de menos.
const TOPE: u64 = 8 * 1024 * 1024;
const MOSTRADOS: usize = 50;
const LARGO_TITULO: usize = 200;

/// Ajustes que mandan sobre los del repositorio.
const AJUSTES: &[(&str, &str)] = &[
    ("core.fsmonitor", "false"),
    ("core.hooksPath", if cfg!(windows) { "NUL" } else { "/dev/null" }),
    ("core.sshCommand", "false"),
    ("core.askPass", ""),
    ("credential.helper", ""),
    ("log.showSignature", "false"),
    ("status.submoduleSummary", "false"),
];

pub struct ModuloGit;

impl Git for ModuloGit {
    fn estado(&self, carpeta: &Path) -> Result<Option<EstadoGit>, ErrorGit> {
        leer(carpeta, LIMITE)
    }
}

fn leer(carpeta: &Path, limite: Duration) -> Result<Option<EstadoGit>, ErrorGit> {
    let Ok(carpeta) = std::path::absolute(carpeta) else { return Ok(None) };
    if !es_raiz(&carpeta) {
        return Ok(None);
    }
    let repo = Repo { programa: programa()?, carpeta, hasta: Instant::now() + limite };

    let filtros = repo.filtros()?;
    let salida = repo.correr(
        &["status", "--porcelain=v2", "--branch", "-z", "--untracked-files=normal"],
        &["--ignore-submodules=all", "--renames", "--no-ahead-behind"],
        &filtros,
    )?;
    let (mut estado, sin_commits) = estado_de(&salida);
    if !sin_commits {
        let salida = repo.correr(
            &["log", "-5", "--format=%s", "-z", "--encoding=UTF-8"],
            &["--no-show-signature", "--no-patch", "--no-ext-diff", "--no-textconv"],
            &filtros,
        )?;
        let salida = String::from_utf8_lossy(&salida);
        if !salida.is_empty() {
            let titulos = salida.strip_suffix('\0').unwrap_or(&salida).split('\0');
            estado.commits = titulos.map(|t| t.chars().take(LARGO_TITULO).collect()).collect();
        }
    }
    Ok(Some(estado))
}

/// La carpeta tiene un `.git` propio, o es un worktree que su repositorio reconoce.
fn es_raiz(carpeta: &Path) -> bool {
    let punto = carpeta.join(".git");
    let Ok(datos) = fs::symlink_metadata(&punto) else { return false };
    if datos.is_dir() {
        // `commondir` en una carpeta `.git` presta el historial de otro repositorio.
        return fs::symlink_metadata(punto.join("commondir")).is_err() && sin_enlaces(&punto);
    }
    datos.is_file() && es_worktree(carpeta, &punto).is_some()
}

fn es_worktree(carpeta: &Path, punto: &Path) -> Option<()> {
    let gitdir = fs::canonicalize(carpeta.join(ruta_en(punto, "gitdir: ")?)).ok()?;
    let vuelta = gitdir.join(ruta_en(&gitdir.join("gitdir"), "")?);
    let comun = fs::canonicalize(gitdir.join(ruta_en(&gitdir.join("commondir"), "")?)).ok()?;
    // Sin lo segundo, una carpeta fabricada se reconocería sola y señalaría el historial de otro.
    let reconoce =
        fs::canonicalize(vuelta).ok()? == fs::canonicalize(punto).ok()? && gitdir.parent()? == comun.join("worktrees");
    (reconoce && sin_enlaces(&gitdir) && sin_enlaces(&comun)).then_some(())
}

/// Nada de lo que git lee para el estado vive fuera de su carpeta.
fn sin_enlaces(gitdir: &Path) -> bool {
    // `alternates` presta los objetos de otro repositorio; también lo usan los clones con `--shared`.
    fs::symlink_metadata(gitdir.join("objects/info/alternates")).is_err()
        && ["HEAD", "index", "objects", "packed-refs", "refs", "reftable"].iter().all(|n| {
            let ruta = gitdir.join(n);
            fs::symlink_metadata(&ruta).map_or(true, |d| propio(&ruta, d.file_type()))
        })
}

fn propio(ruta: &Path, tipo: fs::FileType) -> bool {
    !tipo.is_symlink()
        && (!tipo.is_dir()
            || fs::read_dir(ruta).is_ok_and(|mut hijos| {
                hijos.all(|h| h.is_ok_and(|h| h.file_type().is_ok_and(|tipo| propio(&h.path(), tipo))))
            }))
}

/// La ruta que guarda un archivo de una línea. Solo archivos corrientes: un tubo bloquearía.
fn ruta_en(archivo: &Path, prefijo: &str) -> Option<PathBuf> {
    if !fs::symlink_metadata(archivo).ok()?.is_file() {
        return None;
    }
    let mut texto = String::new();
    File::open(archivo).ok()?.take(4096).read_to_string(&mut texto).ok()?;
    Some(texto.strip_prefix(prefijo)?.trim_end_matches(['\r', '\n']).into())
}

/// Solo carpetas absolutas del PATH: un `git` puesto en el proyecto no se ejecuta.
fn programa() -> Result<PathBuf, ErrorGit> {
    let nombre = if cfg!(windows) { "git.exe" } else { "git" };
    std::env::var_os("PATH")
        .iter()
        .flat_map(std::env::split_paths)
        .filter(|c| c.is_absolute())
        .map(|c| c.join(nombre))
        .find(|c| c.is_file())
        .ok_or_else(|| error("No encontré el programa git."))
}

fn error(mensaje: &str) -> ErrorGit {
    ErrorGit(mensaje.into())
}

struct Repo {
    programa: PathBuf,
    carpeta: PathBuf,
    hasta: Instant,
}

impl Repo {
    /// Los filtros que declara la configuración: `git status` los ejecutaría al comparar archivos.
    fn filtros(&self) -> Result<Vec<String>, ErrorGit> {
        // La marca viaja por el mismo canal que las anulaciones: si no vuelve, este git las ignora.
        let marca = ["malacate.comprobado".to_string()];
        let salida = self.correr(
            &["config", "--includes", "--name-only", "-z"],
            &["--get-regexp", r"^(filter|malacate)\."],
            &marca,
        )?;
        let claves = String::from_utf8(salida).map_err(|_| error("Un filtro de Git tiene un nombre ilegible."))?;
        if !claves.split('\0').any(|c| c == marca[0]) {
            return Err(error("Este git es demasiado antiguo para leer el repositorio con seguridad."));
        }
        let mut nombres: Vec<&str> =
            claves.split('\0').filter_map(|c| Some(c.strip_prefix("filter.")?.rsplit_once('.')?.0)).collect();
        nombres.sort_unstable();
        nombres.dedup();
        Ok(nombres.iter().flat_map(|n| ["clean", "process", "required"].map(|c| format!("filter.{n}.{c}"))).collect())
    }

    /// `anuladas` son claves que se dejan vacías; una clave `required` vacía es falsa.
    fn correr(&self, orden: &[&str], opciones: &[&str], anuladas: &[String]) -> Result<Vec<u8>, ErrorGit> {
        let mut git = Command::new(&self.programa);
        for (nombre, _) in std::env::vars_os() {
            if nombre.to_string_lossy().to_ascii_uppercase().starts_with("GIT_") {
                git.env_remove(nombre);
            }
        }
        git.env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_NO_LAZY_FETCH", "1")
            // Ningún transporte: ni un repositorio parcial hace salir a buscar lo que le falta.
            .env("GIT_ALLOW_PROTOCOL", "ninguno");
        // Por variables y no con `-c`: un nombre de filtro con `=` se cortaría mal.
        let ajustes = AJUSTES.iter().copied().chain(anuladas.iter().map(|c| (c.as_str(), "")));
        let mut cuantos = 0;
        for (clave, valor) in ajustes {
            git.env(format!("GIT_CONFIG_KEY_{cuantos}"), clave).env(format!("GIT_CONFIG_VALUE_{cuantos}"), valor);
            cuantos += 1;
        }
        git.env("GIT_CONFIG_COUNT", cuantos.to_string());
        let argumento = |nombre: &str, ruta: &Path| {
            let mut a = OsString::from(nombre);
            a.push(ruta);
            a
        };
        git.arg("--no-pager")
            .arg(argumento("--git-dir=", &self.carpeta.join(".git")))
            .arg(argumento("--work-tree=", &self.carpeta))
            .args(orden)
            .args(opciones);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut git, 0x0800_0000);
        ejecutar(git, self.hasta)
    }
}

/// Corre un comando con hora límite y tope de salida.
fn ejecutar(mut orden: Command, hasta: Instant) -> Result<Vec<u8>, ErrorGit> {
    let mut hijo = orden
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| error("No pude abrir el programa git."))?;
    let resultado = esperar(&mut hijo, hasta);
    if resultado.is_err() {
        let _ = hijo.kill();
        let _ = hijo.wait();
    }
    resultado
}

fn esperar(hijo: &mut Child, hasta: Instant) -> Result<Vec<u8>, ErrorGit> {
    let fallo = || error("Git no pudo leer el repositorio.");
    let tarde = || error("Git tardó demasiado en responder.");
    let tubo = hijo.stdout.take().ok_or_else(fallo)?;
    let (enviar, recibir) = mpsc::channel();
    thread::spawn(move || {
        let mut salida = Vec::new();
        let leido = tubo.take(TOPE + 1).read_to_end(&mut salida);
        let _ = enviar.send(leido.map(|_| salida));
    });
    let salida = recibir
        .recv_timeout(hasta.saturating_duration_since(Instant::now()))
        .map_err(|_| tarde())?
        .map_err(|_| fallo())?;
    if salida.len() as u64 > TOPE {
        return Err(error("El repositorio tiene demasiados cambios para leerlo."));
    }
    loop {
        match hijo.try_wait() {
            Ok(Some(fin)) if fin.success() => return Ok(salida),
            Ok(None) if Instant::now() < hasta => thread::sleep(Duration::from_millis(5)),
            Ok(None) => return Err(tarde()),
            _ => return Err(fallo()),
        }
    }
}

/// Lee `status --porcelain=v2 --branch -z`. El segundo dato dice si aún no hay commits.
fn estado_de(salida: &[u8]) -> (EstadoGit, bool) {
    let mut estado = EstadoGit::default();
    let mut sin_commits = false;
    let mut partes = salida.split(|b| *b == 0);
    while let Some(parte) = partes.next() {
        let parte = String::from_utf8_lossy(parte);
        if let Some(rama) = parte.strip_prefix("# branch.head ") {
            estado.rama = (rama != "(detached)").then(|| rama.to_string());
        }
        sin_commits |= parte == "# branch.oid (initial)";
        // Antes de la ruta van tantos campos según la clase de registro.
        let campos = match parte.chars().next() {
            Some('1') => 9,
            Some('2') => 10,
            Some('u') => 11,
            Some('?') => 2,
            _ => continue,
        };
        let trozos: Vec<&str> = parte.splitn(campos, ' ').collect();
        let (Some(xy), Some(ruta)) = (trozos.get(1), trozos.get(campos - 1)) else { continue };
        let letra = match trozos[0] {
            "?" => "?",
            "2" => {
                partes.next(); // El nombre de antes viene aparte.
                if xy.starts_with('C') || xy.ends_with('C') { "A" } else { "R" }
            }
            "1" if xy.contains('D') => "D",
            "1" if xy.contains('A') => "A",
            _ => "M",
        };
        estado.total += 1;
        if estado.cambios.len() < MOSTRADOS {
            estado.cambios.push(format!("{letra} {ruta}"));
        }
    }
    (estado, sin_commits)
}

#[cfg(all(test, unix))]
mod pruebas {
    use super::*;

    #[test]
    fn corta_una_salida_sin_fin() {
        let inicio = Instant::now();
        let e = ejecutar(Command::new("yes"), inicio + LIMITE).unwrap_err();
        assert!(e.0.contains("demasiados"), "{e}");
    }

    #[test]
    fn corta_un_git_que_no_responde() {
        let t = tempfile::tempdir().unwrap();
        let correr = |programa: &str, argumentos: &[&str]| {
            assert!(Command::new(programa).args(argumentos).current_dir(t.path()).status().unwrap().success());
        };
        correr("git", &["init", "-q"]);
        // Incluir un tubo sin escritor deja a git esperando para siempre.
        correr("mkfifo", &[".git/tubo"]);
        correr("git", &["config", "include.path", "tubo"]);
        let e = leer(t.path(), Duration::from_millis(300)).unwrap_err();
        assert!(e.0.contains("demasiado"), "{e}");
    }
}
