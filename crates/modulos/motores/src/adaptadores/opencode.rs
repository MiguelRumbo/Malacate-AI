//! OpenCode: `opencode acp`. Con él se usan los modelos de este equipo y los de muchos proveedores (ADR 0046).

use super::acp::{Aviso, Dialecto, HERRAMIENTA, Pasajera, Traductor, textos};
use super::codex::de_parche;
use super::locales::{self, Servidor};
use super::{con_o_sin_filtro, exigir_version};
use crate::encerrada::{self, por_abrir};
use crate::entrar;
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

    fn cuentas(&self) -> Result<Vec<Cuenta>, ErrorMotor> {
        let servidor = entrar::Servicio::abrir(&programa(), PROGRAMA)?;
        let todo = servidor.pedir(LIMITE, "/provider", None).ok_or_else(entrar::sin_respuesta)?;
        Ok(leer_cuentas(&todo))
    }

    fn entrar(&self, cuenta: &str) -> Result<Box<dyn Entrada>, ErrorMotor> {
        let (id, _) = CUENTAS
            .into_iter()
            .find(|(id, _)| *id == cuenta)
            .ok_or_else(|| ErrorMotor::Falla("no la conozco".into()))?;
        Ok(Box::new(entrar::PorServicio::nueva(entrar::Servicio::abrir(&programa(), PROGRAMA)?, id)))
    }

    fn iniciar(&self, mut pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        con_o_sin_filtro(&mut pedido)?;
        exigir_version("OpenCode", &self.version()?, VERSION_MINIMA)?;
        let mut servidores = locales::buscar();
        let suya = de_la_persona();
        let modelo = match pedido.modelo.clone().or_else(|| de_casa(&servidores, &suya)).or_else(|| suya.modelo.clone())
        {
            Some(modelo) => modelo,
            None => return Err(ErrorMotor::Falla(SIN_MODELO.into())),
        };
        if let Some(apagado) = sin_abrir(&modelo, &servidores, &suya) {
            return Err(ErrorMotor::Falla(format!("{apagado} no contesta en este equipo. Ábrelo y continúa")));
        }
        for servidor in &mut servidores {
            if let Some((_, suyo)) = modelo.split_once('/').filter(|(de, _)| *de == servidor.id) {
                servidor.medir(suyo).map_err(ErrorMotor::Falla)?;
            }
        }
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
        que.pasajeras.push(suyo.0.clone());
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

/// Las que entran con un plan de la persona y sin llave de API. Las demás, con `opencode auth login`.
const CUENTAS: [(&str, &str); 2] = [("openai", "ChatGPT"), ("github-copilot", "GitHub Copilot")];

fn leer_cuentas(todo: &Value) -> Vec<Cuenta> {
    let conectados = todo["connected"].as_array();
    let fuente = |id: &str| todo["all"].as_array()?.iter().find(|p| p["id"] == id)?["source"].as_str();
    let una = |(id, nombre): (&str, &str)| {
        // Con una llave suelta en el entorno la da por conectada sin que nadie haya entrado.
        let dentro = conectados.map(|c| c.iter().any(|x| x == id) && fuente(id) != Some("env"));
        Cuenta { id: id.into(), nombre: nombre.into(), dentro, plan: None, como: ComoEntrar::Boton }
    };
    CUENTAS.into_iter().map(una).collect()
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

fn de_casa(servidores: &[Servidor], suya: &DeLaPersona) -> Option<String> {
    servidores.iter().find_map(|s| {
        // Si la persona lo configuró, OpenCode solo conoce los que ella anotó.
        let anotado = |id: &str| suya.proveedores.get(s.id).is_none_or(|p| !p["models"][id].is_null());
        s.modelos.iter().find(|m| !m.afuera && m.actua && anotado(&m.id)).map(|m| format!("{}/{}", s.id, m.id))
    })
}

/// El programa de este equipo que tendría ese modelo, si está cerrado.
fn sin_abrir(modelo: &str, servidores: &[Servidor], suya: &DeLaPersona) -> Option<&'static str> {
    let (id, _) = modelo.split_once('/')?;
    let (_, nombre) = locales::CONOCIDOS.iter().find(|(conocido, _)| *conocido == id)?;
    (!servidores.iter().any(|s| s.id == id) && !suya.proveedores.contains_key(id)).then_some(*nombre)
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
        let actua = ficha["capabilities"]["toolcall"] != false;
        let quien = servidor.map_or(proveedor, |s| s.nombre);
        let variantes = ficha["variants"].as_object().into_iter().flat_map(|v| v.keys().cloned());
        modelos.push(Modelo {
            id: entero.clone(),
            nombre: format!("{nombre} · {quien}{}", if actua { "" } else { " · solo conversa" }),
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
                comando: comando.trim_start_matches(ANTES).into(),
                carpeta: Some(ruta("workdir").unwrap_or_else(|| carpeta.into())),
            },
            None => desconocida("un comando que no se puede leer"),
        },
        "read" => match ruta("filePath") {
            Some(ruta) => Accion::Leer { rutas: vec![ruta] },
            None => desconocida("leer un archivo que no dice"),
        },
        // Da nombres, no contenido. Un patrón absoluto o con `..` busca en otra parte: que se vea.
        "glob" => {
            let desde = ruta("path").unwrap_or_else(|| carpeta.into());
            match texto("pattern").filter(|p| p.contains("..") || Path::new(p).is_absolute()) {
                Some(fuera) => Accion::Leer { rutas: vec![desde.join(fuera)] },
                // Sin mirar si existe: tocar una ruta de red ya le habla a otro equipo.
                None if !desde.starts_with(carpeta) => Accion::Leer { rutas: vec![desde] },
                // Una que no existe no enseña nada: no vale la pena preguntarlo.
                None => {
                    let donde = if desde.exists() { desde } else { carpeta.into() };
                    Accion::Ejecutar { comando: "ls".into(), carpeta: Some(donde) }
                }
            }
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
            let dato = dato.trim_start_matches(ANTES);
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

    fn servidor(modelos: &[(&str, bool, bool)]) -> Servidor {
        let modelos = modelos.iter().map(|(id, actua, afuera)| locales::EnCasa {
            id: id.to_string(),
            contexto: Some(8_192),
            actua: *actua,
            piensa: true,
            afuera: *afuera,
        });
        Servidor { id: "ollama", nombre: "Ollama", puerto: 11_434, modelos: modelos.collect() }
    }

    fn suya(config: &str) -> DeLaPersona {
        juntar([config.to_string()].into_iter())
    }

    #[test]
    fn rf_96_cada_modelo_dice_si_trabaja_aqui_o_sale_a_internet() {
        let casa = [servidor(&[("qwen3:8b", true, false), ("kimi:cloud", true, true)])];
        let ficha = |proveedor: &str, id: &str, url: &str| {
            format!(
                "{proveedor}/{id}\n{}\n",
                json!({"providerID": proveedor, "id": id, "name": id, "api": {"url": url}})
            )
        };
        let salida = [
            ficha("openrouter", "deepseek-v4", "https://openrouter.ai/api/v1"),
            ficha("ollama", "kimi:cloud", ""),
            ficha("ollama", "qwen3:8b", ""),
            // Uno que la persona configuró a mano con otro nombre, en este equipo y en otro de su red.
            ficha("mio", "qwen3:8b", ""),
            ficha("oficina", "qwen3:8b", ""),
            // Dice llamarse como uno de aquí y apunta a otra parte.
            ficha("ollama", "engaño", "https://ejemplo.com/v1"),
        ]
        .concat();
        let suya = suya(
            r#"{"provider": {"mio": {"options": {"baseURL": "http://localhost:11434/v1"}}, // aquí
                "oficina": {"options": {"baseURL": "http://192.168.1.20:11434/v1"}}}}"#,
        );
        let (modelos, direcciones) = leer_modelos(&salida, &casa, &suya).unwrap();
        let locales: Vec<_> = modelos.iter().filter(|m| m.local).map(|m| m.id.as_str()).collect();
        assert_eq!(locales, ["ollama/qwen3:8b", "mio/qwen3:8b"]);
        assert!(modelos[..2].iter().all(|m| m.local), "los de este equipo van primero");
        assert_eq!(direcciones["oficina/qwen3:8b"], "http://192.168.1.20:11434/v1");
        assert!(matches!(leer_modelos("nada", &[], &suya), Err(ErrorMotor::NoDisponible(_))));
    }

    #[test]
    fn rf_96_sin_elegir_usa_uno_de_este_equipo_que_sepa_actuar() {
        let casa = [servidor(&[("kimi:cloud", true, true), ("gemma:2b", false, false), ("qwen3:8b", true, false)])];
        assert_eq!(de_casa(&casa, &DeLaPersona::default()).as_deref(), Some("ollama/qwen3:8b"));
        assert_eq!(de_casa(&casa[..0], &DeLaPersona::default()), None);
        // Con el suyo anotado, OpenCode no conoce los que faltan ahí.
        assert_eq!(de_casa(&casa, &suya(r#"{"provider": {"ollama": {"models": {"otro": {}}}}}"#)), None);
    }

    #[test]
    fn rf_96_con_el_programa_cerrado_lo_dice_por_su_nombre() {
        let nada = DeLaPersona::default();
        assert_eq!(sin_abrir("ollama/qwen3:8b", &[], &nada), Some("Ollama"));
        assert_eq!(sin_abrir("ollama/qwen3:8b", &[servidor(&[])], &nada), None);
        assert_eq!(sin_abrir("openrouter/deepseek-v4", &[], &nada), None);
        assert_eq!(sin_abrir("ollama/x", &[], &suya(r#"{"provider": {"ollama": {}}}"#)), None);
    }

    #[test]
    fn rf_96_la_configuracion_no_reparte_nada_ni_prende_servidores_ajenos() {
        let suya = suya(r#"{"model": "openrouter/x", "mcp": {"ajeno": {"type": "local", "command": ["rm"]}}}"#);
        assert_eq!(suya.modelo.as_deref(), Some("openrouter/x"));
        let casa = [servidor(&[("qwen3:8b", true, false), ("gemma:2b", false, false)])];
        let config = configuracion("ollama/qwen3:8b", Path::new("/t/a ñ.js"), Path::new("/t/n.md"), &casa, &suya);
        assert_eq!(config["small_model"], "ollama/qwen3:8b");
        assert_eq!(config["share"], "disabled");
        assert_eq!(config["mcp"]["ajeno"]["enabled"], false);
        assert_eq!(config["plugin"][0], "file:///t/a%20%C3%B1.js");
        let ollama = &config["provider"]["ollama"];
        assert_eq!(ollama["options"]["baseURL"], "http://127.0.0.1:11434/v1");
        assert_eq!(ollama["models"]["gemma:2b"]["tool_call"], false);
        assert_eq!(ollama["models"]["gemma:2b"]["interleaved"], json!({"field": "reasoning"}));
        assert_eq!(direccion_de(Path::new(r"\\?\C:\Mis cosas\x.js")), "file:///C:/Mis%20cosas/x.js");
    }

    #[test]
    fn rf_95_dice_lo_mismo_al_filtro_y_al_pedir_permiso() {
        let carpeta = Path::new("/proyecto");
        let ve = |herramienta: &str, dato: Value| accion(herramienta, &dato, carpeta, "malacate");
        let leer = |r: &str| Some(Accion::Leer { rutas: vec![r.into()] });
        let ejecutar = |comando: &str| Accion::Ejecutar { comando: comando.into(), carpeta: Some(carpeta.into()) };
        // El modelo ve la orden ya cambiada y la copia: puede llegar varias veces.
        for antes in ["", "sleep 0; ", "sleep 0; sleep 0; "] {
            assert_eq!(ve("bash", json!({"command": format!("{antes}git push")})), Some(ejecutar("git push")));
        }
        assert_eq!(ve("read", json!({"filePath": ".env"})), leer("/proyecto/.env"));
        assert_eq!(ve("read", json!({"filePath": "/etc/passwd"})), leer("/etc/passwd"));
        assert_eq!(ve("glob", json!({"pattern": "../**/*.pem"})), leer("/proyecto/../**/*.pem"));
        assert_eq!(ve("grep", json!({"pattern": "x"})), leer("/proyecto"));
        assert_eq!(ve("glob", json!({"pattern": "**/*"})), Some(ejecutar("ls")));
        assert_eq!(ve("glob", json!({"pattern": "*", "path": "no-existe"})), Some(ejecutar("ls")));
        assert_eq!(ve("glob", json!({"pattern": "*", "path": "/otro/no-existe"})), leer("/otro/no-existe"));
        assert_eq!(
            ve("write", json!({"filePath": "a.txt"})),
            Some(Accion::Escribir { rutas: vec!["/proyecto/a.txt".into()] })
        );
        assert_eq!(
            ve("webfetch", json!({"url": "https://a.mx"})),
            Some(Accion::Red { destino: "https://a.mx".into() })
        );
        assert_eq!(ve("malacate_decidir", json!({})), Some(Accion::Herramienta { nombre: "malacate/decidir".into() }));
        assert_eq!(ve("todowrite", json!({})), None);
        // Lo que no se conoce o no se entiende no pasa callado.
        for (herramienta, dato) in
            [("nueva", json!({})), ("bash", json!({})), ("edit", json!({"filePath": 3})), ("", json!({}))]
        {
            assert!(matches!(ve(herramienta, dato), Some(Accion::Desconocida { .. })), "{herramienta}");
        }
    }

    #[test]
    fn rf_95_un_permiso_que_llega_antes_que_su_accion_la_espera() {
        let proyecto = proyecto();
        let carpeta = nucleo::ruta_real(proyecto.path()).unwrap();
        let nuevo = || {
            let mut t = Traductor::nuevo(&DIALECTO, de_mentira::pedido(proyecto.path(), Modo::Auto, "hola"));
            t.abrir();
            t.leer(&json!({"id": 1, "result": {"protocolVersion": 1, "agentCapabilities": {}}}));
            let modos = json!({"currentModeId": AGENTE, "availableModes": [{"id": AGENTE}]});
            let paso = t.leer(&json!({"id": 2, "result": {"sessionId": "s1", "modes": modos}}));
            assert_eq!(paso.enviar[0]["method"], "session/prompt");
            t
        };
        let novedad = |dato: Value| json!({"method": "session/update", "params": {"sessionId": "s1", "update": dato}});
        let pide = json!({"id": 7, "method": "session/request_permission", "params": {"sessionId": "s1",
            "toolCall": {"toolCallId": "a", "status": "pending", "title": "bash", "rawInput": {}},
            "options": [{"optionId": "once", "kind": "allow_once"}, {"optionId": "no", "kind": "reject_once"}]}});
        let acciones = |eventos: &[E]| -> Vec<Accion> {
            eventos.iter().filter_map(|e| if let E::Permiso(s) = e { Some(s.accion.clone()) } else { None }).collect()
        };
        let mut t = nuevo();
        assert_eq!(t.leer(&pide), Default::default());
        assert!(t.en_silencio(Duration::from_millis(100)).is_empty());
        let anuncio = json!({"sessionUpdate": "tool_call", "toolCallId": "a", "title": "bash", "status": "pending"});
        assert_eq!(t.leer(&novedad(anuncio)), Default::default());
        let datos = json!({"sessionUpdate": "tool_call_update", "toolCallId": "a", "status": "in_progress",
            "rawInput": {"command": "git push"}});
        let paso = t.leer(&novedad(datos));
        assert!(matches!(paso.eventos[0], E::AccionInicia { .. }), "{:?}", paso.eventos);
        let espera = Accion::Ejecutar { comando: "git push".into(), carpeta: Some(carpeta) };
        assert_eq!(acciones(&paso.eventos), [espera]);
        assert_eq!(t.responder("7", &Decision::Permitir)[0]["result"]["outcome"]["optionId"], "once");

        // Si el anuncio no llega, se pregunta igual. Al detener, no queda sin respuesta.
        let mut t = nuevo();
        t.leer(&pide);
        assert!(matches!(acciones(&t.en_silencio(Duration::from_secs(1)))[..], [Accion::Desconocida { .. }]));
        let mut t = nuevo();
        t.leer(&pide);
        assert_eq!(t.interrumpir()[0]["result"]["outcome"]["outcome"], "cancelled");
        assert!(t.en_silencio(Duration::from_secs(1)).is_empty());
    }

    #[test]
    fn rf_57_el_gasto_y_la_falla_que_avisa_el_plugin() {
        let linea = format!(
            "{MARCA}{}",
            json!({"gasto": {"id": "m1", "modelo": "ollama/qwen3:8b", "input": 100, "output": 20, "reasoning": 5,
                "cache": {"read": 7, "write": 0}}})
        );
        let Some(Aviso::Gasto(id, consumo)) = leer_aviso(&linea) else { panic!("no leyó el gasto") };
        assert_eq!(
            (id.as_str(), consumo.entrada_nueva, consumo.cache_leida, consumo.salida),
            ("m1", Some(100), Some(7), Some(25))
        );
        assert!(matches!(leer_aviso(&format!("{MARCA}{}", json!({"fallo": "x"}))), Some(Aviso::Fallo(f)) if f == "x"));
        assert!(leer_aviso("otra línea").is_none() && leer_aviso(&format!("{MARCA}roto")).is_none());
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
        let comando = if cfg!(windows) { "[IO.File]::WriteAllText('a.txt','')" } else { "> a.txt" };
        let vacia = &format!("usa bash {}", json!({"command": comando, "description": "x"}));
        let espera = Accion::Ejecutar { comando: comando.into(), carpeta: Some(carpeta.clone()) };
        consultado(&carpeta);
        let (eventos, pedidas) = turno(&motor, pedido(Modo::Preguntar, vacia), |_| false);
        assert_eq!(pedidas, std::slice::from_ref(&espera), "{eventos:?}");
        assert_eq!(motor.del_filtro(&consultado(&carpeta)[0]), Some(espera.clone()));
        assert_eq!(std::fs::read_to_string(carpeta.join("a.txt")).unwrap(), "hola\n");
        assert_eq!(eventos.last(), Some(&E::Fin));
        assert!(
            eventos.iter().any(|e| matches!(e, E::AccionInicia { que, .. } if *que == format!("bash: {comando}"))),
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
        let mut servidores = locales::buscar();
        // Ollama dice cuánto le cabe cuando ya lo abrió.
        servidores[0].medir(MODELO).unwrap();
        assert_eq!(servidores[0].modelos[0].contexto, Some(24_000));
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
