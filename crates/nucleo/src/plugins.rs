//! Los plugins que la persona instaló en cada CLI, y qué trae cada uno. Solo lee.

use crate::{carpetas::ruta_real, sin_comentarios};
use serde_json::{Map, Value};
use std::fs;
use std::path::{Component, Path, PathBuf};

const MAXIMO: u64 = 32 << 20;
/// Dónde puede estar la ficha de un plugin, según para quién se hizo.
const FICHAS: &[&str] =
    &[".claude-plugin/plugin.json", ".codex-plugin/plugin.json", ".plugin/plugin.json", "plugin.json"];

#[derive(Debug, Clone, Default)]
pub struct Plugin {
    pub nombre: String,
    /// El catálogo de donde salió.
    pub tienda: String,
    pub encendido: bool,
    pub raiz: PathBuf,
    /// Carpetas con su `SKILL.md`.
    pub skills: Vec<PathBuf>,
    pub agentes: Vec<PathBuf>,
    /// Sus servidores MCP, como los escribió.
    pub conectores: Map<String, Value>,
}

impl Plugin {
    /// Como lo nombran las CLIs: `metodo@dev-stack`.
    pub fn id(&self) -> String {
        format!("{}@{}", self.nombre, self.tienda)
    }
}

fn leer(ruta: &Path) -> Value {
    let cabe = fs::metadata(ruta).is_ok_and(|m| m.is_file() && m.len() <= MAXIMO);
    let texto = cabe.then(|| fs::read_to_string(ruta).ok()).flatten().unwrap_or_default();
    serde_json::from_str(&sin_comentarios(&texto)).unwrap_or_default()
}

/// Una parte que un plugin declara. Fuera de su carpeta, no.
fn suya(raiz: &Path, dicha: &str) -> Option<PathBuf> {
    let dicha = Path::new(dicha.trim_start_matches("${CLAUDE_PLUGIN_ROOT}").trim_start_matches(['/', '\\']));
    if dicha.components().any(|c| !matches!(c, Component::Normal(_) | Component::CurDir)) {
        return None;
    }
    let ruta = raiz.join(dicha.components().filter(|c| *c != Component::CurDir).collect::<PathBuf>());
    // Un enlace puede llevar a otra parte.
    ruta_real(&ruta).ok().filter(|r| ruta_real(raiz).is_ok_and(|raiz| r.starts_with(raiz)))?;
    Some(ruta)
}

fn textos(valor: &Value) -> Vec<&str> {
    match valor {
        Value::String(t) => vec![t],
        otro => otro.as_array().into_iter().flatten().filter_map(Value::as_str).collect(),
    }
}

fn hijos(carpeta: &Path) -> Vec<PathBuf> {
    let mut hijos: Vec<PathBuf> = fs::read_dir(carpeta).into_iter().flatten().flatten().map(|e| e.path()).collect();
    hijos.sort();
    hijos
}

/// `declara`: su ficha y lo que dice de él su catálogo.
fn abrir(id: &str, encendido: bool, raiz: PathBuf, del_catalogo: &Value) -> Option<Plugin> {
    let (nombre, tienda) = id.rsplit_once('@')?;
    if !raiz.is_dir() {
        return None;
    }
    let ficha = FICHAS.iter().map(|f| leer(&raiz.join(f))).find(Value::is_object).unwrap_or_default();
    let partes = |clase: &str, comun: &'static str| {
        let dichas = [&ficha[clase], &del_catalogo[clase]].into_iter().flat_map(textos);
        let mut partes: Vec<PathBuf> = std::iter::once(comun).chain(dichas).filter_map(|d| suya(&raiz, d)).collect();
        partes.sort();
        partes.dedup();
        partes
    };
    let es_skill = |c: &PathBuf| c.join("SKILL.md").is_file();
    let skills = partes("skills", "skills").into_iter();
    let mut skills: Vec<PathBuf> = skills.flat_map(|c| if es_skill(&c) { vec![c] } else { hijos(&c) }).collect();
    skills.retain(es_skill);
    let agentes = partes("agents", "agents").into_iter();
    let mut agentes: Vec<PathBuf> = agentes.flat_map(|c| if c.is_file() { vec![c] } else { hijos(&c) }).collect();
    agentes.retain(|a| a.is_file() && a.extension().is_some_and(|e| e == "md" || e == "toml"));
    let mut conectores = Map::new();
    let dichos = [&ficha["mcpServers"], &del_catalogo["mcpServers"]];
    let archivos = dichos.into_iter().flat_map(textos).chain([".mcp.json"]);
    let leidos: Vec<Value> = archivos.filter_map(|a| suya(&raiz, a)).map(|a| leer(&a)).collect();
    for juntos in leidos.iter().map(|l| if l["mcpServers"].is_object() { &l["mcpServers"] } else { l }).chain(dichos) {
        let suyos = juntos.as_object().into_iter().flatten().map(|(n, v)| (n.clone(), con_su_raiz(v, &raiz)));
        conectores.extend(suyos);
    }
    for lista in [&mut skills, &mut agentes] {
        lista.sort();
        lista.dedup();
    }
    let (nombre, tienda) = (nombre.into(), tienda.into());
    Some(Plugin { nombre, tienda, encendido, raiz, skills, agentes, conectores })
}

/// Las CLIs cambian esa variable por la carpeta del plugin.
fn con_su_raiz(valor: &Value, raiz: &Path) -> Value {
    match valor {
        Value::String(t) => t.replace("${CLAUDE_PLUGIN_ROOT}", &raiz.to_string_lossy()).into(),
        Value::Array(l) => l.iter().map(|v| con_su_raiz(v, raiz)).collect(),
        Value::Object(o) => o.iter().map(|(n, v)| (n.clone(), con_su_raiz(v, raiz))).collect::<Map<_, _>>().into(),
        otro => otro.clone(),
    }
}

/// `carpeta`: su `~/.claude`.
pub fn plugins_de_claude(carpeta: &Path) -> Vec<Plugin> {
    let puestos = leer(&carpeta.join("settings.json"));
    let instalados = leer(&carpeta.join("plugins/installed_plugins.json"));
    let tiendas = leer(&carpeta.join("plugins/known_marketplaces.json"));
    let abierto = |(id, si): (&String, &Value)| {
        let (nombre, tienda) = id.rsplit_once('@')?;
        let lugar = tiendas[tienda]["installLocation"].as_str().map(Path::new);
        let catalogo = lugar.map(|c| leer(&c.join(".claude-plugin/marketplace.json"))).unwrap_or_default();
        let suyo = catalogo["plugins"].as_array().into_iter().flatten().find(|p| p["name"] == nombre).cloned();
        let suyo = suyo.unwrap_or_default();
        // El de una carpeta de este equipo no se copia: Claude lo lee donde está.
        let en_su_lugar = lugar.filter(|_| tiendas[tienda]["source"]["source"] == "directory");
        let raiz = match (en_su_lugar, suyo["source"].as_str()) {
            (Some(lugar), Some(donde)) => suya(lugar, donde)?,
            _ => instalados["plugins"][id][0]["installPath"].as_str()?.into(),
        };
        abrir(id, *si != Value::Bool(false), raiz, &suyo)
    };
    puestos["enabledPlugins"].as_object().into_iter().flatten().filter_map(abierto).collect()
}

/// Los catálogos que son una carpeta de este equipo. `carpeta`: su `~/.claude`.
pub fn catalogos_de_claude(carpeta: &Path) -> Vec<PathBuf> {
    let tiendas = leer(&carpeta.join("plugins/known_marketplaces.json"));
    let suyas = tiendas.as_object().into_iter().flatten().filter(|(_, t)| t["source"]["source"] == "directory");
    suyas.filter_map(|(_, t)| Some(t["installLocation"].as_str()?.into())).filter(|c: &PathBuf| c.is_dir()).collect()
}

/// `puestos`: los de su `config.toml`, con si están encendidos. `carpeta`: su `~/.codex`.
pub fn plugins_de_codex(carpeta: &Path, puestos: &[(String, bool)]) -> Vec<Plugin> {
    let abierto = |(id, si): &(String, bool)| {
        let (nombre, tienda) = id.rsplit_once('@')?;
        // Una carpeta por versión: vale la última que instaló.
        let versiones = hijos(&suya(&carpeta.join("plugins/cache"), &format!("{tienda}/{nombre}"))?);
        let cuando = |r: &PathBuf| r.metadata().and_then(|m| m.modified()).ok();
        let raiz = versiones.into_iter().filter(|v| v.is_dir()).max_by_key(cuando)?;
        abrir(id, *si, raiz, &Value::Null)
    };
    puestos.iter().filter_map(abierto).collect()
}

/// `carpeta`: su `~/.copilot`.
pub fn plugins_de_copilot(carpeta: &Path) -> Vec<Plugin> {
    let puestos = leer(&carpeta.join("settings.json"));
    let abierto = |(id, si): (&String, &Value)| {
        let (nombre, tienda) = id.rsplit_once('@')?;
        let raiz = suya(&carpeta.join("installed-plugins"), &format!("{tienda}/{nombre}"))?;
        abrir(id, *si != Value::Bool(false), raiz, &Value::Null)
    };
    puestos["enabledPlugins"].as_object().into_iter().flatten().filter_map(abierto).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn poner(raiz: &Path, ruta: &str, dice: &str) {
        let ruta = raiz.join(ruta);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, dice).unwrap();
    }

    fn nombres(rutas: &[PathBuf]) -> Vec<String> {
        rutas.iter().map(|r| r.file_name().unwrap().to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn rf_119_encuentra_lo_que_trae_un_plugin_de_claude() {
        let casa = tempfile::tempdir().unwrap();
        let (raiz, aqui) = (casa.path(), |r: &str| serde_json::json!(casa.path().join(r)));
        poner(raiz, "settings.json", r#"{"enabledPlugins":{"uno@t":true,"dos@t":false,"tres@t":true,"no@t":true}}"#);
        let instalados = serde_json::json!({"plugins": {
            "uno@t": [{"installPath": aqui("p/uno")}], "dos@t": [{"installPath": aqui("p/dos")}],
            "tres@t": [{"installPath": aqui("p/tres")}],
        }});
        poner(raiz, "plugins/installed_plugins.json", &instalados.to_string());
        poner(
            raiz,
            "plugins/known_marketplaces.json",
            &serde_json::json!({"t": {"installLocation": aqui("t")}}).to_string(),
        );
        // Uno sin ficha: sus skills las dice el catálogo.
        let catalogo = r#"{"plugins":[{"name":"tres","strict":false,"skills":["./suelta","../fuera"]}]}"#;
        poner(raiz, "t/.claude-plugin/marketplace.json", catalogo);
        poner(raiz, "p/uno/.claude-plugin/plugin.json", r#"{"name":"uno","skills":"./.claude/skills/"}"#);
        poner(raiz, "p/uno/.claude/skills/a/SKILL.md", "x");
        poner(raiz, "p/uno/skills/b/SKILL.md", "x");
        poner(raiz, "p/uno/skills/sin-ficha/nota.md", "x");
        poner(raiz, "p/uno/agents/revisor.md", "x");
        poner(raiz, "p/uno/.mcp.json", r#"{"mcpServers":{"caja":{"command":"${CLAUDE_PLUGIN_ROOT}/caja.sh"}}}"#);
        poner(raiz, "p/dos/skills/c/SKILL.md", "x");
        poner(raiz, "p/tres/suelta/SKILL.md", "x");
        poner(raiz, "p/fuera/SKILL.md", "x");

        let todos = plugins_de_claude(raiz);
        let ids: Vec<_> = todos.iter().map(|p| (p.id(), p.encendido, nombres(&p.skills))).collect();
        assert_eq!(
            ids,
            [
                ("dos@t".to_string(), false, vec!["c".to_string()]),
                ("tres@t".into(), true, vec!["suelta".into()]),
                ("uno@t".into(), true, vec!["a".into(), "b".into()]),
            ]
        );
        let local = serde_json::json!({"t": {"installLocation": aqui("local"), "source": {"source": "directory"}}});
        poner(raiz, "plugins/known_marketplaces.json", &local.to_string());
        poner(raiz, "local/.claude-plugin/marketplace.json", r#"{"plugins":[{"name":"uno","source":"./uno"}]}"#);
        poner(raiz, "local/uno/skills/en-su-lugar/SKILL.md", "x");
        assert_eq!(nombres(&plugins_de_claude(raiz)[2].skills), ["en-su-lugar"]);
        assert_eq!(catalogos_de_claude(raiz), [raiz.join("local")]);

        assert_eq!(nombres(&todos[2].agentes), ["revisor.md"]);
        let programa = todos[2].conectores["caja"]["command"].as_str().unwrap();
        assert_eq!(Path::new(programa), raiz.join("p/uno/caja.sh"));
    }

    #[test]
    fn rf_119_encuentra_los_de_codex_y_copilot() {
        let casa = tempfile::tempdir().unwrap();
        poner(casa.path(), "plugins/cache/t/uno/1.0.0/skills/a/SKILL.md", "x");
        let puestos = [("uno@t".to_string(), true), ("../../x@t".into(), true), ("falta@t".into(), true)];
        let suyos = plugins_de_codex(casa.path(), &puestos);
        assert_eq!((suyos.len(), nombres(&suyos[0].skills)), (1, vec!["a".to_string()]));

        poner(casa.path(), "settings.json", "// mío\n{\"enabledPlugins\":{\"uno@t\":true}}");
        poner(casa.path(), "installed-plugins/t/uno/skills/b/SKILL.md", "x");
        assert_eq!(nombres(&plugins_de_copilot(casa.path())[0].skills), ["b"]);
    }
}
