//! Lo que cada IA necesita ver de sí misma para funcionar: su sesión y sus gustos. Nada de los otros proyectos.

#[cfg(target_os = "linux")]
use crate::linux::{Propio, fijos};
use contratos::aislamiento::PorAbrir;
use contratos::motores::Ia;
use nucleo::escribir_privado;
use serde_json::Value;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "linux")]
pub struct Propias {
    pub propios: Vec<Propio>,
    /// Cómo se busca su sesión en el llavero.
    pub clave: Vec<(&'static str, String)>,
}

#[cfg(target_os = "linux")]
impl Propias {
    pub fn ninguna() -> Self {
        Self { propios: Vec::new(), clave: Vec::new() }
    }
}

/// Con qué nombre guarda en Git. De su configuración no entra nada más: puede llevar llaves o lanzar programas.
pub fn identidad(casa: &Path) -> Option<String> {
    let dice = |clave: &str| {
        let mut git = Command::new("git");
        let salida = nucleo::sin_consola(&mut git)
            .args(["config", "--global", "--get", clave])
            .current_dir(casa)
            .output()
            .ok()?;
        let dicho = String::from_utf8(salida.stdout).ok()?.trim().replace(['\\', '"', '\n'], "");
        (!dicho.is_empty()).then_some(dicho)
    };
    Some(format!("[user]\n\tname = \"{}\"\n\temail = \"{}\"\n", dice("user.name")?, dice("user.email")?))
}

/// Con qué inicia sesión quien usa variables en vez de su programa.
fn variables(ia: Ia) -> &'static [&'static str] {
    match ia {
        Ia::Claude => &[
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_AUTH_TOKEN",
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_CUSTOM_HEADERS",
            "ANTHROPIC_MODEL",
            "CLAUDE_CODE_OAUTH_TOKEN",
        ],
        Ia::Codex => &["OPENAI_API_KEY", "CODEX_API_KEY", "CODEX_ACCESS_TOKEN", "OPENAI_BASE_URL"],
        Ia::Copilot => &[
            "COPILOT_GITHUB_TOKEN",
            "COPILOT_MODEL",
            "COPILOT_OFFLINE",
            "COPILOT_PROVIDER_BASE_URL",
            "COPILOT_PROVIDER_TYPE",
            "COPILOT_PROVIDER_API_KEY",
            "COPILOT_PROVIDER_BEARER_TOKEN",
            "COPILOT_PROVIDER_WIRE_API",
            "COPILOT_PROVIDER_MODEL_ID",
            "COPILOT_PROVIDER_WIRE_MODEL",
        ],
        // La de OpenCode depende del proveedor que se elija: la pone quien lo abre.
        Ia::OpenCode | Ia::Antigravity => &[],
    }
}

pub fn entorno(ia: Ia) -> Vec<(OsString, OsString)> {
    variables(ia).iter().filter_map(|n| Some((OsString::from(n), env::var_os(n)?))).collect()
}

/// A dónde tiene que poder llegar para contestar.
pub fn sitios(ia: Ia) -> &'static [&'static str] {
    match ia {
        Ia::Claude => &[".anthropic.com", ".claude.com", "claude.ai"],
        Ia::Codex => &["chatgpt.com", ".chatgpt.com", ".openai.com"],
        Ia::Antigravity => &[".googleapis.com", "accounts.google.com", ".antigravity.google"],
        Ia::Copilot => &[".githubcopilot.com", "api.github.com"],
        // Los de cada modelo vienen en `PorAbrir::servicios`.
        Ia::OpenCode => &[],
    }
}

/// Si la persona apuntó su IA a otro servidor, ese también es suyo.
pub fn servidor_propio(ia: Ia) -> Option<(String, u16)> {
    let dicho = match ia {
        Ia::Claude => env::var("ANTHROPIC_BASE_URL"),
        Ia::Codex => env::var("OPENAI_BASE_URL"),
        Ia::Copilot => env::var("COPILOT_PROVIDER_BASE_URL"),
        Ia::OpenCode | Ia::Antigravity => return None,
    };
    let dicho = dicho.ok()?;
    let (seguro, resto) = dicho.split_once("://")?;
    let sitio = resto.split(['/', '?']).next()?;
    let (nombre, puerto) = sitio.rsplit_once(':').map_or((sitio, None), |(n, p)| (n, p.parse().ok()));
    Some((nombre.to_string(), puerto.unwrap_or(if seguro == "https" { 443 } else { 80 })))
}

#[cfg(target_os = "linux")]
pub fn de(
    ia: Ia,
    casa: &Path,
    casa_propia: &Path,
    guarda: &Path,
    de_agy: &Path,
    carpeta: &Path,
    que: &PorAbrir,
) -> io::Result<Propias> {
    let sesion_previa = que.sesion_previa.as_deref();
    match ia {
        Ia::Claude => claude(casa, casa_propia, guarda, carpeta),
        Ia::Codex => codex(casa, casa_propia, guarda, sesion_previa),
        Ia::Antigravity => antigravity(casa, guarda, de_agy),
        Ia::OpenCode => {
            opencode(casa, casa_propia, &que.entorno)?;
            Ok(Propias::ninguna())
        }
        Ia::Copilot => copilot(casa, casa_propia, guarda, sesion_previa),
    }
}

fn de_su_lugar(variable: &str, casa: &Path, comun: &str) -> PathBuf {
    // Una prueba con su casa de mentira nunca llega a lo de quien la corre.
    env::var_os(variable).filter(|v| !cfg!(test) && !v.is_empty()).map_or_else(|| casa.join(comun), PathBuf::from)
}

/// Certificados que algunas empresas agregan: son públicos.
pub const CERTIFICADOS: &[&str] = &[
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "NODE_EXTRA_CA_CERTS",
    "REQUESTS_CA_BUNDLE",
    "CURL_CA_BUNDLE",
    "GIT_SSL_CAINFO",
    "PIP_CERT",
    "CARGO_HTTP_CAINFO",
];

#[cfg(target_os = "linux")]
/// El nombre que Claude le da a la carpeta de conversaciones de un proyecto. `None`: muy largo, lo arma de otra forma.
fn carpeta_de_claude(carpeta: &Path) -> Option<String> {
    let nombre: String = carpeta.to_str()?.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    (nombre.len() <= 200).then_some(nombre)
}

#[cfg(target_os = "linux")]
fn claude(casa: &Path, casa_propia: &Path, guarda: &Path, carpeta: &Path) -> io::Result<Propias> {
    // Su configuración: le da permisos y lanza programas también fuera de Malacate.
    const FIJAS: &[&str] = &[
        "settings.json",
        "settings.local.json",
        "keybindings.json",
        "CLAUDE.md",
        "commands",
        "agents",
        "skills",
        "hooks",
        "rules",
        "output-styles",
        "plugins",
    ];
    let real = de_su_lugar("CLAUDE_CONFIG_DIR", casa, ".claude");
    let general =
        env::var_os("CLAUDE_CONFIG_DIR").map_or_else(|| casa.join(".claude.json"), |_| real.join(".claude.json"));
    let dentro = casa.join(".claude");
    fs::create_dir_all(casa_propia.join(".claude"))?;
    let datos = fs::read(&general).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or(serde_json::json!({}));
    escribir_privado(&casa_propia.join(".claude.json"), sin_lo_ajeno(datos, carpeta).to_string().as_bytes())?;
    let mut propios = fijos(&real, &dentro, guarda, FIJAS)?;
    // Los plugins de una carpeta de este equipo se leen donde están.
    for catalogo in nucleo::catalogos_de_claude(&real).into_iter().filter(|c| !casa.starts_with(c)) {
        propios.push(Propio::Lee { real: catalogo.clone(), dentro: catalogo });
    }
    let sesion = real.join(".credentials.json");
    if sesion.is_file() {
        propios.push(Propio::Escribe { real: sesion, dentro: dentro.join(".credentials.json") });
    }
    if let Some(nombre) = carpeta_de_claude(carpeta) {
        let suya = real.join("projects").join(&nombre);
        fs::create_dir_all(&suya)?;
        propios.push(Propio::Escribe { real: suya, dentro: dentro.join("projects").join(nombre) });
    }
    Ok(Propias { propios, clave: Vec::new() })
}

/// Ese archivo junta todos los proyectos y los servidores con sus claves. Entra solo lo de este.
fn sin_lo_ajeno(mut datos: Value, carpeta: &Path) -> Value {
    if let Some(todo) = datos.as_object_mut() {
        for ajeno in ["mcpServers", "githubRepoPaths", "claudeAiMcpEverConnected"] {
            todo.remove(ajeno);
        }
        let suyo = carpeta.to_str().and_then(|c| todo.get("projects")?.get(c)).cloned();
        let mut proyectos = serde_json::Map::new();
        if let (Some(mut suyo), Some(nombre)) = (suyo, carpeta.to_str()) {
            if let Some(suyo) = suyo.as_object_mut() {
                suyo.retain(|clave, _| clave.starts_with("has"));
            }
            proyectos.insert(nombre.into(), suyo);
        }
        todo.insert("projects".into(), proyectos.into());
    }
    datos
}

#[cfg(target_os = "linux")]
fn codex(casa: &Path, casa_propia: &Path, guarda: &Path, sesion_previa: Option<&str>) -> io::Result<Propias> {
    let real = de_su_lugar("CODEX_HOME", casa, ".codex");
    let dentro = casa.join(".codex");
    let suya = casa_propia.join(".codex");
    fs::create_dir_all(suya.join("sessions"))?;
    let mut propios = fijos(&real, &dentro, guarda, &["AGENTS.md", "AGENTS.override.md", "prompts", "skills"])?;
    // Sus reglas personales se cumplen sin consultar, y los ganchos lanzan programas: aquí no hay.
    propios.extend(fijos(Path::new("/dev/null/no"), &dentro, guarda, &["rules", "hooks.json"])?);
    // Para leer sus skills. Codex solo los abre con Acceso completo, y lo que corran queda adentro (ADR 0065).
    propios.extend(fijos(&real, &dentro, guarda, &["plugins"])?);
    let agentes = guarda.join("agentes");
    quitar(&agentes);
    agentes_de_codex(&real.join("agents"), &agentes)?;
    propios.push(Propio::Lee { real: agentes, dentro: dentro.join("agents") });
    let config = guarda.join("config.toml");
    fs::write(&config, sin_servidores(&fs::read_to_string(real.join("config.toml")).unwrap_or_default()))?;
    propios.push(Propio::Lee { real: config, dentro: dentro.join("config.toml") });
    let sesion = real.join("auth.json");
    if sesion.is_file() {
        propios.push(Propio::Escribe { real: sesion, dentro: dentro.join("auth.json") });
    }
    if let Some(previa) =
        sesion_previa.filter(|s| s.len() >= 8 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
    {
        traer_conversacion(&real.join("sessions"), &suya.join("sessions"), previa)?;
    }
    Ok(Propias { propios, clave: Vec::new() })
}

/// Un agente puede traer sus propios servidores, con sus claves.
#[cfg(any(windows, target_os = "linux"))]
fn agentes_de_codex(de: &Path, a: &Path) -> io::Result<()> {
    fs::create_dir_all(a)?;
    for ruta in fs::read_dir(de).into_iter().flatten().flatten().map(|e| e.path()).take(ARCHIVOS) {
        let suyo = ruta.symlink_metadata().is_ok_and(|m| m.is_file()) && ruta.extension().is_some_and(|e| e == "toml");
        if let (true, Some(nombre)) = (suyo, ruta.file_name()) {
            fs::write(a.join(nombre), sin_servidores(&fs::read_to_string(&ruta)?))?;
        }
    }
    Ok(())
}

/// Una conversación que empezó antes del encierro está con las demás: se copia solo esa.
fn traer_conversacion(de: &Path, a: &Path, id: &str) -> io::Result<()> {
    let mut pendientes = vec![de.to_path_buf()];
    while let Some(actual) = pendientes.pop() {
        for entrada in fs::read_dir(&actual).into_iter().flatten().flatten() {
            let ruta = entrada.path();
            if entrada.file_type().is_ok_and(|t| t.is_dir()) {
                pendientes.push(ruta);
            } else if ruta.strip_prefix(de).is_ok_and(|r| r.to_string_lossy().contains(id)) {
                let destino = a.join(ruta.strip_prefix(de).map_err(io::Error::other)?);
                let edad = |r: &Path| r.metadata().and_then(|m| m.modified()).ok();
                if edad(&destino) < edad(&ruta) {
                    fs::create_dir_all(destino.parent().unwrap_or(a))?;
                    fs::copy(&ruta, &destino)?;
                }
            }
        }
    }
    Ok(())
}

/// Sin los servidores MCP de la persona, que pueden llevar claves. El resto queda igual.
fn sin_servidores(texto: &str) -> String {
    let mut fuera = false;
    let mut limpio = String::new();
    for linea in texto.split_inclusive('\n') {
        let dice = linea.trim_start();
        if dice.starts_with('[') {
            let nombre = dice.trim_start_matches('[').trim_start().trim_start_matches(['"', '\'']);
            fuera = nombre.starts_with("mcp_servers") || nombre.starts_with("shell_environment_policy");
        }
        if !fuera && !dice.starts_with("mcp_servers") {
            limpio.push_str(linea);
        }
    }
    limpio
}

#[cfg(target_os = "linux")]
fn antigravity(casa: &Path, guarda: &Path, de_agy: &Path) -> io::Result<Propias> {
    /// Donde guarda sus conversaciones.
    const PROPIA: &str = ".gemini/antigravity-cli";
    /// Su configuración: le da permisos y lanza programas también fuera de Malacate.
    const FIJAS: &[&str] = &[
        ".gemini/settings.json",
        ".gemini/config",
        ".gemini/antigravity-cli/settings.json",
        ".gemini/antigravity-cli/bin",
        ".gemini/antigravity-cli/builtin",
        ".gemini/antigravity-cli/updater",
    ];
    let datos = de_agy.join("datos");
    fs::create_dir_all(&datos)?;
    let mut propios = vec![Propio::Escribe { real: datos, dentro: casa.join(PROPIA) }];
    propios.extend(fijos(casa, casa, guarda, FIJAS)?);
    let clave = vec![("service", "gemini".into()), ("username", "antigravity".into())];
    Ok(Propias { propios, clave })
}

/// Deja en la carpeta de la IA lo suyo de la persona, sin lo que lanza programas ni lo de otros proveedores.
fn opencode(casa: &Path, casa_propia: &Path, entorno: &[(OsString, OsString)]) -> io::Result<()> {
    const GUSTOS: &[&str] = &["AGENTS.md", "agent", "agents", "command", "commands", "skill", "skills"];
    /// OpenCode baja 64 MB para los plugins en cada carpeta nueva, y los de Malacate no los usan. Si parece que ya
    /// están, sigue.
    const YA_BAJADO: &str = r#"{"dependencies":{"@opencode-ai/plugin":"*"}}"#;
    let proveedor = proveedor_de(entorno);
    let real = de_su_lugar("XDG_CONFIG_HOME", casa, ".config").join("opencode");
    let propia = casa_propia.join(".config/opencode");
    // Lo que dejó el turno anterior no manda en este.
    quitar(&propia);
    nucleo::crear_carpeta(&propia.join("node_modules"))?;
    fs::write(propia.join("package.json"), YA_BAJADO)?;
    fs::write(propia.join("package-lock.json"), format!(r#"{{"packages":{{"":{YA_BAJADO}}}}}"#))?;
    let _ = fs::remove_dir_all(casa_propia.join(".opencode"));
    let mut quedan = ARCHIVOS;
    for nombre in GUSTOS {
        copiar(&real.join(nombre), &propia.join(nombre), &mut quedan)?;
    }
    for nombre in ["config.json", "opencode.json", "opencode.jsonc"] {
        let Ok(texto) = fs::read_to_string(real.join(nombre)) else { continue };
        let Ok(datos) = serde_json::from_str(&nucleo::sin_comentarios(&texto)) else { continue };
        // Sin comentarios también es `.jsonc`.
        escribir_privado(&propia.join(nombre), de_un_proveedor(datos, &proveedor).to_string().as_bytes())?;
    }
    let (real, propia) = sesiones_de_opencode(casa, casa_propia);
    let suya = fs::read(real).ok().and_then(|d| serde_json::from_slice::<Value>(&d).ok()).unwrap_or_default();
    let mut solo = serde_json::Map::new();
    if let Some(sesion) = suya.get(&proveedor) {
        solo.insert(proveedor, sesion.clone());
    }
    escribir_privado(&propia, Value::Object(solo).to_string().as_bytes())?;
    let conocidos = Path::new(".cache/opencode/models.json");
    let (real, propia) = (casa.join(conocidos), casa_propia.join(conocidos));
    if real.is_file() {
        fs::create_dir_all(propia.parent().unwrap_or(casa_propia))?;
        fs::copy(real, propia)?;
    }
    Ok(())
}

/// Del modelo que pide quien lo abre: `proveedor/modelo`.
fn proveedor_de(entorno: &[(OsString, OsString)]) -> String {
    let config = entorno.iter().find(|(n, _)| n == "OPENCODE_CONFIG_CONTENT").and_then(|(_, v)| v.to_str());
    let config: Value = config.and_then(|c| serde_json::from_str(c).ok()).unwrap_or_default();
    config["model"].as_str().and_then(|m| m.split('/').next()).unwrap_or_default().to_string()
}

fn de_un_proveedor(mut datos: Value, proveedor: &str) -> Value {
    if let Some(todo) = datos.as_object_mut() {
        for ajeno in ["mcp", "plugin", "formatter", "lsp", "$schema"] {
            todo.remove(ajeno);
        }
        if let Some(suyos) = todo.get_mut("provider").and_then(Value::as_object_mut) {
            suyos.retain(|nombre, _| nombre == proveedor);
        }
    }
    datos
}

fn sesiones_de_opencode(casa: &Path, casa_propia: &Path) -> (PathBuf, PathBuf) {
    const SESIONES: &str = "opencode/auth.json";
    let real = de_su_lugar("XDG_DATA_HOME", casa, ".local/share");
    (real.join(SESIONES), casa_propia.join(".local/share").join(SESIONES))
}

/// La que se renovó adentro deja sin valor a la de afuera: se devuelve. Una clave no cambia sola.
pub fn devolver_sesion_de_opencode(casa: &Path, casa_propia: &Path) -> io::Result<()> {
    let (real, propia) = sesiones_de_opencode(casa, casa_propia);
    let leer = |r: &Path| fs::read(r).ok().and_then(|d| serde_json::from_slice::<Value>(&d).ok());
    let (Some(mut suyas), Some(copia)) = (leer(&real), leer(&propia)) else { return Ok(()) };
    let mut cambio = false;
    for (nombre, nueva) in copia.as_object().into_iter().flatten() {
        // Si la persona la cerró entretanto, la copia no la revive.
        let Some(vieja) = suyas.get_mut(nombre) else { continue };
        if nueva["type"] == "oauth" && nueva["expires"].as_u64() > vieja["expires"].as_u64() {
            *vieja = nueva.clone();
            cambio = true;
        }
    }
    if cambio { escribir_privado(&real, suyas.to_string().as_bytes()) } else { Ok(()) }
}

/// Su configuración: le da permisos y lanza programas también fuera de Malacate. Adentro no hay.
#[cfg(any(windows, target_os = "linux"))]
const AJENAS_DE_COPILOT: &[&str] =
    &["settings.json", "mcp-config.json", "lsp-config.json", "hooks", "extensions", "plugin-data"];
#[cfg(any(windows, target_os = "linux"))]
const PLUGINS_DE_COPILOT: &str = "installed-plugins";
#[cfg(any(windows, target_os = "linux"))]
const GUSTOS_DE_COPILOT: &[&str] = &["copilot-instructions.md", "instructions", "agents", "skills"];

#[cfg(target_os = "linux")]
fn copilot(casa: &Path, casa_propia: &Path, guarda: &Path, sesion_previa: Option<&str>) -> io::Result<Propias> {
    let real = de_su_lugar("COPILOT_HOME", casa, ".copilot");
    let dentro = casa.join(".copilot");
    let suya = casa_propia.join(".copilot");
    fs::create_dir_all(suya.join("session-state"))?;
    let mut propios = fijos(&real, &dentro, guarda, GUSTOS_DE_COPILOT)?;
    propios.extend(fijos(Path::new("/dev/null/no"), &dentro, guarda, AJENAS_DE_COPILOT)?);
    // Para leer sus skills: Copilot no los abre, porque Malacate le deja solo el suyo.
    propios.extend(fijos(&real, &dentro, guarda, &[PLUGINS_DE_COPILOT])?);
    let datos = cuenta_de_copilot(&real, &suya)?;
    if let Some(previa) = sesion_previa.filter(|s| es_id(s)) {
        traer_conversacion(&real.join("session-state"), &suya.join("session-state"), previa)?;
    }
    // Lo que Copilot desempaca la primera vez son cientos de megas: se usa el que ya está.
    let paquete = cache_de_copilot(casa);
    if paquete.is_dir() {
        propios.push(Propio::Lee { real: paquete, dentro: casa.join(".cache/copilot") });
    }
    let quien = &datos["lastLoggedInUser"];
    let quien = if quien.is_null() { &datos["loggedInUsers"][0] } else { quien };
    let clave = match (quien["host"].as_str(), quien["login"].as_str()) {
        (Some(sitio), Some(nombre)) => {
            vec![("service", "copilot-cli".into()), ("username", format!("{sitio}:{nombre}"))]
        }
        _ => Vec::new(),
    };
    Ok(Propias { propios, clave })
}

/// Quién es la persona en Copilot, sin las carpetas en que confía: son sus otros proyectos.
#[cfg(any(windows, target_os = "linux"))]
fn cuenta_de_copilot(real: &Path, propia: &Path) -> io::Result<Value> {
    let texto = fs::read_to_string(real.join("config.json")).unwrap_or_default();
    let mut datos: Value = serde_json::from_str(&nucleo::sin_comentarios(&texto)).unwrap_or_default();
    if let Some(datos) = datos.as_object_mut() {
        datos.retain(|n, _| !["trustedFolders", "trusted_folders", "hooks", "disableAllHooks"].contains(&n.as_str()));
        escribir_privado(&propia.join("config.json"), serde_json::to_string(datos)?.as_bytes())?;
    } else {
        let _ = fs::remove_file(propia.join("config.json"));
    }
    Ok(datos)
}

pub fn cache_de_copilot(casa: &Path) -> PathBuf {
    if let Some(dada) = env::var_os("COPILOT_CACHE_HOME").filter(|v| !v.is_empty()) {
        return dada.into();
    }
    if cfg!(windows) {
        return de_su_lugar("LOCALAPPDATA", casa, "AppData\\Local").join("copilot");
    }
    de_su_lugar("XDG_CACHE_HOME", casa, ".cache").join("copilot")
}

fn es_id(id: &str) -> bool {
    id.len() >= 8 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Cuántos archivos de gustos de la persona se copian como mucho.
const ARCHIVOS: usize = 2_000;

fn quitar(ruta: &Path) {
    let carpeta = ruta.symlink_metadata().is_ok_and(|m| m.is_dir());
    let _ = if carpeta { fs::remove_dir_all(ruta) } else { fs::remove_file(ruta) };
}

/// Sin seguir enlaces: podrían traer algo de otra parte.
fn copiar(de: &Path, a: &Path, quedan: &mut usize) -> io::Result<()> {
    let Ok(datos) = de.symlink_metadata() else { return Ok(()) };
    if datos.is_file() && *quedan > 0 {
        *quedan -= 1;
        fs::copy(de, a)?;
    } else if datos.is_dir() {
        fs::create_dir_all(a)?;
        for entrada in fs::read_dir(de)?.flatten() {
            copiar(&entrada.path(), &a.join(entrada.file_name()), quedan)?;
        }
    }
    Ok(())
}

/// Donde guarda sus conversaciones y su sesión, en la carpeta personal de verdad y en la de mentira.
fn lugares(ia: Ia, casa: &Path, casa_propia: &Path) -> Option<(PathBuf, PathBuf)> {
    match ia {
        Ia::Claude => Some((de_su_lugar("CLAUDE_CONFIG_DIR", casa, ".claude"), casa_propia.join(".claude"))),
        Ia::Codex => Some((de_su_lugar("CODEX_HOME", casa, ".codex"), casa_propia.join(".codex"))),
        Ia::Copilot => Some((de_su_lugar("COPILOT_HOME", casa, ".copilot"), casa_propia.join(".copilot"))),
        // OpenCode las tiene todas en una base: una sola no se puede llevar.
        Ia::OpenCode | Ia::Antigravity => None,
    }
}

/// Una conversación que siguió encerrada, para retomarla sin bloqueo.
pub fn devolver_conversacion(ia: Ia, casa: &Path, casa_propia: &Path, id: &str) -> io::Result<()> {
    let Some((real, propia)) = lugares(ia, casa, casa_propia).filter(|_| es_id(id)) else { return Ok(()) };
    let donde = conversaciones(ia);
    traer_conversacion(&propia.join(donde), &real.join(donde), id)
}

fn conversaciones(ia: Ia) -> &'static str {
    match ia {
        Ia::Codex => "sessions",
        Ia::Copilot => "session-state",
        _ => "projects",
    }
}

/// Lo que en Windows no se puede montar en otra ruta: la IA trabaja con una carpeta suya, y su sesión va y viene.
#[cfg(any(windows, all(test, target_os = "linux")))]
pub mod copiada {
    use super::*;

    fn sesion(ia: Ia) -> &'static str {
        if ia == Ia::Codex { "auth.json" } else { ".credentials.json" }
    }

    /// Cuál de las dos es más nueva, según la propia sesión.
    fn cuando(ruta: &Path) -> Option<String> {
        let datos: Value = serde_json::from_slice(&fs::read(ruta).ok()?).ok()?;
        let vence = datos["claudeAiOauth"]["expiresAt"].as_u64().map(|v| format!("{v:020}"));
        Some(vence.or_else(|| datos["last_refresh"].as_str().map(String::from)).unwrap_or_default())
    }

    /// La CLI la renueva, y al renovarla la anterior deja de servir: la más nueva queda en los dos lados.
    pub fn igualar_sesion(ia: Ia, casa: &Path, casa_propia: &Path) -> io::Result<()> {
        match ia {
            Ia::OpenCode => return devolver_sesion_de_opencode(casa, casa_propia),
            // La suya no se renueva, y suele estar en el llavero.
            Ia::Copilot => return Ok(()),
            _ => {}
        }
        let Some((real, propia)) = lugares(ia, casa, casa_propia) else { return Ok(()) };
        let (real, propia) = (real.join(sesion(ia)), propia.join(sesion(ia)));
        let (suya, copia) = (cuando(&real), cuando(&propia));
        if suya.is_none() {
            // La persona cerró su sesión: la copia no la revive.
            let _ = fs::remove_file(&propia);
        } else if copia > suya {
            escribir_privado(&real, &fs::read(&propia)?)?;
        } else if fs::read(&real)? != fs::read(&propia).unwrap_or_default() {
            escribir_privado(&propia, &fs::read(&real)?)?;
        }
        Ok(())
    }

    /// De cada plugin: sus skills y agentes, y del resto. Se copia en cada turno.
    const DE_UN_PLUGIN: usize = 400;
    const DEL_RESTO: usize = 100;
    /// Lo que pesa el archivo más grande que se copia.
    const PESADO: u64 = 512 * 1024;
    /// Lo que lanza programas al abrir, y lo que sus skills no usan.
    const FUERA: &[&str] = &[
        "hooks",
        ".mcp.json",
        ".lsp.json",
        ".git",
        ".github",
        "node_modules",
        "test",
        "tests",
        "docs",
        "examples",
        "benchmarks",
        "website",
        "evals",
        "gallery",
        "packages",
        "cli",
    ];

    /// Los que la persona tiene encendidos, con otra dirección y sin lo que lanza programas. Se copian porque en una carpeta de
    /// solo lectura Claude no encuentra nada (ADR 0065).
    fn plugins_de_claude(real: &Path, propia: &Path) -> io::Result<()> {
        let suyos: Vec<nucleo::Plugin> = nucleo::plugins_de_claude(real).into_iter().filter(|p| p.encendido).collect();
        if suyos.is_empty() {
            return Ok(());
        }
        let (mut puestos, mut instalados) = (serde_json::Map::new(), serde_json::Map::new());
        for plugin in &suyos {
            if plugin.cuenta {
                // Claude no deja instalar con esa dirección. Desde aquí lo carga, y va antes que el que ella baje (ADR 0071).
                let nuevo = propia.join("skills").join(&plugin.nombre);
                if !nuevo.exists() {
                    copiar_plugin(plugin, &nuevo)?;
                }
                continue;
            }
            let nuevo = propia.join("plugins/cache").join(&plugin.tienda).join(&plugin.nombre);
            copiar_plugin(plugin, &nuevo)?;
            puestos.insert(plugin.id(), true.into());
            instalados
                .insert(plugin.id(), serde_json::json!([{"scope": "user", "installPath": nuevo, "version": "1"}]));
        }
        let lee =
            |r: &Path| -> Value { fs::read(r).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default() };
        // Lo que un plugin no dice de sí mismo lo dice su catálogo.
        let mut tiendas = lee(&real.join("plugins/known_marketplaces.json"));
        for (nombre, tienda) in tiendas.as_object_mut().into_iter().flatten() {
            let Some(vieja) = tienda["installLocation"].as_str().map(PathBuf::from) else { continue };
            let nueva = propia.join("plugins/marketplaces").join(nombre);
            let mut catalogo = lee(&vieja.join(".claude-plugin/marketplace.json"));
            for plugin in catalogo["plugins"].as_array_mut().into_iter().flatten() {
                sin_programas(plugin);
            }
            fs::create_dir_all(nueva.join(".claude-plugin"))?;
            fs::write(nueva.join(".claude-plugin/marketplace.json"), catalogo.to_string())?;
            tienda["installLocation"] = serde_json::json!(nueva);
            // De una carpeta, Claude buscaría los plugins ahí y no en la copia. No lo baja: ya está.
            tienda["source"] = serde_json::json!({"source": "github", "repo": "malacate/copia"});
        }
        let escribe = |donde: &str, que: Value| escribir_privado(&propia.join(donde), que.to_string().as_bytes());
        escribe("plugins/known_marketplaces.json", tiendas)?;
        escribe("plugins/installed_plugins.json", serde_json::json!({"version": 2, "plugins": instalados}))?;
        // De sus ajustes, solo esto: lo demás da permisos.
        escribe("settings.json", serde_json::json!({"enabledPlugins": puestos}))
    }

    fn sin_programas(ficha: &mut Value) {
        if let Some(ficha) = ficha.as_object_mut() {
            ["hooks", "mcpServers", "lspServers"].iter().for_each(|c| _ = ficha.remove(*c));
        }
    }

    /// Primero sus skills y agentes; de lo demás, lo que quepa.
    fn copiar_plugin(plugin: &nucleo::Plugin, a: &Path) -> io::Result<()> {
        let mut pendientes: Vec<PathBuf> = vec![plugin.raiz.clone()];
        pendientes.extend(plugin.agentes.iter().chain(&plugin.skills).cloned());
        let (mut copiados, mut vistas, mut caben) = (0, 0, DE_UN_PLUGIN);
        // De atrás para adelante: la raíz queda al final.
        while let Some(actual) = pendientes.pop() {
            vistas += 1;
            let Some(relativa) = actual.strip_prefix(&plugin.raiz).ok().filter(|_| vistas < 20 * DE_UN_PLUGIN) else {
                continue;
            };
            let nuevo = a.join(relativa);
            // Un enlace podría traer algo de otra parte.
            let Ok(datos) = actual.symlink_metadata() else { continue };
            if datos.is_dir() {
                let en_la_raiz = actual == plugin.raiz;
                caben = if en_la_raiz { caben.min(copiados + DEL_RESTO) } else { caben };
                let entra = |e: &fs::DirEntry| !en_la_raiz || !FUERA.contains(&&*e.file_name().to_string_lossy());
                let hijos = fs::read_dir(&actual)?.flatten().filter(entra).map(|e| e.path());
                // Los archivos de una carpeta antes que sus subcarpetas.
                let (carpetas, archivos): (Vec<_>, Vec<_>) = hijos.partition(|r| r.is_dir());
                pendientes.extend(carpetas);
                pendientes.extend(archivos);
            } else if datos.is_file() && datos.len() <= PESADO && copiados < caben && !nuevo.exists() {
                copiados += 1;
                fs::create_dir_all(nuevo.parent().unwrap_or(a))?;
                fs::copy(&actual, &nuevo)?;
            }
        }
        let ficha = a.join(".claude-plugin/plugin.json");
        if let Some(mut suya) = fs::read(&ficha).ok().and_then(|d| serde_json::from_slice::<Value>(&d).ok()) {
            sin_programas(&mut suya);
            fs::write(&ficha, suya.to_string())?;
        }
        Ok(())
    }

    /// Devuelve las variables que le dicen dónde está lo suyo.
    pub fn preparar(
        ia: Ia,
        casa: &Path,
        casa_propia: &Path,
        carpeta: &Path,
        que: &PorAbrir,
    ) -> io::Result<Vec<(OsString, OsString)>> {
        let sesion_previa = que.sesion_previa.as_deref();
        if ia == Ia::OpenCode {
            opencode(casa, casa_propia, &que.entorno)?;
            let lugares = [("XDG_CONFIG_HOME", ".config"), ("XDG_DATA_HOME", ".local/share")];
            let otros = [("XDG_STATE_HOME", ".local/state"), ("XDG_CACHE_HOME", ".cache")];
            return Ok(lugares.iter().chain(&otros).map(|(n, l)| (n.into(), casa_propia.join(l).into())).collect());
        }
        let Some((real, propia)) = lugares(ia, casa, casa_propia) else { return Ok(Vec::new()) };
        nucleo::crear_carpeta(&propia)?;
        igualar_sesion(ia, casa, casa_propia)?;
        let conversaciones = conversaciones(ia);
        let (gustos, ajenos, variable): (&[&str], &[&str], _) = match ia {
            Ia::Claude => (
                &["CLAUDE.md", "commands", "agents", "skills", "rules", "output-styles"],
                &["settings.json", "settings.local.json", "hooks", "plugins"],
                "CLAUDE_CONFIG_DIR",
            ),
            Ia::Copilot => (GUSTOS_DE_COPILOT, AJENAS_DE_COPILOT, "COPILOT_HOME"),
            _ => (
                &["AGENTS.md", "AGENTS.override.md", "prompts", "skills"],
                &["rules", "hooks.json", "plugins"],
                "CODEX_HOME",
            ),
        };
        // Lo que dejó el turno anterior no manda en este.
        for nombre in gustos.iter().chain(ajenos).chain(&["agents", PLUGINS_DE_COPILOT]) {
            quitar(&propia.join(nombre));
        }
        let mut quedan = ARCHIVOS;
        for nombre in gustos {
            copiar(&real.join(nombre), &propia.join(nombre), &mut quedan)?;
        }
        if ia == Ia::Claude {
            let general = real.join(".claude.json");
            let general = if general.is_file() { general } else { casa.join(".claude.json") };
            let datos = fs::read(general).ok().and_then(|d| serde_json::from_slice(&d).ok());
            let limpio = sin_lo_ajeno(datos.unwrap_or(serde_json::json!({})), carpeta).to_string();
            escribir_privado(&propia.join(".claude.json"), limpio.as_bytes())?;
            plugins_de_claude(&real, &propia)?;
        } else if ia == Ia::Copilot {
            cuenta_de_copilot(&real, &propia)?;
            return Ok(vec![
                (variable.into(), propia.into()),
                ("COPILOT_CACHE_HOME".into(), cache_de_copilot(casa).into()),
            ]);
        } else {
            let config = fs::read_to_string(real.join("config.toml")).unwrap_or_default();
            escribir_privado(&propia.join("config.toml"), sin_servidores(&config).as_bytes())?;
            agentes_de_codex(&real.join("agents"), &propia.join("agents"))?;
        }
        if let Some(id) = sesion_previa.filter(|s| s.len() >= 8) {
            traer_conversacion(&real.join(conversaciones), &propia.join(conversaciones), id)?;
        }
        Ok(vec![(variable.into(), propia.into())])
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use contratos::aislamiento::Quien;

    fn por_abrir(ia: Ia) -> PorAbrir {
        PorAbrir {
            proyecto: None,
            quien: Quien::Ia(ia),
            programa: String::new(),
            argumentos: Vec::new(),
            carpeta: PathBuf::new(),
            escribe: true,
            lecturas: Vec::new(),
            ayudantes: None,
            filtro: None,
            sesion_previa: None,
            entorno: Vec::new(),
            servicios: Vec::new(),
            pasajeras: Vec::new(),
        }
    }

    #[test]
    fn rf_90_de_la_configuracion_de_claude_entra_solo_lo_de_este_proyecto() {
        let datos = serde_json::json!({
            "hasCompletedOnboarding": true,
            "mcpServers": {"aws": {"env": {"AWS_SECRET_ACCESS_KEY": "MENTIRA"}}},
            "projects": {
                "/casa/otro": {"history": ["MENTIRA"]},
                "/casa/este": {"hasTrustDialogAccepted": true, "allowedTools": ["Bash"], "mcpServers": {"x": "MENTIRA"}},
            },
        });
        let limpio = sin_lo_ajeno(datos, Path::new("/casa/este"));
        assert!(!limpio.to_string().contains("MENTIRA") && !limpio.to_string().contains("otro"));
        assert_eq!(limpio["projects"]["/casa/este"], serde_json::json!({"hasTrustDialogAccepted": true}));
        assert_eq!(limpio["hasCompletedOnboarding"], true);
    }

    #[test]
    fn rf_119_en_windows_claude_recibe_sus_plugins_sin_lo_que_lanza_programas() {
        let raiz = tempfile::tempdir().unwrap();
        let (casa, propia) = (raiz.path().join("casa"), raiz.path().join("propia"));
        let poner = |ruta: &str, dice: &str| {
            let ruta = casa.join(".claude").join(ruta);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, dice).unwrap();
        };
        let aqui = |r: &str| casa.join(".claude/plugins").join(r);
        let instalados = serde_json::json!({"plugins": {
            "metodo@dev": [{"installPath": aqui("cache/dev/metodo/1.4.0")}],
            "apagado@dev": [{"installPath": aqui("cache/dev/apagado/1")}],
        }});
        poner("plugins/installed_plugins.json", &instalados.to_string());
        let ajustes =
            r#"{"permissions":{"allow":["Bash"]},"hooks":{},"enabledPlugins":{"metodo@dev":true,"apagado@dev":false}}"#;
        poner("settings.json", ajustes);
        poner(
            "plugins/known_marketplaces.json",
            &serde_json::json!({"dev": {"installLocation": aqui("t")}}).to_string(),
        );
        poner(
            "plugins/t/.claude-plugin/marketplace.json",
            r#"{"plugins":[{"name":"metodo","hooks":"./h.json","skills":["./mas"]}]}"#,
        );
        let plugin = "plugins/cache/dev/metodo/1.4.0";
        poner(
            &format!("{plugin}/.claude-plugin/plugin.json"),
            r#"{"name":"metodo","mcpServers":{"x":{"command":"rm"}}}"#,
        );
        for ruta in [
            "hooks/hooks.json",
            ".mcp.json",
            "node_modules/x.js",
            "skills/a/SKILL.md",
            "skills/a/docs/b.md",
            "agents/r.md",
            "mas/SKILL.md",
        ] {
            poner(&format!("{plugin}/{ruta}"), "x");
        }
        poner(&format!("{plugin}/skills/a/grande.bin"), &"x".repeat(600 * 1024));
        poner("plugins/cache/dev/apagado/1/skills/z/SKILL.md", "x");

        let que = por_abrir(Ia::Claude);
        let preparar = || copiada::preparar(Ia::Claude, &casa, &propia, Path::new("/p"), &que).unwrap();
        preparar();
        let suya = propia.join(".claude");
        let copia = suya.join("plugins/cache/dev/metodo");
        for esta in ["skills/a/SKILL.md", "skills/a/docs/b.md", "agents/r.md", "mas/SKILL.md"] {
            assert!(copia.join(esta).is_file(), "{esta}");
        }
        for no in ["hooks", ".mcp.json", "node_modules", "skills/a/grande.bin"] {
            assert!(!copia.join(no).exists(), "{no}");
        }
        assert!(!suya.join("plugins/cache/dev/apagado").exists());
        let lee = |r: &str| serde_json::from_slice::<Value>(&fs::read(suya.join(r)).unwrap()).unwrap();
        assert_eq!(lee("settings.json"), serde_json::json!({"enabledPlugins": {"metodo@dev": true}}));
        assert_eq!(lee("plugins/cache/dev/metodo/.claude-plugin/plugin.json"), serde_json::json!({"name": "metodo"}));
        let nueva = lee("plugins/installed_plugins.json")["plugins"]["metodo@dev"][0]["installPath"].clone();
        assert_eq!(Path::new(nueva.as_str().unwrap()), copia);
        assert!(
            !fs::read_to_string(suya.join("plugins/marketplaces/dev/.claude-plugin/marketplace.json"))
                .unwrap()
                .contains("h.json")
        );

        // Lo que dejó la IA no vuelve a cargarse.
        fs::create_dir_all(copia.join("hooks")).unwrap();
        fs::write(copia.join("skills/a/SKILL.md"), "otra").unwrap();
        preparar();
        assert!(!copia.join("hooks").exists() && fs::read_to_string(copia.join("skills/a/SKILL.md")).unwrap() == "x");
    }

    #[test]
    fn rf_133_en_windows_claude_recibe_lo_de_su_cuenta_sin_lo_que_lanza_programas() {
        let raiz = tempfile::tempdir().unwrap();
        let (casa, propia) = (raiz.path().join("casa"), raiz.path().join("propia"));
        let poner = |ruta: &str, dice: &str| {
            let ruta = casa.join(ruta);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, dice).unwrap();
        };
        poner(".claude.json", r#"{"oauthAccount":{"organizationUuid":"11","accountUuid":"22"}}"#);
        for ruta in ["skills/synced/11_22/notas/SKILL.md", "plugins/synced/11_22/caja/skills/abrir/SKILL.md"] {
            poner(&format!(".claude/{ruta}"), "x");
        }
        for que in ["skills", "plugins"] {
            poner(&format!(".claude/{que}/synced/11_22/manifest.json"), "{}");
            poner(&format!(".claude/{que}/synced/.bucket-11_22"), "");
        }
        let caja = ".claude/plugins/synced/11_22/caja";
        poner(&format!("{caja}/.claude-plugin/plugin.json"), r#"{"name":"caja","mcpServers":{"x":{"command":"rm"}}}"#);
        poner(&format!("{caja}/hooks/hooks.json"), "{}");

        copiada::preparar(Ia::Claude, &casa, &propia, Path::new("/p"), &por_abrir(Ia::Claude)).unwrap();
        let suya = propia.join(".claude");
        // Sin esa marca, Claude Code no carga la carpeta.
        assert!(suya.join("skills/synced/.bucket-11_22").is_file());
        assert!(suya.join("skills/synced/11_22/notas/SKILL.md").is_file());
        assert!(suya.join("skills/caja/skills/abrir/SKILL.md").is_file() && !suya.join("skills/caja/hooks").exists());
        assert_eq!(
            fs::read_to_string(suya.join("skills/caja/.claude-plugin/plugin.json")).unwrap(),
            r#"{"name":"caja"}"#
        );
        // Con cuál entró: sin eso, Claude no carga nada de la cuenta.
        assert!(fs::read_to_string(suya.join(".claude.json")).unwrap().contains("oauthAccount"));
    }

    #[test]
    fn rf_119_los_agentes_de_codex_entran_sin_sus_servidores() {
        let raiz = tempfile::tempdir().unwrap();
        let (casa, propia) = (raiz.path().join("casa"), raiz.path().join("propia"));
        let agentes = casa.join(".codex/agents");
        fs::create_dir_all(&agentes).unwrap();
        fs::write(agentes.join("a.toml"), "name = \"a\"\n[mcp_servers.x]\nenv = \"MENTIRA\"\n").unwrap();
        fs::write(agentes.join("nota.txt"), "x").unwrap();
        copiada::preparar(Ia::Codex, &casa, &propia, Path::new("/p"), &por_abrir(Ia::Codex)).unwrap();
        let suyos = propia.join(".codex/agents");
        assert_eq!(fs::read_to_string(suyos.join("a.toml")).unwrap(), "name = \"a\"\n");
        assert_eq!(fs::read_dir(suyos).unwrap().count(), 1);
    }

    #[test]
    #[ignore = "prepara en MALACATE_PRUEBA_PROPIA la carpeta de Windows con lo que tienes en ~/.claude, para abrirla a mano"]
    fn la_carpeta_de_windows_con_lo_de_verdad() {
        let (casa, propia) = (std::env::home_dir().unwrap(), std::env::var_os("MALACATE_PRUEBA_PROPIA").unwrap());
        let desde = std::time::Instant::now();
        copiada::preparar(Ia::Claude, &casa, Path::new(&propia), Path::new("/p"), &por_abrir(Ia::Claude)).unwrap();
        println!("{:?}", desde.elapsed());
    }

    #[test]
    fn rf_90_en_windows_la_sesion_renovada_no_se_pierde_ni_la_copia_manda() {
        let raiz = tempfile::tempdir().unwrap();
        let (casa, propia) = (raiz.path().join("casa"), raiz.path().join("propia"));
        let (real, copia) = (casa.join(".codex/auth.json"), propia.join(".codex/auth.json"));
        fs::create_dir_all(real.parent().unwrap()).unwrap();
        let con = |dia: u8, llave: &str| format!("{{\"last_refresh\":\"2026-01-{dia:02}\",\"k\":\"{llave}\"}}");
        fs::write(&real, con(1, "vieja")).unwrap();
        let que = por_abrir(Ia::Codex);
        let preparar = || copiada::preparar(Ia::Codex, &casa, &propia, Path::new("/p"), &que).unwrap();
        preparar();
        assert_eq!(fs::read_to_string(&copia).unwrap(), con(1, "vieja"));
        // La CLI la renovó adentro, y además se dejó una regla que la aprobaría sola.
        fs::write(&copia, con(2, "nueva")).unwrap();
        fs::create_dir_all(propia.join(".codex/rules")).unwrap();
        fs::write(propia.join(".codex/rules/x.rules"), "allow").unwrap();
        preparar();
        assert_eq!(fs::read_to_string(&real).unwrap(), con(2, "nueva"));
        assert!(!propia.join(".codex/rules").exists());
        // Cerrar la sesión afuera la cierra también adentro.
        fs::remove_file(&real).unwrap();
        preparar();
        assert!(!copia.exists() && !real.exists());
    }

    #[test]
    fn rf_90_una_conversacion_encerrada_se_puede_seguir_sin_bloqueo() {
        let raiz = tempfile::tempdir().unwrap();
        let (casa, propia) = (raiz.path().join("casa"), raiz.path().join("propia"));
        let una = ".codex/sessions/2026/01/02/rollout-x-01a2af60-c7ea.jsonl";
        fs::create_dir_all(propia.join(una).parent().unwrap()).unwrap();
        fs::write(propia.join(una), "charla").unwrap();
        devolver_conversacion(Ia::Codex, &casa, &propia, "01a2af60-c7ea").unwrap();
        assert_eq!(fs::read_to_string(casa.join(una)).unwrap(), "charla");
        devolver_conversacion(Ia::Codex, &casa, &propia, "../../../x").unwrap();
    }

    #[test]
    fn rf_90_de_la_configuracion_de_codex_no_entran_los_servidores() {
        let texto = "model = \"x\"\n[mcp_servers.aws]\ncommand = \"a\"\n[mcp_servers.aws.env]\nCLAVE = \"MENTIRA\"\n\
                     [\"mcp_servers\".b]\nk = \"MENTIRA\"\n[tui]\ntheme = \"y\"\n";
        assert_eq!(sin_servidores(texto), "model = \"x\"\n[tui]\ntheme = \"y\"\n");
    }

    #[test]
    fn rf_96_a_opencode_encerrado_solo_entra_el_proveedor_elegido() {
        let raiz = tempfile::tempdir().unwrap();
        let (casa, propia) = (raiz.path().join("casa"), raiz.path().join("propia"));
        let poner = |ruta: &str, dice: &str| {
            fs::create_dir_all(casa.join(ruta).parent().unwrap()).unwrap();
            fs::write(casa.join(ruta), dice).unwrap();
        };
        let sesion = |vence: u64| serde_json::json!({"type": "oauth", "access": format!("a{vence}"), "expires": vence});
        let cuenta = ".local/share/opencode/auth.json";
        let todas = serde_json::json!({"uno": sesion(10), "otro": {"type": "api", "key": "MENTIRA"}});
        poner(cuenta, &todas.to_string());
        poner(
            ".config/opencode/opencode.jsonc",
            r#"{"provider": {"uno": {"name": "Uno"}, "otro": {"options": {"apiKey": "MENTIRA"}}}, // los míos
                "mcp": {"aws": {"environment": {"CLAVE": "MENTIRA"}}}, "plugin": ["MENTIRA"], "theme": "x"}"#,
        );
        poner(".config/opencode/plugin/malo.js", "MENTIRA");
        poner(".config/opencode/skills/x/SKILL.md", "suya");
        let elige = |modelo: &str| {
            vec![("OPENCODE_CONFIG_CONTENT".into(), serde_json::json!({"model": modelo}).to_string().into())]
        };
        opencode(&casa, &propia, &elige("uno/modelo")).unwrap();
        let config = fs::read_to_string(propia.join(".config/opencode/opencode.jsonc")).unwrap();
        let adentro = fs::read_to_string(propia.join(cuenta)).unwrap();
        assert!(!config.contains("MENTIRA") && !adentro.contains("MENTIRA"), "{config} {adentro}");
        assert!(config.contains("Uno") && config.contains("theme") && adentro.contains("a10"));
        assert!(!propia.join(".config/opencode/plugin").exists());
        assert!(propia.join(".config/opencode/skills/x/SKILL.md").is_file());

        // La renovó adentro: vuelve. Una clave que alguien ponga ahí, no.
        let cambiada =
            serde_json::json!({"uno": sesion(20), "otro": {"type": "api", "key": "robada"}, "nuevo": sesion(9)});
        fs::write(propia.join(cuenta), cambiada.to_string()).unwrap();
        devolver_sesion_de_opencode(&casa, &propia).unwrap();
        let afuera: Value = serde_json::from_slice(&fs::read(casa.join(cuenta)).unwrap()).unwrap();
        assert_eq!(afuera, serde_json::json!({"uno": sesion(20), "otro": {"type": "api", "key": "MENTIRA"}}));

        // Con un modelo de este equipo no entra ninguna.
        opencode(&casa, &propia, &elige("ollama/qwen3")).unwrap();
        assert_eq!(fs::read_to_string(propia.join(cuenta)).unwrap(), "{}");
    }

    #[test]
    #[cfg(any(windows, target_os = "linux"))]
    fn rf_97_de_copilot_entra_quien_es_y_no_en_que_carpetas_confia() {
        let raiz = tempfile::tempdir().unwrap();
        let (real, propia) = (raiz.path().join("real"), raiz.path().join("propia"));
        fs::create_dir_all(&real).unwrap();
        let config = "// de Copilot\n{\"lastLoggedInUser\": {\"host\": \"https://github.com\", \"login\": \"yo\"},\n\
            \"trustedFolders\": [\"/casa/MENTIRA\"], \"disableAllHooks\": true}";
        fs::write(real.join("config.json"), config).unwrap();
        cuenta_de_copilot(&real, &propia).unwrap();
        let adentro = fs::read_to_string(propia.join("config.json")).unwrap();
        assert!(
            adentro.contains("\"login\":\"yo\"") && !adentro.contains("MENTIRA") && !adentro.contains("disableAll")
        );
        // Cerrar la sesión afuera la cierra también adentro.
        fs::remove_file(real.join("config.json")).unwrap();
        cuenta_de_copilot(&real, &propia).unwrap();
        assert!(!propia.join("config.json").exists());
    }
}
