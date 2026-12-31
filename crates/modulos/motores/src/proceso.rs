//! Abre una CLI, conversa con ella línea por línea y la cierra con todo lo que abrió.

use contratos::motores::ErrorMotor;
use serde_json::Value;
use std::ffi::OsString;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

/// Tiempo para que la CLI guarde su sesión antes de cerrarla a la fuerza.
const DESPEDIDA: Duration = Duration::from_secs(3);
const RESPIRO: Duration = Duration::from_millis(20);
const LINEA_MAXIMA: u64 = 16 * 1024 * 1024;
/// La clave con que llega una línea de su salida de errores. Las CLI no la usan.
pub const AVISO: &str = "malacate_aviso";

pub struct Arranque<'a> {
    pub programa: &'a str,
    pub argumentos: Vec<String>,
    pub carpeta: &'a Path,
    /// Variables que confundirían a la CLI si Malacate corre dentro de otra IA.
    pub quitar_entorno: &'a [&'a str],
    /// `None`: el de Malacate. Lo encerrado trae el suyo y no recibe nada más.
    pub entorno: Option<&'a [(OsString, OsString)]>,
    /// Se suma al que tenga.
    pub agregar_entorno: &'a [(OsString, OsString)],
    /// A dónde va su salida, si no se lee mientras trabaja: hay CLI que al cerrar pierden lo que un tubo no alcanzó a
    /// llevarse.
    pub salida: Option<&'a File>,
    /// Sus mensajes llevan delante su tamaño (`Content-Length`) en vez de ir uno por línea.
    pub con_tamano: bool,
}

impl<'a> Arranque<'a> {
    pub fn nuevo(programa: &'a str, carpeta: &'a Path) -> Self {
        Self {
            programa,
            argumentos: Vec::new(),
            carpeta,
            quitar_entorno: &[],
            entorno: None,
            agregar_entorno: &[],
            salida: None,
            con_tamano: false,
        }
    }
}

pub enum Llegada {
    Mensaje(Value),
    Nada,
    Cerro,
}

/// Ya no va a escribir nada más.
pub struct Cerrado;

pub struct Proceso {
    hijo: Child,
    entrada: Option<Sender<String>>,
    lineas: Receiver<String>,
    errores: Receiver<String>,
    con_tamano: bool,
}

impl Proceso {
    pub fn abrir(arranque: &Arranque<'_>) -> Result<Self, ErrorMotor> {
        Self::abrir_con(arranque, false)
    }

    /// `con_avisos`: lo que escribe como error llega también como mensajes, línea por línea.
    pub fn abrir_con(arranque: &Arranque<'_>, con_avisos: bool) -> Result<Self, ErrorMotor> {
        let programa = buscar(arranque.programa)?;
        // Si la app muere de golpe, la CLI muere con ella. Vale para el hilo que la abre: debe vivir tanto como ella.
        #[cfg(target_os = "linux")]
        let mut orden = match buscar("setpriv") {
            Ok(setpriv) => {
                let mut orden = Command::new(setpriv);
                orden.args(["--pdeathsig", "KILL", "--"]).arg(programa);
                orden
            }
            Err(_) => Command::new(programa),
        };
        #[cfg(not(target_os = "linux"))]
        let mut orden = Command::new(programa);
        orden
            .args(&arranque.argumentos)
            .current_dir(arranque.carpeta)
            .stdin(Stdio::piped())
            .stdout(match arranque.salida {
                Some(archivo) => archivo.try_clone().map(Stdio::from).map_err(|e| ErrorMotor::Falla(e.to_string()))?,
                None => Stdio::piped(),
            })
            .stderr(Stdio::piped());
        if let Some(entorno) = arranque.entorno {
            orden.env_clear().envs(entorno.iter().map(|(n, v)| (n, v)));
        }
        for variable in arranque.quitar_entorno {
            orden.env_remove(variable);
        }
        orden.envs(arranque.agregar_entorno.iter().map(|(n, v)| (n, v)));
        // En su propio grupo, para poder cerrar también lo que la CLI abra.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut orden, 0);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut orden, 0x0800_0000);
        let mut hijo =
            orden.spawn().map_err(|e| ErrorMotor::Falla(format!("No pude abrir {}: {e}", arranque.programa)))?;

        // Un hilo por tubo: si uno se llena sin que nadie lo lea, la CLI se congela.
        let mut tubo = hijo.stdin.take().expect("entrada pedida");
        let (entrada, por_escribir) = mpsc::channel::<String>();
        thread::spawn(move || {
            for linea in por_escribir {
                if tubo.write_all(linea.as_bytes()).and_then(|()| tubo.flush()).is_err() {
                    break;
                }
            }
        });
        let (enviar, lineas) = mpsc::sync_channel::<String>(1024);
        let de_avisos = con_avisos.then(|| enviar.clone());
        let salida = hijo.stdout.take();
        let con_tamano = arranque.con_tamano;
        thread::spawn(move || {
            let Some(salida) = salida else { return };
            let mut lector = BufReader::new(salida);
            let mut linea = Vec::new();
            while siguiente(&mut lector, &mut linea, con_tamano) {
                if enviar.send(String::from_utf8_lossy(&linea).into_owned()).is_err() {
                    break;
                }
                linea.clear();
            }
        });
        let avisos = hijo.stderr.take().expect("errores pedidos");
        let (avisar, errores) = mpsc::channel();
        thread::spawn(move || {
            let aparte = Aparte { tubo: avisos, linea: Vec::new(), enviar: de_avisos };
            avisar.send(ultimas_lineas(aparte))
        });
        Ok(Self { hijo, entrada: Some(entrada), lineas, errores, con_tamano })
    }

    pub fn enviar(&self, mensaje: &Value) {
        // Si la CLI ya cerró, su salida dirá por qué.
        if let Some(entrada) = &self.entrada {
            let mensaje = mensaje.to_string();
            let _ = entrada.send(if self.con_tamano {
                format!("Content-Length: {}\r\n\r\n{mensaje}", mensaje.len())
            } else {
                mensaje + "\n"
            });
        }
    }

    /// Espera el siguiente mensaje JSON. Lo que no es JSON se descarta.
    pub fn recibir(&mut self, espera: Duration) -> Llegada {
        let hasta = Instant::now() + espera;
        loop {
            // Un programa que la CLI dejó abierto puede retener el tubo después de que ella cerró.
            let cerro = matches!(self.hijo.try_wait(), Ok(Some(_)));
            let falta = hasta.saturating_duration_since(Instant::now());
            let turno = if cerro { RESPIRO * 5 } else { falta.min(Duration::from_millis(250)) };
            match self.lineas.recv_timeout(turno) {
                Ok(linea) => {
                    if let Ok(valor) = serde_json::from_str(linea.trim()) {
                        return Llegada::Mensaje(valor);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return Llegada::Cerro,
                Err(RecvTimeoutError::Timeout) if cerro => return Llegada::Cerro,
                Err(RecvTimeoutError::Timeout) => {}
            }
            if Instant::now() >= hasta {
                return Llegada::Nada;
            }
        }
    }

    /// La siguiente línea tal cual, para la CLI que escribe para una persona.
    pub fn linea(&mut self, espera: Duration) -> Result<Option<String>, Cerrado> {
        match self.lineas.recv_timeout(espera) {
            Ok(linea) => Ok(Some(linea)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(Cerrado),
        }
    }

    /// Cómo acabó. `None`: sigue.
    pub fn acabo(&mut self) -> Option<bool> {
        self.hijo.try_wait().ok().flatten().map(|e| e.success())
    }

    /// Lo último que la CLI escribió como error, tras cerrarse.
    pub fn motivo(&self) -> String {
        self.errores.recv_timeout(Duration::from_millis(250)).unwrap_or_default()
    }

    /// Cierra la entrada, espera un momento y termina lo que quede.
    pub fn despedir(&mut self) {
        // Al cerrar la CLI sus hijos quedan huérfanos: hay que anotarlos antes.
        #[cfg(unix)]
        let hijos = descendientes(self.hijo.id());
        self.entrada = None;
        let hasta = Instant::now() + DESPEDIDA;
        while Instant::now() < hasta && matches!(self.hijo.try_wait(), Ok(None)) {
            // La CLI se atora al despedirse si nadie lee su salida.
            while self.lineas.try_recv().is_ok() {}
            thread::sleep(RESPIRO);
        }
        self.matar();
        #[cfg(unix)]
        {
            let vivos = procesos();
            terminar(hijos.iter().filter(|h| vivos.iter().any(|v| v.id == h.id && v.grupo == h.grupo)));
        }
    }

    fn matar(&mut self) {
        let id = self.hijo.id();
        // Claude abre cada comando en su propio grupo, así que no basta con el de la CLI.
        #[cfg(unix)]
        {
            let hijos = descendientes(id);
            callado("kill", &["-KILL".into(), "--".into(), format!("-{id}")]);
            terminar(hijos.iter());
        }
        #[cfg(windows)]
        callado("taskkill", &["/T".into(), "/F".into(), "/PID".into(), id.to_string()]);
        let _ = self.hijo.kill();
        let _ = self.hijo.wait();
    }
}

impl Drop for Proceso {
    fn drop(&mut self) {
        self.matar();
    }
}

/// Una línea sin fin agotaría la memoria: se deja de leer y el turno acaba.
fn siguiente(lector: &mut impl BufRead, linea: &mut Vec<u8>, con_tamano: bool) -> bool {
    let mut una = |linea: &mut Vec<u8>| {
        lector.by_ref().take(LINEA_MAXIMA).read_until(b'\n', linea).is_ok_and(|n| n > 0)
            && (linea.len() as u64) < LINEA_MAXIMA
    };
    if !una(linea) {
        return false;
    }
    let Some(tamano) = tamano_de(linea).filter(|_| con_tamano) else { return true };
    // Puede traer más cabeceras; el mensaje va tras la línea vacía y no termina en salto.
    while !linea.trim_ascii().is_empty() {
        linea.clear();
        if !una(linea) {
            return false;
        }
    }
    linea.clear();
    lector.by_ref().take(tamano).read_to_end(linea).is_ok_and(|n| n as u64 == tamano)
}

/// `None`: no es esa cabecera, o dice más de lo que se está dispuesto a leer.
fn tamano_de(linea: &[u8]) -> Option<u64> {
    let (nombre, valor) = std::str::from_utf8(linea).ok()?.split_once(':')?;
    let tamano = valor.trim().parse().ok().filter(|t| *t < LINEA_MAXIMA)?;
    nombre.eq_ignore_ascii_case("content-length").then_some(tamano)
}

fn callado(programa: &str, argumentos: &[String]) {
    let _ = Command::new(programa).args(argumentos).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

#[cfg(unix)]
struct EnMarcha {
    id: u32,
    padre: u32,
    grupo: u32,
}

#[cfg(unix)]
fn procesos() -> Vec<EnMarcha> {
    let salida =
        Command::new("ps").args(["-A", "-o", "pid=,ppid=,pgid="]).output().map(|s| s.stdout).unwrap_or_default();
    String::from_utf8_lossy(&salida)
        .lines()
        .filter_map(|linea| {
            let mut n = linea.split_whitespace().map(|n| n.parse().ok());
            Some(EnMarcha { id: n.next()??, padre: n.next()??, grupo: n.next()?? })
        })
        .collect()
}

/// Todo lo que cuelga de un proceso, sin contarlo a él.
#[cfg(unix)]
fn descendientes(raiz: u32) -> Vec<EnMarcha> {
    let mut familia = vec![raiz];
    let (mut hallados, mut resto) = (Vec::new(), procesos());
    loop {
        let (nuevos, otros): (Vec<_>, Vec<_>) = resto.into_iter().partition(|p| familia.contains(&p.padre));
        if nuevos.is_empty() {
            return hallados;
        }
        familia.extend(nuevos.iter().map(|p| p.id));
        hallados.extend(nuevos);
        resto = otros;
    }
}

#[cfg(unix)]
fn terminar<'a>(procesos: impl Iterator<Item = &'a EnMarcha>) {
    let ids: Vec<String> = procesos.map(|p| p.id.to_string()).collect();
    if !ids.is_empty() {
        callado("kill", &[vec!["-KILL".to_string(), "--".into()], ids].concat());
    }
}

/// Conversación corta para preguntar un dato sin enviar mensajes a un modelo.
pub fn consultar<T>(
    arranque: &Arranque<'_>,
    preguntas: &[Value],
    limite: Duration,
    mut leer: impl FnMut(&Value) -> Option<Result<T, ErrorMotor>>,
) -> Result<T, ErrorMotor> {
    let mut proceso = Proceso::abrir(arranque)?;
    for pregunta in preguntas {
        proceso.enviar(pregunta);
    }
    let hasta = Instant::now() + limite;
    loop {
        match proceso.recibir(hasta.saturating_duration_since(Instant::now())) {
            Llegada::Mensaje(valor) => {
                if let Some(respuesta) = leer(&valor) {
                    return respuesta;
                }
            }
            Llegada::Cerro => return Err(ErrorMotor::NoDisponible(proceso.motivo())),
            Llegada::Nada => return Err(ErrorMotor::NoDisponible(format!("{} no respondió", arranque.programa))),
        }
    }
}

/// Corre un comando que termina solo y devuelve su salida.
pub fn ejecutar(arranque: &Arranque<'_>, limite: Duration) -> Result<String, ErrorMotor> {
    let mut proceso = Proceso::abrir(arranque)?;
    proceso.entrada = None;
    let hasta = Instant::now() + limite;
    let mut salida = String::new();
    loop {
        match proceso.lineas.recv_timeout(hasta.saturating_duration_since(Instant::now())) {
            Ok(linea) => salida.push_str(&linea),
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {
                return Err(ErrorMotor::NoDisponible(format!("{} no respondió", arranque.programa)));
            }
        }
    }
    loop {
        match proceso.hijo.try_wait() {
            Ok(Some(estado)) if estado.success() => return Ok(salida),
            Ok(None) if Instant::now() < hasta => thread::sleep(RESPIRO),
            Ok(None) => return Err(ErrorMotor::NoDisponible(format!("{} no terminó", arranque.programa))),
            _ => return Err(ErrorMotor::NoDisponible(proceso.motivo())),
        }
    }
}

/// Pasa cada línea conforme se lee. Si nadie las recoge se pierden: la CLI no debe esperar por esto.
struct Aparte<R> {
    tubo: R,
    linea: Vec<u8>,
    enviar: Option<mpsc::SyncSender<String>>,
}

impl<R: Read> Read for Aparte<R> {
    fn read(&mut self, donde: &mut [u8]) -> std::io::Result<usize> {
        let n = self.tubo.read(donde)?;
        let Some(enviar) = &self.enviar else { return Ok(n) };
        for letra in &donde[..n] {
            if *letra != b'\n' {
                if self.linea.len() < 8_192 {
                    self.linea.push(*letra);
                }
                continue;
            }
            let linea = String::from_utf8_lossy(&std::mem::take(&mut self.linea)).into_owned();
            let _ = enviar.try_send(serde_json::json!({ AVISO: linea }).to_string());
        }
        Ok(n)
    }
}

fn ultimas_lineas(mut tubo: impl Read) -> String {
    let mut todo = Vec::new();
    let mut parte = [0u8; 4096];
    while let Ok(n) = tubo.read(&mut parte) {
        if n == 0 {
            break;
        }
        todo.extend_from_slice(&parte[..n]);
        if todo.len() > 16_384 {
            todo.drain(..todo.len() - 8_192);
        }
    }
    let texto = String::from_utf8_lossy(&todo);
    let lineas: Vec<&str> = texto.lines().filter(|l| !l.trim().is_empty()).collect();
    lineas[lineas.len().saturating_sub(3)..].join(" | ")
}

pub fn buscar(nombre: &str) -> Result<PathBuf, ErrorMotor> {
    nucleo::buscar_programa(nombre).ok_or_else(|| ErrorMotor::NoInstalado(nombre.to_string()))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_27_los_mensajes_con_tamano_se_separan_aunque_no_acaben_en_salto() {
        let dicho = "aviso suelto\nContent-Length: 10\r\n\r\n{\"a\":\"ñ\"}content-length: 2\r\nOtra: x\r\n\r\n{}";
        let mut lector = dicho.as_bytes();
        let mut linea = Vec::new();
        for esperado in ["aviso suelto\n", "{\"a\":\"ñ\"}", "{}"] {
            assert!(siguiente(&mut lector, &mut linea, true));
            assert_eq!(String::from_utf8_lossy(&linea), esperado);
            linea.clear();
        }
        assert!(!siguiente(&mut lector, &mut linea, true));
        for cortado in ["Content-Length: 9\r\n\r\n{}", "Content-Length: 9\r\n"] {
            assert!(!siguiente(&mut cortado.as_bytes(), &mut Vec::new(), true));
        }
        assert_eq!(tamano_de(b"Content-Length: 99999999999\r\n"), None);
    }
}
