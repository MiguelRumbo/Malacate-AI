//! El encierro en Linux: `bwrap` arma un equipo aparte con solo lo que se nombra aquí (ADR 0012 y 0042).

use crate::proyecto::{
    Delicado, Hallado, apartar, configuraciones, desvios, git_comun, repositorios_con_trampa, revisar, sin_llaves,
};
use crate::red::Red;
use contratos::aislamiento::Guardia;
use contratos::motores::ServidorAyudantes;
use nucleo::{buscar_programa, es_credencial};
use std::collections::BTreeSet;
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
/// Lo único del disco que se ve sin que nadie lo pida: los programas del sistema. Lo demás no existe adentro.
const SISTEMA: &[&str] =
    &["bin", "sbin", "lib", "lib32", "lib64", "libx32", "usr", "etc", "opt", "nix", "gnu", "snap", "sys"];
/// Lo único del entorno que entra: el resto puede llevar llaves.
const ENTORNO: &[&str] = &["USER", "LOGNAME", "LANG", "LANGUAGE", "TERM", "TZ", "SHELL"];
const PROXIES: &[&str] = &["HTTP_PROXY", "HTTPS_PROXY", "NO_PROXY", "http_proxy", "https_proxy", "no_proxy"];
/// Carpetas de herramientas que algunas buscan por su variable. Se ven, sin poder cambiarlas.
const HERRAMIENTAS: &[&str] = &[
    "JAVA_HOME",
    "ANDROID_HOME",
    "ANDROID_SDK_ROOT",
    "ANDROID_NDK_HOME",
    "GOROOT",
    "RUSTUP_HOME",
    "NVM_BIN",
    "PYENV_ROOT",
    "DOTNET_ROOT",
];
const LLAVEROS: &str = "org.freedesktop.secrets";
/// Donde se ve, adentro, la carpeta con la salida.
const SALIDA: &str = "/run/malacate";
/// Donde escucha, adentro, el ayudante que lleva a esa salida.
pub const PUERTO_DE_SALIDA: u16 = 47_831;

/// Algo de la persona o de Malacate que se ve en otra parte.
pub enum Propio {
    Escribe { real: PathBuf, dentro: PathBuf },
    Lee { real: PathBuf, dentro: PathBuf },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ComoGit {
    /// Ni guardar cambios: así trabaja quien no consulta (ADR 0012).
    Fijo,
    /// Guarda cambios y crea ramas; la configuración y los ganchos, que lanzan programas, no se tocan.
    Guardar,
}

/// El camino a la salida: sin él, lo encerrado usa la red del equipo.
pub struct Salida<'a> {
    pub red: Red,
    /// Malacate mismo, que adentro lleva las conexiones al enchufe.
    pub ayudante: &'a Path,
    /// Puertos de este equipo que adentro se ven en el mismo número.
    pub puertos: Vec<u16>,
}

pub struct Pedido<'a> {
    pub programa: &'a str,
    pub argumentos: Vec<String>,
    pub carpeta: &'a Path,
    /// De fuera, solo para leer.
    pub lecturas: &'a [PathBuf],
    /// De fuera, también para escribir.
    pub escrituras: &'a [PathBuf],
    /// Del proyecto: parecen llevar claves y la persona dijo que sí se vean.
    pub a_la_vista: &'a [PathBuf],
    /// La carpeta personal: queda vacía salvo lo que se nombra aquí.
    pub casa: &'a Path,
    /// Lo que ve en lugar de la carpeta personal. `None`: nada, y lo que escriba ahí se pierde.
    pub casa_propia: Option<&'a Path>,
    pub propios: Vec<Propio>,
    pub escribe: bool,
    /// Donde Malacate pone lo que prepara para este encierro. No se ve desde adentro.
    pub guarda: &'a Path,
    pub git: ComoGit,
    /// Cómo se busca su sesión en el llavero.
    pub clave: &'a [(&'a str, &'a str)],
    /// El puente y su llave: de los datos de Malacate es lo único que entra, y solo para leer.
    pub ayudantes: Option<&'a ServidorAyudantes>,
    pub salida: Option<Salida<'a>>,
    pub entorno: Vec<(OsString, OsString)>,
}

pub struct Encierro {
    pub argumentos: Vec<String>,
    pub entorno: Vec<(OsString, OsString)>,
    delicados: BTreeSet<Delicado>,
    carpeta: PathBuf,
    git: ComoGit,
    repositorios: Vec<PathBuf>,
    desvios: BTreeSet<PathBuf>,
    /// Se cierran al soltar el encierro.
    #[allow(dead_code)]
    llavero: Option<Llavero>,
    #[allow(dead_code)]
    red: Option<Red>,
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

fn corre(argumentos: &[&str]) -> Result<(), String> {
    let bwrap = buscar_programa(BWRAP).ok_or("falta instalar bubblewrap (sudo apt install bubblewrap)")?;
    // Hay sistemas que lo traen y no lo dejan funcionar.
    let salida = Command::new(bwrap).args(argumentos).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    if salida.status.success() {
        return Ok(());
    }
    let de_ubuntu = Path::new("/proc/sys/kernel/apparmor_restrict_unprivileged_userns");
    if std::fs::read_to_string(de_ubuntu).is_ok_and(|v| v.trim() == "1") {
        return Err("Ubuntu no deja trabajar a bubblewrap sin un permiso. Los comandos para dárselo están en \
                    docs/guias/aislamiento.md"
            .into());
    }
    let dicho = String::from_utf8_lossy(&salida.stderr).lines().next().unwrap_or_default().to_string();
    Err(format!("bubblewrap está, pero el sistema no lo deja trabajar: {dicho}"))
}

/// Si aquí se puede encerrar algo, también sin red.
pub fn disponible() -> Result<(), String> {
    static PRUEBA: OnceLock<Result<(), String>> = OnceLock::new();
    PRUEBA
        .get_or_init(|| {
            corre(&[
                "--ro-bind",
                "/",
                "/",
                "--unshare-pid",
                "--unshare-net",
                "--proc",
                "/proc",
                "--dev",
                "/dev",
                "true",
            ])
        })
        .clone()
}

/// Codex arma su propio encierro dentro de este.
pub fn anidado() -> Result<(), String> {
    static PRUEBA: OnceLock<Result<(), String>> = OnceLock::new();
    const DENTRO: &[&str] = &["--ro-bind", "/", "/", "--unshare-user", "--unshare-pid", "--unshare-net", "true"];
    PRUEBA
        .get_or_init(|| {
            disponible()?;
            let bwrap = buscar_programa(BWRAP).ok_or("falta bubblewrap")?;
            let bwrap = bwrap.to_string_lossy();
            let fuera =
                ["--ro-bind", "/", "/", "--unshare-pid", "--unshare-net", "--proc", "/proc", "--dev", "/dev", &bwrap];
            corre(&[&fuera, DENTRO].concat())
                .map_err(|_| "su propio bloqueo no cabe dentro de este. En Sin freno sí trabaja; para los demás modos, mira docs/guias/aislamiento.md".to_string())
        })
        .clone()
}

/// Antigravity guarda su sesión en el llavero del sistema.
pub fn con_llavero() -> Result<(), String> {
    disponible()?;
    buscar_programa(PROXY).map(drop).ok_or("falta instalar xdg-dbus-proxy (sudo apt install xdg-dbus-proxy)".into())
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
    fn escribir(&mut self, ruta: &Path) {
        self.poner(&[&"--bind", &ruta, &ruta]);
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

    /// Lo que hace que un repositorio obedezca o lance algo queda fijo; lo demás se puede guardar.
    fn repositorio(&mut self, git: &Path, propia: Option<&Path>) -> std::io::Result<()> {
        // Si faltaran, los podría crear.
        fs::create_dir_all(git.join("hooks"))?;
        self.escribir(git);
        for fijo in ["config", "config.worktree", "hooks", "modules", "info", "commondir", "gitdir"] {
            let fijo = git.join(fijo);
            if fijo.exists() {
                self.leer(&fijo);
            }
        }
        for copia in fs::read_dir(git.join("worktrees")).into_iter().flatten().flatten().map(|c| c.path()) {
            if propia != Some(&copia) {
                self.leer(&copia);
                continue;
            }
            for fijo in ["commondir", "gitdir", "config.worktree"].map(|f| copia.join(f)) {
                if fijo.exists() {
                    self.leer(&fijo);
                }
            }
        }
        Ok(())
    }
}

/// Lo que da permisos a una CLI o lanza programas: se ve como está, o vacío si no está. Si faltara y la IA lo creara,
/// en el turno siguiente mandaría.
pub fn fijos(de: &Path, dentro: &Path, guarda: &Path, nombres: &[&str]) -> std::io::Result<Vec<Propio>> {
    let mut lista = Vec::new();
    for nombre in nombres {
        let (real, dentro) = (de.join(nombre), dentro.join(nombre));
        if real.exists() {
            lista.push(Propio::Lee { real, dentro });
            continue;
        }
        let archivo = Path::new(nombre).extension();
        let vacio = guarda.join(match archivo {
            Some(tipo) if tipo == "json" => "vacio.json",
            Some(_) => "vacio.txt",
            None => "vacia",
        });
        match archivo {
            Some(tipo) => fs::write(&vacio, if tipo == "json" { "{}" } else { "" })?,
            None => fs::create_dir_all(&vacio)?,
        }
        lista.push(Propio::Lee { real: vacio, dentro });
    }
    Ok(lista)
}

pub fn encerrar(pedido: Pedido<'_>) -> Result<Encierro, String> {
    let casa = nucleo::ruta_real(pedido.casa).map_err(|e| e.to_string())?;
    let carpeta = nucleo::ruta_real(pedido.carpeta).map_err(|e| e.to_string())?;
    if casa.starts_with(&carpeta) {
        return Err("la carpeta del proyecto contiene la carpeta personal".into());
    }
    fs::create_dir_all(pedido.guarda).map_err(|e| e.to_string())?;
    let programa = buscar_programa(pedido.programa).ok_or(format!("no encontré «{}»", pedido.programa))?;
    let programa = nucleo::ruta_real(&programa).unwrap_or(programa);
    let hallado = revisar(&carpeta, pedido.a_la_vista).ok_or("el proyecto es demasiado grande para revisarlo")?;

    let mut m = Montajes::default();
    m.poner(&[&"--unshare-pid", &"--unshare-ipc", &"--unshare-uts", &"--unshare-cgroup-try"]);
    m.poner(&[&"--die-with-parent", &"--new-session"]);
    if pedido.salida.is_some() {
        m.poner(&[&"--unshare-net"]);
    }
    for parte in SISTEMA.iter().map(|s| Path::new("/").join(s)) {
        match fs::read_link(&parte) {
            Ok(destino) => m.poner(&[&"--symlink", &destino, &parte]),
            Err(_) if parte.is_dir() => m.leer(&parte),
            Err(_) => {}
        }
    }
    m.poner(&[&"--dev", &"/dev", &"--proc", &"/proc"]);
    ["/tmp", "/var/tmp", "/run"].iter().for_each(|v| m.vaciar(Path::new(v)));
    // Sin este archivo no hay internet.
    if let Some(nombres) = nucleo::ruta_real(Path::new("/etc/resolv.conf")).ok().filter(|r| r.starts_with("/run")) {
        m.leer(&nombres);
    }
    match pedido.casa_propia {
        Some(propia) => {
            nucleo::crear_carpeta(propia).map_err(|e| e.to_string())?;
            m.poner(&[&"--bind", &propia, &casa]);
        }
        None => m.vaciar(&casa),
    }

    let (rutas, herramientas) = herramientas(&casa, &programa);
    // Una que contenga la carpeta personal o los datos de Malacate volvería a enseñar lo que se acaba de vaciar.
    let abre_de_mas = |h: &Path| casa.starts_with(h) || pedido.guarda.starts_with(h);
    if programa.parent().is_some_and(abre_de_mas) {
        m.leer(&programa);
    }
    for herramienta in herramientas.iter().filter(|h| h.is_dir() && !abre_de_mas(h)) {
        m.leer(herramienta);
        for entrada in fs::read_dir(herramienta).into_iter().flatten().flatten() {
            if es_credencial(&entrada.file_name().to_string_lossy()) {
                m.tapar(&entrada.path());
            }
        }
    }
    let certificados = crate::propias::CERTIFICADOS.iter().filter_map(|n| Some((OsString::from(n), env::var_os(n)?)));
    let certificados: Vec<_> =
        certificados.filter(|(_, v)| Path::new(v).is_absolute() && Path::new(v).exists()).collect();
    certificados.iter().map(|(_, v)| Path::new(v)).filter(|v| !del_sistema(v)).for_each(|v| m.leer(v));
    for propio in &pedido.propios {
        match propio {
            Propio::Escribe { real, dentro } => m.poner(&[&"--bind", real, dentro]),
            Propio::Lee { real, dentro } => m.poner(&[&"--ro-bind", real, dentro]),
        }
    }

    // Antes que el proyecto: si una lo contiene, el proyecto sigue siendo suyo.
    let ajenas = pedido.lecturas.iter().map(|l| (l, false));
    let ajenas = ajenas.chain(pedido.escrituras.iter().map(|e| (e, pedido.escribe)));
    for (ajena, escribe) in ajenas {
        let real = nucleo::ruta_real(ajena).ok().filter(|r| !casa.starts_with(r));
        let real = real.ok_or("una carpeta adjunta ya no se puede abrir")?;
        if escribe {
            m.escribir(&real)
        } else {
            m.leer(&real)
        }
        if real.is_file() {
            continue;
        }
        let hallado = revisar(&real, &[]).ok_or("una carpeta adjunta es demasiado grande para revisarla")?;
        hallado.credenciales.iter().for_each(|c| m.tapar(c));
        // La dirección de un repositorio puede llevar su contraseña.
        hallado.protegidas.iter().filter(|(p, _)| p.ends_with(".git") && p.is_dir()).for_each(|(p, _)| m.tapar(p));
    }
    let repositorios = montar_proyecto(&mut m, &pedido, &carpeta, &hallado)?;

    // Al final: nada de lo anterior los tapa ni deja escribirlos.
    let ayudantes = pedido.ayudantes.iter().flat_map(|a| [Some(&a.programa), a.llave.as_ref()]);
    ayudantes.flatten().for_each(|ruta| m.leer(ruta));

    let llavero = match buscar_clave(pedido.clave) {
        Some(clave) => abrir_llavero(&clave)?,
        None => None,
    };
    let mut entorno: Vec<(OsString, OsString)> =
        vec![("PATH".into(), env::join_paths(rutas).map_err(|e| e.to_string())?), ("HOME".into(), casa.clone().into())];
    if let Some(llavero) = &llavero {
        m.poner(&[&"--ro-bind", &llavero.enchufe, &"/run/user/bus"]);
        entorno.push(("DBUS_SESSION_BUS_ADDRESS".into(), "unix:path=/run/user/bus".into()));
    }
    let con_red = pedido.salida.is_none();
    entorno.extend(env::vars_os().filter(|(nombre, valor)| {
        ENTORNO.iter().any(|e| nombre == *e)
            || nombre.to_string_lossy().starts_with("LC_")
            || con_red && PROXIES.iter().any(|e| nombre == *e)
            || HERRAMIENTAS.iter().any(|e| nombre == *e) && Path::new(valor).is_dir()
    }));
    entorno.extend(certificados);
    let mut final_ = Vec::new();
    let red = pedido.salida.map(|salida| {
        m.poner(&[&"--ro-bind", &salida.red.carpeta(), &SALIDA]);
        m.leer(salida.ayudante);
        let proxy = format!("http://127.0.0.1:{PUERTO_DE_SALIDA}");
        for nombre in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "http_proxy", "https_proxy", "all_proxy"] {
            entorno.push((nombre.into(), (&proxy).into()));
        }
        for nombre in ["NO_PROXY", "no_proxy"] {
            entorno.push((nombre.into(), "localhost,127.0.0.1,::1".into()));
        }
        // Node solo obedece a las anteriores si se le pide.
        entorno.push(("NODE_USE_ENV_PROXY".into(), "1".into()));
        let puertos: Vec<String> = salida.puertos.iter().map(u16::to_string).collect();
        let ayudante = salida.ayudante.as_os_str().to_os_string();
        final_.extend([ayudante, crate::adentro::ARGUMENTO.into(), format!("{SALIDA}/{}", Red::ENCHUFE).into()]);
        final_.extend([puertos.join(",").into(), "--".into()]);
        salida.red
    });
    entorno.extend(pedido.entorno);
    // Lo último: ya nadie necesita crear nada en la raíz.
    m.poner(&[&"--remount-ro", &"/", &"--chdir", &carpeta, &"--"]);
    m.0.extend(final_);
    m.poner(&[&programa]);
    let argumentos = m.0.into_iter().map(OsString::into_string).collect::<Result<Vec<_>, _>>();
    let mut argumentos = argumentos.map_err(|_| "una ruta tiene caracteres que no puedo leer")?;
    argumentos.extend(pedido.argumentos);
    Ok(Encierro {
        argumentos,
        entorno,
        delicados: hallado.protegidas,
        carpeta,
        git: pedido.git,
        desvios: desvios(&repositorios),
        repositorios,
        llavero,
        red,
    })
}

fn del_sistema(ruta: &Path) -> bool {
    SISTEMA.iter().any(|s| ruta.starts_with(Path::new("/").join(s)))
}

/// Lo del `PATH`, y lo que hay que montar para que sirva.
fn herramientas(casa: &Path, programa: &Path) -> (Vec<PathBuf>, BTreeSet<PathBuf>) {
    let mut rutas = Vec::new();
    let mut herramientas = BTreeSet::from([casa.join(".rustup")]);
    for ruta in env::var_os("PATH").iter().flat_map(env::split_paths) {
        let Ok(ruta) = nucleo::ruta_real(&ruta) else { continue };
        if del_sistema(&ruta) {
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
    if !del_sistema(programa) {
        herramientas.extend(programa.parent().map(Path::to_path_buf));
    }
    let dichas = HERRAMIENTAS.iter().filter_map(env::var_os).map(PathBuf::from);
    herramientas
        .extend(dichas.filter_map(|d| nucleo::ruta_real(d).ok()).filter(|d| !casa.starts_with(d) && !del_sistema(d)));
    (rutas, herramientas)
}

/// Devuelve los repositorios que quedan abiertos para guardar.
fn montar_proyecto(
    m: &mut Montajes,
    pedido: &Pedido<'_>,
    carpeta: &Path,
    hallado: &Hallado,
) -> Result<Vec<PathBuf>, String> {
    let guardar = pedido.git == ComoGit::Guardar && pedido.escribe;
    m.poner(&[&if pedido.escribe { "--bind" } else { "--ro-bind" }, &carpeta, &carpeta]);
    let es_git = |p: &Path| p.ends_with(".git");
    let fijas = hallado.protegidas.iter().map(|(p, _)| p).filter(|p| !p.is_symlink());
    // A quien consulta cada cambio, el freno ya le pregunta por lo que lanza programas.
    fijas.filter(|p| pedido.git == ComoGit::Fijo || es_git(p)).for_each(|p| m.leer(p));
    let propios: Vec<PathBuf> = hallado
        .protegidas
        .iter()
        .map(|(p, _)| p)
        .filter(|p| es_git(p) && p.is_dir() && !p.is_symlink())
        .cloned()
        .collect();
    let comun = git_comun(carpeta);
    if let Some((comun, _)) = &comun {
        m.leer(comun);
    }
    let mut abiertos = Vec::new();
    if guardar {
        for git in &propios {
            m.repositorio(git, None).map_err(|e| e.to_string())?;
            abiertos.push(git.clone());
        }
        if let Some((comun, copia)) = &comun {
            m.repositorio(comun, Some(copia)).map_err(|e| e.to_string())?;
            abiertos.push(comun.clone());
        }
    }
    hallado.credenciales.iter().for_each(|c| m.tapar(c));
    let todos = propios.iter().chain(comun.iter().map(|(c, _)| c));
    for (numero, config) in todos.flat_map(|r| configuraciones(r)).enumerate() {
        let texto = fs::read(&config).map_err(|e| e.to_string())?;
        let texto = String::from_utf8_lossy(&texto);
        let limpio = sin_llaves(&texto);
        if limpio != texto {
            let copia = pedido.guarda.join(format!("config-{numero}"));
            fs::write(&copia, limpio).map_err(|e| e.to_string())?;
            m.poner(&[&"--ro-bind", &copia, &config]);
        }
    }
    Ok(abiertos)
}

impl Guardia for Encierro {
    fn al_terminar(&mut self) -> Option<String> {
        match self.git {
            ComoGit::Fijo => self.aparecidos(),
            ComoGit::Guardar => {
                let apartado = apartar(&self.repositorios, &self.desvios);
                let ahora = revisar(&self.carpeta, &[]).unwrap_or_default().protegidas;
                let trampas = repositorios_con_trampa(&self.delicados, &ahora);
                let trampas: Vec<String> = trampas.iter().map(|t| t.display().to_string()).collect();
                let aviso = format!(
                    "Apareció un repositorio de Git que lanza programas al usarlo. Revísalo antes: {}",
                    trampas.join(", ")
                );
                let partes = [apartado, (!trampas.is_empty()).then_some(aviso)];
                let partes: Vec<String> = partes.into_iter().flatten().collect();
                (!partes.is_empty()).then(|| partes.join("\n"))
            }
        }
    }
}

impl Encierro {
    fn aparecidos(&self) -> Option<String> {
        let Some(ahora) = revisar(&self.carpeta, &[]) else {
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
fn abrir_llavero(clave: &str) -> Result<Option<Llavero>, String> {
    static CUENTA: AtomicU32 = AtomicU32::new(0);
    let Some(corredor) = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) else { return Ok(None) };
    if !corredor.join("bus").exists() {
        return Ok(None);
    }
    let numero = CUENTA.fetch_add(1, Ordering::Relaxed);
    let enchufe = corredor.join(format!("malacate-{}-{numero}", std::process::id()));
    let _ = fs::remove_file(&enchufe);
    let proxy = Command::new(buscar_programa(BWRAP).ok_or("falta bubblewrap")?)
        .args(["--dev-bind", "/", "/", "--unshare-pid", "--die-with-parent", "--"])
        .arg(buscar_programa(PROXY).ok_or("falta xdg-dbus-proxy")?)
        .arg(format!("unix:path={}", corredor.join("bus").display()))
        .arg(&enchufe)
        .arg("--filter")
        .args(reglas_llavero(clave))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("no pude abrir el llavero: {e}"))?;
    let llavero = Llavero { proxy, enchufe };
    let hasta = Instant::now() + Duration::from_secs(3);
    while !llavero.enchufe.exists() {
        if Instant::now() > hasta {
            return Err("el llavero no respondió".into());
        }
        thread::sleep(Duration::from_millis(10));
    }
    Ok(Some(llavero))
}

#[cfg(test)]
mod pruebas;
