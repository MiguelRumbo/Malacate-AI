//! OpenCode: `opencode acp`. Con él se usan los modelos de este equipo y los de muchos proveedores (ADR 0046).

use super::acp::{Aviso, Dialecto, HERRAMIENTA, Pasajera, Traductor, textos};
use super::codex::de_parche;
use super::locales::{self, Servidor};
use super::{con_o_sin_filtro, exigir_version};
use crate::encerrada::{self, por_abrir};
use crate::proceso::{Arranque, buscar, ejecutar};
use crate::sesion::Traductor as _;
use contratos::aislamiento::Aislamiento;
use contratos::motores::*;
use contratos::permisos::{Accion, Modo};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

const PROGRAMA: &str = "opencode";
const LIMITE: Duration = Duration::from_secs(45);
/// Con esta se probó. Lo que Malacate le pone depende de cómo carga sus plugins.
const VERSION_MINIMA: [u32; 3] = [1, 19, 0];
const PLUGIN: &str = include_str!("opencode.js");
/// Con esto empiezan las líneas que escribe el plugin.
const MARCA: &str = "malacate ";
/// Va antes de cada comando y no hace nada: vale en Bash y en PowerShell.
const ANTES: &str = "sleep 0; ";
/// El agente que pone el plugin.
const AGENTE: &str = "malacate";

pub struct MotorOpenCode {
    pub aislamiento: Arc<dyn Aislamiento>,
    /// A dónde le habla cada modelo, según la última lista.
    direcciones: Mutex<HashMap<String, String>>,
}

impl MotorOpenCode {
    pub fn nuevo(aislamiento: Arc<dyn Aislamiento>) -> Self {
        Self { aislamiento, direcciones: Mutex::default() }
    }

    fn listar(&self, servidores: &[Servidor]) -> Result<Vec<Modelo>, ErrorMotor> {
        let suya = de_la_persona();
        let config = json!({"provider": proveedores(servidores, &suya)}).to_string();
        let entorno = entorno(&config);
        let carpeta = std::env::temp_dir();
        let argumentos = ["models", "--verbose"].map(String::from).to_vec();
        let programa = programa();
        let suyo = Pasajera::nueva()?;
        let donde = suyo.poner("modelos", "")?;
        let archivo = File::options().write(true).open(&donde).map_err(|e| ErrorMotor::Falla(e.to_string()))?;
        let abierta = Arranque::nuevo(&programa, &carpeta);
        let abierta = Arranque { argumentos, agregar_entorno: &entorno, salida: Some(&archivo), ..abierta };
        ejecutar(&abierta, LIMITE)?;
        let salida = std::fs::read_to_string(donde).map_err(|e| ErrorMotor::Falla(e.to_string()))?;
        let (modelos, direcciones) = leer_modelos(&salida, servidores, &suya)?;
        *self.direcciones.lock().unwrap_or_else(PoisonError::into_inner) = direcciones;
        Ok(modelos)
    }

    fn direccion(&self, modelo: &str) -> Option<String> {
        self.direcciones.lock().unwrap_or_else(PoisonError::into_inner).get(modelo).cloned()
    }
}

impl Motor for MotorOpenCode {
    fn ia(&self) -> Ia {
        Ia::OpenCode
    }

    fn modos(&self) -> Vec<Modo> {
        vec![Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno]
    }

    fn filtra(&self) -> bool {
        true
    }

    fn del_filtro(&self, dicho: &str) -> Option<Accion> {
        let dicho: Value = serde_json::from_str(dicho).unwrap_or_default();
        let carpeta = PathBuf::from(dicho["cwd"].as_str().unwrap_or_default());
        accion(dicho["tool"].as_str().unwrap_or_default(), &dicho["args"], &carpeta, "malacate")
    }

    fn version(&self) -> Result<String, ErrorMotor> {
        let carpeta = std::env::temp_dir();
        let argumentos = vec!["--version".into()];
        Ok(ejecutar(&Arranque { argumentos, ..Arranque::nuevo(PROGRAMA, &carpeta) }, LIMITE)?.trim().to_string())
    }

    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        self.listar(&locales::buscar())
    }

    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        Err(ErrorMotor::NoDisponible("OpenCode no informa cuotas: las lleva cada proveedor".into()))
    }

    fn iniciar(&self, mut pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        con_o_sin_filtro(&mut pedido)?;
        exigir_version("OpenCode", &self.version()?, VERSION_MINIMA)?;
        let servidores = locales::buscar();
        let suya = de_la_persona();
        let modelo = match pedido.modelo.clone().or_else(|| de_casa(&servidores)).or_else(|| suya.modelo.clone()) {
            Some(modelo) => modelo,
            None => return Err(ErrorMotor::Falla(SIN_MODELO.into())),
        };
        pedido.modelo = Some(modelo.clone());
        let direccion = match self.direccion(&modelo) {
            None if !servidores.iter().any(|s| modelo.starts_with(&format!("{}/", s.id))) => {
                let _ = self.listar(&servidores);
                self.direccion(&modelo)
            }
            conocida => conocida,
        };
        let suyo = Pasajera::nueva()?;
        let plugin = suyo.poner("malacate.js", &plugin(&pedido))?;
        // Lo que diga del bloqueo se escribe al saber si lo hay.
        let nota = suyo.poner("bloqueo.md", "")?;
        let config = configuracion(&modelo, &plugin, &nota, &servidores, &suya).to_string();
        let mut que = por_abrir(Ia::OpenCode, &programa(), &pedido);
        que.entorno = entorno(&config);
        // La lista de modelos se pone al día al pedirla, no en cada turno.
        que.entorno.push(("OPENCODE_DISABLE_MODELS_FETCH".into(), "1".into()));
        que.entorno.extend(llaves_de(&modelo));
        que.lecturas.push(suyo.0.clone());
        let de_casa = servidores.iter().find(|s| modelo.starts_with(&format!("{}/", s.id)));
        que.servicios.extend(de_casa.map(|s| ("127.0.0.1".to_string(), s.puerto)));
        que.servicios.extend(direccion.as_deref().and_then(locales::sitio_de));
        let mut traductor = Traductor::nuevo(&DIALECTO, pedido);
        traductor.suyo = Some(suyo);
        que.argumentos = traductor.argumentos();
        encerrada::abrir(&*self.aislamiento, que, &[], traductor, |encerrado, traductor| {
            if let (Some(encerrado), Some(suyo)) = (encerrado, &traductor.suyo) {
                let _ = suyo.poner("bloqueo.md", &encerrado.nota);
            }
            traductor
        })
    }
}

const SIN_MODELO: &str = "Elige un modelo de OpenCode. No encontré ninguno en este equipo, y Malacate no manda tu proyecto a \
    un servicio que no escogiste";

/// En Windows, `npm` deja un guion que busca el programa. Encerrado no llega a encontrarlo.
fn programa() -> String {
    let del_guion = |guion: PathBuf| {
        let paquetes = guion.parent()?.join("node_modules");
        let suyo = format!("opencode-windows-{}", if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" });
        let hallar = |paquete: String| {
            [paquetes.join("opencode-ai/node_modules"), paquetes.clone()]
                .map(|c| c.join(&paquete).join("bin/opencode.exe"))
                .into_iter()
                .find(|p| p.is_file())
        };
        // El segundo es para procesadores viejos.
        let del_paquete = Some(paquetes.join("opencode-ai/bin/opencode.exe")).filter(|p| p.is_file());
        hallar(suyo.clone()).or_else(|| hallar(format!("{suyo}-baseline"))).or(del_paquete)
    };
    let propio = buscar(PROGRAMA).ok().filter(|_| cfg!(windows)).and_then(del_guion);
    propio.map_or(PROGRAMA.into(), |p| p.to_string_lossy().into_owned())
}

/// Lo que importa de su configuración. OpenCode la lee aparte: aquí solo se mira.
#[derive(Default)]
struct DeLaPersona {
    modelo: Option<String>,
    proveedores: Map<String, Value>,
    servidores: Vec<String>,
}

fn de_la_persona() -> DeLaPersona {
    let casa = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    let Some(casa) = casa else { return DeLaPersona::default() };
    let dada = |variable: &str| std::env::var_os(variable).filter(|v| !v.is_empty()).map(PathBuf::from);
    let general = dada("XDG_CONFIG_HOME").unwrap_or_else(|| casa.join(".config")).join(PROGRAMA);
    let archivos = ["config.json", "opencode.json", "opencode.jsonc"].map(|n| general.join(n)).into_iter();
    let suelto = dada("OPENCODE_CONFIG").into_iter();
    let otra = [Some(casa.join(".opencode")), dada("OPENCODE_CONFIG_DIR")];
    let otros = otra.into_iter().flatten().flat_map(|c| ["opencode.json", "opencode.jsonc"].map(|n| c.join(n)));
    let textos = archivos.chain(suelto).chain(otros).filter_map(|a| std::fs::read_to_string(a).ok());
    juntar(textos)
}

fn juntar(textos: impl Iterator<Item = String>) -> DeLaPersona {
    let mut suya = DeLaPersona::default();
    for datos in textos.filter_map(|t| serde_json::from_str::<Value>(&nucleo::sin_comentarios(&t)).ok()) {
        suya.modelo = datos["model"].as_str().map(String::from).or(suya.modelo);
        if let Some(proveedores) = datos["provider"].as_object() {
            suya.proveedores.extend(proveedores.clone());
        }
        suya.servidores.extend(datos["mcp"].as_object().into_iter().flat_map(|m| m.keys().cloned()));
    }
    suya
}

/// Los de este equipo que la persona no configuró por su cuenta.
fn proveedores(servidores: &[Servidor], suya: &DeLaPersona) -> Value {
    let nuestros = servidores.iter().filter(|s| !suya.proveedores.contains_key(s.id));
    Value::Object(nuestros.map(|s| (s.id.to_string(), s.proveedor())).collect())
}

fn de_casa(servidores: &[Servidor]) -> Option<String> {
    servidores
        .iter()
        .find_map(|s| s.modelos.iter().find(|m| !m.afuera && m.actua).map(|m| format!("{}/{}", s.id, m.id)))
}

fn configuracion(modelo: &str, plugin: &Path, nota: &Path, servidores: &[Servidor], suya: &DeLaPersona) -> Value {
    // Un servidor de otro arranca programas sin consultar: solo va el de Malacate.
    let apagados: Map<String, Value> =
        suya.servidores.iter().map(|nombre| (nombre.clone(), json!({"enabled": false}))).collect();
    json!({
        "model": modelo,
        // Para lo que hace aparte, como resumir: nada va a otro modelo.
        "small_model": modelo,
        "plugin": [direccion_de(plugin)],
        "instructions": [sin_prefijo(nota)],
        "provider": proveedores(servidores, suya),
        "mcp": apagados,
        "share": "disabled",
        "autoupdate": false,
        "formatter": false,
        "lsp": false,
        // Un no de la persona no termina el turno: la IA busca otra forma o lo dice.
        "experimental": {"continue_loop_on_deny": true},
    })
}

/// Windows pone uno a la ruta real que OpenCode no entiende.
fn sin_prefijo(ruta: &Path) -> String {
    ruta.to_string_lossy().trim_start_matches(r"\\?\").replace('\\', "/")
}

/// `file://` con lo que no cabe en una dirección escrito aparte.
fn direccion_de(ruta: &Path) -> String {
    let texto = sin_prefijo(ruta);
    let mut salida = String::from(if texto.starts_with('/') { "file://" } else { "file:///" });
    for letra in texto.bytes() {
        if letra.is_ascii_alphanumeric() || b"/:._-~".contains(&letra) {
            salida.push(letra as char);
        } else {
            salida.push_str(&format!("%{letra:02X}"));
        }
    }
    salida
}

fn entorno(config: &str) -> Vec<(OsString, OsString)> {
    [
        ("OPENCODE_CONFIG_CONTENT", config),
        // La configuración del repositorio puede traer programas que corren al abrir.
        ("OPENCODE_DISABLE_PROJECT_CONFIG", "1"),
        ("OPENCODE_DISABLE_AUTOUPDATE", "1"),
        ("OPENCODE_DISABLE_LSP_DOWNLOAD", "1"),
        ("OPENCODE_CLIENT", "malacate"),
    ]
    .map(|(nombre, valor)| (nombre.into(), valor.into()))
    .to_vec()
}

/// La del proveedor elegido, si la persona la guarda en una variable. Encerrada no recibe las de otros.
fn llaves_de(modelo: &str) -> Vec<(OsString, OsString)> {
    let proveedor = modelo.split('/').next().unwrap_or_default();
    let comun = format!("{}_API_KEY", proveedor.to_uppercase().replace(['-', '.'], "_"));
    let otras: &[&str] = match proveedor {
        "google" => &["GOOGLE_GENERATIVE_AI_API_KEY", "GEMINI_API_KEY"],
        "togetherai" => &["TOGETHER_API_KEY"],
        "huggingface" => &["HF_TOKEN"],
        "fireworks-ai" => &["FIREWORKS_API_KEY"],
        "github-copilot" | "github-models" => &["GITHUB_TOKEN"],
        _ => &[],
    };
    let nombres = std::iter::once(comun.as_str()).chain(otras.iter().copied());
    nombres.filter_map(|n| Some((n.into(), std::env::var_os(n)?))).collect()
}

fn plugin(pedido: &Pedido) -> String {
    let libre = pedido.modo == Modo::SinFreno;
    let reglas = reglas(libre);
    let mut de_plan = reglas.clone();
    de_plan["edit"] = "deny".into();
    let datos = json!({
        "marca": MARCA,
        "reglas": reglas,
        "de_plan": de_plan,
        "antes": if libre { "" } else { ANTES },
        "sin_revisar": "Malacate no pudo revisar esto y no se hizo. Avisa a la persona.",
        "filtro": pedido.filtro.as_ref().map(|f| json!({"programa": f.programa, "argumentos": f.argumentos})),
    });
    // Un texto JSON dentro de otro es también un texto de JavaScript.
    PLUGIN.replacen("DATOS", &Value::from(datos.to_string()).to_string(), 1)
}

/// Qué consulta. Lo decide Malacate, con las reglas de la persona.
fn reglas(libre: bool) -> Value {
    if libre {
        return json!({"*": "allow", "question": "deny", "plan_enter": "deny", "plan_exit": "deny"});
    }
    json!({
        "*": "ask",
        "read": "ask", "edit": "ask", "glob": "ask", "grep": "ask", "list": "ask", "bash": "ask",
        "webfetch": "ask", "websearch": "ask", "codesearch": "ask", "repo_clone": "ask", "repo_overview": "ask",
        // Ya se consulta la acción, con su ruta a la vista.
        "external_directory": "allow",
        "todowrite": "allow",
        "skill": "allow",
        // Repetir lo mismo tres veces: preguntarlo sin decir qué es no le sirve a nadie.
        "doom_loop": "deny",
        // Lo que pregunta un subagente no llega por este protocolo, y el turno se quedaría esperando.
        "task": "deny",
        "lsp": "deny", "question": "deny", "plan_enter": "deny", "plan_exit": "deny",
    })
}

type Direcciones = HashMap<String, String>;

/// Cada modelo es una línea con su id y después su ficha en JSON.
fn leer_modelos(
    salida: &str,
    servidores: &[Servidor],
    suya: &DeLaPersona,
) -> Result<(Vec<Modelo>, Direcciones), ErrorMotor> {
    let (mut modelos, mut direcciones) = (Vec::new(), HashMap::new());
    let mut resto = salida;
    while let Some(inicio) = resto.find('{') {
        let mut fichas = serde_json::Deserializer::from_str(&resto[inicio..]).into_iter::<Value>();
        let Some(Ok(ficha)) = fichas.next() else {
            resto = &resto[inicio + 1..];
            continue;
        };
        resto = &resto[inicio + fichas.byte_offset()..];
        let (Some(proveedor), Some(id)) = (ficha["providerID"].as_str(), ficha["id"].as_str()) else { continue };
        let entero = format!("{proveedor}/{id}");
        // La de uno configurado a mano no viene en la ficha.
        let suyo = || suya.proveedores.get(proveedor).and_then(|p| p["options"]["baseURL"].as_str());
        let url = ficha["api"]["url"].as_str().filter(|u| !u.is_empty()).or_else(suyo).unwrap_or_default();
        let puesto = |s: &&Servidor| s.id == proveedor && !suya.proveedores.contains_key(proveedor);
        let servidor = servidores.iter().find(|s| if url.is_empty() { puesto(s) } else { s.atiende(url) });
        let local = servidor.is_some_and(|s| !s.afuera(id));
        let nombre = ficha["name"].as_str().filter(|n| !n.is_empty()).unwrap_or(id);
        let quien = servidor.map_or(proveedor, |s| s.nombre);
        let variantes = ficha["variants"].as_object().into_iter().flat_map(|v| v.keys().cloned());
        modelos.push(Modelo {
            id: entero.clone(),
            nombre: format!("{nombre} · {quien}"),
            esfuerzos: variantes.collect(),
            local,
        });
        let sitio = if url.is_empty() { conocido(proveedor).unwrap_or_default() } else { url };
        if !sitio.is_empty() {
            direcciones.insert(entero, sitio.to_string());
        }
    }
    if modelos.is_empty() {
        return Err(ErrorMotor::NoDisponible(
            "OpenCode no tiene modelos todavía. Abre Ollama o LM Studio, o entra a un proveedor con «opencode auth login»"
                .into(),
        ));
    }
    // Primero los de este equipo. En lo demás, como los da OpenCode.
    modelos.sort_by_key(|m| !m.local);
    Ok((modelos, direcciones))
}

/// Los que hablan con su propia librería no dicen a dónde.
fn conocido(proveedor: &str) -> Option<&'static str> {
    Some(match proveedor {
        "anthropic" => "https://api.anthropic.com",
        "openai" => "https://api.openai.com",
        "google" => "https://generativelanguage.googleapis.com",
        "github-copilot" => "https://api.githubcopilot.com",
        "groq" => "https://api.groq.com",
        "mistral" => "https://api.mistral.ai",
        "xai" => "https://api.x.ai",
        "deepseek" => "https://api.deepseek.com",
        "openrouter" => "https://openrouter.ai",
        "togetherai" => "https://api.together.xyz",
        "cerebras" => "https://api.cerebras.ai",
        "cohere" => "https://api.cohere.com",
        "deepinfra" => "https://api.deepinfra.com",
        "perplexity" => "https://api.perplexity.ai",
        _ => return None,
    })
}

static DIALECTO: Dialecto = Dialecto {
    nombre: "OpenCode",
    argumentos: |_| vec!["acp".into()],
    modo: |modo| if modo == Modo::Plan { "plan" } else { AGENTE },
    traducir,
    conector: |llamada, pedido| match traducir(llamada, pedido) {
        Accion::Herramienta { nombre } => Some(nombre),
        _ => None,
    },
    skill: |llamada| {
        let es = llamada[HERRAMIENTA] == "skill";
        llamada["rawInput"]["name"].as_str().filter(|n| es && !n.is_empty()).map(String::from)
    },
    // El de la última respuesta. Los de las demás llegan aparte.
    consumo: |uso| {
        let n = |campo: &str| uso[campo].as_u64();
        Consumo {
            modelo: None,
            entrada_nueva: n("inputTokens"),
            cache_leida: n("cachedReadTokens"),
            cache_escrita: n("cachedWriteTokens"),
            salida: n("outputTokens").map(|s| s + n("thoughtTokens").unwrap_or(0)),
            razonamiento: n("thoughtTokens"),
        }
    },
    es_fallo: |_| false,
    aviso: Some(leer_aviso),
    describir: Some(describir),
    exige: Some(AGENTE),
};

fn leer_aviso(linea: &str) -> Option<Aviso> {
    let dicho: Value = serde_json::from_str(linea.strip_prefix(MARCA)?).ok()?;
    if let Some(fallo) = dicho["fallo"].as_str() {
        return Some(Aviso::Fallo(fallo.to_string()));
    }
    let gasto = &dicho["gasto"];
    let razonamiento = gasto["reasoning"].as_u64();
    let consumo = Consumo {
        modelo: gasto["modelo"].as_str().map(String::from),
        entrada_nueva: gasto["input"].as_u64(),
        cache_leida: gasto["cache"]["read"].as_u64(),
        cache_escrita: gasto["cache"]["write"].as_u64(),
        salida: gasto["output"].as_u64().map(|s| s + razonamiento.unwrap_or(0)),
        razonamiento,
    };
    Some(Aviso::Gasto(gasto["id"].as_str()?.to_string(), consumo))
}

fn traducir(llamada: &Value, pedido: &Pedido) -> Accion {
    let herramienta = llamada[HERRAMIENTA].as_str().unwrap_or_default();
    let propio = pedido.ayudantes.as_ref().map_or("malacate", |a| &a.nombre);
    accion(herramienta, &llamada["rawInput"], &pedido.carpeta, propio)
        .unwrap_or_else(|| Accion::Desconocida { que: format!("{herramienta} de OpenCode") })
}

/// Dicho igual al filtro y al pedir permiso. `None`: nada que le toque a Malacate.
fn accion(herramienta: &str, dato: &Value, carpeta: &Path, propio: &str) -> Option<Accion> {
    let desconocida = |que: &str| Accion::Desconocida { que: que.to_string() };
    let texto = |clave: &str| dato[clave].as_str().filter(|t| !t.is_empty());
    let ruta = |clave: &str| texto(clave).map(|r| carpeta.join(r));
    Some(match herramienta {
        "" => desconocida("una acción sin nombre"),
        "bash" => match texto("command") {
            Some(comando) => Accion::Ejecutar {
                comando: comando.strip_prefix(ANTES).unwrap_or(comando).into(),
                carpeta: Some(ruta("workdir").unwrap_or_else(|| carpeta.into())),
            },
            None => desconocida("un comando que no se puede leer"),
        },
        "read" => match ruta("filePath") {
            Some(ruta) => Accion::Leer { rutas: vec![ruta] },
            None => desconocida("leer un archivo que no dice"),
        },
        // Un patrón absoluto o con `..` busca en otra parte: que se vea.
        "glob" => {
            let desde = ruta("path").unwrap_or_else(|| carpeta.into());
            let fuera = texto("pattern").filter(|p| p.contains("..") || Path::new(p).is_absolute());
            Accion::Leer { rutas: vec![fuera.map_or(desde.clone(), |p| desde.join(p))] }
        }
        "grep" | "list" => Accion::Leer { rutas: vec![ruta("path").unwrap_or_else(|| carpeta.into())] },
        "edit" | "write" | "multiedit" => match ruta("filePath") {
            Some(ruta) => Accion::Escribir { rutas: vec![ruta] },
            None => desconocida("cambiar un archivo que no dice"),
        },
        "apply_patch" | "patch" => de_parche(texto("patchText").unwrap_or_default(), carpeta),
        "webfetch" => match texto("url") {
            Some(url) => Accion::Red { destino: url.into() },
            None => desconocida("abrir una página que no dice"),
        },
        "websearch" | "codesearch" => Accion::Red { destino: texto("query").unwrap_or("búsqueda web").into() },
        "todowrite" | "todoread" | "skill" | "task" | "question" | "invalid" | "plan_enter" | "plan_exit" => {
            return None;
        }
        otra => match otra.strip_prefix(propio).and_then(|r| r.strip_prefix('_')) {
            Some(suya) => Accion::Herramienta { nombre: format!("{propio}/{suya}") },
            None => desconocida(otra),
        },
    })
}

fn describir(llamada: &Value, pedido: &Pedido) -> String {
    let herramienta = llamada[HERRAMIENTA].as_str().unwrap_or("acción");
    let entrada = &llamada["rawInput"];
    let claves = ["command", "filePath", "url", "query", "pattern", "path", "name", "description"];
    let nombre = match traducir(llamada, pedido) {
        Accion::Herramienta { nombre } => nombre,
        _ => herramienta.to_string(),
    };
    match textos(entrada, &claves).first() {
        Some(dato) => {
            let dato = dato.strip_prefix(ANTES).unwrap_or(dato);
            format!("{nombre}: {}", dato.lines().next().unwrap_or_default().chars().take(400).collect::<String>())
        }
        None => nombre,
    }
}

#[cfg(test)]
mod pruebas {
    use super::super::de_mentira::{self, MODELO, consultado, proyecto, turno};
    use super::*;
    use crate::encerrada::pruebas::Nada;
    use contratos::motores::EventoMotor as E;

    fn motor() -> MotorOpenCode {
        MotorOpenCode::nuevo(Arc::new(Nada))
    }

    #[test]
    #[ignore = "usa la CLI instalada con un modelo de mentira en el puerto de Ollama; no gasta"]
    fn la_cli_de_verdad_con_un_modelo_local() {
        let _turno = de_mentira::TURNO.lock().unwrap_or_else(PoisonError::into_inner);
        de_mentira::encender();
        let motor = motor();
        println!("{}", motor.version().unwrap());
        let modelos = motor.modelos().unwrap();
        assert_eq!(modelos[0].id, format!("ollama/{MODELO}"));
        assert!(modelos[0].local && modelos[0].nombre.ends_with("Ollama"), "{:?}", modelos[0]);
        assert!(modelos.iter().skip(1).all(|m| !m.local), "lo de la nube no es de aquí");

        let proyecto = proyecto();
        let carpeta = nucleo::ruta_real(proyecto.path()).unwrap();
        let pedido = |modo, mensaje: &str| de_mentira::pedido(proyecto.path(), modo, mensaje);

        // Sin elegir modelo usa el de este equipo, y no llama a otro para nada.
        de_mentira::recibido();
        let (eventos, pedidas) = turno(&motor, pedido(Modo::Auto, "saluda"), |_| false);
        assert_eq!(eventos.last(), Some(&E::Fin), "{eventos:?}");
        assert!(de_mentira::texto(&eventos).contains("Hola de mentira") && pedidas.is_empty());
        assert_eq!(de_mentira::recibido().len(), 1);
        let Some(E::Sesion(sesion)) = eventos.first().cloned() else { panic!("{eventos:?}") };
        let gastado = |eventos: &[E]| -> Vec<Consumo> {
            eventos.iter().filter_map(|e| if let E::Consumo(c) = e { Some(c.clone()) } else { None }).collect()
        };
        let uno = Consumo {
            modelo: Some(format!("ollama/{MODELO}")),
            entrada_nueva: Some(800),
            cache_leida: Some(200),
            cache_escrita: Some(0),
            salida: Some(50),
            razonamiento: Some(10),
        };
        let sin_escrita = |c: &Consumo| Consumo { cache_escrita: None, ..c.clone() };
        assert_eq!(gastado(&eventos).iter().map(sin_escrita).collect::<Vec<_>>(), [sin_escrita(&uno)]);

        // Un comando que no lleva programa también se consulta, y con el nombre que tiene.
        let vacia = "usa bash {\"command\":\"> a.txt\",\"description\":\"x\"}";
        let espera = Accion::Ejecutar { comando: "> a.txt".into(), carpeta: Some(carpeta.clone()) };
        consultado(&carpeta);
        let (eventos, pedidas) = turno(&motor, pedido(Modo::Preguntar, vacia), |_| false);
        assert_eq!(pedidas, std::slice::from_ref(&espera), "{eventos:?}");
        assert_eq!(motor.del_filtro(&consultado(&carpeta)[0]), Some(espera.clone()));
        assert_eq!(std::fs::read_to_string(carpeta.join("a.txt")).unwrap(), "hola\n");
        assert_eq!(eventos.last(), Some(&E::Fin));
        assert!(
            eventos.iter().any(|e| matches!(e, E::AccionInicia { que, .. } if que == "bash: > a.txt")),
            "{eventos:?}"
        );
        assert!(eventos.iter().any(|e| matches!(e, E::AccionTermina { bien: false, .. })));
        // Dos respuestas en el turno: se cuentan las dos.
        assert_eq!(gastado(&eventos)[0].entrada_nueva, Some(1_600));

        // Leer una clave se consulta aunque sea del proyecto.
        let clave = "usa read {\"filePath\":\".env\"}";
        let (_, pedidas) = turno(&motor, pedido(Modo::Auto, clave), |_| false);
        assert_eq!(pedidas, [Accion::Leer { rutas: vec![carpeta.join(".env")] }]);

        // Lo que se permite, se hace; y sigue la misma conversación.
        let escribe = "usa write {\"filePath\":\"b.txt\",\"content\":\"b\"}";
        let siguiente = Pedido { sesion_previa: Some(sesion.clone()), ..pedido(Modo::Auto, escribe) };
        de_mentira::recibido();
        let (eventos, pedidas) = turno(&motor, siguiente, |_| true);
        assert_eq!(pedidas, [Accion::Escribir { rutas: vec![carpeta.join("b.txt")] }], "{eventos:?}");
        assert_eq!(std::fs::read_to_string(carpeta.join("b.txt")).unwrap(), "b");
        assert_eq!(eventos.first(), Some(&E::Sesion(sesion)));
        assert!(de_mentira::recibido()[0].to_string().contains("saluda"));

        // En Plan no se escribe ni pidiéndolo.
        let (eventos, pedidas) =
            turno(&motor, pedido(Modo::Plan, "usa write {\"filePath\":\"c.txt\",\"content\":\"c\"}"), |_| true);
        assert!(pedidas.is_empty() && !carpeta.join("c.txt").exists(), "{eventos:?}");

        // Sin freno no pregunta, pero el filtro manda. Tampoco se salva un subagente.
        let libre = |mensaje: &str, pasa| {
            let mut pedido = pedido(Modo::SinFreno, mensaje);
            pedido.filtro = Some(de_mentira::filtro(proyecto.path(), pasa));
            pedido
        };
        consultado(&carpeta);
        let (eventos, pedidas) = turno(&motor, libre(vacia, false), |_| true);
        assert!(pedidas.is_empty() && consultado(&carpeta).len() == 1);
        assert_eq!(std::fs::read_to_string(carpeta.join("a.txt")).unwrap(), "hola\n");
        assert!(
            eventos
                .iter()
                .any(|e| matches!(e, E::AccionTermina { bien: false, salida, .. } if salida.contains("No pasa"))),
            "{eventos:?}"
        );
        let subagente = json!({"description": "x", "subagent_type": "general", "prompt": vacia});
        let (eventos, _) = turno(&motor, libre(&format!("usa task {subagente}"), true), |_| true);
        let dichos: Vec<Option<Accion>> = consultado(&carpeta).iter().map(|d| motor.del_filtro(d)).collect();
        assert_eq!(dichos, [None, Some(espera)], "{eventos:?}");
        std::fs::write(carpeta.join("a.txt"), "hola\n").unwrap();
        let (eventos, _) = turno(&motor, libre(vacia, true), |_| true);
        assert_eq!(std::fs::read_to_string(carpeta.join("a.txt")).unwrap(), "", "{eventos:?}");

        // Sin cuota lo dice en vez de reintentar para siempre.
        let (eventos, _) = turno(&motor, pedido(Modo::Auto, "sin cuota"), |_| true);
        assert!(matches!(eventos.last(), Some(E::Limite { .. })), "{eventos:?}");
    }

    #[test]
    #[ignore = "usa la CLI instalada; no envía mensajes"]
    fn sin_su_plugin_no_trabaja() {
        let _turno = de_mentira::TURNO.lock().unwrap_or_else(PoisonError::into_inner);
        de_mentira::encender();
        let proyecto = proyecto();
        let pedido = de_mentira::pedido(proyecto.path(), Modo::Plan, "hola");
        let servidores = locales::buscar();
        let modelo = format!("ollama/{MODELO}");
        let config =
            configuracion(&modelo, Path::new("/no/esta.js"), Path::new("/no"), &servidores, &DeLaPersona::default());
        let mut que = por_abrir(Ia::OpenCode, &programa(), &pedido);
        que.entorno = entorno(&config.to_string());
        let traductor = Traductor::nuevo(&DIALECTO, pedido);
        let mut sesion = encerrada::abrir(&Nada, que, &[], traductor, |_, t| t).unwrap();
        let evento = sesion.siguiente(Duration::from_secs(60)).unwrap();
        assert!(matches!(&evento, Some(E::Error(d)) if d.contains("filtro de Malacate")), "{evento:?}");
    }
}
