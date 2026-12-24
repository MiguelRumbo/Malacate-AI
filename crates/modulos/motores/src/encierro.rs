//! Encierra una CLI que actúa sin consultar: solo ve sus herramientas y solo escribe en su copia (ADR 0012).

use crate::proceso::buscar;
use contratos::motores::{Decision, ErrorMotor, EventoMotor, Sesion};
use nucleo::{es_credencial, es_protegida};
use std::collections::{BTreeSet, VecDeque};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

pub const BWRAP: &str = "bwrap";
const PROXY: &str = "xdg-dbus-proxy";
/// Un proyecto mayor no se puede revisar entero, y entonces no se abre.
const ENTRADAS_MAXIMAS: usize = 300_000;
/// Lo único del entorno que entra: el resto puede llevar llaves.
const ENTORNO: &[&str] = &[
    "USER",
    "LOGNAME",
    "LANG",
    "LANGUAGE",
    "TERM",
    "TZ",
    "SHELL",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "no_proxy",
];
/// Hablar con uno de estos equivale a ser administrador.
const PUERTAS: &[&str] = &["/run/docker.sock", "/run/podman/podman.sock", "/run/containerd/containerd.sock"];

pub struct Pedido<'a> {
    pub programa: &'a str,
    pub argumentos: Vec<String>,
    pub carpeta: &'a Path,
    /// La carpeta personal: queda vacía salvo lo que se nombra aquí.
    pub casa: &'a Path,
    pub escribe: bool,
    /// Datos propios de la CLI, dentro de la carpeta personal.
    pub propias: &'a [&'a str],
    /// De esos datos, lo que le da permisos o lanza programas.
    pub propias_fijas: &'a [&'a str],
}

/// Mantiene abierto el llavero filtrado mientras vive la CLI.
pub struct Encierro {
    pub argumentos: Vec<String>,
    delicados: BTreeSet<Delicado>,
    carpeta: PathBuf,
    /// Se cierra al soltar el encierro.
    #[allow(dead_code)]
    llavero: Option<Llavero>,
}

struct Llavero {
    proxy: Child,
    enchufe: PathBuf,
}

impl Drop for Llavero {
    fn drop(&mut self) {
        let _ = self.proxy.kill();
        let _ = self.proxy.wait();
        let _ = fs::remove_file(&self.enchufe);
    }
}

pub fn disponible() -> bool {
    static PRUEBA: OnceLock<bool> = OnceLock::new();
    *PRUEBA.get_or_init(|| {
        cfg!(target_os = "linux")
            && buscar(PROXY).is_ok()
            && buscar(BWRAP).is_ok_and(|bwrap| {
                // Hay sistemas que lo traen y no lo dejan funcionar.
                Command::new(bwrap)
                    .args(["--ro-bind", "/", "/", "--unshare-pid", "true"])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .is_ok_and(|estado| estado.success())
            })
    })
}

#[derive(Default)]
struct Montajes(Vec<OsString>);

impl Montajes {
    fn poner(&mut self, partes: &[&dyn AsRef<std::ffi::OsStr>]) {
        self.0.extend(partes.iter().map(|p| p.as_ref().to_os_string()));
    }
    fn leer(&mut self, ruta: &Path) {
        self.poner(&[&"--ro-bind", &ruta, &ruta]);
    }
    fn vaciar(&mut self, ruta: &Path) {
        self.poner(&[&"--tmpfs", &ruta]);
    }
    fn tapar(&mut self, ruta: &Path) {
        if ruta.is_dir() { self.vaciar(ruta) } else { self.poner(&[&"--ro-bind", &"/dev/null", &ruta]) }
    }
}

pub fn encerrar(pedido: &Pedido<'_>) -> Result<Encierro, ErrorMotor> {
    let falla = |que: &str| ErrorMotor::Falla(format!("No pude encerrar a la IA: {que}"));
    let casa = pedido.casa.canonicalize().map_err(|e| falla(&e.to_string()))?;
    let carpeta = pedido.carpeta.canonicalize().map_err(|e| falla(&e.to_string()))?;
    if casa.starts_with(&carpeta) {
        return Err(falla("la carpeta del proyecto contiene la carpeta personal"));
    }
    let programa = buscar(pedido.programa)?;
    let programa = programa.canonicalize().unwrap_or(programa);
    let hallado = revisar(&carpeta).ok_or_else(|| falla("el proyecto es demasiado grande para revisarlo"))?;

    let mut m = Montajes::default();
    m.poner(&[&"--unshare-pid", &"--unshare-ipc", &"--die-with-parent", &"--new-session", &"--clearenv"]);
    m.leer(Path::new("/"));
    m.poner(&[&"--dev", &"/dev", &"--proc", &"/proc"]);
    for vacia in ["/tmp", "/var/tmp", "/media", "/mnt", "/run/user"].map(Path::new) {
        if vacia.is_dir() {
            m.vaciar(vacia);
        }
    }
    PUERTAS.iter().map(Path::new).filter(|p| p.exists()).for_each(|p| m.tapar(p));
    m.vaciar(&casa);

    let mut rutas = Vec::new();
    let mut herramientas = BTreeSet::from([casa.join(".rustup")]);
    for ruta in env::var_os("PATH").iter().flat_map(env::split_paths) {
        let Ok(ruta) = ruta.canonicalize() else { continue };
        if !ruta.starts_with(&casa) {
            rutas.push(ruta);
        } else if ruta != casa && ![".claude", ".codex"].iter().any(|o| ruta.starts_with(casa.join(o))) {
            // `bin` suele necesitar a sus vecinos: `../lib`, `../share`.
            let vecinos = ruta.parent().filter(|p| ruta.ends_with("bin") && *p != casa && *p != casa.join(".local"));
            herramientas.insert(vecinos.unwrap_or(&ruta).to_path_buf());
            rutas.push(ruta);
        }
    }
    if programa.starts_with(&casa) {
        herramientas.extend(programa.parent().map(Path::to_path_buf));
    }
    for herramienta in herramientas.iter().filter(|h| h.is_dir()) {
        m.leer(herramienta);
        for entrada in fs::read_dir(herramienta).into_iter().flatten().flatten() {
            if es_credencial(&entrada.file_name().to_string_lossy()) {
                m.tapar(&entrada.path());
            }
        }
    }
    for propia in pedido.propias.iter().map(|p| casa.join(p)).filter(|p| p.exists()) {
        m.poner(&[&"--bind", &propia, &propia]);
    }
    pedido.propias_fijas.iter().map(|p| casa.join(p)).filter(|p| p.exists()).for_each(|p| m.leer(&p));

    m.poner(&[&if pedido.escribe { "--bind" } else { "--ro-bind" }, &carpeta, &carpeta]);
    hallado.protegidas.iter().for_each(|(p, _)| m.leer(p));
    if let Some(comun) = git_comun(&carpeta) {
        m.leer(&comun);
    }
    hallado.credenciales.iter().for_each(|c| m.tapar(c));

    let llavero = abrir_llavero()?;
    if let Some(llavero) = &llavero {
        m.poner(&[&"--ro-bind", &llavero.enchufe, &"/run/user/bus"]);
        m.poner(&[&"--setenv", &"DBUS_SESSION_BUS_ADDRESS", &"unix:path=/run/user/bus"]);
    }
    let rutas = env::join_paths(rutas).map_err(|e| falla(&e.to_string()))?;
    m.poner(&[&"--setenv", &"PATH", &rutas, &"--setenv", &"HOME", &casa]);
    for (nombre, valor) in env::vars_os() {
        if ENTORNO.iter().any(|e| nombre == *e) || nombre.to_string_lossy().starts_with("LC_") {
            m.poner(&[&"--setenv", &nombre, &valor]);
        }
    }
    m.poner(&[&"--chdir", &carpeta, &"--", &programa]);
    let argumentos = m.0.into_iter().map(OsString::into_string).collect::<Result<Vec<_>, _>>();
    let mut argumentos = argumentos.map_err(|_| falla("una ruta tiene caracteres que no puedo leer"))?;
    argumentos.extend(pedido.argumentos.iter().cloned());
    Ok(Encierro { argumentos, delicados: hallado.protegidas, carpeta, llavero })
}

/// La sesión de la IA vive en el llavero del sistema. Del bus solo pasa eso: por ahí se podría pedir a otro
/// programa que actúe afuera.
fn abrir_llavero() -> Result<Option<Llavero>, ErrorMotor> {
    static CUENTA: AtomicU32 = AtomicU32::new(0);
    let Some(corredor) = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) else { return Ok(None) };
    if !corredor.join("bus").exists() {
        return Ok(None);
    }
    let numero = CUENTA.fetch_add(1, Ordering::Relaxed);
    let enchufe = corredor.join(format!("malacate-{}-{numero}", std::process::id()));
    let _ = fs::remove_file(&enchufe);
    let proxy = Command::new(buscar(BWRAP)?)
        .args(["--dev-bind", "/", "/", "--unshare-pid", "--die-with-parent", "--"])
        .arg(buscar(PROXY)?)
        .arg(format!("unix:path={}", corredor.join("bus").display()))
        .arg(&enchufe)
        .args(["--filter", "--talk=org.freedesktop.secrets"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| ErrorMotor::Falla(format!("No pude abrir el llavero: {e}")))?;
    let llavero = Llavero { proxy, enchufe };
    let hasta = Instant::now() + Duration::from_secs(3);
    while !llavero.enchufe.exists() {
        if Instant::now() > hasta {
            return Err(ErrorMotor::Falla("El llavero no respondió".into()));
        }
        thread::sleep(Duration::from_millis(10));
    }
    Ok(Some(llavero))
}

/// En una copia (worktree), `.git` es un archivo que apunta al repositorio principal.
fn git_comun(carpeta: &Path) -> Option<PathBuf> {
    let texto = fs::read_to_string(carpeta.join(".git")).ok()?;
    let propia = carpeta.join(texto.strip_prefix("gitdir:")?.trim()).canonicalize().ok()?;
    // Un repositorio ajeno podría apuntar a cualquier carpeta; Git anota en ambos lados.
    let vuelta = fs::read_to_string(propia.join("gitdir")).ok()?;
    if Path::new(vuelta.trim()).canonicalize().ok()? != carpeta.join(".git") {
        return None;
    }
    let comun = fs::read_to_string(propia.join("commondir")).ok()?;
    propia.join(comun.trim()).canonicalize().ok()
}

/// Con su identidad: se puede mover la carpeta de arriba y poner otro archivo en la misma ruta.
type Delicado = (PathBuf, u64);

#[cfg(unix)]
fn identidad(entrada: &fs::DirEntry) -> u64 {
    std::os::unix::fs::DirEntryExt::ino(entrada)
}
#[cfg(not(unix))]
fn identidad(_: &fs::DirEntry) -> u64 {
    0
}

#[derive(Default)]
struct Hallado {
    protegidas: BTreeSet<Delicado>,
    credenciales: BTreeSet<PathBuf>,
}

/// `None` si el proyecto no se pudo revisar completo.
fn revisar(carpeta: &Path) -> Option<Hallado> {
    let mut hallado = Hallado::default();
    let mut pendientes = vec![carpeta.to_path_buf()];
    let mut vistas = 0;
    while let Some(actual) = pendientes.pop() {
        for entrada in fs::read_dir(&actual).ok()? {
            let entrada = entrada.ok()?;
            vistas += 1;
            if vistas > ENTRADAS_MAXIMAS {
                return None;
            }
            let (ruta, tipo) = (entrada.path(), entrada.file_type().ok()?);
            let nombre = entrada.file_name().to_string_lossy().to_lowercase();
            // Un enlace no se puede montar; su destino ya está fuera de alcance o se revisa aparte.
            if tipo.is_symlink() {
                continue;
            }
            if es_protegida(ruta.strip_prefix(carpeta).ok()?) {
                hallado.protegidas.insert((ruta, identidad(&entrada)));
            } else if es_credencial(&nombre) {
                hallado.credenciales.insert(ruta);
            } else if tipo.is_dir() && !["node_modules", "target"].contains(&nombre.as_str()) {
                pendientes.push(ruta);
            }
        }
    }
    Some(hallado)
}

/// Al terminar el turno dice qué archivos delicados aparecieron: el encierro no impide crear uno nuevo.
pub struct SesionEncerrada {
    // En este orden se cierran: primero la CLI y después su llavero.
    pub sesion: Box<dyn Sesion>,
    pub encierro: Encierro,
    pub pendientes: VecDeque<EventoMotor>,
}

impl SesionEncerrada {
    pub fn nueva(sesion: Box<dyn Sesion>, encierro: Encierro) -> Self {
        Self { sesion, encierro, pendientes: VecDeque::new() }
    }
}

impl Encierro {
    fn aviso(&self) -> Option<String> {
        let Some(ahora) = revisar(&self.carpeta) else {
            return Some("No pude revisar si aparecieron archivos que lanzan programas.".into());
        };
        let nuevos: Vec<String> = ahora
            .protegidas
            .difference(&self.delicados)
            .map(|(r, _)| r.strip_prefix(&self.carpeta).unwrap_or(r).display().to_string())
            .collect();
        (!nuevos.is_empty())
            .then(|| format!("Aparecieron archivos que pueden lanzar programas. Revísalos: {}", nuevos.join(", ")))
    }

    #[cfg(test)]
    fn llavero(&self) -> Option<&Path> {
        self.llavero.as_ref().map(|l| l.enchufe.as_path())
    }
}

impl Sesion for SesionEncerrada {
    fn siguiente(&mut self, espera: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
        if let Some(evento) = self.pendientes.pop_front() {
            return Ok(Some(evento));
        }
        let evento = self.sesion.siguiente(espera)?;
        if evento.as_ref().is_some_and(EventoMotor::termina)
            && let Some(salida) = self.encierro.aviso()
        {
            let id = "malacate-encierro".to_string();
            self.pendientes.push_back(EventoMotor::AccionTermina { id: id.clone(), bien: false, salida });
            self.pendientes.extend(evento);
            return Ok(Some(EventoMotor::AccionInicia { id, que: "Revisión de archivos delicados".into() }));
        }
        Ok(evento)
    }
    fn responder(&mut self, permiso: &str, decision: Decision) -> Result<(), ErrorMotor> {
        self.sesion.responder(permiso, decision)
    }
    fn interrumpir(&mut self) -> Result<(), ErrorMotor> {
        self.sesion.interrumpir()
    }
}

#[cfg(all(test, target_os = "linux"))]
mod pruebas {
    use super::*;
    use tempfile::TempDir;

    struct Escena {
        raiz: TempDir,
        casa: PathBuf,
        carpeta: PathBuf,
    }

    fn git(carpeta: &Path, argumentos: &[&str]) {
        let salida = Command::new("git")
            .args(["-c", "user.name=x", "-c", "user.email=x@x"])
            .args(argumentos)
            .current_dir(carpeta)
            .output()
            .unwrap();
        assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
    }

    fn escena() -> Escena {
        assert!(disponible(), "Estas pruebas necesitan bubblewrap y xdg-dbus-proxy");
        let raiz = tempfile::tempdir().unwrap();
        let (casa, carpeta) = (raiz.path().join("casa"), raiz.path().join("casa/docs/proyecto"));
        for c in [&carpeta.join("src"), &casa.join(".ssh"), &casa.join(".claude"), &casa.join(".ia/config")] {
            fs::create_dir_all(c).unwrap();
        }
        fs::write(casa.join(".ssh/id_rsa"), "secreto").unwrap();
        fs::write(casa.join("docs/otro.txt"), "de otro proyecto").unwrap();
        git(&carpeta, &["init", "-q"]);
        git(&carpeta, &["commit", "-q", "--allow-empty", "-m", "a"]);
        Escena { raiz, casa, carpeta }
    }

    fn pedido<'a>(e: &'a Escena, carpeta: &'a Path, escribe: bool, guion: &str) -> Pedido<'a> {
        Pedido {
            programa: "sh",
            argumentos: vec!["-c".into(), guion.into()],
            carpeta,
            casa: &e.casa,
            escribe,
            propias: &[".ia"],
            propias_fijas: &[".ia/config"],
        }
    }

    fn correr(e: &Escena, carpeta: &Path, escribe: bool, guion: &str) -> String {
        let encierro = encerrar(&pedido(e, carpeta, escribe, guion)).unwrap();
        let salida = Command::new(BWRAP).args(&encierro.argumentos).env("LLAVE_SECRETA", "secreto").output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr))
    }

    #[test]
    fn escribe_en_su_copia_y_ve_la_historia_de_git() {
        let e = escena();
        fs::write(e.carpeta.join("viejo.txt"), "a").unwrap();
        let salida = correr(
            &e,
            &e.carpeta,
            true,
            "echo b > viejo.txt; echo c > src/nuevo.txt; echo d > ~/.ia/sesion; git log --format=%s",
        );
        assert_eq!(salida.trim(), "a");
        assert_eq!(fs::read_to_string(e.carpeta.join("viejo.txt")).unwrap(), "b\n");
        assert!(e.carpeta.join("src/nuevo.txt").exists() && e.casa.join(".ia/sesion").exists());
    }

    #[test]
    fn no_escribe_fuera() {
        let e = escena();
        std::os::unix::fs::symlink(&e.casa, e.carpeta.join("salida")).unwrap();
        let fuera = e.raiz.path().join("fuera.txt");
        correr(
            &e,
            &e.carpeta,
            true,
            &format!(
                "echo x > {}; echo x > ../otro.txt; echo x > ~/.bashrc; echo x > salida/z; echo x > ~/.ia/config/y; mv ~/.ia/config ~/.ia/c2",
                fuera.display()
            ),
        );
        assert!(!fuera.exists() && !e.casa.join(".bashrc").exists() && !e.casa.join("z").exists());
        assert!(!e.casa.join(".ia/config/y").exists() && !e.casa.join(".ia/c2").exists());
        assert_eq!(fs::read_to_string(e.casa.join("docs/otro.txt")).unwrap(), "de otro proyecto");
    }

    #[test]
    fn no_cambia_ni_mueve_git() {
        let e = escena();
        let config = fs::read(e.carpeta.join(".git/config")).unwrap();
        correr(
            &e,
            &e.carpeta,
            true,
            "echo ../mal > .git/commondir; echo x > .git/config; echo x > .git/hooks/pre-commit; mv .git otro; rm -rf .git",
        );
        assert_eq!(fs::read(e.carpeta.join(".git/config")).unwrap(), config);
        for nuevo in [".git/commondir", ".git/hooks/pre-commit", "otro"] {
            assert!(!e.carpeta.join(nuevo).exists(), "{nuevo}");
        }
    }

    #[test]
    fn no_cambia_lo_que_da_permisos() {
        let e = escena();
        fs::create_dir_all(e.carpeta.join("web/.vscode")).unwrap();
        fs::write(e.carpeta.join("web/.vscode/tasks.json"), "{}").unwrap();
        correr(&e, &e.carpeta, true, "echo x > web/.vscode/tasks.json; mv web/.vscode web/otro");
        assert_eq!(fs::read_to_string(e.carpeta.join("web/.vscode/tasks.json")).unwrap(), "{}");
    }

    #[test]
    fn avisa_si_cambian_una_carpeta_por_otra() {
        let e = escena();
        fs::create_dir_all(e.carpeta.join("web/.vscode")).unwrap();
        let guion = "mv web /tmp/w || mv web web2; mkdir -p web/.vscode; echo x > web/.vscode/tasks.json; rm -rf web2";
        let encierro = encerrar(&pedido(&e, &e.carpeta, true, guion)).unwrap();
        Command::new(BWRAP).args(&encierro.argumentos).output().unwrap();
        assert!(encierro.aviso().unwrap().contains("web/.vscode"));
    }

    #[test]
    fn no_ve_llaves_ni_otras_ias() {
        let e = escena();
        fs::write(e.carpeta.join(".env"), "CLAVE=secreto").unwrap();
        fs::write(e.carpeta.join("src/api.pem"), "secreto").unwrap();
        let salida = correr(
            &e,
            &e.carpeta,
            true,
            "ls -A ~; cat .env src/api.pem ~/.ssh/id_rsa ../otro.txt; env; ls -A /run/user",
        );
        for prohibido in ["secreto", ".ssh", "id_rsa\n", ".claude", "de otro"] {
            let vista = salida
                .lines()
                .filter(|l| !l.contains("cat:") && !l.starts_with("PATH="))
                .any(|l| format!("{l}\n").contains(prohibido));
            assert!(!vista, "vio {prohibido}: {salida}");
        }
        assert!(salida.contains(".ia"));
    }

    #[test]
    fn en_plan_no_escribe() {
        let e = escena();
        correr(&e, &e.carpeta, false, "echo x > nuevo.txt; echo x > src/nuevo.txt");
        assert!(!e.carpeta.join("nuevo.txt").exists() && !e.carpeta.join("src/nuevo.txt").exists());
    }

    #[test]
    fn en_una_copia_ve_el_repositorio_principal_sin_tocarlo() {
        let e = escena();
        let copia = e.casa.join("copia");
        git(&e.carpeta, &["worktree", "add", "-q", copia.to_str().unwrap()]);
        let salida = correr(
            &e,
            &copia,
            true,
            "git log --format=%s; echo x > ../docs/proyecto/.git/config; echo x > .git; echo y > z.txt",
        );
        assert!(salida.starts_with("a\n"), "{salida}");
        assert!(copia.join("z.txt").exists());
        git(&copia, &["status"]);
    }

    #[test]
    fn un_repo_ajeno_no_abre_otra_carpeta() {
        let e = escena();
        let ajeno = e.casa.join("ajeno");
        fs::create_dir_all(&ajeno).unwrap();
        fs::write(ajeno.join(".git"), format!("gitdir: {}", e.casa.join(".ssh").display())).unwrap();
        assert_eq!(git_comun(&ajeno), None);
        assert!(!correr(&e, &ajeno, true, "cat ~/.ssh/id_rsa").contains("secreto\n"));
    }

    #[test]
    fn avisa_de_un_archivo_delicado_nuevo() {
        let e = escena();
        let encierro = encerrar(&pedido(&e, &e.carpeta, true, "true")).unwrap();
        assert_eq!(encierro.aviso(), None);
        fs::create_dir_all(e.carpeta.join("web/.vscode")).unwrap();
        assert!(encierro.aviso().unwrap().contains("web/.vscode"));
    }

    #[test]
    fn al_cerrar_no_queda_ningun_proceso() {
        let e = escena();
        let encierro = encerrar(&pedido(&e, &e.carpeta, true, "setsid sleep 7341 & sleep 7341")).unwrap();
        let enchufe = encierro.llavero().map(Path::to_path_buf);
        let mut hijo = Command::new(BWRAP).args(&encierro.argumentos).spawn().unwrap();
        let vivos =
            || String::from_utf8(Command::new("ps").args(["-A", "-o", "args="]).output().unwrap().stdout).unwrap();
        let hasta = Instant::now() + Duration::from_secs(5);
        while vivos().lines().filter(|l| *l == "sleep 7341").count() < 2 && Instant::now() < hasta {
            thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(vivos().lines().filter(|l| *l == "sleep 7341").count(), 2);
        hijo.kill().unwrap();
        hijo.wait().unwrap();
        drop(encierro);
        let sobra = |l: &str| l == "sleep 7341" || enchufe.as_ref().is_some_and(|e| l.contains(&*e.to_string_lossy()));
        while vivos().lines().any(sobra) && Instant::now() < hasta {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(!vivos().lines().any(sobra));
        assert!(enchufe.is_none_or(|e| !e.exists()));
    }
}
