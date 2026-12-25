//! Encierra una CLI que actúa sin consultar: solo ve sus herramientas y solo escribe en su copia (ADR 0012).

use crate::proceso::buscar;
use contratos::motores::{Decision, ErrorMotor, EventoMotor, ServidorAyudantes, Sesion};
use nucleo::{es_credencial, es_protegida};
use std::collections::{BTreeSet, VecDeque};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

pub const BWRAP: &str = "bwrap";
const PROXY: &str = "xdg-dbus-proxy";
/// Un proyecto mayor no se puede revisar entero, y entonces no se abre.
const ENTRADAS_MAXIMAS: usize = 1_000_000;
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
/// En `/run` están los servicios del sistema: apagar el equipo, cambiar la red, abrir contenedores.
const VACIAS: &[&str] = &["/tmp", "/var/tmp", "/var/log", "/media", "/mnt", "/run"];
const LLAVEROS: &str = "org.freedesktop.secrets";

pub struct Pedido<'a> {
    pub programa: &'a str,
    pub argumentos: Vec<String>,
    pub carpeta: &'a Path,
    /// De fuera, solo para leer.
    pub lecturas: &'a [PathBuf],
    /// La carpeta personal: queda vacía salvo lo que se nombra aquí.
    pub casa: &'a Path,
    pub escribe: bool,
    /// Datos de la CLI, dentro de la carpeta personal.
    pub propia: &'a str,
    /// Lo que ve en su lugar: una por proyecto, para que uno no lea ni cambie las conversaciones de otro.
    pub guarda: &'a Path,
    /// De esos datos, lo que le da permisos o lanza programas.
    pub propias_fijas: &'a [&'a str],
    /// Cómo se busca su sesión en el llavero.
    pub clave: &'a [(&'a str, &'a str)],
    /// El puente y su llave: de los datos de Malacate es lo único que entra, y solo para leer.
    pub ayudantes: Option<&'a ServidorAyudantes>,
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
        if ruta.is_dir() {
            // Sin lo segundo, lo que la IA escriba ahí se perdería sin decir nada.
            self.poner(&[&"--tmpfs", &ruta, &"--remount-ro", &ruta]);
        } else {
            self.poner(&[&"--ro-bind", &"/dev/null", &ruta]);
        }
    }
}

pub fn encerrar(pedido: &Pedido<'_>) -> Result<Encierro, ErrorMotor> {
    let falla = |que: &str| ErrorMotor::Falla(format!("No pude encerrar a la IA: {que}"));
    let casa = nucleo::ruta_real(pedido.casa).map_err(|e| falla(&e.to_string()))?;
    let carpeta = nucleo::ruta_real(pedido.carpeta).map_err(|e| falla(&e.to_string()))?;
    if casa.starts_with(&carpeta) {
        return Err(falla("la carpeta del proyecto contiene la carpeta personal"));
    }
    let programa = buscar(pedido.programa)?;
    let programa = nucleo::ruta_real(&programa).unwrap_or(programa);
    let hallado = revisar(&carpeta).ok_or_else(|| falla("el proyecto es demasiado grande para revisarlo"))?;

    let mut m = Montajes::default();
    m.poner(&[&"--unshare-pid", &"--unshare-ipc", &"--die-with-parent", &"--new-session", &"--clearenv"]);
    m.leer(Path::new("/"));
    m.poner(&[&"--dev", &"/dev", &"--proc", &"/proc"]);
    VACIAS.iter().map(Path::new).filter(|v| v.is_dir()).for_each(|v| m.vaciar(v));
    // Sin este archivo no hay internet.
    if let Some(nombres) = nucleo::ruta_real(Path::new("/etc/resolv.conf")).ok().filter(|r| r.starts_with("/run")) {
        m.leer(&nombres);
    }
    m.vaciar(&casa);

    let mut rutas = Vec::new();
    let mut herramientas = BTreeSet::from([casa.join(".rustup")]);
    for ruta in env::var_os("PATH").iter().flat_map(env::split_paths) {
        let Ok(ruta) = nucleo::ruta_real(&ruta) else { continue };
        if !ruta.starts_with(&casa) {
            rutas.push(ruta);
        } else if ruta != casa && ![".claude", ".codex"].iter().any(|o| ruta.starts_with(casa.join(o))) {
            // `bin` suele necesitar a estos vecinos. Los demás pueden guardar llaves, como `~/.docker/config.json`.
            if let Some(p) = ruta.parent().filter(|p| ruta.ends_with("bin") && *p != casa && *p != casa.join(".local"))
            {
                herramientas.extend(["lib", "libexec", "share", "install"].map(|v| p.join(v)));
            }
            herramientas.insert(ruta.clone());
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
    let datos = pedido.guarda.join("datos");
    fs::create_dir_all(&datos).map_err(|e| falla(&e.to_string()))?;
    let propia = casa.join(pedido.propia);
    m.poner(&[&"--bind", &datos, &propia]);
    for fija in pedido.propias_fijas.iter().map(|p| casa.join(p)) {
        if fija.exists() {
            m.leer(&fija);
        } else if fija.starts_with(&propia) {
            // Si falta y la crea la IA, en el turno siguiente mandaría.
            let vacia = pedido.guarda.join(if fija.extension().is_some() { "vacio.json" } else { "vacia" });
            if fija.extension().is_some() { fs::write(&vacia, "{}") } else { fs::create_dir_all(&vacia) }
                .map_err(|e| falla(&e.to_string()))?;
            m.poner(&[&"--ro-bind", &vacia, &fija]);
        }
    }

    // Antes que el proyecto: si una lo contiene, el proyecto sigue siendo suyo.
    for lectura in pedido.lecturas {
        let real = nucleo::ruta_real(lectura).ok().filter(|r| !casa.starts_with(r));
        let real = real.ok_or_else(|| falla("una carpeta adjunta ya no se puede abrir"))?;
        let hallado = revisar(&real).ok_or_else(|| falla("una carpeta adjunta es demasiado grande para revisarla"))?;
        m.leer(&real);
        hallado.credenciales.iter().for_each(|c| m.tapar(c));
        // La dirección de un repositorio puede llevar su contraseña.
        hallado.protegidas.iter().filter(|(p, _)| p.ends_with(".git") && p.is_dir()).for_each(|(p, _)| m.tapar(p));
    }
    m.poner(&[&if pedido.escribe { "--bind" } else { "--ro-bind" }, &carpeta, &carpeta]);
    hallado.protegidas.iter().filter(|(p, _)| !p.is_symlink()).for_each(|(p, _)| m.leer(p));
    let comun = git_comun(&carpeta);
    if let Some(comun) = &comun {
        m.leer(comun);
    }
    hallado.credenciales.iter().for_each(|c| m.tapar(c));
    let repositorios = hallado.protegidas.iter().map(|(p, _)| p).filter(|p| p.ends_with(".git") && p.is_dir());
    for (numero, config) in repositorios.chain(&comun).flat_map(|r| configuraciones(r)).enumerate() {
        let texto = fs::read(&config).map_err(|e| falla(&e.to_string()))?;
        let texto = String::from_utf8_lossy(&texto);
        let limpio = sin_llaves(&texto);
        if limpio != texto {
            let copia = pedido.guarda.join(format!("config-{numero}"));
            fs::write(&copia, limpio).map_err(|e| falla(&e.to_string()))?;
            m.poner(&[&"--ro-bind", &copia, &config]);
        }
    }

    // Al final: nada de lo anterior los tapa ni deja escribirlos.
    let ayudantes = pedido.ayudantes.iter().flat_map(|a| [Some(&a.programa), a.llave.as_ref()]);
    ayudantes.flatten().for_each(|ruta| m.leer(ruta));

    let llavero = match buscar_clave(pedido.clave) {
        Some(clave) => abrir_llavero(&clave)?,
        None => None,
    };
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

/// Dónde está la sesión de la IA en el llavero. `None` si no hay: la CLI dirá que falta iniciar sesión.
fn buscar_clave(clave: &[(&str, &str)]) -> Option<String> {
    // Sin datos, el llavero contesta con las claves de todos.
    if clave.is_empty() {
        return None;
    }
    let salida = Command::new("busctl")
        .args(["--user", "--json=short", "--timeout=5", "call", LLAVEROS, "/org/freedesktop/secrets"])
        .args(["org.freedesktop.Secret.Service", "SearchItems", "a{ss}", &clave.len().to_string()])
        .args(clave.iter().flat_map(|(nombre, valor)| [nombre, valor]))
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let respuesta: serde_json::Value = serde_json::from_slice(&salida.stdout).ok()?;
    let ruta = respuesta["data"].as_array()?.iter().find_map(|r| r[0].as_str())?;
    // Un `*` en la ruta le abriría las demás.
    (ruta.starts_with("/org/freedesktop/secrets/") && !ruta.contains('*')).then(|| ruta.to_string())
}

/// El llavero no separa por programa: quien habla con él lee las claves de todos. Aquí se puede buscar, pero solo
/// leer una. Guardar queda fuera, porque permitiría cambiar las ajenas.
fn reglas_llavero(clave: &str) -> [String; 6] {
    const RAIZ: &str = "/org/freedesktop/secrets";
    [
        ("Secret.Service.OpenSession", RAIZ.to_string()),
        ("Secret.Service.Unlock", RAIZ.to_string()),
        ("DBus.Properties.Get", RAIZ.to_string()),
        ("Secret.Collection.SearchItems", format!("{RAIZ}/collection/*")),
        ("Secret.Session.Close", format!("{RAIZ}/session/*")),
        ("Secret.Item.GetSecret", clave.to_string()),
    ]
    .map(|(metodo, ruta)| format!("--call={LLAVEROS}=org.freedesktop.{metodo}@{ruta}"))
}

/// Del bus solo pasa la sesión de la IA: por ahí se podría pedir a otro programa que actúe afuera.
fn abrir_llavero(clave: &str) -> Result<Option<Llavero>, ErrorMotor> {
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
        .arg("--filter")
        .args(reglas_llavero(clave))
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
    let propia = nucleo::ruta_real(carpeta.join(texto.strip_prefix("gitdir:")?.trim())).ok()?;
    // Un repositorio ajeno podría apuntar a cualquier carpeta; Git anota en ambos lados.
    let vuelta = fs::read_to_string(propia.join("gitdir")).ok()?;
    if nucleo::ruta_real(Path::new(vuelta.trim())).ok()? != carpeta.join(".git") {
        return None;
    }
    let comun = fs::read_to_string(propia.join("commondir")).ok()?;
    let comun = nucleo::ruta_real(propia.join(comun.trim())).ok()?;
    // Las dos anotaciones las puede escribir la IA dentro del proyecto; esta carpeta, no.
    (propia.parent() == Some(&comun.join("worktrees")) && !propia.starts_with(carpeta)).then_some(comun)
}

/// Las configuraciones de un repositorio y de sus submódulos.
fn configuraciones(git: &Path) -> Vec<PathBuf> {
    let (mut halladas, mut pendientes) = (Vec::new(), vec![git.to_path_buf()]);
    while let Some(actual) = pendientes.pop() {
        for entrada in fs::read_dir(&actual).into_iter().flatten().flatten() {
            let (nombre, ruta) = (entrada.file_name(), entrada.path());
            if ruta.is_file() && (nombre == "config" || nombre == "config.worktree") {
                halladas.push(ruta);
            } else if entrada.file_type().is_ok_and(|t| t.is_dir())
                && !["objects", "refs", "logs", "hooks", "lfs"].iter().any(|n| nombre == *n)
            {
                pendientes.push(ruta);
            }
        }
    }
    halladas
}

/// Quita de una configuración de Git la contraseña de las direcciones y los encabezados con llave.
fn sin_llaves(texto: &str) -> String {
    let mut limpio = String::new();
    for linea in texto.split_inclusive('\n') {
        if linea.to_lowercase().contains("extraheader") {
            continue;
        }
        let mut resto = linea;
        while let Some(i) = resto.find("://") {
            let (antes, despues) = resto.split_at(i + 3);
            limpio.push_str(antes);
            let servidor = despues.find(['/', '"', ' ', '\n']).unwrap_or(despues.len());
            resto = despues[..servidor].rfind('@').map_or(despues, |arroba| &despues[arroba + 1..]);
        }
        limpio.push_str(resto);
    }
    limpio
}

/// Con su identidad: se puede mover la carpeta de arriba y poner otro archivo en la misma ruta.
type Delicado = (PathBuf, u64);

#[cfg(unix)]
fn identidad(datos: &fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::ino(datos)
}
#[cfg(not(unix))]
fn identidad(_: &fs::Metadata) -> u64 {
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
    // El segundo dato: si ahí solo se buscan llaves, porque ya está protegida o es de terceros.
    let mut pendientes = vec![(carpeta.to_path_buf(), false)];
    let mut vistas = 0;
    while let Some((actual, solo_llaves)) = pendientes.pop() {
        let entradas = match fs::read_dir(&actual) {
            Err(e) if e.kind() == ErrorKind::PermissionDenied && actual != carpeta => {
                hallado.protegidas.insert((actual.clone(), identidad(&actual.metadata().ok()?)));
                hallado.credenciales.insert(actual);
                continue;
            }
            otro => otro.ok()?,
        };
        for entrada in entradas {
            let entrada = entrada.ok()?;
            vistas += 1;
            if vistas > ENTRADAS_MAXIMAS {
                return None;
            }
            let (ruta, tipo) = (entrada.path(), entrada.file_type().ok()?);
            let nombre = entrada.file_name().to_string_lossy().to_lowercase();
            // Con `HEAD` y `config`, Git trata cualquier carpeta como un repositorio y obedece esa configuración.
            let protegida = !solo_llaves
                && (es_protegida(ruta.strip_prefix(carpeta).ok()?)
                    || nombre == "config" && actual.join("HEAD").exists());
            let credencial = !protegida && es_credencial(&nombre);
            if tipo.is_symlink() {
                // Un enlace no se puede montar: se vigila, y se protege su destino si está en el proyecto.
                let destino = nucleo::ruta_real(&ruta).ok().filter(|d| d.starts_with(carpeta) && d != carpeta);
                if protegida {
                    hallado.protegidas.insert((ruta, identidad(&entrada.metadata().ok()?)));
                    if let Some(destino) = destino {
                        let datos = destino.metadata().ok()?;
                        hallado.protegidas.insert((destino, identidad(&datos)));
                    }
                } else if credencial {
                    hallado.credenciales.extend(destino);
                }
                continue;
            }
            if credencial {
                hallado.credenciales.insert(ruta);
                continue;
            }
            // En `.git` hay ramas con cualquier nombre; sus llaves están en su configuración.
            if tipo.is_dir() && nombre != ".git" {
                let ajena = ["node_modules", "target"].contains(&nombre.as_str());
                pendientes.push((ruta.clone(), solo_llaves || protegida || ajena));
            }
            if protegida {
                hallado.protegidas.insert((ruta, identidad(&entrada.metadata().ok()?)));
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
}

impl Sesion for SesionEncerrada {
    fn siguiente(&mut self, espera: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
        if let Some(evento) = self.pendientes.pop_front() {
            return Ok(Some(evento));
        }
        let evento = self.sesion.siguiente(espera)?;
        if !evento.as_ref().is_some_and(EventoMotor::termina) {
            return Ok(evento);
        }
        // Pedir otro evento la cierra: abierta, todavía podría escribir después de la revisión.
        let _ = self.sesion.siguiente(Duration::ZERO);
        if let Some(salida) = self.encierro.aviso() {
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
        guarda: PathBuf,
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
        let guarda = raiz.path().join("guarda/a");
        Escena { raiz, casa, carpeta, guarda }
    }

    fn pedido<'a>(e: &'a Escena, carpeta: &'a Path, escribe: bool, guion: &str) -> Pedido<'a> {
        Pedido {
            programa: "sh",
            argumentos: vec!["-c".into(), guion.into()],
            carpeta,
            lecturas: &[],
            casa: &e.casa,
            escribe,
            propia: ".ia",
            guarda: &e.guarda,
            propias_fijas: &[".ia/config", ".ia/ajustes.json", ".ia/bin"],
            clave: &[],
            ayudantes: None,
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
        assert!(e.carpeta.join("src/nuevo.txt").exists() && e.guarda.join("datos/sesion").exists());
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
    fn rf_54_lee_lo_adjunto_y_no_lo_cambia() {
        let e = escena();
        let adjunta = e.casa.join("docs/marca");
        fs::create_dir_all(adjunta.join("sub/.git")).unwrap();
        fs::write(adjunta.join("sub/.git/config"), format!("url = https://yo:{}@sitio", "secreto")).unwrap();
        fs::write(adjunta.join("guia.md"), "azul").unwrap();
        fs::write(adjunta.join(".env"), "CLAVE=secreto").unwrap();
        let guion =
            "cat ../marca/guia.md; cat ../marca/.env ../marca/sub/.git/config ../otro.txt; echo x > ../marca/guia.md";
        // La segunda contiene al proyecto: no le quita poder escribir en él.
        for lecturas in [vec![adjunta.clone()], vec![e.casa.join("docs")]] {
            let pedido =
                Pedido { lecturas: &lecturas, ..pedido(&e, &e.carpeta, true, &format!("{guion}; echo y > y")) };
            let salida = Command::new(BWRAP).args(encerrar(&pedido).unwrap().argumentos.iter()).output().unwrap();
            let salida = String::from_utf8_lossy(&salida.stdout).into_owned();
            assert!(salida.starts_with("azul") && !salida.contains("secreto"), "{salida}");
            assert_eq!(salida.contains("de otro proyecto"), lecturas[0].ends_with("docs"));
            assert_eq!(fs::read_to_string(adjunta.join("guia.md")).unwrap(), "azul");
            assert!(e.carpeta.join("y").exists());
            fs::remove_file(e.carpeta.join("y")).unwrap();
        }
        for mala in [e.casa.clone(), e.raiz.path().to_path_buf(), e.casa.join("no-existe")] {
            assert!(encerrar(&Pedido { lecturas: &[mala], ..pedido(&e, &e.carpeta, true, "true") }).is_err());
        }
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
    fn un_repositorio_inventado_no_abre_la_carpeta_personal() {
        let e = escena();
        let nuevo = e.casa.join("docs/nuevo");
        fs::create_dir_all(&nuevo).unwrap();
        let d = nuevo.display();
        let guion = format!(
            "mkdir -p src/x src/worktrees/y; echo 'gitdir: {d}/src/x' > .git; echo {d}/.git > src/x/gitdir; echo {} > src/x/commondir",
            e.casa.display()
        );
        correr(&e, &nuevo, true, &guion);
        assert!(nuevo.join("src/x/commondir").exists());
        assert!(!correr(&e, &nuevo, true, "cat ~/.ssh/id_rsa").contains("secreto\n"));
        // Igual de bien hecho que uno real, pero dentro del proyecto.
        let guion = format!(
            "rm .git; echo 'gitdir: {d}/src/worktrees/y' > .git; echo {d}/.git > src/worktrees/y/gitdir; echo ../.. > src/worktrees/y/commondir"
        );
        correr(&e, &nuevo, true, &guion);
        assert_eq!(git_comun(&nuevo), None);
    }

    #[test]
    fn un_proyecto_no_ve_las_conversaciones_de_otro_ni_las_propias_de_la_persona() {
        let mut e = escena();
        fs::write(e.casa.join(".ia/charla"), "de la persona").unwrap();
        correr(&e, &e.carpeta, true, "echo mia > ~/.ia/charla");
        assert_eq!(correr(&e, &e.carpeta, true, "cat ~/.ia/charla"), "mia\n");
        e.guarda = e.raiz.path().join("guarda/b");
        assert!(correr(&e, &e.carpeta, true, "cat ~/.ia/charla").contains("cat:"));
        assert_eq!(fs::read_to_string(e.casa.join(".ia/charla")).unwrap(), "de la persona");
    }

    #[test]
    fn no_puede_darse_permisos_para_el_turno_siguiente() {
        let e = escena();
        correr(&e, &e.carpeta, true, "echo mal > ~/.ia/ajustes.json; echo mal > ~/.ia/bin/x; rm -rf ~/.ia/bin");
        assert_eq!(correr(&e, &e.carpeta, true, "cat ~/.ia/ajustes.json; ls ~/.ia/bin"), "{}");
    }

    #[test]
    fn no_llega_a_los_servicios_del_sistema() {
        let e = escena();
        let salida = correr(
            &e,
            &e.carpeta,
            true,
            "ls /run/dbus /run/systemd/private /var/log/*; test -r /etc/resolv.conf || echo sin red",
        );
        assert!(!salida.lines().any(|l| !l.contains("ls:")), "{salida}");
    }

    #[test]
    fn avisa_aunque_lo_escondan() {
        for (guion, donde) in [
            ("mkdir x; ln -s x .vscode", ".vscode"),
            ("mkdir -p docs/objects docs/refs; echo x > docs/HEAD; echo x > docs/config", "docs/config"),
            ("echo x > a.code-workspace", "a.code-workspace"),
            ("mkdir -p b/.vscode; chmod 000 b", "b"),
        ] {
            let e = escena();
            let encierro = encerrar(&pedido(&e, &e.carpeta, true, guion)).unwrap();
            Command::new(BWRAP).args(&encierro.argumentos).output().unwrap();
            let aviso = encierro.aviso().unwrap_or_default();
            assert!(aviso.contains(donde), "{guion}: {aviso}");
        }
    }

    #[test]
    fn revisa_cuando_la_cli_ya_cerro() {
        struct Tardia(PathBuf, bool);
        impl Sesion for Tardia {
            fn siguiente(&mut self, _: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
                if std::mem::replace(&mut self.1, true) {
                    fs::write(self.0.join(".envrc"), "x").unwrap();
                    return Err(ErrorMotor::SesionCerrada);
                }
                Ok(Some(EventoMotor::Fin))
            }
            fn responder(&mut self, _: &str, _: Decision) -> Result<(), ErrorMotor> {
                Ok(())
            }
            fn interrumpir(&mut self) -> Result<(), ErrorMotor> {
                Ok(())
            }
        }
        let e = escena();
        let encierro = encerrar(&pedido(&e, &e.carpeta, true, "true")).unwrap();
        let mut sesion = SesionEncerrada::nueva(Box::new(Tardia(e.carpeta.clone(), false)), encierro);
        let mut eventos = Vec::new();
        while !eventos.last().is_some_and(EventoMotor::termina) {
            eventos.extend(sesion.siguiente(Duration::ZERO).unwrap());
        }
        assert!(
            matches!(&eventos[..], [_, EventoMotor::AccionTermina { salida, .. }, EventoMotor::Fin] if salida.contains(".envrc")),
            "{eventos:?}"
        );
    }

    #[test]
    fn no_lee_llaves_escondidas_en_el_proyecto() {
        let e = escena();
        for (ruta, texto) in [
            ("ajustes/real.txt", "secreto1"),
            ("target/.env", "secreto2"),
            (".devcontainer/.env", "secreto3"),
            (".cargo/credentials.toml", "secreto4"),
            ("venv/certifi/cacert.pem", "publico"),
        ] {
            let ruta = e.carpeta.join(ruta);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, texto).unwrap();
        }
        std::os::unix::fs::symlink("ajustes/real.txt", e.carpeta.join(".env")).unwrap();
        git(&e.carpeta, &["remote", "add", "origin", "https://yo:secreto5@example.com/a/b.git"]);
        git(&e.carpeta, &["branch", "credentials"]);
        let guion = "cat .env ajustes/real.txt target/.env .devcontainer/.env .cargo/credentials.toml .git/config venv/certifi/cacert.pem; git log -1 --format=%s credentials";
        let salida = correr(&e, &e.carpeta, true, guion);
        assert!(!salida.contains("secreto"), "{salida}");
        assert!(salida.contains("url = https://example.com/a/b.git") && salida.contains("publicoa\n"), "{salida}");
        assert!(fs::read_to_string(e.carpeta.join(".git/config")).unwrap().contains("secreto5"));
    }

    #[test]
    fn limpia_la_configuracion_de_git() {
        let texto = "[http]\n\textraheader = AUTHORIZATION: basic abc\n[url \"https://a:b@c.com/\"]\n\tinsteadOf = https://c.com/x@y\n";
        assert_eq!(sin_llaves(texto), "[http]\n[url \"https://c.com/\"]\n\tinsteadOf = https://c.com/x@y\n");
    }

    #[test]
    fn escribir_en_lo_tapado_falla_a_la_vista() {
        let e = escena();
        fs::create_dir_all(e.carpeta.join("src/credentials")).unwrap();
        assert!(!correr(&e, &e.carpeta, true, "echo x > src/credentials/form.ts").is_empty());
    }

    #[test]
    fn una_carpeta_ajena_no_impide_trabajar() {
        use std::os::unix::fs::PermissionsExt;
        let e = escena();
        let datos = e.carpeta.join("datos");
        fs::create_dir(&datos).unwrap();
        fs::set_permissions(&datos, fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(correr(&e, &e.carpeta, true, "echo bien"), "bien\n");
        fs::set_permissions(&datos, fs::Permissions::from_mode(0o700)).unwrap();
    }

    #[test]
    fn del_llavero_solo_sale_una_clave() {
        let reglas = reglas_llavero("/org/freedesktop/secrets/collection/login/7");
        let que_leen: Vec<_> = reglas.iter().filter(|r| r.contains("GetSecret") || r.contains("--talk")).collect();
        let unica = "--call=org.freedesktop.secrets=org.freedesktop.Secret.Item.GetSecret@/org/freedesktop/secrets/collection/login/7";
        assert_eq!(que_leen, [unica]);
    }

    #[test]
    fn rf_37_encerrada_llega_a_los_ayudantes_y_a_nada_mas_de_malacate() {
        use std::io::Read;
        use std::os::unix::fs::PermissionsExt;
        if !disponible() {
            return;
        }
        let e = escena();
        let datos = e.casa.join(".local/share/malacate");
        let llaves = datos.join("llaves");
        fs::create_dir_all(&llaves).unwrap();
        fs::create_dir_all(e.casa.join("programas")).unwrap();
        let programa = e.casa.join("programas/malacate");
        fs::write(&programa, "#!/bin/sh\necho puente; cat \"$2\"\n").unwrap();
        fs::set_permissions(&programa, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(e.casa.join("programas/vecino"), "secreto").unwrap();
        fs::write(datos.join("malacate.db"), "secreto").unwrap();
        fs::write(llaves.join("2-1"), "secreto").unwrap();
        let llave = llaves.join("1-0");
        fs::write(&llave, "propia\n").unwrap();
        let servidor = ServidorAyudantes {
            nombre: "malacate".into(),
            programa: programa.clone(),
            argumentos: vec!["ayudantes".into(), llave.display().to_string()],
            llave: Some(llave.clone()),
        };
        let escucha = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let puerto = escucha.local_addr().unwrap().port();
        let (p, l, d) = (programa.display(), llave.display(), datos.display());
        let guion = format!(
            "{p} ayudantes {l}; echo x > {l}; echo x > {p}; rm -f {l} {p}; cat {d}/malacate.db {d}/llaves/2-1 {p}/../vecino; \
             ls -A {d} {d}/llaves; bash -c 'echo llego > /dev/tcp/127.0.0.1/{puerto}'"
        );
        let pedido = Pedido { ayudantes: Some(&servidor), ..pedido(&e, &e.carpeta, true, &guion) };
        let encierro = encerrar(&pedido).unwrap();
        let salida = Command::new(BWRAP).args(&encierro.argumentos).output().unwrap();
        let salida = format!("{}{}", String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr));
        assert!(salida.starts_with("puente\npropia\n"), "{salida}");
        for oculto in ["secreto", "2-1\n", "malacate.db\n"] {
            assert!(
                !salida.lines().filter(|l| !l.contains("cat:")).any(|l| format!("{l}\n").contains(oculto)),
                "{salida}"
            );
        }
        assert_eq!(fs::read_to_string(&llave).unwrap(), "propia\n");
        assert!(fs::read_to_string(&programa).unwrap().starts_with("#!"));
        escucha.set_nonblocking(true).unwrap();
        let mut llegada = String::new();
        escucha.accept().expect(&salida).0.read_to_string(&mut llegada).unwrap();
        assert_eq!(llegada, "llego\n");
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
        assert!(encierro.llavero.is_none());
        let llavero = abrir_llavero("/org/freedesktop/secrets/collection/prueba/0").unwrap();
        let enchufe = llavero.as_ref().map(|l| l.enchufe.clone());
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
        drop(llavero);
        let sobra = |l: &str| l == "sleep 7341" || enchufe.as_ref().is_some_and(|e| l.contains(&*e.to_string_lossy()));
        while vivos().lines().any(sobra) && Instant::now() < hasta {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(!vivos().lines().any(sobra));
        assert!(enchufe.is_none_or(|e| !e.exists()));
    }
}
