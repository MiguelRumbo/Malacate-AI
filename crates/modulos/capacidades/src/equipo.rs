//! Lo que cada CLI ya tiene por su cuenta. Solo lee su configuración: no abre ningún programa ni copia una clave.

use crate::{ficha_valida, skills};
use contratos::capacidades::{ClaseDeHallazgo, Complemento, EnTuEquipo, FichaConector, Llega};
use contratos::motores::Ia;
use nucleo::Plugin;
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

/// De quién la carga su CLI: no todas llegan igual.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Origen {
    /// La carpeta de esa CLI.
    Suya,
    /// Una que leen varias.
    Compartida,
    Plugin,
}

/// Cómo abriría Malacate a la IA en ese proyecto.
#[derive(Clone, Copy)]
pub struct Como {
    pub encerrada: bool,
    /// Acceso completo.
    pub libre: bool,
}

pub struct Hallado {
    pub visto: EnTuEquipo,
    /// La carpeta de una skill, o el archivo de un agente.
    pub ruta: Option<PathBuf>,
    /// Lo que hay que poder leer para usarla.
    pub raiz: PathBuf,
}

impl Hallado {
    pub fn es(&self, ia: Ia, clase: ClaseDeHallazgo, nombre: &str) -> bool {
        (self.visto.ia, self.visto.clase) == (ia, clase) && self.visto.nombre == nombre
    }
}

/// Un lugar con skills o agentes.
struct Fuente {
    ia: Ia,
    origen: Origen,
    /// Su nombre y si está encendido.
    plugin: Option<(String, bool)>,
    cuenta: bool,
    raiz: Option<PathBuf>,
    rutas: Vec<PathBuf>,
}

fn leer(ruta: &Path) -> Option<String> {
    fs::metadata(ruta).ok().filter(|m| m.is_file() && m.len() <= MAXIMO)?;
    fs::read_to_string(ruta).ok()
}

fn leer_json(ruta: &Path) -> Value {
    leer(ruta).and_then(|t| serde_json::from_str(&nucleo::sin_comentarios(&t)).ok()).unwrap_or_default()
}

/// Lo que cada CLI carga sola, medido con ellas (ADR 0065). Lo demás se lo da Malacate.
fn skill_llega(ia: Ia, origen: Origen, como: Como) -> Llega {
    let sola = match (ia, origen) {
        (Ia::Claude, _) | (Ia::Codex | Ia::OpenCode | Ia::Copilot, Origen::Suya) => true,
        // En Windows trabaja con una carpeta propia.
        (Ia::Antigravity, Origen::Suya | Origen::Plugin) => !cfg!(windows),
        (Ia::Antigravity, _) => !como.encerrada && !cfg!(windows),
        (_, Origen::Compartida) => !como.encerrada,
        // Malacate le apaga los plugins, que también traen ganchos y servidores, menos con Acceso completo.
        (Ia::Codex, Origen::Plugin) => como.libre && !(como.encerrada && cfg!(windows)),
        (_, Origen::Plugin) => false,
    };
    if sola { Llega::Sola } else { Llega::Dada }
}

fn hijos(carpeta: &Path) -> Vec<PathBuf> {
    let mut hijos: Vec<PathBuf> = fs::read_dir(carpeta).into_iter().flatten().flatten().map(|e| e.path()).collect();
    hijos.sort();
    hijos
}

/// Las carpetas de skills que la persona sumó en la configuración de su CLI.
fn sumadas(l: &Lugares, ia: Ia) -> Vec<PathBuf> {
    let (archivos, donde) = match ia {
        Ia::Copilot => (vec![l.copilot.join("settings.json")], "/skillDirectories"),
        Ia::OpenCode => {
            (["config.json", "opencode.json", "opencode.jsonc"].map(|a| l.opencode.join(a)).to_vec(), "/skills/paths")
        }
        Ia::Antigravity => (vec![l.gemini.join("config/skills.json")], "/entries"),
        Ia::Claude | Ia::Codex => return Vec::new(),
    };
    let casa = l.agentes.parent().unwrap_or(&l.agentes);
    let leidos: Vec<Value> = archivos.iter().map(|a| leer_json(a)).collect();
    let dichas = leidos.iter().filter_map(|v| v.pointer(donde)?.as_array()).flatten();
    let ruta = |d: &Value| {
        let dicha = d.as_str().or(d["path"].as_str())?;
        let ruta = dicha.strip_prefix("~/").map_or(PathBuf::from(dicha), |r| casa.join(r));
        // Una relativa depende del proyecto.
        ruta.is_absolute().then_some(ruta)
    };
    dichas.filter_map(ruta).collect()
}

/// `dichos`: los de la cuenta, si su CLI ya contestó.
fn plugins(l: &Lugares, ia: Ia, dichos: &[Complemento]) -> Vec<Plugin> {
    let mut suyos = plugins_de(l, ia);
    for plugin in suyos.iter_mut().filter(|p| p.cuenta) {
        let dicho = dichos.iter().find(|c| c.id == plugin.id());
        plugin.encendido = dicho.map_or(plugin.encendido, |c| c.encendido);
    }
    suyos
}

fn plugins_de(l: &Lugares, ia: Ia) -> Vec<Plugin> {
    match ia {
        Ia::Claude => nucleo::plugins_de_claude(&l.claude),
        Ia::Codex => nucleo::plugins_de_codex(&l.codex, &de_codex(&config_de_codex(l)).1),
        Ia::Copilot => nucleo::plugins_de_copilot(&l.copilot),
        Ia::Antigravity => nucleo::plugins_de_antigravity(&l.gemini.join("config")),
        // OpenCode llama así a otra cosa: programas suyos.
        Ia::OpenCode => Vec::new(),
    }
}

fn config_de_codex(l: &Lugares) -> String {
    leer(&l.codex.join("config.toml")).unwrap_or_default()
}

fn de_plugins(plugins: &[Plugin], ia: Ia, cuales: fn(&Plugin) -> &Vec<PathBuf>) -> Vec<Fuente> {
    let una = |p: &Plugin| Fuente {
        ia,
        origen: Origen::Plugin,
        plugin: Some((p.id(), p.encendido)),
        cuenta: p.cuenta,
        raiz: Some(p.raiz.clone()),
        rutas: cuales(p).clone(),
    };
    plugins.iter().map(una).collect()
}

fn skills_de(l: &Lugares, ia: Ia, plugins: &[Plugin], como: Como) -> Vec<Hallado> {
    let compartidas = l.agentes.join("skills");
    let sueltas = match ia {
        Ia::Claude => vec![(Origen::Suya, l.claude.join("skills"))],
        Ia::Codex => vec![
            (Origen::Suya, l.codex.join("skills")),
            // Las que Codex trae de fábrica.
            (Origen::Suya, l.codex.join("skills/.system")),
            (Origen::Compartida, compartidas),
        ],
        // Las dos últimas solo las lee su CLI, no su app.
        Ia::Antigravity => vec![
            (Origen::Suya, l.gemini.join("config/skills")),
            (Origen::Compartida, compartidas),
            (Origen::Compartida, l.gemini.join("antigravity-cli/skills")),
            (Origen::Compartida, l.gemini.join("skills")),
        ],
        Ia::OpenCode => vec![
            (Origen::Suya, l.opencode.join("skill")),
            (Origen::Suya, l.opencode.join("skills")),
            (Origen::Compartida, l.claude.join("skills")),
            (Origen::Compartida, compartidas),
        ],
        Ia::Copilot => vec![(Origen::Suya, l.copilot.join("skills")), (Origen::Compartida, compartidas)],
    };
    let suelta = |(origen, c): (Origen, PathBuf)| Fuente {
        ia,
        origen,
        plugin: None,
        cuenta: false,
        raiz: None,
        rutas: hijos(&c),
    };
    let de_sumada = |c: PathBuf| Fuente {
        rutas: if c.join("SKILL.md").is_file() { vec![c.clone()] } else { hijos(&c) },
        ..suelta((Origen::Compartida, PathBuf::new()))
    };
    // Las que Claude bajó de la cuenta. Con el mismo nombre, Claude deja la de este equipo.
    let bajadas = nucleo::de_la_cuenta_de_claude(&l.claude, "skills").filter(|_| ia == Ia::Claude);
    let bajadas = bajadas.map(|c| Fuente { cuenta: true, ..suelta((Origen::Suya, c)) });
    let fuentes = sueltas
        .into_iter()
        .map(suelta)
        .chain(sumadas(l, ia).into_iter().map(de_sumada))
        .chain(bajadas)
        .chain(de_plugins(plugins, ia, |p| &p.skills));
    let mut todas: Vec<Hallado> = Vec::new();
    for fuente in fuentes {
        for ruta in &fuente.rutas {
            let Some((nombre, detalle)) = skills::presentacion(ruta) else { continue };
            let suya = hallado((&fuente, como), ClaseDeHallazgo::Skill, nombre, detalle, ruta);
            // La misma en dos carpetas es una sola: vale la primera.
            if !todas.iter().any(|h| h.visto.nombre == suya.visto.nombre) {
                todas.push(suya);
            }
        }
    }
    todas
}

fn agentes_de(l: &Lugares, ia: Ia, plugins: &[Plugin], como: Como) -> Vec<Hallado> {
    let sueltos = match ia {
        Ia::Claude => vec![l.claude.join("agents")],
        Ia::Codex => vec![l.codex.join("agents")],
        Ia::OpenCode => vec![l.opencode.join("agent"), l.opencode.join("agents")],
        Ia::Copilot => vec![l.copilot.join("agents")],
        Ia::Antigravity => Vec::new(),
    };
    let suelto =
        |c: PathBuf| Fuente { ia, origen: Origen::Suya, plugin: None, cuenta: false, raiz: None, rutas: hijos(&c) };
    // Codex no carga los agentes de sus plugins.
    let de_plugins = if ia == Ia::Codex { Vec::new() } else { de_plugins(plugins, ia, |p| &p.agentes) };
    let mut todos = Vec::new();
    for fuente in sueltos.into_iter().map(suelto).chain(de_plugins) {
        for ruta in &fuente.rutas {
            let Some((nombre, detalle)) = agente(ia, ruta) else { continue };
            todos.push(hallado((&fuente, como), ClaseDeHallazgo::Agente, nombre, detalle, ruta));
        }
    }
    todos
}

fn hallado(
    (fuente, como): (&Fuente, Como),
    clase: ClaseDeHallazgo,
    nombre: String,
    detalle: String,
    ruta: &Path,
) -> Hallado {
    let ia = fuente.ia;
    let apodo = fuente.plugin.as_ref().and_then(|(id, _)| id.split('@').next());
    let nombre = apodo.map_or(nombre.clone(), |p| format!("{p}:{nombre}"));
    let llega = match clase {
        _ if fuente.plugin.as_ref().is_some_and(|(_, si)| !si) => Llega::Apagada,
        ClaseDeHallazgo::Skill => skill_llega(ia, fuente.origen, como),
        _ if ia == Ia::OpenCode || (ia, fuente.origen) == (Ia::Copilot, Origen::Plugin) => Llega::NoLlega,
        _ if ia == Ia::Antigravity && cfg!(windows) => Llega::NoLlega,
        _ => Llega::Sola,
    };
    let plugin = fuente.plugin.as_ref().map(|(id, _)| id.clone());
    Hallado {
        visto: EnTuEquipo { ia, clase, nombre, detalle, plugin, llega, ficha: None, cuenta: fuente.cuenta },
        ruta: Some(ruta.into()),
        raiz: fuente.raiz.clone().unwrap_or_else(|| ruta.into()),
    }
}

/// Las instrucciones de la persona para todos sus proyectos. Las carga cada CLI.
fn instrucciones_de(l: &Lugares, ia: Ia) -> Option<Hallado> {
    let candidatas = match ia {
        Ia::Claude => vec![l.claude.join("CLAUDE.md")],
        Ia::Codex => vec![l.codex.join("AGENTS.override.md"), l.codex.join("AGENTS.md")],
        Ia::OpenCode => vec![l.opencode.join("AGENTS.md")],
        Ia::Copilot => vec![l.copilot.join("copilot-instructions.md")],
        Ia::Antigravity => Vec::new(),
    };
    let ruta = candidatas.into_iter().find(|r| leer(r).is_some_and(|t| !t.trim().is_empty()))?;
    let nombre = ruta.file_name()?.to_string_lossy().into_owned();
    let (clase, detalle, llega) = (ClaseDeHallazgo::Instrucciones, String::new(), Llega::Sola);
    let visto = EnTuEquipo { ia, clase, nombre, detalle, plugin: None, llega, ficha: None, cuenta: false };
    Some(Hallado { visto, raiz: ruta.clone(), ruta: Some(ruta) })
}

fn conectores_de(l: &Lugares, ia: Ia, plugins: &[Plugin]) -> Vec<Hallado> {
    let mut todos = Vec::new();
    let mut sumar = |nombre: &str, plugin: Option<&Plugin>, ficha| {
        let nombre: String = nombre.chars().filter(|c| !c.is_control()).take(80).collect();
        let llega = if plugin.is_some_and(|p| !p.encendido) { Llega::Apagada } else { Llega::PorConfigurar };
        let cuenta = plugin.is_some_and(|p| p.cuenta);
        let (clase, detalle, plugin) = (ClaseDeHallazgo::Conector, String::new(), plugin.map(Plugin::id));
        let visto = EnTuEquipo { ia, clase, nombre, detalle, plugin, llega, ficha, cuenta };
        todos.push(Hallado { visto, ruta: None, raiz: PathBuf::new() });
    };
    let archivos = match ia {
        Ia::Claude => vec![(l.claude_json.clone(), "mcpServers")],
        Ia::Antigravity => vec![
            (l.gemini.join("config/mcp_config.json"), "mcpServers"),
            (l.gemini.join("settings.json"), "mcpServers"),
        ],
        Ia::Copilot => vec![(l.copilot.join("mcp-config.json"), "mcpServers")],
        Ia::OpenCode => {
            ["config.json", "opencode.json", "opencode.jsonc"].map(|a| (l.opencode.join(a), "mcp")).to_vec()
        }
        Ia::Codex => Vec::new(),
    };
    for (archivo, donde) in archivos {
        for (nombre, datos) in leer_json(&archivo)[donde].as_object().into_iter().flatten() {
            let ficha = if ia == Ia::OpenCode { de_opencode(nombre, datos) } else { de_json(nombre, datos) };
            sumar(nombre, None, ficha);
        }
    }
    if ia == Ia::Codex {
        de_codex(&config_de_codex(l)).0.into_iter().for_each(|(nombre, ficha)| sumar(&nombre, None, ficha));
    }
    for plugin in plugins {
        plugin.conectores.iter().for_each(|(nombre, datos)| sumar(nombre, Some(plugin), de_json(nombre, datos)));
    }
    todos
}

/// Los plugins enteros: alguno no trae nada que se pueda ver. De los de la cuenta, también los que no han bajado.
fn complementos_de(ia: Ia, plugins: &[Plugin], dichos: &[Complemento]) -> Vec<Hallado> {
    let uno = |id: String, encendido: bool, aqui: bool, detalle: &str, cuenta: bool| {
        let nombre = id.split('@').next().unwrap_or_default().to_string();
        let llega = match (encendido, aqui) {
            (false, _) => Llega::Apagada,
            (true, true) => Llega::Sola,
            (true, false) => Llega::NoLlega,
        };
        let (clase, detalle) = (ClaseDeHallazgo::Complemento, skills::corto(detalle, 300));
        let visto = EnTuEquipo { ia, clase, nombre, detalle, plugin: Some(id), llega, ficha: None, cuenta };
        Hallado { visto, ruta: None, raiz: PathBuf::new() }
    };
    let faltan = dichos.iter().filter(|c| !plugins.iter().any(|p| p.id() == c.id));
    let faltan = faltan.map(|c| uno(c.id.clone(), c.encendido, false, "", true));
    plugins.iter().map(|p| uno(p.id(), p.encendido, true, &p.detalle, p.cuenta)).chain(faltan).collect()
}

/// Todo lo que tiene esa IA en este equipo. `dichos`: los complementos de su cuenta, si su CLI ya contestó.
pub fn buscar(l: &Lugares, ia: Ia, como: Como, dichos: &[Complemento]) -> Vec<Hallado> {
    let plugins = plugins(l, ia, dichos);
    let mut todo: Vec<Hallado> = instrucciones_de(l, ia).into_iter().collect();
    todo.extend(complementos_de(ia, &plugins, dichos));
    todo.extend(skills_de(l, ia, &plugins, como));
    todo.extend(agentes_de(l, ia, &plugins, como));
    todo.extend(conectores_de(l, ia, &plugins));
    todo
}

/// Las suyas que su CLI no carga así como se abre.
pub fn por_dar(l: &Lugares, ia: Ia, como: Como, dichos: &[Complemento]) -> Vec<Hallado> {
    let mut suyas = skills_de(l, ia, &plugins(l, ia, dichos), como);
    suyas.retain(|h| h.visto.llega == Llega::Dada);
    suyas
}

/// Su nombre y para qué sirve. Codex los escribe en TOML; las demás, como una skill.
fn agente(ia: Ia, ruta: &Path) -> Option<(String, String)> {
    let texto = leer(ruta)?;
    let archivo = ruta.file_stem()?.to_string_lossy().trim_end_matches(".agent").to_string();
    let dice = |clave: &str| {
        if ia != Ia::Codex {
            return nucleo::campo(&nucleo::cabecera(&texto).0, clave);
        }
        let linea = texto
            .lines()
            .take_while(|l| !l.starts_with('['))
            .find_map(|l| l.split_once('=').filter(|(n, _)| n.trim() == clave));
        linea.and_then(|(_, v)| serde_json::from_str(v.trim()).ok())
    };
    let termina = ruta.extension().is_some_and(|e| e == if ia == Ia::Codex { "toml" } else { "md" });
    let nombre = skills::corto(&dice("name").unwrap_or(archivo), 64);
    let detalle = skills::corto(&dice("description").unwrap_or_default(), 300);
    (termina && !nombre.is_empty()).then_some((nombre, detalle))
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

/// Sus conectores, y sus plugins con si están encendidos.
type DeCodex = (Vec<(String, Option<FichaConector>)>, Vec<(String, bool)>);

/// Lo justo de TOML para leer sus tablas `mcp_servers` y `plugins`. Lo que no se entiende queda solo con su nombre.
fn de_codex(texto: &str) -> DeCodex {
    #[derive(Default)]
    struct Servidor {
        nombre: String,
        programa: Option<String>,
        argumentos: Option<Vec<String>>,
        variables: Vec<String>,
        dudoso: bool,
    }
    let mut servidores: Vec<Servidor> = Vec::new();
    let mut plugins: Vec<(String, bool)> = Vec::new();
    let mut en_plugin = false;
    // En qué tabla se está: el servidor, y si es su `env`.
    let mut actual: Option<(usize, bool)> = None;
    for linea in texto.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some(tabla) = linea.strip_prefix('[').and_then(|l| l.split(']').next()) {
            (actual, en_plugin) = (None, false);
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
                ["plugins", nombre] => {
                    plugins.push((nombre.to_string(), true));
                    en_plugin = true;
                }
                _ => {}
            }
            continue;
        }
        if en_plugin && let Some(("enabled", dice)) = linea.split_once('=').map(|(n, v)| (n.trim(), v.trim())) {
            plugins.last_mut().into_iter().for_each(|p| p.1 = !dice.starts_with("false"));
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
        (nombre, suya)
    });
    (conectores.collect(), plugins)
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
