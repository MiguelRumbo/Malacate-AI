//! Lee el repositorio de la persona y maneja sus copias sin ejecutar nada de él.

mod cambios;
mod copias;
mod juntar;
mod salida;
mod trabajos;

use contratos::git::*;
use nucleo::a_la_vez;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, UNIX_EPOCH};

const LIMITE: Duration = Duration::from_secs(10);
/// Unos cien mil cambios. Más allá se rechaza antes que contar de menos.
const TOPE: u64 = 8 * 1024 * 1024;
const MOSTRADOS: usize = 50;
const LARGO_TITULO: usize = 200;
/// Se hace antes y después de cada turno: no puede retrasar la conversación.
const LIMITE_INVENTARIO: Duration = Duration::from_secs(3);
/// Para revisar todas las copias. Las que no alcancen se listan sin su estado.
const LIMITE_COPIAS: Duration = Duration::from_secs(20);
const COPIAS_MAXIMAS: usize = 200;
const NO_PUDO: &str = "Git no pudo leer el repositorio.";

/// Ajustes que mandan sobre los del repositorio.
const AJUSTES: &[(&str, &str)] = &[
    ("core.fsmonitor", "false"),
    ("core.hooksPath", if cfg!(windows) { "NUL" } else { "/dev/null" }),
    ("core.sshCommand", "false"),
    ("core.askPass", ""),
    ("credential.helper", ""),
    ("log.showSignature", "false"),
    ("status.submoduleSummary", "false"),
    // Lo más grande no se compara línea por línea.
    ("core.bigFileThreshold", "1m"),
];

pub struct ModuloGit;

impl Git for ModuloGit {
    fn estado(&self, carpeta: &Path) -> Result<Option<EstadoGit>, ErrorGit> {
        leer(carpeta, LIMITE)
    }

    fn inventario(&self, carpeta: &Path) -> Result<Option<Inventario>, ErrorGit> {
        let Ok(carpeta) = std::path::absolute(carpeta) else { return Ok(None) };
        if !es_raiz(&carpeta) {
            return Ok(None);
        }
        let repo = Repo { programa: programa()?, carpeta, hasta: Instant::now() + LIMITE_INVENTARIO };
        let salida = repo.correr(&["ls-files", "-z", "--cached", "--others", "--exclude-standard"], &[], &[])?;
        let salida = String::from_utf8_lossy(&salida);
        let archivos = salida.split('\0').filter(|a| !a.is_empty()).map(str::to_string).collect();
        // Falla si no está en ninguna rama.
        let rama = repo.correr(&["symbolic-ref", "--short", "HEAD"], &[], &[]).ok();
        let rama = rama.and_then(|r| Some(String::from_utf8(r).ok()?.trim().to_string()));
        Ok(Some(Inventario { rama, archivos }))
    }

    fn copias(&self, carpeta: &Path) -> Result<Vec<Copia>, ErrorGit> {
        let Some((carpeta, comun)) = raiz(carpeta) else { return Ok(Vec::new()) };
        let hasta = Instant::now() + LIMITE_COPIAS;
        let base = Repo { programa: programa()?, carpeta: carpeta.clone(), hasta };
        let base = base.correr(&["rev-parse", "--verify", "HEAD^{commit}"], &[], &[]).ok();
        let base = base.and_then(|s| Some(String::from_utf8(s).ok()?.trim().to_string()));
        let registradas: Vec<_> = registradas(&comun)
            .into_iter()
            .take(COPIAS_MAXIMAS)
            .filter(|(gitdir, _)| nucleo::ruta_real(carpeta.join(".git")).ok().as_ref() != Some(gitdir))
            .filter(|(_, copia)| *copia != carpeta && copia.to_str().is_some())
            .collect();
        let mut copias =
            a_la_vez(&registradas, |(gitdir, copia)| describir(gitdir, copia.clone(), base.as_deref(), hasta));
        copias.sort_by_key(|c| std::cmp::Reverse(c.movida));
        Ok(copias)
    }

    fn reconoce(&self, carpeta: &Path, copia: &Path) -> bool {
        raiz(carpeta)
            .is_some_and(|(_, comun)| registradas(&comun).iter().any(|(gitdir, c)| c == copia && es_copia(gitdir, c)))
    }

    fn crear(&self, carpeta: &Path, lugar: &Path, nombre: &str, desde: Option<&str>) -> Result<Creada, ErrorGit> {
        copias::crear(carpeta, lugar, nombre, desde)
    }

    fn mover(&self, carpeta: &Path, copia: &Path, destino: &Path) -> Result<(), ErrorGit> {
        copias::mover(carpeta, copia, destino)
    }

    fn eliminar(&self, carpeta: &Path, copia: &Path, papelera: &Path) -> Result<(), ErrorGit> {
        copias::eliminar(carpeta, copia, papelera)
    }

    fn cambiados(&self, copia: &Path, desde: &str) -> Result<Vec<String>, ErrorGit> {
        copias::cambiados(copia, desde)
    }

    fn cambios(&self, copia: &Path, desde: Option<&str>) -> Result<Cambios, ErrorGit> {
        cambios::cambios(copia, desde)
    }

    fn detalle(&self, copia: &Path, desde: Option<&str>, ruta: &str, antes: Option<&str>) -> Result<Detalle, ErrorGit> {
        cambios::detalle(copia, desde, ruta, antes)
    }

    fn archivo(&self, copia: &Path, ruta: &str) -> Result<Detalle, ErrorGit> {
        cambios::archivo(copia, ruta)
    }

    fn marcar(&self, copia: &Path) -> Result<Option<String>, ErrorGit> {
        cambios::marcar(copia)
    }

    fn poner(&self, copia: &Path, marca: &str) -> Result<(), ErrorGit> {
        cambios::poner(copia, marca)
    }

    fn regresar(&self, copia: &Path, de: &str, a: &str) -> Result<Vec<String>, ErrorGit> {
        cambios::regresar(copia, de, a)
    }

    fn soltar_marcas(&self, carpeta: &Path, marcas: &[String]) -> Result<(), ErrorGit> {
        cambios::soltar_marcas(carpeta, marcas)
    }

    fn publicado(&self, carpeta: &Path) -> Result<Option<Publicado>, ErrorGit> {
        trabajos::publicado(carpeta)
    }

    fn union(&self, copia: &Path, con: &str, desde: Option<&str>) -> Result<Union, ErrorGit> {
        trabajos::union(copia, con, desde)
    }

    fn remoto(&self, carpeta: &Path) -> Result<Option<String>, ErrorGit> {
        salida::remoto(carpeta)
    }

    fn guardar(&self, copia: &Path, titulo: &str) -> Result<String, ErrorGit> {
        salida::guardar(copia, titulo)
    }

    fn juntar(&self, carpeta: &Path, copia: &Path, titulo: &str) -> Result<Juntada, ErrorGit> {
        juntar::juntar(carpeta, copia, titulo)
    }

    fn por_salir(&self, copia: &Path) -> Result<PorSalir, ErrorGit> {
        salida::por_salir(copia)
    }

    fn aparte(&self, copia: &Path, lugar: &Path, url: &str) -> Result<(), ErrorGit> {
        salida::aparte(copia, lugar, url)
    }

    fn traer(&self, carpeta: &Path, que: &Traida) -> Result<(), ErrorGit> {
        salida::traer(carpeta, que)
    }

    fn publicar(&self, copia: &Path, envio: &Publicacion) -> Result<(), ErrorGit> {
        salida::publicar(copia, envio)
    }
}

/// La carpeta y la de Git que comparten todas sus copias.
fn raiz(carpeta: &Path) -> Option<(PathBuf, PathBuf)> {
    let carpeta = std::path::absolute(carpeta).ok()?;
    if !es_raiz(&carpeta) {
        return None;
    }
    let punto = carpeta.join(".git");
    let comun = if punto.is_dir() { nucleo::ruta_real(punto).ok()? } else { es_worktree(&carpeta, &punto)? };
    Some((carpeta, comun))
}

/// Las copias que Git anotó: su carpeta dentro de `worktrees/` y dónde dice que están.
fn registradas(comun: &Path) -> Vec<(PathBuf, PathBuf)> {
    let Ok(entradas) = fs::read_dir(comun.join("worktrees")) else { return Vec::new() };
    entradas
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| {
            let punto = e.path().join(ruta_en(&e.path().join("gitdir"), "")?);
            // Con rutas relativas quedan `..`: se resuelve la carpeta si todavía existe.
            let copia = punto.parent()?;
            let relativa = copia.components().any(|c| c == std::path::Component::ParentDir);
            let copia = if relativa { nucleo::ruta_real(copia).unwrap_or(copia.into()) } else { copia.into() };
            // Git anota `C:/…` en Windows y la pantalla compara letra por letra: se escribe como en el sistema.
            Some((e.path(), copia.components().collect()))
        })
        .collect()
}

/// La carpeta y Git se reconocen el uno al otro, sin enlaces de por medio.
fn es_copia(gitdir: &Path, copia: &Path) -> bool {
    let punto = copia.join(".git");
    let suya = || nucleo::ruta_real(copia.join(ruta_en(&punto, "gitdir: ")?)).ok();
    nucleo::ruta_real(copia).is_ok_and(|real| real == copia)
        && es_worktree(copia, &punto).is_some()
        && suya() == nucleo::ruta_real(gitdir).ok()
}

fn describir(gitdir: &Path, carpeta: PathBuf, base: Option<&str>, hasta: Instant) -> Copia {
    let cuando = |n: &str| {
        let hora = fs::symlink_metadata(gitdir.join(n)).ok()?.modified().ok()?;
        i64::try_from(hora.duration_since(UNIX_EPOCH).ok()?.as_millis()).ok()
    };
    let movida = ["HEAD", "index", "logs/HEAD"].into_iter().filter_map(cuando).max();
    let rama = ruta_en(&gitdir.join("HEAD"), "ref: refs/heads/").map(|r| r.to_string_lossy().into_owned());
    let estado = if fs::symlink_metadata(&carpeta).is_err() {
        EstadoCopia::Borrada
    } else if !es_copia(gitdir, &carpeta) {
        EstadoCopia::Ajena
    } else {
        match leer_con(&carpeta, hasta.saturating_duration_since(Instant::now()).min(LIMITE), false) {
            Ok(Some(e)) => EstadoCopia::Sana { cambios: e.total, adelante: adelante(&carpeta, base, hasta) },
            Ok(None) => EstadoCopia::Ajena,
            Err(e) => EstadoCopia::Ilegible(e.0),
        }
    };
    Copia { carpeta, rama, estado, movida }
}

/// Commits de la copia que no están en `base`.
fn adelante(copia: &Path, base: Option<&str>, hasta: Instant) -> Option<u32> {
    let repo = Repo { programa: programa().ok()?, carpeta: copia.into(), hasta };
    let salida = repo.correr(&["rev-list", "--count", "HEAD", &format!("^{}", base?)], &["--"], &[]).ok()?;
    String::from_utf8(salida).ok()?.trim().parse().ok()
}

fn leer(carpeta: &Path, limite: Duration) -> Result<Option<EstadoGit>, ErrorGit> {
    leer_con(carpeta, limite, true)
}

/// Sin `titulos` no pide los últimos commits: abrir git cuesta, y con treinta copias se nota.
fn leer_con(carpeta: &Path, limite: Duration, titulos: bool) -> Result<Option<EstadoGit>, ErrorGit> {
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
    if titulos && !sin_commits {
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

/// La carpeta de Git que comparte con su repositorio, si este lo reconoce.
fn es_worktree(carpeta: &Path, punto: &Path) -> Option<PathBuf> {
    let gitdir = nucleo::ruta_real(carpeta.join(ruta_en(punto, "gitdir: ")?)).ok()?;
    let vuelta = gitdir.join(ruta_en(&gitdir.join("gitdir"), "")?);
    let comun = nucleo::ruta_real(gitdir.join(ruta_en(&gitdir.join("commondir"), "")?)).ok()?;
    // Sin lo segundo, una carpeta fabricada se reconocería sola y señalaría el historial de otro.
    let reconoce = nucleo::ruta_real(vuelta).ok()? == nucleo::ruta_real(punto).ok()?
        && gitdir.parent()? == comun.join("worktrees");
    (reconoce && sin_enlaces(&gitdir) && sin_enlaces(&comun)).then_some(comun)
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
    /// Los filtros que declara la configuración: Git los ejecutaría al comparar archivos o al escribirlos.
    fn filtros(&self) -> Result<Vec<String>, ErrorGit> {
        // La marca viaja por el mismo canal que las anulaciones: si no vuelve, este git las ignora.
        let marca = ["malacate.comprobado".to_string()];
        let salida = self.correr(
            &["config", "--includes", "--name-only", "-z"],
            &["--get-regexp", r"^(filter|malacate|merge)\."],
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
        let uniones = claves.split('\0').filter(|c| c.starts_with("merge.") && c.ends_with(".driver"));
        Ok(nombres
            .iter()
            .flat_map(|n| ["clean", "smudge", "process", "required"].map(|c| format!("filter.{n}.{c}")))
            .chain(uniones.map(str::to_string))
            .collect())
    }

    /// `anuladas` son claves que se dejan vacías; una clave `required` vacía es falsa.
    fn correr(&self, orden: &[&str], opciones: &[&str], anuladas: &[String]) -> Result<Vec<u8>, ErrorGit> {
        match ejecutar(self.preparar(orden, opciones, anuladas), &[], self.hasta)? {
            (salida, Some(0)) => Ok(salida),
            _ => Err(error(NO_PUDO)),
        }
    }

    /// La orden lista para correr, con lo que protege de la configuración del repositorio.
    fn preparar(&self, orden: &[&str], opciones: &[&str], anuladas: &[String]) -> Command {
        let mut git = self.preparar_con(&[], orden, anuladas);
        git.args(opciones);
        git
    }

    /// `ajustes` van antes de la orden.
    fn preparar_con(&self, ajustes_de_orden: &[&str], orden: &[&str], anuladas: &[String]) -> Command {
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
        // Sin su programa, unir dos versiones daría por bueno lo que nadie unió: se prefiere decir que choca.
        let nada = |c: &str| if c.starts_with("merge.") { "false" } else { "" };
        let ajustes = AJUSTES.iter().copied().chain(anuladas.iter().map(|c| (c.as_str(), nada(c))));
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
            .args(ajustes_de_orden)
            .args(orden);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut git, 0x0800_0000);
        git
    }
}

/// Corre un comando con hora límite y tope de salida. Devuelve también con qué código terminó.
fn ejecutar(mut orden: Command, entrada: &[u8], hasta: Instant) -> Result<(Vec<u8>, Option<i32>), ErrorGit> {
    let mut hijo = orden
        .stdin(if entrada.is_empty() { Stdio::null() } else { Stdio::piped() })
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| error("No pude abrir el programa git."))?;
    if let Some(mut tubo) = hijo.stdin.take() {
        // Aparte: si git escribe antes de leerlo todo, los dos se quedarían esperando.
        let entrada = entrada.to_vec();
        thread::spawn(move || tubo.write_all(&entrada));
    }
    let resultado = esperar(&mut hijo, hasta);
    if resultado.is_err() {
        let _ = hijo.kill();
        let _ = hijo.wait();
    }
    resultado
}

fn esperar(hijo: &mut Child, hasta: Instant) -> Result<(Vec<u8>, Option<i32>), ErrorGit> {
    let fallo = || error(NO_PUDO);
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
            Ok(Some(fin)) => return Ok((salida, fin.code())),
            Ok(None) if Instant::now() < hasta => thread::sleep(Duration::from_millis(5)),
            Ok(None) => return Err(tarde()),
            Err(_) => return Err(fallo()),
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
        let e = ejecutar(Command::new("yes"), &[], inicio + LIMITE).unwrap_err();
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
