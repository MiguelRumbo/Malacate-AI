//! El encierro en Windows: el del sistema, a través de la librería MXC de Microsoft (ADR 0042). Ahí nada se monta en
//! otra ruta: cada carpeta se permite, se deja solo para leer o se niega donde está.

use crate::canales::{Canal, Canales};
use crate::propias::CERTIFICADOS;
use crate::proyecto::{Delicado, Hallado, apartar, desvios, git_comun, repositorios_con_trampa, revisar};
use crate::red::{Red, desde_adentro, unir};
use contratos::aislamiento::Guardia;
use mxc_sdk::v1::policy::{NetworkAction, NetworkEgressPolicy, NetworkIngressPolicy};
use mxc_sdk::v1::{
    self, BackendCapability, ContainerRequest, FilesystemPolicy, NetworkPolicy, SpawnOptions, UiPolicy, WaitResult,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use std::{env, fs, io, thread};

/// Con esto Malacate sabe que lo abrieron para encerrar a otro programa.
pub const ARGUMENTO: &str = "encerrar";
/// Y con esto, que ya está adentro.
pub const DENTRO: &str = "encerrado";
/// Con esto el puente de ayudantes sabe que tiene que salir por el proxy.
const SALIDA: &str = "MALACATE_SALIDA";
const LOCAL: &str = "AppData\\Local";
/// Lo único del entorno que entra: el resto puede llevar llaves.
const ENTORNO: &[&str] = &[
    "SystemRoot",
    "SystemDrive",
    "windir",
    "ComSpec",
    "PATHEXT",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramW6432",
    "ProgramData",
    "CommonProgramFiles",
    "PSModulePath",
    "NUMBER_OF_PROCESSORS",
    "PROCESSOR_ARCHITECTURE",
    "OS",
    "USERNAME",
    "LANG",
    "TZ",
];
/// Carpetas de herramientas que algunas buscan por su variable. Se ven, sin poder cambiarlas.
const HERRAMIENTAS: &[&str] = &[
    "JAVA_HOME",
    "ANDROID_HOME",
    "ANDROID_SDK_ROOT",
    "GOROOT",
    "DOTNET_ROOT",
    "NVM_HOME",
    "NVM_SYMLINK",
    "VSINSTALLDIR",
];

pub fn disponible() -> Result<(), String> {
    static PRUEBA: OnceLock<Result<(), String>> = OnceLock::new();
    PRUEBA
        .get_or_init(|| {
            let falta = "hace falta Windows 11 con las actualizaciones de agosto de 2026 o una posterior";
            // Sin lo primero no se puede tapar un archivo del proyecto; sin lo segundo, tampoco vigilar la red.
            let hacen_falta = [BackendCapability::FilesystemDeniedPaths, BackendCapability::IdentitylessLoopbackProxy];
            let sirve = v1::available_backends()
                .iter()
                .any(|b| b.backend == "processcontainer" && hacen_falta.iter().all(|c| b.capabilities.contains(c)));
            if sirve { Ok(()) } else { Err(falta.to_string()) }
        })
        .clone()
}

/// Lo que recibe quien encierra. Está donde lo encerrado no llega.
#[derive(Serialize, Deserialize)]
struct Reglas {
    escribe: Vec<PathBuf>,
    lee: Vec<PathBuf>,
    niega: Vec<PathBuf>,
    carpeta: PathBuf,
    /// El del proxy de Malacate.
    puerto: u16,
    /// Los de este equipo que se ven adentro, por ese proxy.
    puertos: Vec<u16>,
}

pub struct Pedido<'a> {
    pub programa: &'a str,
    pub argumentos: Vec<String>,
    pub carpeta: &'a Path,
    pub lecturas: &'a [PathBuf],
    pub escrituras: &'a [PathBuf],
    pub a_la_vista: &'a [PathBuf],
    pub casa: &'a Path,
    pub casa_propia: &'a Path,
    pub escribe: bool,
    pub guarda: &'a Path,
    pub de_malacate: Vec<PathBuf>,
    pub salida: (Red, u16),
    pub puertos: Vec<u16>,
    pub entorno: Vec<(OsString, OsString)>,
}

pub struct Encierro {
    pub argumentos: Vec<String>,
    pub entorno: Vec<(OsString, OsString)>,
    delicados: BTreeSet<Delicado>,
    carpeta: PathBuf,
    /// Los que quedan abiertos para guardar, y lo que ya los desviaba.
    repositorios: Vec<PathBuf>,
    desvios: BTreeSet<PathBuf>,
    _retenidos: Vec<fs::File>,
    /// Se cierra al soltar el encierro.
    _red: Red,
}

/// Lo que se abre de verdad. `npm` deja un guion, y abrirlo a través de `cmd` cambiaría lo que se le dice.
fn de_verdad(programa: &Path) -> Result<Vec<PathBuf>, String> {
    let tipo = programa.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if tipo != "cmd" && tipo != "bat" {
        return Ok(vec![programa.into()]);
    }
    let texto = fs::read_to_string(programa).map_err(|e| e.to_string())?.replace("%~dp0", "%dp0%");
    let junto = programa.parent().unwrap_or(programa);
    let dichos = texto.split('"').filter_map(|p| p.split_once("%dp0%\\"));
    let suyos: Vec<PathBuf> = dichos.map(|(_, d)| junto.join(d)).filter(|r| r.is_file()).collect();
    let ultimo = suyos.last().ok_or(format!("no sé qué abre {}", programa.display()))?;
    match ultimo.extension().and_then(|e| e.to_str()) {
        Some("exe") => Ok(vec![ultimo.clone()]),
        Some("js" | "mjs" | "cjs") => {
            let node = junto.join("node.exe");
            let node =
                if node.is_file() { node } else { nucleo::buscar_programa("node").ok_or("no encontré «node»")? };
            Ok(vec![node, ultimo.clone()])
        }
        _ => Err(format!("no sé qué abre {}", programa.display())),
    }
}

pub fn encerrar(pedido: Pedido<'_>) -> Result<Encierro, String> {
    let casa = nucleo::ruta_real(pedido.casa).map_err(|e| e.to_string())?;
    let carpeta = nucleo::ruta_real(pedido.carpeta).map_err(|e| e.to_string())?;
    if casa.starts_with(&carpeta) {
        return Err("la carpeta del proyecto contiene la carpeta personal".into());
    }
    let programa = nucleo::buscar_programa(pedido.programa).ok_or(format!("no encontré «{}»", pedido.programa))?;
    let abre = de_verdad(&programa)?;
    let hallado = revisar(&carpeta, pedido.a_la_vista).ok_or("el proyecto es demasiado grande para revisarlo")?;
    let temporal = pedido.casa_propia.join("tmp");
    nucleo::crear_carpeta(&temporal).map_err(|e| e.to_string())?;

    let mut reglas = Reglas {
        escribe: vec![pedido.casa_propia.into()],
        lee: Vec::new(),
        niega: Vec::new(),
        carpeta: carpeta.clone(),
        puerto: pedido.salida.1,
        puertos: pedido.puertos,
    };
    // Una que contenga la carpeta personal o los datos de Malacate enseñaría lo que se quiere cerrar.
    let abre_de_mas = |h: &Path| casa.starts_with(h) || pedido.guarda.starts_with(h);
    let mut rutas = Vec::new();
    for ruta in env::var_os("PATH").iter().flat_map(env::split_paths) {
        let Ok(ruta) = nucleo::ruta_real(&ruta) else { continue };
        if !abre_de_mas(&ruta) {
            reglas.lee.push(ruta.clone());
            rutas.push(ruta);
        }
    }
    let dichas = HERRAMIENTAS.iter().filter_map(env::var_os).filter_map(|d| nucleo::ruta_real(Path::new(&d)).ok());
    reglas.lee.extend(dichas.filter(|d| d.is_dir() && !abre_de_mas(d)));
    reglas.lee.push(env::current_exe().and_then(nucleo::ruta_real).unwrap_or_default());
    for herramienta in &reglas.lee {
        let suyos = fs::read_dir(herramienta).into_iter().flatten().flatten();
        reglas
            .niega
            .extend(suyos.filter(|e| nucleo::es_credencial(&e.file_name().to_string_lossy())).map(|e| e.path()));
    }
    // En un equipo de empresa, sin los suyos no se entra a ningún sitio.
    let certificados: Vec<_> = CERTIFICADOS.iter().filter_map(|n| Some((OsString::from(n), env::var_os(n)?))).collect();
    let de_certificados = certificados.iter().filter_map(|(_, r)| nucleo::ruta_real(Path::new(r)).ok());
    reglas.lee.extend(de_certificados.filter(|r| !abre_de_mas(r)));
    let rustup = env::var_os("RUSTUP_HOME").map_or_else(|| casa.join(".rustup"), PathBuf::from);
    reglas.lee.extend(rustup.is_dir().then(|| rustup.clone()));
    for suyo in &abre {
        // Con su paquete entero: suele traer vecinos que necesita.
        let paquete = suyo.ancestors().find(|a| a.parent().is_some_and(|p| p.ends_with("node_modules")));
        let paquete = paquete.or(suyo.parent()).filter(|p| !abre_de_mas(p));
        reglas.lee.push(paquete.unwrap_or(suyo).into());
    }
    let ajenas = pedido.lecturas.iter().map(|l| (l, false));
    for (ajena, escribe) in ajenas.chain(pedido.escrituras.iter().map(|e| (e, pedido.escribe))) {
        let real = nucleo::ruta_real(ajena).ok().filter(|r| !casa.starts_with(r));
        let real = real.ok_or("una carpeta adjunta ya no se puede abrir")?;
        if real.is_dir() {
            let hallado = revisar(&real, &[]).ok_or("una carpeta adjunta es demasiado grande para revisarla")?;
            reglas.niega.extend(hallado.credenciales);
            // La dirección de un repositorio puede llevar su contraseña.
            let git = hallado.protegidas.into_iter().map(|(p, _)| p).filter(|p| p.ends_with(".git") && p.is_dir());
            reglas.niega.extend(git);
        }
        if escribe { reglas.escribe.push(real) } else { reglas.lee.push(real) }
    }
    let repositorios = proyecto(&mut reglas, &carpeta, pedido.escribe, &hallado).map_err(|e| e.to_string())?;
    let desvios = desvios(&repositorios);
    let copia = git_comun(&carpeta).map(|(_, copia)| copia).filter(|_| pedido.escribe);
    let copias = repositorios.iter().map(|r| r.join("worktrees")).filter(|c| c.is_dir());
    let retenidos =
        repositorios.iter().cloned().chain(copia).chain(copias).map(|r| retener(&r)).collect::<io::Result<_>>();
    let retenidos = retenidos.map_err(|e| e.to_string())?;
    reglas.lee.extend(pedido.de_malacate);

    let propia = pedido.casa_propia.as_os_str().to_os_string();
    let mut entorno: Vec<(OsString, OsString)> = vec![
        ("PATH".into(), env::join_paths(rutas).map_err(|e| e.to_string())?),
        ("USERPROFILE".into(), propia.clone()),
        ("HOME".into(), propia),
        ("APPDATA".into(), pedido.casa_propia.join("AppData\\Roaming").into()),
        ("LOCALAPPDATA".into(), pedido.casa_propia.join(LOCAL).into()),
        ("TEMP".into(), temporal.clone().into()),
        ("TMP".into(), temporal.into()),
        ("RUSTUP_HOME".into(), rustup.into()),
        // Encerrada, Windows no le dice a PowerShell dónde queda y la deja en la copia del hilo.
        ("PSModuleAnalysisCachePath".into(), pedido.casa_propia.join(LOCAL).join("modulos-de-powershell").into()),
        ("NODE_USE_ENV_PROXY".into(), "1".into()),
    ];
    let deja = |n: &OsString| ENTORNO.iter().chain(HERRAMIENTAS).any(|e| n.eq_ignore_ascii_case(e));
    entorno.extend(env::vars_os().filter(|(nombre, _)| deja(nombre)));
    entorno.extend(certificados);
    entorno.extend(pedido.entorno);
    for carpeta in ["AppData\\Roaming", LOCAL] {
        fs::create_dir_all(pedido.casa_propia.join(carpeta)).map_err(|e| e.to_string())?;
    }

    let escritas = pedido.guarda.join("reglas.json");
    let texto = serde_json::to_vec(&reglas).map_err(|e| e.to_string())?;
    fs::write(&escritas, texto).map_err(|e| e.to_string())?;
    let mut argumentos = vec![ARGUMENTO.to_string(), escritas.to_string_lossy().into_owned()];
    argumentos.extend(abre.iter().map(|a| a.to_string_lossy().into_owned()));
    argumentos.extend(pedido.argumentos);
    let delicados = hallado.protegidas;
    Ok(Encierro {
        argumentos,
        entorno,
        delicados,
        carpeta,
        repositorios,
        desvios,
        _retenidos: retenidos,
        _red: pedido.salida.0,
    })
}

/// Mientras siga abierta, nadie le cambia el nombre ni a las que la contienen: si no, desde adentro se podría poner otro
/// repositorio en su lugar.
fn retener(carpeta: &Path) -> io::Result<fs::File> {
    // Leer y escribir a la vez que otros, no borrar.
    const COMPARTIDA: u32 = 1 | 2;
    const CARPETA: u32 = 0x0200_0000;
    fs::OpenOptions::new().read(true).share_mode(COMPARTIDA).custom_flags(CARPETA).open(carpeta)
}

/// Devuelve los repositorios que quedan abiertos para guardar.
fn proyecto(reglas: &mut Reglas, carpeta: &Path, escribe: bool, hallado: &Hallado) -> io::Result<Vec<PathBuf>> {
    if escribe {
        reglas.escribe.push(carpeta.into())
    } else {
        reglas.lee.push(carpeta.into())
    }
    reglas.niega.extend(hallado.credenciales.iter().cloned());
    let suyos = hallado.protegidas.iter().map(|(p, _)| p).filter(|p| p.ends_with(".git"));
    let (propios, archivos): (Vec<PathBuf>, Vec<PathBuf>) = suyos.cloned().partition(|p| p.is_dir() && !p.is_symlink());
    reglas.lee.extend(archivos);
    let comun = git_comun(carpeta);
    let mut todos: Vec<_> = propios.iter().map(|p| (p, None)).collect();
    todos.extend(comun.iter().map(|(comun, copia)| (comun, Some(copia))));
    for (git, copia) in &todos {
        if escribe { repositorio(reglas, git, *copia)? } else { reglas.lee.push(git.to_path_buf()) }
    }
    Ok(todos.into_iter().filter(|_| escribe).map(|(g, _)| g.clone()).collect())
}

/// Lo que hace que un repositorio obedezca o lance algo queda fijo; lo demás se puede guardar. Lo que falta y no se puede
/// fijar se aparta al terminar.
fn repositorio(reglas: &mut Reglas, git: &Path, copia: Option<&PathBuf>) -> io::Result<()> {
    for falta in ["hooks", "info", "modules"] {
        fs::create_dir_all(git.join(falta))?;
    }
    reglas.escribe.push(git.into());
    let fijos = ["config", "config.worktree", "hooks", "modules", "info", "commondir", "gitdir"].map(|f| git.join(f));
    let copias: Vec<_> =
        fs::read_dir(git.join("worktrees")).into_iter().flatten().flatten().map(|c| c.path()).collect();
    let ajenas = copias.into_iter().filter(|c| Some(c) != copia);
    let suyos = copia.into_iter().flat_map(|c| ["commondir", "gitdir", "config.worktree"].map(|f| c.join(f)));
    reglas.lee.extend(fijos.into_iter().chain(ajenas).chain(suyos).filter(|f| f.exists()));
    Ok(())
}

impl Guardia for Encierro {
    fn al_terminar(&mut self) -> Option<String> {
        let apartado = apartar(&self.repositorios, &self.desvios);
        let ahora = revisar(&self.carpeta, &[]).unwrap_or_default().protegidas;
        let trampas = repositorios_con_trampa(&self.delicados, &ahora);
        let trampas: Vec<String> = trampas.iter().map(|t| t.display().to_string()).collect();
        let aviso = (!trampas.is_empty()).then(|| {
            format!(
                "Apareció un repositorio de Git que lanza programas al usarlo. Revísalo antes: {}",
                trampas.join(", ")
            )
        });
        let partes: Vec<String> = [apartado, aviso].into_iter().flatten().collect();
        (!partes.is_empty()).then(|| partes.join("\n"))
    }
}

/// Como lo separa cada programa: comillas alrededor, y las diagonales antes de una comilla, dobles.
fn citar(argumento: &str) -> String {
    if !argumento.is_empty() && !argumento.contains([' ', '\t', '\n', '"']) {
        return argumento.into();
    }
    let (mut citado, mut diagonales) = (String::from("\""), 0);
    for letra in argumento.chars() {
        match letra {
            '\\' => diagonales += 1,
            '"' => {
                citado.push_str(&"\\".repeat(diagonales * 2 + 1));
                diagonales = 0;
            }
            _ => {
                citado.push_str(&"\\".repeat(diagonales));
                diagonales = 0;
            }
        }
        if letra != '\\' {
            citado.push(letra);
        }
    }
    citado.push_str(&"\\".repeat(diagonales * 2));
    citado.push('"');
    citado
}

/// Lo que sigue al programa. `cmd /S /C "…"` lee lo suyo tal cual.
fn linea(programa: &str, argumentos: &[String]) -> String {
    let es_cmd = programa.to_lowercase().ends_with("cmd.exe");
    let corte = argumentos.iter().position(|a| es_cmd && a.eq_ignore_ascii_case("/C"));
    let citados = |a: &[String]| a.iter().map(|a| citar(a)).collect::<Vec<_>>().join(" ");
    match corte {
        Some(corte) => format!("{} \"{}\"", citados(&argumentos[..=corte]), argumentos[corte + 1..].join(" ")),
        None => citados(argumentos),
    }
}

/// Un fallo no se vuelve un cero al recortarlo.
fn salida(codigo: i32) -> ExitCode {
    ExitCode::from(if codigo != 0 && codigo as u8 == 0 { 1 } else { codigo as u8 })
}

/// `<puertos> <programa> <su línea>`, ya adentro. Windows cambia la carpeta de paso y la de datos por unas que no
/// existen: se le devuelven las suyas, que además se conservan entre turnos.
pub fn dentro(mut argumentos: impl Iterator<Item = OsString>) -> ExitCode {
    let partes = (argumentos.next(), argumentos.next(), argumentos.next(), env::var_os("USERPROFILE"));
    let (Some(puertos), Some(programa), Some(linea), Some(casa)) = partes else { return ExitCode::from(2) };
    let puertos = puertos.to_string_lossy().split(',').filter_map(|p| p.parse().ok()).collect();
    let (canales, principal) = Canales::nuevos(io::stdout());
    let suyos = canales.clone();
    // Nadie de afuera abre un canal: solo se contestan los de aquí.
    thread::spawn(move || suyos.repartir(io::stdin(), drop));
    let salida_propia = match proxy(&canales, puertos) {
        Ok(puerto) => format!("127.0.0.1:{puerto}"),
        Err(error) => {
            eprintln!("Malacate no pudo preparar la salida: {error}");
            return ExitCode::from(125);
        }
    };
    let (casa, mut orden) = (PathBuf::from(casa), Command::new(&programa));
    orden.raw_arg(linea).env("LOCALAPPDATA", casa.join(LOCAL));
    orden.env("TEMP", casa.join("tmp")).env("TMP", casa.join("tmp")).env(SALIDA, &salida_propia);
    orden.envs(["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"].map(|n| (n, format!("http://{salida_propia}"))));
    let mut hijo = match nucleo::en_su_grupo(&mut orden).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn() {
        Ok(hijo) => hijo,
        Err(error) => {
            eprintln!("No se pudo abrir «{}»: {error}", programa.display());
            return ExitCode::from(127);
        }
    };
    if let Some(entrada) = hijo.stdin.take() {
        let de = principal.clone();
        thread::spawn(move || pasar(de, entrada));
    }
    let dicho = hijo.stdout.take().map(|salida| contar(salida, principal.clone()));
    let termino = hijo.wait();
    if let Some((hilo, pasos)) = dicho {
        // Lo que dejó corriendo puede tener abierta la salida para siempre: se espera solo mientras haya qué entregar.
        while !hilo.is_finished() {
            let antes = pasos.load(Ordering::SeqCst);
            thread::sleep(Duration::from_millis(500));
            if antes % 2 == 0 && antes == pasos.load(Ordering::SeqCst) {
                break;
            }
        }
    }
    principal.terminar();
    salida(termino.ok().and_then(|t| t.code()).unwrap_or(1))
}

/// El único proxy que ve lo encerrado. Afuera no llega nadie más que por los canales.
fn proxy(canales: &Arc<Canales>, puertos: Vec<u16>) -> io::Result<u16> {
    let escucha = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let puerto = escucha.local_addr()?.port();
    let (canales, puertos) = (canales.clone(), Arc::new(puertos));
    thread::spawn(move || {
        for llega in escucha.incoming().flatten() {
            let (canales, puertos) = (canales.clone(), puertos.clone());
            thread::spawn(move || desde_adentro(Box::new(llega), &puertos, || Ok(Box::new(canales.abrir()?))));
        }
    });
    Ok(puerto)
}

/// Como `pasar`, y cuenta cada trozo al llegar y al entregarse: impar es que hay uno a medio entregar.
fn contar(mut de: impl Read + Send + 'static, mut a: Canal) -> (thread::JoinHandle<()>, Arc<AtomicUsize>) {
    let pasos = Arc::new(AtomicUsize::new(0));
    let suyos = pasos.clone();
    let hilo = thread::spawn(move || {
        let mut trozo = vec![0; 65_536];
        while let Ok(n @ 1..) = de.read(&mut trozo) {
            suyos.fetch_add(1, Ordering::SeqCst);
            if a.write_all(&trozo[..n]).is_err() {
                return;
            }
            suyos.fetch_add(1, Ordering::SeqCst);
        }
    });
    (hilo, pasos)
}

/// `<reglas> <programa> <argumentos…>`, con el entorno que recibió. Termina como termine el programa.
pub fn correr(mut argumentos: impl Iterator<Item = OsString>) -> ExitCode {
    let reglas = argumentos.next().and_then(|r| fs::read(r).ok()).and_then(|r| serde_json::from_slice(&r).ok());
    let partes: Vec<String> = argumentos.map(|a| a.to_string_lossy().into_owned()).collect();
    let Some(reglas) = reglas.filter(|_| !partes.is_empty()) else { return ExitCode::from(2) };
    match abrir(reglas, &partes) {
        Ok(codigo) => salida(codigo),
        Err(error) => {
            eprintln!("Windows no dejó encerrarlo: {error}");
            ExitCode::from(125)
        }
    }
}

/// Cada trozo en cuanto llega: del otro lado hay una conversación.
fn pasar(mut de: impl Read, mut a: impl Write) {
    let mut trozo = vec![0; 65_536];
    while let Ok(n @ 1..) = de.read(&mut trozo) {
        if a.write_all(&trozo[..n]).and_then(|()| a.flush()).is_err() {
            return;
        }
    }
}

fn abrir(reglas: Reglas, partes: &[String]) -> Result<i32, String> {
    let texto = |rutas: Vec<PathBuf>| {
        let unicas: BTreeSet<String> = rutas.iter().map(|r| r.to_string_lossy().into_owned()).collect();
        unicas.into_iter().collect::<Vec<_>>()
    };
    let yo = env::current_exe().map_err(|e| e.to_string())?.to_string_lossy().into_owned();
    let suya = linea(&partes[0], &partes[1..]);
    let puertos: Vec<_> = reglas.puertos.iter().map(u16::to_string).collect();
    let completa = [&yo, DENTRO, &puertos.join(","), &partes[0], &suya].map(citar).join(" ");
    let mut arriba = BTreeSet::new();
    if env::var_os("MALACATE_SONDA").is_some_and(|v| !v.is_empty()) {
        for ruta in reglas.escribe.iter().chain(&reglas.lee) {
            arriba.extend(ruta.ancestors().skip(1).map(Path::to_path_buf));
        }
    }
    let mut suyo = v1::configs::ProcessContainerConfig::default();
    let mut discos = v1::configs::ProcessContainerFilesystem::default();
    discos.enumerate_paths = arriba.into_iter().map(|r| r.to_string_lossy().into_owned()).collect();
    suyo.filesystem = Some(discos);
    let pedido = ContainerRequest {
        containment: v1::Containment::ProcessContainer(suyo),
        filesystem: Some(FilesystemPolicy {
            readwrite_paths: texto(reglas.escribe),
            readonly_paths: texto(reglas.lee),
            denied_paths: texto(reglas.niega),
            ..Default::default()
        }),
        // Ninguna: solo se alcanza a sí mismo. Con el proxy de la librería no se alcanzaba ni eso, y OpenCode se habla
        // por la red a sí misma; sus reglas por puerto no valen para la vuelta del equipo, que se abría entera.
        network: Some(NetworkPolicy {
            egress: Some(NetworkEgressPolicy { default: Some(NetworkAction::Deny), allow: None, deny: None }),
            ingress: Some(NetworkIngressPolicy {
                default: Some(NetworkAction::Deny),
                host_loopback: Some(NetworkAction::Deny),
            }),
            runtime_config: None,
        }),
        // Sin esto no abre ni la consola. El portapapeles y las teclas siguen cerrados.
        ui: Some(UiPolicy { disable: false, ..Default::default() }),
        working_directory: Some(reglas.carpeta.to_string_lossy().into_owned()),
        environment: Some(env::vars().collect()),
        ..ContainerRequest::new(completa)
    };
    // Con las suyas, Windows le abriría una consola a la vista: Malacate las lleva y trae.
    let mut proceso = v1::spawn(pedido, SpawnOptions::default()).map_err(|e| e.to_string())?;
    let (Some(entrada), Some(dicho)) = (proceso.take_stdin(), proceso.take_stdout()) else {
        return Err("no dejó hablar con él".into());
    };
    let (canales, principal) = Canales::nuevos(entrada);
    let puerto = reglas.puerto;
    thread::spawn(move || {
        canales.repartir(dicho, |canal| {
            thread::spawn(move || {
                if let Ok(proxy) = TcpStream::connect((Ipv4Addr::LOCALHOST, puerto)) {
                    unir(Box::new(canal), Box::new(proxy));
                }
            });
        })
    });
    let suya = principal.clone();
    thread::spawn(move || {
        pasar(io::stdin().lock(), suya.clone());
        suya.terminar();
    });
    let salidas = [
        Some(thread::spawn(move || pasar(principal, io::stdout()))),
        proceso.take_stderr().map(|s| thread::spawn(move || pasar(s, io::stderr()))),
    ];
    let termino = proceso.wait().map_err(|e| e.to_string())?;
    for salida in salidas.into_iter().flatten() {
        let _ = salida.join();
    }
    match termino {
        WaitResult::Exited(codigo) => Ok(codigo),
        _ => Err("se cortó".into()),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_90_cada_argumento_llega_igual() {
        let caso = |programa: &str, partes: &[&str]| {
            linea(programa, &partes.iter().map(|p| p.to_string()).collect::<Vec<_>>())
        };
        assert_eq!(caso("a.exe", &["-p", ""]), "-p \"\"");
        assert_eq!(caso("a.exe", &[r#"{"a":"b c"}"#]), r#""{\"a\":\"b c\"}""#);
        assert_eq!(caso("a.exe", &[r"C:\x y\", r#"\""#]), r#""C:\x y\\" "\\\"""#);
        assert_eq!(caso(r"C:\w\cmd.exe", &["/D", "/S", "/C", "echo \"a\" & dir"]), "/D /S /C \"echo \"a\" & dir\"");
    }
}
