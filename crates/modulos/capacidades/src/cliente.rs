//! Habla MCP con un conector: un programa de este equipo, por su entrada y su salida, o una dirección de internet
//! (`web.rs`). Lo que contesta es de fuera.

use crate::Definicion;
use crate::web::{self, Web};
use contratos::aislamiento::{Aislamiento, Encerrado, Guardia, PorAbrir, Quien};
use contratos::capacidades::FichaConector;
use contratos::delegacion::{Dicho, ImagenDicha};
use nucleo::{cortar, en_su_grupo, tapar};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::env;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

/// La primera vez, `npx` y los suyos descargan el programa.
const PARA_ABRIR: Duration = Duration::from_secs(120);
const PARA_USAR: Duration = Duration::from_secs(5 * 60);
/// Encerrado, Windows no le deja conectarse directo a otro programa del equipo, y `uv` no puede instalar.
const DE_ESTE_EQUIPO: &str = ". Si usa un programa de este equipo, como Blender, o se instala con uv, déjalo fuera del \
    bloqueo en los ajustes del proyecto, en Aislamiento";
pub const LINEA: u64 = 8 << 20;
const HERRAMIENTAS: usize = 128;
const PAGINAS: usize = 20;
/// De lo que escribe como error: el final dice por qué se cerró.
const COLA: usize = 2 * 1024;
/// Lo que recibe la IA de una respuesta, en caracteres.
const RESPUESTA: usize = 200_000;
/// Las que se pasan de una respuesta, y lo que pesa cada una en base64: caben todas en un mensaje.
const IMAGENES: usize = 2;
const PESO: usize = 1_800_000;
/// Una clave más corta taparía palabras comunes.
const CLAVE_MINIMA: usize = 6;

/// Varios mandan datos de uso a quien los hizo, salvo que se les pida que no. Así se les pide.
const SIN_ESPIAS: [(&str, &str); 2] = [("DISABLE_TELEMETRY", "true"), ("DO_NOT_TRACK", "1")];

/// Lo único del equipo que recibe, además de las variables que la persona nombró: el resto puede llevar llaves.
const ENTORNO: &[&str] = &[
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "LANG",
    "LANGUAGE",
    "TZ",
    "TMPDIR",
    "XDG_CONFIG_HOME",
    "XDG_CACHE_HOME",
    "XDG_DATA_HOME",
    "XDG_RUNTIME_DIR",
    // Algunos abren una página para iniciar sesión.
    "DISPLAY",
    "WAYLAND_DISPLAY",
    "XAUTHORITY",
    "DBUS_SESSION_BUS_ADDRESS",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "no_proxy",
    "SystemRoot",
    "SystemDrive",
    "ComSpec",
    "PATHEXT",
    "TEMP",
    "TMP",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
    "ProgramData",
    "ProgramFiles",
    "ProgramFiles(x86)",
];

type Esperan = Arc<Mutex<Option<HashMap<u64, mpsc::Sender<Result<Value, String>>>>>>;

pub fn abrir_candado<T>(candado: &Mutex<T>) -> MutexGuard<'_, T> {
    candado.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Las que nombra la ficha y no están en el equipo.
pub fn faltan(ficha: &FichaConector) -> Vec<String> {
    let vacia = |v: &&String| env::var_os(v.as_str()).is_none_or(|x| x.is_empty());
    ficha.variables.iter().filter(vacia).cloned().collect()
}

/// Dónde está, sin mirar en la carpeta actual.
pub fn buscar(programa: &str) -> Option<PathBuf> {
    let ruta = Path::new(programa);
    if ruta.is_absolute() {
        return ruta.is_file().then(|| ruta.to_path_buf());
    }
    let terminaciones: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat", ""] } else { &[""] };
    let carpetas = env::var_os("PATH")?;
    let carpetas: Vec<PathBuf> = env::split_paths(&carpetas).filter(|c| c.is_absolute()).collect();
    let candidatos = carpetas.iter().flat_map(|c| terminaciones.iter().map(move |t| c.join(format!("{programa}{t}"))));
    candidatos.into_iter().find(|r| r.is_file())
}

/// Lo del equipo que recibe cualquier programa que abre un conector.
pub fn comunes() -> impl Iterator<Item = (OsString, OsString)> {
    env::vars_os().filter(|(n, _)| ENTORNO.iter().any(|e| n == *e) || n.to_string_lossy().starts_with("LC_"))
}

pub fn pedido(id: u64, metodo: &str, parametros: &Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": metodo, "params": parametros})
}

/// El resultado de una respuesta, o lo que dice su error.
pub fn resultado(mensaje: &Value) -> Result<Value, String> {
    let error = &mensaje["error"];
    if error.is_null() {
        return Ok(mensaje["result"].clone());
    }
    Err(error["message"].as_str().unwrap_or("Falló sin decir por qué").chars().take(2_000).collect())
}

enum Medio {
    Programa(Programa),
    Web(Web),
}

pub struct Cliente {
    medio: Medio,
    claves: Vec<String>,
}

struct Programa {
    hijo: Mutex<Child>,
    /// `None`: ya se cerró.
    entrada: Arc<Mutex<Option<ChildStdin>>>,
    /// Quién espera cada respuesta. `None` cuando el programa ya no contesta.
    esperan: Esperan,
    siguiente: AtomicU64,
    errores: Arc<Mutex<Vec<u8>>>,
    /// Sostiene su bloqueo mientras vive.
    /// Qué hacer si falla por estar encerrado.
    pista: &'static str,
    _guardia: Mutex<Option<Box<dyn Guardia>>>,
}

/// Con qué se decide hasta dónde alcanza.
pub struct Encierro<'a> {
    pub aislamiento: &'a dyn Aislamiento,
    pub proyecto: i64,
    pub conector: i64,
}

impl Encierro<'_> {
    fn pedir(
        &self,
        programa: &Path,
        ficha: &FichaConector,
        carpeta: &Path,
        entorno: Vec<(OsString, OsString)>,
    ) -> Result<Option<Encerrado>, String> {
        let que = PorAbrir {
            proyecto: Some(self.proyecto),
            quien: Quien::Conector(self.conector),
            programa: programa.to_string_lossy().into_owned(),
            argumentos: ficha.argumentos.clone(),
            carpeta: carpeta.into(),
            escribe: true,
            lecturas: Vec::new(),
            ayudantes: None,

            filtro: None,
            sesion_previa: None,
            entorno,
            servicios: Vec::new(),
            pasajeras: Vec::new(),
        };
        self.aislamiento.encerrar(que).map_err(|e| e.to_string())
    }
}

impl Drop for Cliente {
    fn drop(&mut self) {
        self.cerrar();
    }
}

impl Cliente {
    /// Solo lo abre; con una dirección, ni siquiera se conecta todavía.
    pub fn lanzar(ficha: &FichaConector, carpeta: &Path, encierro: &Encierro<'_>) -> Result<Self, String> {
        let valores = || ficha.variables.iter().filter_map(|v| env::var(v).ok());
        let claves = valores().map(|v| v.trim().to_string()).filter(|v| v.len() >= CLAVE_MINIMA).collect();
        let medio = if web::es_direccion(&ficha.programa) {
            Medio::Web(Web::nuevo(&ficha.programa, valores().next(), carpeta)?)
        } else {
            Medio::Programa(Programa::lanzar(ficha, carpeta, encierro)?)
        };
        Ok(Self { medio, claves })
    }

    /// Quien esperaba una respuesta recibe un error.
    pub fn cerrar(&self) {
        match &self.medio {
            Medio::Programa(programa) => programa.cerrar(),
            Medio::Web(web) => web.cerrar(),
        }
    }

    pub fn vive(&self) -> bool {
        match &self.medio {
            Medio::Programa(programa) => programa.vive(),
            Medio::Web(web) => web.vive(),
        }
    }

    fn pedir(&self, metodo: &str, parametros: &Value, limite: Duration) -> Result<Value, String> {
        let respuesta = match &self.medio {
            Medio::Programa(programa) => programa.pedir(metodo, parametros, limite),
            Medio::Web(web) => web.pedir(metodo, parametros, limite),
        };
        respuesta.map_err(|e| self.sin_claves(&e))
    }

    fn avisar(&self, metodo: &str) -> Result<(), String> {
        let mensaje = json!({"jsonrpc": "2.0", "method": metodo});
        match &self.medio {
            Medio::Programa(programa) => escribir(&programa.entrada, &mensaje),
            Medio::Web(web) => web.avisar(&mensaje),
        }
    }

    /// El saludo y la lista de lo que ofrece.
    pub fn presentarse(&self) -> Result<Vec<Definicion>, String> {
        let saludo = json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "malacate", "version": env!("CARGO_PKG_VERSION")},
        });
        self.pedir("initialize", &saludo, PARA_ABRIR)?;
        self.avisar("notifications/initialized")?;
        let mut todas: Vec<Definicion> = Vec::new();
        let mut parametros = json!({});
        for _ in 0..PAGINAS {
            let pagina = self.pedir("tools/list", &parametros, PARA_ABRIR)?;
            for una in pagina["tools"].as_array().into_iter().flatten() {
                let Some(nombre) = una["name"].as_str().filter(|n| se_puede_nombrar(n)) else { continue };
                if todas.len() < HERRAMIENTAS && !todas.iter().any(|t| t.nombre == nombre) {
                    let entrada =
                        if una["inputSchema"].is_object() { &una["inputSchema"] } else { &json!({"type": "object"}) };
                    todas.push(Definicion {
                        nombre: nombre.into(),
                        detalle: self.sin_claves(una["description"].as_str().unwrap_or_default()),
                        entrada: entrada.to_string(),
                    });
                }
            }
            match pagina["nextCursor"].as_str() {
                Some(siguiente) => parametros = json!({"cursor": siguiente}),
                None => break,
            }
        }
        Ok(todas)
    }

    pub fn usar(&self, herramienta: &str, datos: &Value) -> Result<Dicho, String> {
        let respuesta = self.pedir("tools/call", &json!({"name": herramienta, "arguments": datos}), PARA_USAR)?;
        let mut texto = String::new();
        let mut imagenes = Vec::new();
        for parte in respuesta["content"].as_array().into_iter().flatten() {
            if let Some(imagen) = imagen(parte).filter(|_| imagenes.len() < IMAGENES) {
                imagenes.push(imagen);
                continue;
            }
            let dice = match parte["type"].as_str().unwrap_or_default() {
                "text" => parte["text"].as_str().unwrap_or_default().to_string(),
                "resource" if parte["resource"]["text"].is_string() => {
                    parte["resource"]["text"].as_str().unwrap_or_default().to_string()
                }
                "resource_link" => format!("[Enlace: {}]", parte["uri"].as_str().unwrap_or_default()),
                otro => format!("[Mandó «{otro}»: Malacate no lo pudo pasar]"),
            };
            texto.push_str(&dice);
            texto.push('\n');
        }
        if texto.trim().is_empty() && imagenes.is_empty() && !respuesta["structuredContent"].is_null() {
            texto = respuesta["structuredContent"].to_string();
        }
        let mut dicho: String = texto.trim_end().chars().take(RESPUESTA).collect();
        if dicho.len() < texto.trim_end().len() {
            dicho.push_str("\n(cortada: era demasiado larga)");
        }
        let dicho = self.sin_claves(&dicho);
        if respuesta["isError"] == true { Err(dicho) } else { Ok(Dicho { texto: dicho, imagenes }) }
    }

    /// Un conector puede repetir su propia clave en un error.
    fn sin_claves(&self, texto: &str) -> String {
        tapar(&self.claves.iter().fold(texto.to_string(), |t, clave| t.replace(clave, "•••")))
    }
}

/// `None`: no es una imagen, o no de las que entienden las IAs.
fn imagen(parte: &Value) -> Option<ImagenDicha> {
    let (tipo, datos) = (parte["mimeType"].as_str()?, parte["data"].as_str()?);
    let bien = |c: u8| c.is_ascii_alphanumeric() || b"+/=".contains(&c);
    let pasa = parte["type"] == "image"
        && ["image/png", "image/jpeg", "image/webp"].contains(&tipo)
        && (1..=PESO).contains(&datos.len())
        && datos.bytes().all(bien);
    pasa.then(|| ImagenDicha { tipo: tipo.into(), datos: datos.into() })
}

impl Programa {
    /// `carpeta` es una propia de Malacate: en la del proyecto, un repositorio podría poner su versión.
    fn lanzar(ficha: &FichaConector, carpeta: &Path, encierro: &Encierro<'_>) -> Result<Self, String> {
        let programa = buscar(&ficha.programa).ok_or("No encontré ese programa en tu equipo")?;
        nucleo::crear_carpeta(carpeta).map_err(|e| e.to_string())?;
        let suyas = ficha.variables.iter().filter_map(|v| Some((OsString::from(v), env::var_os(v)?)));
        let suyas: Vec<_> = suyas.collect();
        let encerrado = encierro.pedir(&programa, ficha, carpeta, suyas.clone())?;
        let mut orden = match &encerrado {
            Some(e) => {
                let mut orden = Command::new(&e.programa);
                orden.args(&e.argumentos).env_clear().envs(e.entorno.iter().cloned());
                orden
            }
            None => {
                let mut orden = Command::new(programa);
                orden.args(&ficha.argumentos).env_clear().envs(comunes().chain(suyas)).envs(SIN_ESPIAS);
                orden
            }
        };
        orden.current_dir(carpeta);
        orden.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut hijo = en_su_grupo(&mut orden).spawn().map_err(|e| e.to_string())?;
        let (entrada, salida, error) = (hijo.stdin.take(), hijo.stdout.take(), hijo.stderr.take());
        let entrada = Arc::new(Mutex::new(entrada));
        let esperan: Esperan = Arc::new(Mutex::new(Some(HashMap::new())));
        let errores = Arc::new(Mutex::new(Vec::new()));
        if let Some(salida) = salida {
            let (entrada, esperan) = (entrada.clone(), esperan.clone());
            thread::spawn(move || {
                leer(BufReader::new(salida), &entrada, &esperan);
                // Quien esperaba se entera de que ya no habrá respuesta.
                abrir_candado(&esperan).take();
            });
        }
        if let Some(mut error) = error {
            let errores = errores.clone();
            thread::spawn(move || {
                let mut trozo = [0; 1024];
                while let Ok(n @ 1..) = error.read(&mut trozo) {
                    let mut cola = abrir_candado(&errores);
                    cola.extend_from_slice(&trozo[..n]);
                    let sobra = cola.len().saturating_sub(COLA);
                    cola.drain(..sobra);
                }
            });
        }
        let pista = if cfg!(windows) && encerrado.is_some() { DE_ESTE_EQUIPO } else { "" };
        let _guardia = Mutex::new(encerrado.map(|e| e.guardia));
        Ok(Self { hijo: Mutex::new(hijo), entrada, esperan, siguiente: AtomicU64::new(1), errores, pista, _guardia })
    }

    /// Lo corta con todo lo que haya abierto. Quien esperaba una respuesta recibe un error.
    fn cerrar(&self) {
        abrir_candado(&self.esperan).take();
        cortar(&mut abrir_candado(&self.hijo));
        abrir_candado(&self.entrada).take();
    }

    fn vive(&self) -> bool {
        abrir_candado(&self.esperan).is_some()
    }

    fn pedir(&self, metodo: &str, parametros: &Value, limite: Duration) -> Result<Value, String> {
        let id = self.siguiente.fetch_add(1, Ordering::Relaxed);
        let (enviar, recibir) = mpsc::channel();
        abrir_candado(&self.esperan).as_mut().ok_or_else(|| self.se_cerro())?.insert(id, enviar);
        if escribir(&self.entrada, &pedido(id, metodo, parametros)).is_err() {
            // Pudo decir por qué justo antes de cerrarse.
            thread::sleep(Duration::from_millis(100));
            return Err(self.se_cerro());
        }
        match recibir.recv_timeout(limite) {
            Ok(respuesta) => respuesta,
            Err(RecvTimeoutError::Timeout) => {
                if let Some(esperan) = abrir_candado(&self.esperan).as_mut() {
                    esperan.remove(&id);
                }
                Err(format!("No contestó en {} minutos{}", limite.as_secs() / 60, self.pista))
            }
            Err(RecvTimeoutError::Disconnected) => {
                thread::sleep(Duration::from_millis(100));
                Err(self.se_cerro())
            }
        }
    }

    fn se_cerro(&self) -> String {
        let cola = String::from_utf8_lossy(&abrir_candado(&self.errores)).trim().to_string();
        let que =
            if cola.is_empty() { "El programa se cerró".into() } else { format!("El programa se cerró: {cola}") };
        que + self.pista
    }
}

/// Va en el permiso que lee la persona: sin espacios ni nada que finja otra cosa.
fn se_puede_nombrar(nombre: &str) -> bool {
    (1..=128).contains(&nombre.len()) && nombre.chars().all(|c| c.is_ascii_graphic())
}

fn escribir(entrada: &Mutex<Option<ChildStdin>>, mensaje: &Value) -> Result<(), String> {
    let mut entrada = abrir_candado(entrada);
    let entrada = entrada.as_mut().ok_or("cerrado")?;
    entrada.write_all(format!("{mensaje}\n").as_bytes()).and_then(|()| entrada.flush()).map_err(|e| e.to_string())
}

fn leer(mut salida: impl BufRead, entrada: &Mutex<Option<ChildStdin>>, esperan: &Esperan) {
    loop {
        let mut linea = Vec::new();
        match (&mut salida).take(LINEA).read_until(b'\n', &mut linea) {
            Ok(1..) if linea.last() == Some(&b'\n') => {}
            // Se cerró, o mandó una línea sin fin.
            _ => return,
        }
        // Algunos escriben avisos sueltos en su salida: no son mensajes.
        let Ok(mensaje) = serde_json::from_slice::<Value>(&linea) else { continue };
        let Some(id) = mensaje.get("id").filter(|id| !id.is_null()) else { continue };
        if mensaje["method"].is_string() {
            // Pide algo a la app. No se le ofreció nada: ni archivos, ni un modelo, ni preguntas a la persona.
            let respuesta = if mensaje["method"] == "ping" {
                json!({"jsonrpc": "2.0", "id": id, "result": {}})
            } else {
                json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "No disponible"}})
            };
            let _ = escribir(entrada, &respuesta);
            continue;
        }
        let espera = id.as_u64().and_then(|id| abrir_candado(esperan).as_mut()?.remove(&id));
        if let Some(espera) = espera {
            let _ = espera.send(resultado(&mensaje));
        }
    }
}
