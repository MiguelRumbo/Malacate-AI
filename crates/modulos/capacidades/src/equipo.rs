//! Lo que cada CLI ya tiene por su cuenta. Solo lee su configuración: no abre ningún programa ni copia una clave.

use crate::{ficha_valida, skills};
use contratos::capacidades::{ClaseDeHallazgo, EnTuEquipo, FichaConector};
use contratos::motores::Ia;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

const MAXIMO: u64 = 32 << 20;

/// Dónde guarda cada CLI lo suyo.
pub struct Lugares {
    /// `~/.claude.json`: sus conectores.
    pub claude_json: PathBuf,
    pub claude: PathBuf,
    pub codex: PathBuf,
    pub gemini: PathBuf,
    pub opencode: PathBuf,
    pub copilot: PathBuf,
    /// Skills que comparten varias.
    pub agentes: PathBuf,
}

/// El segundo dato es la carpeta de una skill.
pub type Hallado = (EnTuEquipo, Option<PathBuf>);

fn leer(ruta: &Path) -> Option<String> {
    fs::metadata(ruta).ok().filter(|m| m.is_file() && m.len() <= MAXIMO)?;
    fs::read_to_string(ruta).ok()
}

fn leer_json(ruta: &Path) -> Value {
    leer(ruta).and_then(|t| serde_json::from_str(&nucleo::sin_comentarios(&t)).ok()).unwrap_or_default()
}

pub fn buscar(l: &Lugares) -> Vec<Hallado> {
    let mut todo = Vec::new();
    let mut sumar = |ia, clase, nombre: &str, ficha, ruta| {
        let nombre: String = nombre.chars().filter(|c| !c.is_control()).take(80).collect();
        todo.push((EnTuEquipo { ia, clase, nombre, ficha }, ruta));
    };
    for (ia, archivo) in [
        (Ia::Claude, l.claude_json.clone()),
        (Ia::Antigravity, l.gemini.join("config/mcp_config.json")),
        (Ia::Antigravity, l.gemini.join("settings.json")),
        (Ia::Copilot, l.copilot.join("mcp-config.json")),
    ] {
        for (nombre, datos) in leer_json(&archivo)["mcpServers"].as_object().into_iter().flatten() {
            sumar(ia, ClaseDeHallazgo::Conector, nombre, de_json(nombre, datos), None);
        }
    }
    for archivo in ["config.json", "opencode.json", "opencode.jsonc"] {
        for (nombre, datos) in leer_json(&l.opencode.join(archivo))["mcp"].as_object().into_iter().flatten() {
            sumar(Ia::OpenCode, ClaseDeHallazgo::Conector, nombre, de_opencode(nombre, datos), None);
        }
    }
    for (nombre, si) in leer_json(&l.claude.join("settings.json"))["enabledPlugins"].as_object().into_iter().flatten() {
        if *si != Value::Bool(false) {
            sumar(Ia::Claude, ClaseDeHallazgo::Plugin, nombre, None, None);
        }
    }
    for (clase, nombre, ficha) in de_codex(&leer(&l.codex.join("config.toml")).unwrap_or_default()) {
        sumar(Ia::Codex, clase, &nombre, ficha, None);
    }
    for (ia, carpeta) in [
        (Ia::Claude, l.claude.join("skills")),
        (Ia::Codex, l.codex.join("skills")),
        (Ia::Codex, l.agentes.join("skills")),
        (Ia::Antigravity, l.gemini.join("config/skills")),
        (Ia::OpenCode, l.opencode.join("skill")),
        (Ia::OpenCode, l.opencode.join("skills")),
        (Ia::Copilot, l.copilot.join("skills")),
    ] {
        let mut suyas: Vec<PathBuf> = fs::read_dir(carpeta).into_iter().flatten().flatten().map(|e| e.path()).collect();
        suyas.sort();
        for ruta in suyas {
            if let Some((nombre, _)) = skills::presentacion(&ruta) {
                sumar(ia, ClaseDeHallazgo::Skill, &nombre, None, Some(ruta));
            }
        }
    }
    todo
}

fn ficha(nombre: &str, programa: &str, argumentos: Vec<String>, variables: Vec<String>) -> Option<FichaConector> {
    let nombre = nombre.replace('/', "-");
    let ficha = FichaConector { nombre, para_que: String::new(), programa: programa.into(), argumentos, variables };
    // Con una clave dentro no se enseña ni se copia.
    ficha_valida(&ficha).ok()
}

fn textos(valor: &Value) -> Option<Vec<String>> {
    valor.as_array()?.iter().map(|v| v.as_str().map(String::from)).collect()
}

fn de_json(nombre: &str, datos: &Value) -> Option<FichaConector> {
    if let Some(direccion) = ["httpUrl", "serverUrl", "url"].iter().find_map(|c| datos[c].as_str()) {
        // El modo viejo, que habla por dos conexiones, no se ofrece.
        if datos["type"] == "sse" {
            return None;
        }
        let mut clave = Vec::new();
        for (cabecera, valor) in datos["headers"].as_object().into_iter().flatten() {
            // Solo si es «Bearer ${NOMBRE}»: cualquier otra cosa puede ser la clave misma.
            let nombre = valor.as_str()?.strip_prefix("Bearer ")?.trim().strip_prefix('$')?;
            let nombre = nombre.strip_prefix('{').map_or(Some(nombre), |n| n.strip_suffix('}'))?;
            cabecera.eq_ignore_ascii_case("authorization").then(|| clave.push(nombre.to_string()))?;
        }
        return ficha(nombre, direccion, Vec::new(), clave);
    }
    let argumentos = if datos["args"].is_null() { Vec::new() } else { textos(&datos["args"])? };
    let variables = datos["env"].as_object().into_iter().flat_map(|e| e.keys().cloned()).collect();
    ficha(nombre, datos["command"].as_str()?, argumentos, variables)
}

/// Escribe el programa y sus argumentos en una sola lista, y las variables con otro nombre.
fn de_opencode(nombre: &str, datos: &Value) -> Option<FichaConector> {
    if datos["type"] == "remote" {
        return de_json(nombre, datos);
    }
    let mut orden = textos(&datos["command"])?;
    let programa = (!orden.is_empty()).then(|| orden.remove(0))?;
    let variables = datos["environment"].as_object().into_iter().flat_map(|e| e.keys().cloned()).collect();
    ficha(nombre, &programa, orden, variables)
}

/// Lo justo de TOML para leer sus tablas `mcp_servers` y `plugins`. Lo que no se entiende queda solo con su nombre.
fn de_codex(texto: &str) -> Vec<(ClaseDeHallazgo, String, Option<FichaConector>)> {
    #[derive(Default)]
    struct Servidor {
        nombre: String,
        programa: Option<String>,
        argumentos: Option<Vec<String>>,
        variables: Vec<String>,
        dudoso: bool,
    }
    let mut servidores: Vec<Servidor> = Vec::new();
    let mut plugins = Vec::new();
    // En qué tabla se está: el servidor, y si es su `env`.
    let mut actual: Option<(usize, bool)> = None;
    for linea in texto.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(tabla) = linea.strip_prefix('[').and_then(|l| l.split(']').next()) {
            actual = None;
            let partes = partes(tabla);
            match partes.iter().map(String::as_str).collect::<Vec<_>>()[..] {
                ["mcp_servers", nombre] | ["mcp_servers", nombre, _] => {
                    let donde = servidores.iter().position(|s| s.nombre == nombre).unwrap_or_else(|| {
                        servidores.push(Servidor { nombre: nombre.into(), ..Servidor::default() });
                        servidores.len() - 1
                    });
                    let env = partes.get(2).is_some_and(|p| p == "env");
                    actual = (partes.len() == 2 || env).then_some((donde, env));
                }
                ["plugins", nombre] => plugins.push(nombre.to_string()),
                _ => {}
            }
            continue;
        }
        let (Some((donde, env)), Some((clave, valor))) = (actual, linea.split_once('=')) else { continue };
        let (suyo, clave, valor) = (&mut servidores[donde], clave.trim().trim_matches('"'), valor.trim());
        if env {
            suyo.variables.push(clave.into());
            continue;
        }
        let literal = valor.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')).map(String::from);
        match clave {
            "command" => suyo.programa = literal.or_else(|| serde_json::from_str(valor).ok()),
            "args" => suyo.argumentos = serde_json::from_str(valor).ok(),
            "env_vars" => suyo.variables.extend(serde_json::from_str::<Vec<String>>(valor).unwrap_or_default()),
            "url" => suyo.programa = literal.or_else(|| serde_json::from_str(valor).ok()),
            "bearer_token_env_var" => suyo.variables.extend(serde_json::from_str::<String>(valor).ok()),
            "env" | "http_headers" | "env_http_headers" => suyo.dudoso = true,
            _ => {}
        }
        suyo.dudoso |= clave == "args" && suyo.argumentos.is_none();
    }
    let conectores = servidores.into_iter().map(|s| {
        let Servidor { nombre, programa, argumentos, variables, dudoso } = s;
        let entendida = programa.filter(|_| !dudoso);
        let suya = entendida.and_then(|p| ficha(&nombre, &p, argumentos.unwrap_or_default(), variables));
        (ClaseDeHallazgo::Conector, nombre, suya)
    });
    conectores.chain(plugins.into_iter().map(|p| (ClaseDeHallazgo::Plugin, p, None))).collect()
}

/// `mcp_servers."con.punto".env` en sus partes.
fn partes(tabla: &str) -> Vec<String> {
    let (mut todas, mut comillas) = (vec![String::new()], false);
    for c in tabla.chars() {
        match c {
            '"' | '\'' => comillas = !comillas,
            '.' if !comillas => todas.push(String::new()),
            _ => todas.last_mut().into_iter().for_each(|p| p.push(c)),
        }
    }
    todas.iter().map(|p| p.trim().to_string()).collect()
}
