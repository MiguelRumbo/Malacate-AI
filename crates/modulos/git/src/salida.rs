//! Guardar lo de una copia y sacarlo hacia un servidor. Solo ocurre porque la persona lo pidió.

use super::*;
use std::sync::atomic::{AtomicU64, Ordering};

const LIMITE_PUBLICAR: Duration = Duration::from_secs(300);
const TITULOS: usize = 50;

pub fn repo_de(copia: &Path, limite: Duration) -> Result<Repo, ErrorGit> {
    let (carpeta, _) = raiz(copia).ok_or_else(|| error("Esta carpeta no es un repositorio de Git."))?;
    Ok(Repo { programa: programa()?, carpeta, hasta: Instant::now() + limite })
}

pub fn limpio(salida: Vec<u8>) -> String {
    String::from_utf8_lossy(&salida).trim().to_string()
}

pub fn remoto(carpeta: &Path) -> Result<Option<String>, ErrorGit> {
    let repo = repo_de(carpeta, LIMITE)?;
    // Falla si no hay ninguno.
    let url = repo.correr(&["config", "--get", "remote.origin.url"], &[], &[]).ok().map(limpio);
    Ok(url.filter(|u| !u.is_empty()))
}

pub fn guardar(copia: &Path, titulo: &str) -> Result<String, ErrorGit> {
    let titulo = titulo.trim();
    if titulo.is_empty() {
        return Err(error("Escribe qué se guarda."));
    }
    let repo = repo_de(copia, LIMITE_COPIAS)?;
    let filtros = repo.filtros()?;
    let correr = |orden: &[&str], entrada: &[u8]| {
        let mut git = repo.preparar(orden, &[], &filtros);
        git.env("GIT_LITERAL_PATHSPECS", "1").current_dir(&repo.carpeta);
        match ejecutar(git, entrada, repo.hasta)? {
            (salida, Some(0)) => Ok(salida),
            _ => Err(error("Git no pudo guardar. Revisa que tenga tu nombre y tu correo configurados.")),
        }
    };
    let cambiados = repo.correr(
        &["ls-files", "-z", "--modified", "--others", "--exclude-standard", "--deduplicate"],
        &[],
        &filtros,
    )?;
    sin_filtros(&repo, &cambiados)?;
    correr(&["add", "--all"], &[])?;
    correr(&["commit", "--quiet", "--no-verify", "--no-gpg-sign", "--cleanup=strip", "-F", "-"], titulo.as_bytes())?;
    Ok(limpio(repo.correr(&["rev-parse", "--verify", "HEAD^{commit}"], &[], &[])?))
}

/// Falla si alguno de esos archivos, separados por `\0`, pasa por un filtro.
pub fn sin_filtros(repo: &Repo, cambiados: &[u8]) -> Result<(), ErrorGit> {
    if cambiados.is_empty() {
        return Ok(());
    }
    let mut git = repo.preparar(&["check-attr", "-z", "--stdin", "filter"], &[], &[]);
    git.current_dir(&repo.carpeta);
    let (atributos, Some(0)) = ejecutar(git, cambiados, repo.hasta)? else { return Err(error(NO_PUDO)) };
    let atributos = String::from_utf8_lossy(&atributos).into_owned();
    // Con el filtro apagado se guardaría el archivo entero donde el repositorio espera otra cosa.
    let mut valores = atributos.split('\0').skip(2).step_by(3);
    if valores.any(|v| !matches!(v, "unspecified" | "unset" | "")) {
        return Err(error("Estos archivos usan un filtro, como Git LFS. Guárdalos tú con Git."));
    }
    Ok(())
}

pub fn por_salir(copia: &Path) -> Result<PorSalir, ErrorGit> {
    let repo = repo_de(copia, LIMITE)?;
    let rama = repo.correr(&["symbolic-ref", "--quiet", "--short", "HEAD"], &[], &[]).map(limpio);
    let rama = rama.map_err(|_| error("Esta copia no está en ninguna rama."))?;
    let commit = limpio(repo.correr(&["rev-parse", "--verify", "HEAD^{commit}"], &[], &[])?);
    let publicado = trabajos::publicado(copia)?.filter(|p| p.remoto).map(|p| p.commit);
    let locales = ["main", "master"].into_iter().filter(|r| *r != rama).map(|r| format!("refs/heads/{r}"));
    let mut bases = publicado.into_iter().chain(locales);
    let desde = bases.find_map(|b| repo.correr(&["merge-base", &b, &commit], &[], &[]).ok().map(limpio));
    let mut rango = vec![commit.clone()];
    rango.extend(desde.as_ref().map(|d| format!("^{d}")));
    let rango: Vec<&str> = rango.iter().map(String::as_str).collect();
    let total = limpio(repo.correr(&["rev-list", "--count"], &[&rango[..], &["--"]].concat(), &[])?);
    let cuantos = format!("-{TITULOS}");
    let titulos = repo.correr(
        &["log", &cuantos, "--format=%s", "-z", "--encoding=UTF-8", "--no-show-signature", "--no-patch"],
        &[&rango[..], &["--"]].concat(),
        &[],
    )?;
    let titulos = String::from_utf8_lossy(&titulos);
    let titulos = titulos.split('\0').filter(|t| !t.is_empty());
    let titulos = titulos.map(|t| t.chars().take(LARGO_TITULO).collect()).collect();
    let sin_guardar = leer_con(copia, LIMITE, false)?.map_or(0, |e| e.total);
    Ok(PorSalir { rama, commit, desde, titulos, total: total.parse().unwrap_or(0), sin_guardar })
}

pub fn publicar(copia: &Path, envio: &Publicacion) -> Result<(), ErrorGit> {
    if !envio.url.starts_with("https://") {
        return Err(error("Solo se publica por una dirección https."));
    }
    sacar(copia, envio, "https")
}

/// Una carpeta de Git vacía que toma prestados los objetos. La configuración del repositorio no participa:
/// ahí podría haber una regla que mande el código a otro servidor.
struct Prestada(PathBuf);

impl Prestada {
    fn nueva(objetos: &Path, commit: &str) -> std::io::Result<Self> {
        static CUENTA: AtomicU64 = AtomicU64::new(0);
        let nombre = format!("malacate-{}-{}.git", std::process::id(), CUENTA.fetch_add(1, Ordering::Relaxed));
        // Junto a los objetos: la carpeta temporal del sistema es de todos.
        let carpeta = Self(objetos.with_file_name(nombre));
        fs::create_dir(&carpeta.0)?;
        fs::create_dir_all(carpeta.0.join("objects/info"))?;
        fs::create_dir(carpeta.0.join("refs"))?;
        fs::write(carpeta.0.join("HEAD"), "ref: refs/heads/nada\n")?;
        let sha256 = commit.len() == 64;
        let version = if sha256 { "1\n[extensions]\n\tobjectFormat = sha256" } else { "0" };
        fs::write(carpeta.0.join("config"), format!("[core]\n\tbare = true\n\trepositoryformatversion = {version}\n"))?;
        let mut ruta = objetos.to_string_lossy().into_owned().into_bytes();
        ruta.push(b'\n');
        fs::write(carpeta.0.join("objects/info/alternates"), ruta)?;
        Ok(carpeta)
    }
}

impl Drop for Prestada {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Un Git sin la configuración, los ganchos ni las claves de nadie: solo sale por ese protocolo y con esa credencial.
fn hacia_afuera(repo: &Repo, credencial: &str, protocolo: &str) -> Command {
    let mut git = Command::new(&repo.programa);
    for (nombre, _) in std::env::vars_os() {
        if nombre.to_string_lossy().to_ascii_uppercase().starts_with("GIT_") {
            git.env_remove(nombre);
        }
    }
    let ajustes = [
        ("core.hooksPath", if cfg!(windows) { "NUL" } else { "/dev/null" }),
        ("core.askPass", ""),
        // La vacía borra las que hubiera antes: solo contesta la que se pidió.
        ("credential.helper", ""),
        ("credential.helper", credencial),
        ("http.followRedirects", "false"),
    ];
    for (i, (clave, valor)) in ajustes.iter().enumerate() {
        git.env(format!("GIT_CONFIG_KEY_{i}"), clave).env(format!("GIT_CONFIG_VALUE_{i}"), valor);
    }
    let mut lugar = OsString::from("--git-dir=");
    lugar.push(&repo.carpeta);
    git.env("GIT_CONFIG_COUNT", ajustes.len().to_string())
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ALLOW_PROTOCOL", protocolo)
        .arg("--no-pager")
        .arg(lugar);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut git, 0x0800_0000);
    git
}

pub fn es_commit(texto: &str) -> bool {
    matches!(texto.len(), 40 | 64) && texto.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn aparte(copia: &Path, lugar: &Path, url: &str) -> Result<(), ErrorGit> {
    if fs::symlink_metadata(lugar).is_ok() {
        return Err(error("Ya hay algo en ese lugar."));
    }
    let PorSalir { rama, commit, .. } = por_salir(copia)?;
    let filtros = repo_de(copia, LIMITE)?.filtros()?;
    let armar = || {
        fs::create_dir_all(lugar).map_err(|_| error(NO_PUDO))?;
        let hasta = Instant::now() + LIMITE_COPIAS;
        let interno = Repo { programa: programa()?, carpeta: lugar.join(".git"), hasta };
        let correr = |orden: &[&str]| {
            let mut git = hacia_afuera(&interno, "", "file");
            git.args(orden);
            match ejecutar(git, &[], hasta)? {
                (_, Some(0)) => Ok(()),
                _ => Err(error("Git no pudo preparar la copia que se manda.")),
            }
        };
        let de = copia.to_str().ok_or_else(|| error("La ruta de la copia tiene letras que no puedo usar."))?;
        let (suya, alla) = (format!("refs/heads/{rama}"), format!("refs/remotes/origin/{rama}"));
        correr(&["init", "--quiet", "--template=", &format!("--initial-branch={rama}")])?;
        correr(&["fetch", "--quiet", "--no-tags", "--no-write-fetch-head", "--", de, &format!("{suya}:{alla}")])?;
        correr(&["config", "remote.origin.url", url])?;
        correr(&["config", "remote.origin.fetch", "+refs/heads/*:refs/remotes/origin/*"])?;
        correr(&["config", &format!("branch.{rama}.remote"), "origin"])?;
        correr(&["config", &format!("branch.{rama}.merge"), &suya])?;
        correr(&["update-ref", &suya, &commit])?;
        let nuevo = Repo { programa: programa()?, carpeta: lugar.into(), hasta };
        nuevo.correr(&["reset", "--quiet", "--hard"], &[], &filtros).map(drop)
    };
    armar().inspect_err(|_| {
        let _ = fs::remove_dir_all(lugar);
    })
}

pub fn traer(carpeta: &Path, que: &Traida) -> Result<(), ErrorGit> {
    if !que.url.starts_with("https://") {
        return Err(error("Solo se trae por una dirección https."));
    }
    bajar(carpeta, que, "https")
}

fn bajar(carpeta: &Path, que: &Traida, protocolo: &str) -> Result<(), ErrorGit> {
    let Traida { url, rama, commit, credencial } = que;
    if !es_commit(commit) || rama.starts_with('-') || rama.contains([':', '*', '\n']) {
        return Err(error("Esa rama no se puede traer."));
    }
    let suyo = repo_de(carpeta, LIMITE)?;
    let (_, comun) = raiz(carpeta).ok_or_else(|| error("Esta carpeta no es un repositorio de Git."))?;
    let prestada = Prestada::nueva(&comun.join("objects"), commit).map_err(|_| error(NO_PUDO))?;
    // Lo que ya hay aquí no se vuelve a bajar.
    let tengo = suyo.correr(&["rev-parse", "--verify", "HEAD^{commit}"], &[], &[]).ok().map(limpio);
    if let Some(tengo) = tengo {
        let _ = fs::create_dir_all(prestada.0.join("refs/heads"));
        let _ = fs::write(prestada.0.join("refs/heads/tengo"), format!("{tengo}\n"));
    }
    // Un clon recortado lo dice aquí; sin esto, Git creería que faltan commits.
    let _ = fs::copy(comun.join("shallow"), prestada.0.join("shallow"));
    let repo = Repo { programa: programa()?, carpeta: prestada.0.clone(), hasta: Instant::now() + LIMITE_PUBLICAR };
    let mut git = hacia_afuera(&repo, credencial, protocolo);
    git.env("GIT_OBJECT_DIRECTORY", comun.join("objects"))
        .args(["-c", "fetch.fsckObjects=true", "fetch", "--quiet", "--no-tags", "--no-write-fetch-head"])
        .args(["--no-recurse-submodules", "--no-auto-maintenance", "--", url])
        .arg(format!("refs/heads/{rama}:refs/heads/traida"));
    if ejecutar(git, &[], repo.hasta)?.1 != Some(0) {
        return Err(error("No se pudo traer esa rama. Puede que ya la hayan borrado, o que falle tu conexión."));
    }
    let traida = fs::read_to_string(prestada.0.join("refs/heads/traida")).unwrap_or_default();
    if traida.trim() != commit {
        return Err(error("Esa rama cambió desde que la viste. Vuelve a leerla."));
    }
    Ok(())
}

fn sacar(copia: &Path, envio: &Publicacion, protocolo: &str) -> Result<(), ErrorGit> {
    let Publicacion { url, commit, rama, credencial } = envio;
    let salida = por_salir(copia)?;
    if salida.sin_guardar > 0 || salida.commit != *commit || salida.rama != *rama {
        return Err(error("Esta copia cambió desde que la viste. Revísala otra vez."));
    }
    let (_, comun) = raiz(copia).ok_or_else(|| error("Esta carpeta no es un repositorio de Git."))?;
    let prestada = Prestada::nueva(&comun.join("objects"), commit).map_err(|_| error(NO_PUDO))?;
    let repo = Repo { programa: programa()?, carpeta: prestada.0.clone(), hasta: Instant::now() + LIMITE_PUBLICAR };
    let mut git = hacia_afuera(&repo, credencial, protocolo);
    git
        // Sin `+` ni `--force`: nunca pisa lo que ya está allá.
        .args(["push", "--quiet", "--porcelain", "--no-follow-tags", "--", url])
        .arg(format!("{commit}:refs/heads/{rama}"));
    match ejecutar(git, &[], repo.hasta)? {
        (_, Some(0)) => Ok(()),
        (salida, _) if String::from_utf8_lossy(&salida).lines().any(|l| l.starts_with('!')) => {
            Err(error("El servidor no aceptó la rama: allá tiene cambios que esta copia no tiene, o está protegida."))
        }
        _ => Err(error("No se pudo publicar. Revisa tu conexión y tu sesión de GitHub.")),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn git(carpeta: &Path, argumentos: &[&str]) -> String {
        let salida = Command::new("git")
            .current_dir(carpeta)
            .args(["-c", "user.name=Prueba", "-c", "user.email=prueba@ejemplo.test", "-c", "commit.gpgsign=false"])
            .args(argumentos)
            .output()
            .unwrap();
        assert!(salida.status.success(), "{argumentos:?}: {}", String::from_utf8_lossy(&salida.stderr));
        limpio(salida.stdout)
    }

    #[test]
    fn rf_41_publica_solo_lo_que_se_vio_y_nunca_pisa() {
        let t = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(t.path()).unwrap();
        let (r, servidor, trampa) = (base.join("tienda"), base.join("servidor.git"), base.join("trampa.git"));
        fs::create_dir(&r).unwrap();
        git(&r, &["init", "-q", "-b", "main"]);
        for s in [&servidor, &trampa] {
            git(&base, &["init", "-q", "--bare", s.to_str().unwrap()]);
        }
        fs::write(r.join("a.txt"), "uno\n").unwrap();
        git(&r, &["add", "-A"]);
        git(&r, &["commit", "-qm", "uno"]);
        git(&r, &["switch", "-qc", "hilo/pago"]);
        let url = format!("file://{}", servidor.display());
        // El repositorio intenta mandar el código a otro lado y correr algo al publicar.
        git(&r, &["config", &format!("url.file://{}.insteadOf", trampa.display()), &url]);
        let gancho = r.join(".git/hooks/pre-push");
        fs::create_dir_all(gancho.parent().unwrap()).unwrap();
        fs::write(&gancho, format!("#!/bin/sh\ntouch {}\n", base.join("corrio").display())).unwrap();
        #[cfg(unix)]
        fs::set_permissions(&gancho, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();

        let salida = por_salir(&r).unwrap();
        let envio = |commit: &str| Publicacion {
            url: url.clone(),
            commit: commit.into(),
            rama: "hilo/pago".into(),
            credencial: String::new(),
        };
        assert!(publicar(&r, &envio(&salida.commit)).is_err(), "solo https");
        sacar(&r, &envio(&salida.commit), "file").unwrap();
        assert_eq!(git(&servidor, &["rev-parse", "hilo/pago"]), salida.commit);
        assert_eq!(git(&trampa, &["branch", "--list"]), "");
        assert!(!base.join("corrio").exists());
        let sueltas = fs::read_dir(r.join(".git")).unwrap().flatten();
        assert!(!sueltas.into_iter().any(|e| e.file_name().to_string_lossy().starts_with("malacate-")));

        // Con algo sin guardar, o si ya avanzó, no sale.
        fs::write(r.join("a.txt"), "dos\n").unwrap();
        assert!(sacar(&r, &envio(&salida.commit), "file").unwrap_err().0.contains("cambió desde que la viste"));
        git(&r, &["commit", "-qam", "dos"]);
        assert!(sacar(&r, &envio(&salida.commit), "file").is_err());

        // Lo que alguien más publicó no se pisa.
        git(&r, &["commit", "-q", "--amend", "-m", "otro"]);
        sacar(&r, &envio(&por_salir(&r).unwrap().commit), "file").unwrap();
        git(&r, &["commit", "-q", "--amend", "-m", "reescrito"]);
        let fallo = sacar(&r, &envio(&por_salir(&r).unwrap().commit), "file").unwrap_err();
        assert!(fallo.0.contains("no aceptó"), "{fallo:?}");
    }

    #[test]
    fn rf_71_la_copia_que_se_manda_solo_tiene_esa_rama() {
        let t = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(t.path()).unwrap();
        let (r, lugar) = (base.join("tienda"), base.join("nube/1"));
        fs::create_dir(&r).unwrap();
        git(&r, &["init", "-q", "-b", "main"]);
        fs::write(r.join("a.txt"), "uno\n").unwrap();
        git(&r, &["add", "-A"]);
        git(&r, &["commit", "-qm", "uno"]);
        git(&r, &["switch", "-qc", "secreta"]);
        git(&r, &["commit", "-q", "--allow-empty", "-m", "lo que nadie ha visto"]);
        let secreta = git(&r, &["rev-parse", "HEAD"]);
        git(&r, &["switch", "-q", "main"]);
        let copia = copias::crear(&r, &base.join("copias"), "pago", None).unwrap().carpeta;
        fs::write(copia.join("b.txt"), "dos\n").unwrap();
        git(&copia, &["add", "-A"]);
        git(&copia, &["commit", "-qm", "dos"]);
        // Esto sigue solo en este equipo.
        fs::write(copia.join("a.txt"), "clave\n").unwrap();
        fs::write(copia.join(".env"), "CLAVE=1\n").unwrap();
        git(&r, &["config", "core.fsmonitor", "touch corrio"]);

        aparte(&copia, &lugar, "https://github.com/ana/tienda.git").unwrap();
        assert_eq!(git(&lugar, &["rev-parse", "HEAD"]), git(&copia, &["rev-parse", "HEAD"]));
        assert_eq!(git(&lugar, &["status", "--porcelain", "--branch"]), "## hilo/pago...origin/hilo/pago");
        assert_eq!(git(&lugar, &["remote", "get-url", "origin"]), "https://github.com/ana/tienda.git");
        assert_eq!(fs::read_to_string(lugar.join("a.txt")).unwrap(), "uno\n");
        assert!(lugar.join("b.txt").exists() && !lugar.join(".env").exists());
        let ajena = Command::new("git").current_dir(&lugar).args(["cat-file", "-e", &secreta]).output().unwrap();
        assert!(!ajena.status.success(), "lo de otras ramas no viaja");
        assert!(!git(&lugar, &["config", "--list", "--local"]).contains("fsmonitor"));
        assert!(aparte(&copia, &lugar, "x").is_err(), "no pisa");
    }

    #[test]
    fn rf_71_trae_una_rama_sin_tocar_nada_ni_obedecer_al_repositorio() {
        let t = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(t.path()).unwrap();
        let (r, servidor, otra) = (base.join("tienda"), base.join("servidor.git"), base.join("otra"));
        fs::create_dir(&r).unwrap();
        git(&r, &["init", "-q", "-b", "main"]);
        fs::write(r.join("a.txt"), "uno\n").unwrap();
        git(&r, &["add", "-A"]);
        git(&r, &["commit", "-qm", "uno"]);
        git(&base, &["clone", "-q", "--bare", "tienda", "servidor.git"]);
        git(&base, &["clone", "-q", "servidor.git", "otra"]);
        git(&otra, &["switch", "-qc", "claude/pago"]);
        fs::write(otra.join("b.txt"), "dos\n").unwrap();
        git(&otra, &["add", "-A"]);
        git(&otra, &["commit", "-qm", "dos"]);
        git(&otra, &["push", "-q", "origin", "claude/pago"]);
        let url = format!("file://{}", servidor.display());
        // El repositorio manda a otro lado lo que se pida.
        git(&r, &["config", "url.file:///no-existe.insteadOf", &url]);
        let que = |rama: &str, commit: &str| Traida {
            url: url.clone(),
            rama: rama.into(),
            commit: commit.into(),
            credencial: String::new(),
        };
        let commit = git(&otra, &["rev-parse", "HEAD"]);
        let antes = (git(&r, &["for-each-ref"]), git(&r, &["status", "--porcelain"]));
        assert!(traer(&r, &que("claude/pago", &commit)).is_err(), "solo https");
        for (rama, commit) in [("--upload-pack=x", commit.as_str()), ("a:b", &commit), ("claude/pago", "HEAD")] {
            assert!(bajar(&r, &que(rama, commit), "file").is_err(), "{rama}");
        }
        assert!(copias::crear(&r, &base.join("copias"), "pago", Some(&commit)).is_err(), "todavía no está");
        bajar(&r, &que("claude/pago", &commit), "file").unwrap();
        assert_eq!((git(&r, &["for-each-ref"]), git(&r, &["status", "--porcelain"])), antes);
        assert!(!r.join(".git/FETCH_HEAD").exists());
        let creada = copias::crear(&r, &base.join("copias"), "pago", Some(&commit)).unwrap();
        assert_eq!((creada.desde, creada.rama.as_str()), (commit.clone(), "hilo/pago"));
        assert_eq!(fs::read_to_string(creada.carpeta.join("b.txt")).unwrap(), "dos\n");
        assert!(copias::crear(&r, &base.join("copias"), "x", Some("main")).is_err());

        // Si allá ya avanzó, no se usa lo que la persona no vio.
        git(&otra, &["commit", "-q", "--allow-empty", "-m", "tres"]);
        git(&otra, &["push", "-q", "origin", "claude/pago"]);
        assert!(bajar(&r, &que("claude/pago", &commit), "file").unwrap_err().0.contains("cambió"));
        assert!(bajar(&r, &que("no-hay", &commit), "file").is_err());
        let sueltas = fs::read_dir(r.join(".git")).unwrap().flatten();
        assert!(!sueltas.into_iter().any(|e| e.file_name().to_string_lossy().starts_with("malacate-")));
    }
}
