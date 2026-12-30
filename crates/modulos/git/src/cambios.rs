//! Qué cambió y en qué líneas. Leer no escribe nada; marcar solo agrega un commit suelto.

use super::*;
use std::collections::HashMap;
use std::path::Component;
use std::sync::atomic::{AtomicU64, Ordering};

/// Los que se nombran. El total los cuenta todos.
const NOMBRADOS: usize = 5000;
/// Más que esto no se muestra ni se cuenta línea por línea.
const TAMANO: u64 = 1024 * 1024;
/// Un archivo así no entra en la marca: Git guardaría otra copia de él por cada turno.
const TAMANO_MARCA: u64 = 5 * 1024 * 1024;
/// Se hace antes de cada turno: no puede retrasar la conversación.
const LIMITE_MARCA: Duration = Duration::from_secs(5);
/// Para volver atrás: escribir muchos archivos tarda, y a medias no se puede quedar.
const LIMITE_REGRESAR: Duration = Duration::from_secs(120);
const MARCAS: &str = "refs/malacate/";

const DIFERENCIA: &[&str] = &[
    "diff",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--ignore-submodules=all",
    "--submodule=short",
    "--find-renames",
];

fn repo_de(copia: &Path, limite: Duration) -> Result<Repo, ErrorGit> {
    let (carpeta, _) = raiz(copia).ok_or_else(|| error("Esta carpeta no es un repositorio de Git."))?;
    Ok(Repo { programa: programa()?, carpeta, hasta: Instant::now() + limite })
}

/// Un índice aparte, que se borra al soltarlo: el de la persona queda como estaba.
struct Aparte<'a> {
    repo: &'a Repo,
    filtros: Vec<String>,
    indice: PathBuf,
}

impl<'a> Aparte<'a> {
    fn nuevo(repo: &'a Repo) -> Result<Self, ErrorGit> {
        static CUENTA: AtomicU64 = AtomicU64::new(0);
        let filtros = repo.filtros()?;
        let gitdir = String::from_utf8(repo.correr(&["rev-parse", "--absolute-git-dir"], &[], &[])?);
        let gitdir = PathBuf::from(gitdir.map_err(|_| error(NO_PUDO))?.trim_end_matches(['\r', '\n']));
        let nombre = format!("malacate-{}-{}.index", std::process::id(), CUENTA.fetch_add(1, Ordering::Relaxed));
        let aparte = Self { repo, filtros, indice: gitdir.join(nombre) };
        if gitdir.join("index").exists() {
            fs::copy(gitdir.join("index"), &aparte.indice).map_err(|_| error(NO_PUDO))?;
        }
        Ok(aparte)
    }

    fn correr(&self, orden: &[&str], entrada: &[u8]) -> Result<Vec<u8>, ErrorGit> {
        let mut git = self.repo.preparar(orden, &[], &self.filtros);
        // Las rutas son las que se dieron: un nombre con `*` no elige otros archivos.
        git.env("GIT_INDEX_FILE", &self.indice).env("GIT_LITERAL_PATHSPECS", "1").current_dir(&self.repo.carpeta);
        for quien in ["AUTHOR", "COMMITTER"] {
            git.env(format!("GIT_{quien}_NAME"), "Malacate").env(format!("GIT_{quien}_EMAIL"), "malacate@localhost");
        }
        match ejecutar(git, entrada, self.repo.hasta)? {
            (salida, Some(0)) => Ok(salida),
            _ => Err(error(NO_PUDO)),
        }
    }

    /// Los que Git no conoce entran con su nombre y sin su contenido: así se comparan igual que los demás.
    fn con_sueltos(self, cuales: &[&str]) -> Result<Self, ErrorGit> {
        let orden = [&["ls-files", "-z", "--others", "--exclude-standard", "--"], cuales].concat();
        let salida = self.correr(&orden, &[])?;
        // Con `/` al final es otro repositorio metido aquí.
        let sueltos = elegidos(&salida, |ruta| !ruta.ends_with(b"/"));
        if !sueltos.is_empty() {
            self.correr(&["add", "--intent-to-add", "--pathspec-from-file=-", "--pathspec-file-nul"], &sueltos)?;
        }
        Ok(self)
    }
}

impl Drop for Aparte<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.indice);
        let _ = fs::remove_file(self.indice.with_extension("index.lock"));
    }
}

fn elegidos(rutas: &[u8], sirve: impl Fn(&[u8]) -> bool) -> Vec<u8> {
    rutas.split(|b| *b == 0).filter(|r| !r.is_empty() && sirve(r)).flat_map(|r| [r, b"\0"].concat()).collect()
}

/// El commit con que se compara. Sin commits todavía, una carpeta vacía.
fn base(repo: &Repo, desde: Option<&str>) -> Result<String, ErrorGit> {
    if let Some(desde) = desde {
        if desde.len() < 40 || !desde.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(error("Ese punto de partida no es un commit."));
        }
        return match repo.correr(&["cat-file", "-e", &format!("{desde}^{{commit}}")], &[], &[]) {
            Ok(_) => Ok(desde.into()),
            Err(_) => Err(error("Git ya no conserva el punto de partida de estos cambios.")),
        };
    }
    let salida = repo
        .correr(&["rev-parse", "--verify", "HEAD^{commit}"], &[], &[])
        .or_else(|_| repo.correr(&["hash-object", "-t", "tree", "--stdin"], &[], &[]))?;
    Ok(String::from_utf8_lossy(&salida).trim().to_string())
}

pub fn cambios(copia: &Path, desde: Option<&str>) -> Result<Cambios, ErrorGit> {
    let repo = repo_de(copia, LIMITE)?;
    let base = base(&repo, desde)?;
    let aparte = Aparte::nuevo(&repo)?.con_sueltos(&[])?;
    let mut archivos = de_git(&aparte.correr(&[DIFERENCIA, &["--raw", "--numstat", "-z", &base, "--"]].concat(), &[])?);
    archivos.sort_by(|a, b| a.ruta.cmp(&b.ruta));
    let total = archivos.len() as u32;
    archivos.truncate(NOMBRADOS);
    Ok(Cambios { archivos, total })
}

/// Lee `diff --raw --numstat -z`: primero la clase de cada archivo y después sus números.
fn de_git(salida: &[u8]) -> Vec<Cambio> {
    let texto = String::from_utf8_lossy(salida);
    let mut trozos = texto.split('\0');
    let mut archivos: Vec<Cambio> = Vec::new();
    let mut lugares: HashMap<String, usize> = HashMap::new();
    while let Some(trozo) = trozos.next() {
        if let Some(datos) = trozo.strip_prefix(':') {
            let letra = datos.rsplit(' ').next().and_then(|l| l.chars().next()).unwrap_or('M');
            let Some(primera) = trozos.next() else { break };
            let (antes, ruta) = match letra {
                'R' | 'C' => (Some(primera.to_string()), trozos.next().unwrap_or_default().to_string()),
                _ => (None, primera.to_string()),
            };
            let clase = match letra {
                'A' | 'C' => ClaseCambio::Nuevo,
                'D' => ClaseCambio::Borrado,
                'R' => ClaseCambio::Movido,
                _ => ClaseCambio::Cambiado,
            };
            let antes = antes.filter(|_| clase == ClaseCambio::Movido);
            lugares.insert(ruta.clone(), archivos.len());
            archivos.push(Cambio { ruta, antes, clase, mas: None, menos: None });
        } else if let [mas, menos, ruta] = trozo.splitn(3, '\t').collect::<Vec<_>>()[..] {
            // Si se movió, la ruta viene vacía y siguen la de antes y la de ahora.
            let ruta = if ruta.is_empty() { trozos.nth(1).unwrap_or_default() } else { ruta };
            if let Some(i) = lugares.get(ruta) {
                (archivos[*i].mas, archivos[*i].menos) = (mas.parse().ok(), menos.parse().ok());
            }
        }
    }
    archivos
}

/// Dentro de la copia, sin enlaces en el camino y fuera de lo que es de Git.
fn dentro(copia: &Path, ruta: &str) -> Result<PathBuf, ErrorGit> {
    let mala = || error("Ese archivo no es de esta copia.");
    let relativa = Path::new(ruta);
    let normal = |c: Component| matches!(c, Component::Normal(n) if !n.eq_ignore_ascii_case(".git"));
    if ruta.is_empty() || !relativa.components().all(normal) {
        return Err(mala());
    }
    let archivo = copia.join(relativa);
    let carpeta = archivo.parent().ok_or_else(mala)?;
    match nucleo::ruta_real(carpeta) {
        Ok(real) if real == carpeta => Ok(archivo),
        _ => Err(mala()),
    }
}

enum Leido {
    Texto(String),
    Otro(Detalle),
}

fn leer_archivo(copia: &Path, ruta: &str) -> Result<Leido, ErrorGit> {
    let falla = || error("No pude leer ese archivo.");
    let archivo = dentro(copia, ruta)?;
    let datos = fs::symlink_metadata(&archivo).map_err(|_| error("Ese archivo ya no está."))?;
    if datos.is_symlink() {
        let destino = fs::read_link(&archivo).map_err(|_| falla())?;
        return Ok(Leido::Otro(Detalle::Enlace(destino.to_string_lossy().into_owned())));
    }
    if !datos.is_file() {
        return Err(error("Eso no es un archivo."));
    }
    if datos.len() > TAMANO {
        return Ok(Leido::Otro(Detalle::MuyGrande { bytes: datos.len() }));
    }
    let mut bytes = Vec::new();
    // Pudo crecer desde que se midió.
    File::open(archivo).map_err(|_| falla())?.take(TAMANO).read_to_end(&mut bytes).map_err(|_| falla())?;
    if bytes.contains(&0) {
        return Ok(Leido::Otro(Detalle::Binario));
    }
    Ok(Leido::Texto(String::from_utf8_lossy(&bytes).into_owned()))
}

pub fn archivo(copia: &Path, ruta: &str) -> Result<Detalle, ErrorGit> {
    let repo = repo_de(copia, LIMITE)?;
    Ok(match leer_archivo(&repo.carpeta, ruta)? {
        Leido::Texto(texto) => {
            let numero = |i: usize| Some(i as u32 + 1);
            let linea = |(i, texto): (usize, &str)| Linea {
                clase: ClaseLinea::Igual,
                antes: numero(i),
                ahora: numero(i),
                texto: texto.into(),
            };
            let lineas: Vec<Linea> = texto.lines().enumerate().map(linea).collect();
            Detalle::Texto(if lineas.is_empty() { Vec::new() } else { vec![lineas] })
        }
        Leido::Otro(detalle) => detalle,
    })
}

pub fn detalle(copia: &Path, desde: Option<&str>, ruta: &str, antes: Option<&str>) -> Result<Detalle, ErrorGit> {
    let repo = repo_de(copia, LIMITE)?;
    let base = base(&repo, desde)?;
    let de_antes = antes.unwrap_or(ruta);
    // No se usa `dentro`: la carpeta de un archivo borrado puede ya no existir.
    let suya = |r: &str| !r.is_empty() && Path::new(r).components().all(|c| matches!(c, Component::Normal(_)));
    if ![ruta, de_antes].into_iter().all(suya) {
        return Err(error("Ese archivo no es de esta copia."));
    }
    let ahora = fs::symlink_metadata(repo.carpeta.join(ruta)).ok();
    if ahora.as_ref().is_some_and(|d| d.is_symlink())
        && let Leido::Otro(enlace) = leer_archivo(&repo.carpeta, ruta)?
    {
        return Ok(enlace);
    }
    let guardado = repo.correr(&["cat-file", "-s", &format!("{base}:{de_antes}")], &[], &[]);
    let guardado = guardado.ok().and_then(|s| String::from_utf8_lossy(&s).trim().parse::<u64>().ok());
    let bytes = guardado.unwrap_or(0).max(ahora.map_or(0, |d| d.len()));
    if bytes > TAMANO {
        return Ok(Detalle::MuyGrande { bytes });
    }
    let aparte = Aparte::nuevo(&repo)?.con_sueltos(&[ruta])?;
    let rutas = if ruta == de_antes { vec![ruta] } else { vec![ruta, de_antes] };
    let orden = [DIFERENCIA, &["--unified=3", "--inter-hunk-context=0", &base, "--"], &rutas].concat();
    Ok(tramos(&aparte.correr(&orden, &[])?))
}

/// Lee un `diff` de un solo archivo.
fn tramos(salida: &[u8]) -> Detalle {
    let texto = String::from_utf8_lossy(salida);
    let mut tramos: Vec<Vec<Linea>> = Vec::new();
    let (mut antes, mut ahora) = (0, 0);
    // No `lines()`: un retorno de carro al final de la línea también es un cambio.
    for linea in texto.split('\n') {
        if let Some(cabecera) = linea.strip_prefix("@@ -") {
            let numero = |parte: Option<&str>| parte?.split([',', ' ']).next()?.parse().ok();
            (antes, ahora) = (
                numero(Some(cabecera)).unwrap_or(0),
                numero(cabecera.split_once(" +").map(|(_, resto)| resto)).unwrap_or(0),
            );
            tramos.push(Vec::new());
            continue;
        }
        let Some(tramo) = tramos.last_mut() else {
            if linea.starts_with("Binary files ") {
                return Detalle::Binario;
            }
            continue;
        };
        let clase = match linea.as_bytes().first() {
            Some(b' ') => ClaseLinea::Igual,
            Some(b'+') => ClaseLinea::Mas,
            Some(b'-') => ClaseLinea::Menos,
            _ => continue,
        };
        let avanza = |numero: &mut u32, toca: bool| {
            toca.then(|| {
                *numero += 1;
                *numero - 1
            })
        };
        let (a, b) = (avanza(&mut antes, clase != ClaseLinea::Mas), avanza(&mut ahora, clase != ClaseLinea::Menos));
        tramo.push(Linea { clase, antes: a, ahora: b, texto: linea[1..].into() });
    }
    Detalle::Texto(tramos)
}

pub fn marcar(copia: &Path) -> Result<Option<String>, ErrorGit> {
    if raiz(copia).is_none() {
        return Ok(None);
    }
    let repo = repo_de(copia, LIMITE_MARCA)?;
    let aparte = Aparte::nuevo(&repo)?;
    let orden = ["ls-files", "-z", "--modified", "--deleted", "--others", "--exclude-standard"];
    // Sin datos: se borró. Una carpeta es otro repositorio.
    let cabe = |ruta: &[u8]| {
        let datos = fs::symlink_metadata(repo.carpeta.join(String::from_utf8_lossy(ruta).as_ref()));
        datos.map_or(true, |d| !d.is_dir() && d.len() <= TAMANO_MARCA)
    };
    let cambiadas = elegidos(&aparte.correr(&orden, &[])?, cabe);
    if !cambiadas.is_empty() {
        aparte.correr(&["update-index", "-z", "--add", "--remove", "--stdin"], &cambiadas)?;
    }
    let limpio = |s: Vec<u8>| String::from_utf8_lossy(&s).trim().to_string();
    let arbol = limpio(aparte.correr(&["write-tree"], &[])?);
    let marca = limpio(aparte.correr(&["commit-tree", &arbol, "-m", "Antes de un turno en Malacate"], &[])?);
    // Sin un nombre, la limpieza de Git se la llevaría.
    repo.correr(&["update-ref", &format!("{MARCAS}{marca}"), &marca], &[], &[])?;
    Ok(Some(marca))
}

fn es_marca(marca: &str) -> Result<(), ErrorGit> {
    let bien = marca.len() >= 40 && marca.bytes().all(|b| b.is_ascii_hexdigit());
    bien.then_some(()).ok_or_else(|| error("Ese momento no es una marca."))
}

pub fn poner(copia: &Path, marca: &str) -> Result<(), ErrorGit> {
    es_marca(marca)?;
    let repo = repo_de(copia, LIMITE_MARCA)?;
    let fuente = format!("--source={marca}");
    repo.correr(&["restore", "--quiet", &fuente, "--worktree"], &["--", ":/"], &repo.filtros()?).map(drop)
}

pub fn regresar(copia: &Path, de: &str, a: &str) -> Result<Vec<String>, ErrorGit> {
    es_marca(de)?;
    es_marca(a)?;
    let repo = repo_de(copia, LIMITE_REGRESAR)?;
    let grande =
        |ruta: &str| fs::symlink_metadata(repo.carpeta.join(ruta)).is_ok_and(|d| d.is_file() && d.len() > TAMANO_MARCA);
    // La marca no los guardó como están: cambiarlos sería perderlos.
    let mut quedan: Vec<String> =
        cambios(copia, Some(a))?.archivos.into_iter().map(|c| c.ruta).filter(|r| grande(r)).collect();
    llevar(&repo, de, a, &mut quedan).inspect_err(|_| {
        if let Ok(repo) = repo_de(copia, LIMITE_REGRESAR) {
            let _ = llevar(&repo, a, de, &mut quedan.clone());
        }
    })?;
    Ok(quedan)
}

fn llevar(repo: &Repo, de: &str, a: &str, quedan: &mut Vec<String>) -> Result<(), ErrorGit> {
    let orden = ["diff-tree", "-r", "-z", "--name-status", "--no-renames", de, a, "--"];
    let salida = repo.correr(&orden, &[], &[])?;
    let texto = String::from_utf8(salida).map_err(|_| error("Hay un nombre de archivo que no se puede leer."))?;
    let mut trozos = texto.split_terminator('\0');
    let (mut sobran, mut vuelven) = (Vec::new(), Vec::new());
    while let (Some(clase), Some(ruta)) = (trozos.next(), trozos.next()) {
        if !quedan.iter().any(|q| q == ruta) {
            if clase == "D" { &mut sobran } else { &mut vuelven }.push((clase == "A", ruta));
        }
    }
    // Está en el disco y la marca no lo tenía: Git lo ignora desde entonces. En Windows, «A» y «a» son el mismo archivo.
    let mismo = |ruta: &str| sobran.iter().any(|(_, s)| s.eq_ignore_ascii_case(ruta));
    vuelven.retain(|(nuevo, ruta)| {
        let ajeno = *nuevo && !mismo(ruta) && fs::symlink_metadata(repo.carpeta.join(ruta)).is_ok_and(|d| !d.is_dir());
        if ajeno {
            quedan.push(ruta.to_string());
        }
        !ajeno
    });
    for (_, ruta) in &sobran {
        if fs::symlink_metadata(repo.carpeta.join(ruta)).is_err() {
            continue;
        }
        let archivo = dentro(&repo.carpeta, ruta)?;
        fs::remove_file(&archivo)
            .map_err(|_| error(&format!("No pude quitar {ruta}: otro programa lo está usando.")))?;
        // Git no guarda carpetas vacías. Con algo dentro, esto falla y se queda.
        let mut carpeta = archivo.parent();
        while let Some(esta) = carpeta.filter(|c| *c != repo.carpeta && fs::remove_dir(c).is_ok()) {
            carpeta = esta.parent();
        }
    }
    if vuelven.is_empty() {
        return Ok(());
    }
    // Un enlace en el camino llevaría a escribir fuera.
    for (_, ruta) in &vuelven {
        let mut carpeta = repo.carpeta.clone();
        for parte in Path::new(ruta).parent().into_iter().flat_map(Path::components) {
            carpeta.push(parte);
            if carpeta.is_symlink() {
                return Err(error(&format!("{ruta} pasa por un enlace.")));
            }
        }
    }
    let rutas: Vec<u8> = vuelven.iter().flat_map(|(_, r)| [r.as_bytes(), b"\0"].concat()).collect();
    let fuente = format!("--source={a}");
    let orden = ["restore", "--quiet", &fuente, "--worktree", "--pathspec-from-file=-", "--pathspec-file-nul"];
    let mut git = repo.preparar(&orden, &[], &repo.filtros()?);
    git.env("GIT_LITERAL_PATHSPECS", "1").current_dir(&repo.carpeta);
    match ejecutar(git, &rutas, repo.hasta)? {
        (_, Some(0)) => Ok(()),
        _ => Err(error("Git no pudo escribir los archivos.")),
    }
}

pub fn soltar_marcas(carpeta: &Path, marcas: &[String]) -> Result<(), ErrorGit> {
    let Some((carpeta, _)) = raiz(carpeta) else { return Ok(()) };
    let repo = Repo { programa: programa()?, carpeta, hasta: Instant::now() + LIMITE };
    for marca in marcas.iter().filter(|m| m.len() >= 40 && m.bytes().all(|b| b.is_ascii_hexdigit())) {
        let _ = repo.correr(&["update-ref", "-d", &format!("{MARCAS}{marca}")], &[], &[]);
    }
    Ok(())
}
