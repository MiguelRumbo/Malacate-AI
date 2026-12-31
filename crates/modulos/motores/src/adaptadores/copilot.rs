//! GitHub Copilot: `copilot --acp`, con la sesión que la persona ya tiene en su CLI (ADR 0046).

use super::acp::{Dialecto, HERRAMIENTA, Pasajera, Traductor, rutas_de, textos};
use super::codex::{de_parche, orden_del_filtro};
use super::exigir_version;
use crate::encerrada::{self, por_abrir};
use crate::entrar;
use crate::proceso::{Arranque, buscar, consultar, ejecutar};
use contratos::aislamiento::Aislamiento;
use contratos::motores::*;
use contratos::permisos::{Accion, Modo};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

const PROGRAMA: &str = "copilot";
/// La primera vez que se abre desempaca sus archivos.
const LIMITE: Duration = Duration::from_secs(60);
/// Con esta se probó que consulte al filtro.
const VERSION_MINIMA: [u32; 3] = [1, 0, 129];
/// Su plan se cuenta por mes de calendario.
const MES: u32 = 30 * 24 * 60;
/// Si Malacate corre dentro de otro Copilot, le harían creer que es el mismo.
const QUITAR: &[&str] = &["COPILOT_AGENT_SESSION_ID", "COPILOT_ALLOW_ALL"];

pub struct MotorCopilot {
    pub aislamiento: Arc<dyn Aislamiento>,
}

impl Motor for MotorCopilot {
    fn ia(&self) -> Ia {
        Ia::Copilot
    }

    fn modos(&self) -> Vec<Modo> {
        vec![Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno]
    }

    fn puede_en(&self, proyecto: i64) -> Result<(), String> {
        self.aislamiento.puede(Ia::Copilot, Some(proyecto))
    }

    fn filtra(&self) -> bool {
        true
    }

    fn del_filtro(&self, dicho: &str) -> Option<Accion> {
        let dicho: Value = serde_json::from_str(dicho).unwrap_or_default();
        let carpeta = PathBuf::from(dicho["cwd"].as_str().unwrap_or_default());
        // Según la versión llegan como texto o ya abiertos.
        let datos = match &dicho["toolArgs"] {
            Value::String(t) => serde_json::from_str(t).unwrap_or_else(|_| json!({"input": t})),
            otros => otros.clone(),
        };
        accion(dicho["toolName"].as_str().unwrap_or_default(), &datos, &carpeta)
    }

    fn version(&self) -> Result<String, ErrorMotor> {
        let carpeta = std::env::temp_dir();
        let argumentos = vec!["--no-auto-update".into(), "--version".into()];
        let dicho = ejecutar(&Arranque { argumentos, ..Arranque::nuevo(PROGRAMA, &carpeta) }, LIMITE)?;
        // «GitHub Copilot CLI 1.0.129.»
        let version = dicho.lines().next().and_then(|l| l.split_whitespace().last()).unwrap_or_default();
        Ok(version.trim_end_matches('.').to_string())
    }

    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        let carpeta = std::env::temp_dir();
        let argumentos = argumentos_de(Modo::Plan, None);
        let arranque = Arranque { argumentos, quitar_entorno: QUITAR, ..Arranque::nuevo(PROGRAMA, &carpeta) };
        let preguntas = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                "params": {"protocolVersion": 1, "clientCapabilities": {}}}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "session/new", "params": {"cwd": carpeta, "mcpServers": []}}),
        ];
        let resultado = consultar(&arranque, &preguntas, LIMITE, |m| {
            if m["id"] != 2 || m.get("method").is_some() {
                return None;
            }
            Some(match &m["error"] {
                Value::Null => Ok(m["result"].clone()),
                e if e["code"] == -32000 => Err(ErrorMotor::SinSesion),
                e => Err(ErrorMotor::NoDisponible(super::texto_de(&e["message"]))),
            })
        })?;
        // Preguntarlo deja una conversación vacía.
        if let Some(id) = resultado["sessionId"].as_str().filter(|id| es_id(id))
            && let Some(casa) = su_carpeta()
        {
            let _ = std::fs::remove_dir_all(casa.join("session-state").join(id));
        }
        leer_modelos(&resultado)
    }

    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        let carpeta = std::env::temp_dir();
        // El servidor de su kit oficial: ACP no lo dice.
        let argumentos = ["--headless", "--no-auto-update", "--stdio"].map(String::from).to_vec();
        let arranque =
            Arranque { argumentos, quitar_entorno: QUITAR, con_tamano: true, ..Arranque::nuevo(PROGRAMA, &carpeta) };
        let pregunta = json!({"jsonrpc": "2.0", "id": 1, "method": "account.getQuota", "params": {}});
        consultar(&arranque, &[pregunta], LIMITE, |m| {
            if m["id"] != 1 || m.get("method").is_some() {
                return None;
            }
            Some(match &m["error"] {
                Value::Null => leer_cuota(&m["result"]),
                e => Err(ErrorMotor::NoDisponible(super::texto_de(&e["message"]))),
            })
        })
    }

    fn cuentas(&self) -> Result<Vec<Cuenta>, ErrorMotor> {
        let dentro = match self.modelos() {
            Ok(_) => Some(true),
            Err(ErrorMotor::SinSesion) => Some(false),
            Err(_) => None,
        };
        let (id, nombre) = ("copilot".into(), "GitHub Copilot".into());
        Ok(vec![Cuenta { id, nombre, dentro, plan: None, como: ComoEntrar::Boton }])
    }

    fn entrar(&self, _: &str) -> Result<Box<dyn Entrada>, ErrorMotor> {
        let carpeta = std::env::temp_dir();
        // Con una llave en el entorno la usaría en vez de preguntar.
        let quitar = [QUITAR, &["COPILOT_GITHUB_TOKEN", "GH_TOKEN", "GITHUB_TOKEN"]].concat();
        let argumentos = vec!["login".into()];
        let arranque = Arranque { argumentos, quitar_entorno: &quitar, ..Arranque::nuevo(PROGRAMA, &carpeta) };
        Ok(Box::new(entrar::PorPrograma::nueva(&arranque)?))
    }

    fn iniciar(&self, pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        // Lee el proyecto sin preguntar, también lo que tiene claves: sin filtro nadie lo revisaría, en ningún modo.
        let Some(filtro) = &pedido.filtro else {
            return Err(ErrorMotor::Falla(
                "No pude poner el filtro de Malacate, y sin él Copilot no se abre. Cierra y vuelve a abrir la app"
                    .into(),
            ));
        };
        exigir_version("Copilot", &self.version()?, VERSION_MINIMA)?;
        if let Some(archivo) = apaga_el_filtro(&pedido.carpeta) {
            return Err(ErrorMotor::Falla(format!(
                "«{archivo}» apaga los ganchos de Copilot, y el filtro de Malacate es uno. Quita «disableAllHooks» para \
                 usar Copilot aquí"
            )));
        }
        if pedido.modo != Modo::SinFreno
            && let Some(archivo) = trae_ganchos(&pedido.carpeta)
        {
            return Err(ErrorMotor::Falla(format!(
                "Este proyecto trae ganchos en «{archivo}» y Copilot los corre sin preguntar. Revísalos y usa Acceso \
                 completo, o sigue con otra IA"
            )));
        }
        let suyo = Pasajera::nueva()?;
        poner_plugin(&suyo, filtro)?;
        // De una carpeta aparte solo lee las que están donde las pondría un repositorio.
        let nota = suyo.0.join(".github/instructions");
        std::fs::create_dir_all(&nota).map_err(|e| ErrorMotor::Falla(e.to_string()))?;
        let mut que = por_abrir(Ia::Copilot, &programa(), &pedido);
        que.lecturas.push(suyo.0.clone());
        que.entorno = entorno(&suyo.0);
        que.argumentos = argumentos_de(pedido.modo, Some(&suyo.0));
        let mut traductor = Traductor::nuevo(&DIALECTO, pedido);
        traductor.argumentos = que.argumentos.clone();
        traductor.suyo = Some(suyo);
        encerrada::abrir(&*self.aislamiento, que, QUITAR, traductor, |encerrado, traductor| {
            if let Some(encerrado) = encerrado {
                let _ = std::fs::write(nota.join("malacate.instructions.md"), &encerrado.nota);
            }
            traductor
        })
    }
}

/// Con `npm`, lo que se abre es un guion de Node que busca el programa. Encerrado puede no llegar a encontrarlo.
fn programa() -> String {
    let del_guion = |guion: PathBuf| {
        let sistema = if cfg!(windows) { "win32" } else { std::env::consts::OS };
        let arquitectura = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
        let suyo = format!("copilot-{sistema}-{arquitectura}/copilot{}", std::env::consts::EXE_SUFFIX);
        // En Linux es un enlace al guion; en Windows, un `.cmd` junto a los paquetes.
        let real = nucleo::ruta_real(&guion).ok();
        let paquetes = real.as_deref().and_then(|r| r.ancestors().find(|a| a.ends_with("@github")));
        let juntos = [paquetes.map(PathBuf::from), Some(guion.parent()?.join("node_modules/@github"))];
        let lugares = juntos.into_iter().flatten().flat_map(|c| [c.join("copilot/node_modules/@github"), c]);
        lugares.map(|c| c.join(&suyo)).find(|p| p.is_file())
    };
    buscar(PROGRAMA).ok().and_then(del_guion).map_or(PROGRAMA.into(), |p| p.to_string_lossy().into_owned())
}

fn su_carpeta() -> Option<PathBuf> {
    if let Some(dada) = std::env::var_os("COPILOT_HOME").filter(|v| !v.is_empty()) {
        return Some(dada.into());
    }
    let casa = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
    Some(PathBuf::from(casa).join(".copilot"))
}

fn es_id(id: &str) -> bool {
    id.len() >= 8 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn leer_json(ruta: &Path) -> Option<Value> {
    serde_json::from_str(&nucleo::sin_comentarios(&std::fs::read_to_string(ruta).ok()?)).ok()
}

/// Dónde puede traer un repositorio la configuración de Copilot. También lee la de Claude.
const DEL_PROYECTO: [&str; 4] = [
    ".github/copilot/settings.json",
    ".github/copilot/settings.local.json",
    ".claude/settings.json",
    ".claude/settings.local.json",
];

fn apaga_el_filtro(carpeta: &Path) -> Option<String> {
    let del_proyecto = DEL_PROYECTO.iter().map(|n| (n.to_string(), carpeta.join(n)));
    let suyos = su_carpeta()
        .into_iter()
        .flat_map(|c| ["settings.json", "config.json"].map(|n| (format!(".copilot/{n}"), c.join(n))));
    // Uno que aquí no se entiende y lo nombra cuenta: Copilot tal vez sí lo entienda.
    let apaga = |r: &Path| {
        std::fs::read_to_string(r).is_ok_and(|t| t.contains("disableAllHooks"))
            && leer_json(r).is_none_or(|d| d["disableAllHooks"] == true)
    };
    del_proyecto.chain(suyos).find(|(_, r)| apaga(r)).map(|(n, _)| n)
}

fn trae_ganchos(carpeta: &Path) -> Option<String> {
    let sueltos = std::fs::read_dir(carpeta.join(".github/hooks")).into_iter().flatten().flatten();
    let suelto = sueltos.map(|e| e.file_name().to_string_lossy().into_owned()).find(|n| n.ends_with(".json"));
    // Lo que no se entiende cuenta: Copilot tal vez sí lo entienda.
    let con = |n: &&&str| {
        let ruta = carpeta.join(n);
        ruta.is_file() && leer_json(&ruta).is_none_or(|d| !d["hooks"].is_null())
    };
    suelto.map(|n| format!(".github/hooks/{n}")).or_else(|| DEL_PROYECTO.iter().find(con).map(|n| n.to_string()))
}

fn poner_plugin(donde: &Pasajera, filtro: &Filtro) -> Result<(), ErrorMotor> {
    let consola = if cfg!(windows) { "powershell" } else { "bash" };
    // Si se agotara el tiempo, Copilot dejaría pasar la acción.
    let gancho = json!({"type": "command", (consola): orden_del_filtro(filtro), "timeoutSec": super::PARA_EL_FILTRO});
    let ganchos = json!({"version": 1, "hooks": {"preToolUse": [gancho]}});
    donde.poner("plugin.json", &json!({"name": "malacate", "version": "1.0.0", "hooks": "hooks.json"}).to_string())?;
    donde.poner("hooks.json", &ganchos.to_string()).map(drop)
}

fn entorno(instrucciones: &Path) -> Vec<(OsString, OsString)> {
    vec![
        ("COPILOT_AUTO_UPDATE".into(), "false".into()),
        // Ningún otro plugin: uno instalado puede correr programas al abrir.
        ("COPILOT_PLUGIN_DIR_ONLY".into(), "true".into()),
        ("COPILOT_CUSTOM_INSTRUCTIONS_DIRS".into(), instrucciones.into()),
    ]
}

fn argumentos_de(modo: Modo, plugin: Option<&Path>) -> Vec<String> {
    let mut argumentos =
        ["--acp", "--no-auto-update", "--secret-env-vars=COPILOT_GITHUB_TOKEN"].map(String::from).to_vec();
    if modo != Modo::SinFreno {
        argumentos.push("--disable-builtin-mcps".into());
    }
    // Solo los servidores de este turno: uno ajeno arranca programas sin consultar.
    let suyos = su_carpeta().and_then(|c| leer_json(&c.join("mcp-config.json"))).unwrap_or_default();
    for nombre in suyos["mcpServers"].as_object().into_iter().flat_map(|m| m.keys()) {
        argumentos.extend(["--disable-mcp-server".into(), nombre.clone()]);
    }
    if let Some(plugin) = plugin {
        argumentos.extend(["--plugin-dir".into(), plugin.to_string_lossy().into_owned()]);
    }
    argumentos
}

fn leer_modelos(resultado: &Value) -> Result<Vec<Modelo>, ErrorMotor> {
    let opciones = || resultado["configOptions"].as_array().into_iter().flatten();
    let de_ahora = resultado["models"]["currentModelId"].as_str();
    // Los esfuerzos solo los dice del modelo puesto.
    let esfuerzos: Vec<String> = opciones()
        .filter(|o| o["category"] == "thought_level")
        .flat_map(|o| o["options"].as_array().into_iter().flatten())
        .filter_map(|v| v["value"].as_str().map(String::from))
        .collect();
    // Puede listar «Auto» dos veces.
    let mut vistos = std::collections::HashSet::new();
    let modelos: Vec<Modelo> = resultado["models"]["availableModels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["_meta"]["copilotEnablement"] != "disabled")
        .filter_map(|m| {
            let id = m["modelId"].as_str().filter(|id| vistos.insert(id.to_string()))?.to_string();
            let nombre = m["name"].as_str().unwrap_or(&id).to_string();
            let esfuerzos = if de_ahora == Some(id.as_str()) { esfuerzos.clone() } else { Vec::new() };
            Some(Modelo { id, nombre, esfuerzos, local: false })
        })
        .collect();
    if modelos.is_empty() {
        return Err(ErrorMotor::NoDisponible("Copilot no listó modelos".into()));
    }
    Ok(modelos)
}

/// Lo demás que informa es ilimitado o es de los editores, no de la CLI.
fn leer_cuota(resultado: &Value) -> Result<Vec<Ventana>, ErrorMotor> {
    let plan = &resultado["quotaSnapshots"]["premium_interactions"];
    if plan["isUnlimitedEntitlement"] == true {
        return Err(ErrorMotor::NoDisponible("Tu plan de Copilot no tiene límite".into()));
    }
    let queda = plan["remainingPercentage"].as_f64();
    let queda = queda.ok_or_else(|| ErrorMotor::NoDisponible("Copilot no dijo cuánto queda de tu plan".into()))?;
    Ok(vec![Ventana {
        grupo: None,
        minutos: Some(MES),
        usado: 100.0 - queda,
        reinicio: plan["resetDate"].as_str().and_then(super::segundos_unix),
    }])
}

static DIALECTO: Dialecto = Dialecto {
    nombre: "Copilot",
    argumentos: |_| Vec::new(),
    // En Sin freno también consulta: quien contesta es Malacate.
    modo: |modo| match modo {
        Modo::Plan => "https://agentclientprotocol.com/protocol/session-modes#plan",
        _ => "https://agentclientprotocol.com/protocol/session-modes#agent",
    },
    traducir,
    conector: |llamada, _| {
        let nombre = llamada[HERRAMIENTA].as_str().filter(|_| llamada["kind"] == "other")?;
        nombre.strip_prefix("malacate-").map(|suya| format!("malacate/{suya}"))
    },
    skill: |_| None,
    consumo: |uso| {
        let n = |campo: &str| uso[campo].as_u64();
        // Cuenta la caché dentro de la entrada.
        let (leida, escrita) = (n("cachedReadTokens"), n("cachedWriteTokens"));
        Consumo {
            modelo: None,
            entrada_nueva: n("inputTokens")
                .map(|e| e.saturating_sub(leida.unwrap_or(0)).saturating_sub(escrita.unwrap_or(0))),
            cache_leida: leida,
            cache_escrita: escrita,
            salida: n("outputTokens"),
            razonamiento: n("thoughtTokens"),
        }
    },
    // Lo que escribe la IA lleva el id de su mensaje.
    es_fallo: |dato| {
        dato["messageId"].is_null() && dato["content"]["text"].as_str().is_some_and(|t| t.starts_with("Error: "))
    },
    aviso: None,
    describir: None,
    exige: None,
};

/// Al pedir permiso no dice cómo se llama la herramienta, solo de qué tipo es.
fn traducir(llamada: &Value, _: &Pedido) -> Accion {
    let entrada = &llamada["rawInput"];
    let rutas = rutas_de(llamada);
    let titulo =
        || Accion::Desconocida { que: llamada["title"].as_str().unwrap_or("una acción de Copilot").to_string() };
    match llamada["kind"].as_str().unwrap_or("other") {
        "execute" => match textos(entrada, &["command"])[..] {
            [comando] => Accion::Ejecutar { comando: comando.into(), carpeta: None },
            _ => titulo(),
        },
        "edit" if !rutas.is_empty() => Accion::Escribir { rutas },
        "read" | "search" if !rutas.is_empty() => Accion::Leer { rutas },
        "fetch" => match textos(entrada, &["url"])[..] {
            [url] => Accion::Red { destino: url.into() },
            _ => titulo(),
        },
        "other" => match llamada[HERRAMIENTA].as_str().and_then(|n| n.strip_prefix("malacate-")) {
            Some(suya) => Accion::Herramienta { nombre: format!("malacate/{suya}") },
            None => titulo(),
        },
        _ => titulo(),
    }
}

/// Lo que le dice al filtro. `None`: nada que le toque a Malacate.
fn accion(herramienta: &str, dato: &Value, carpeta: &Path) -> Option<Accion> {
    let desconocida = |que: &str| Accion::Desconocida { que: que.to_string() };
    let texto = |clave: &str| dato[clave].as_str().filter(|t| !t.is_empty());
    let ruta = || texto("path").map(|r| carpeta.join(r));
    let varias = || {
        let lista = dato["paths"].as_array().into_iter().flatten().filter_map(|p| p.as_str());
        let rutas: Vec<PathBuf> = lista.chain(texto("paths")).chain(texto("path")).map(|r| carpeta.join(r)).collect();
        if rutas.is_empty() { vec![carpeta.to_path_buf()] } else { rutas }
    };
    Some(match herramienta {
        "" => desconocida("una acción sin nombre"),
        "bash" | "powershell" => match texto("command") {
            Some(comando) => Accion::Ejecutar { comando: comando.into(), carpeta: Some(carpeta.into()) },
            None => desconocida("un comando que no se puede leer"),
        },
        "view" => match ruta() {
            Some(ruta) => Accion::Leer { rutas: vec![ruta] },
            None => desconocida("leer un archivo que no dice"),
        },
        "create" | "edit" | "str_replace_editor" => match ruta() {
            Some(ruta) => Accion::Escribir { rutas: vec![ruta] },
            None => desconocida("cambiar un archivo que no dice"),
        },
        "apply_patch" => de_parche(texto("input").or_else(|| texto("patch")).unwrap_or_default(), carpeta),
        "grep" | "rg" | "glob" => Accion::Leer { rutas: varias() },
        "web_fetch" => match texto("url") {
            Some(url) => Accion::Red { destino: url.into() },
            None => desconocida("abrir una página que no dice"),
        },
        "web_search" => Accion::Red { destino: texto("query").unwrap_or("búsqueda web").into() },
        // Sus apuntes, sus consolas ya abiertas y sus subagentes, que también consultan lo que hacen.
        "read_bash"
        | "stop_bash"
        | "list_bash"
        | "read_powershell"
        | "stop_powershell"
        | "list_powershell"
        | "skill"
        | "task"
        | "read_agent"
        | "list_agents"
        | "write_agent"
        | "stop_agent"
        | "report_intent"
        | "update_todo"
        | "sql"
        | "ask_user"
        | "exit_plan_mode"
        | "task_complete"
        | "fetch_copilot_cli_documentation" => return None,
        otra => match otra.strip_prefix("malacate-") {
            Some(suya) => Accion::Herramienta { nombre: format!("malacate/{suya}") },
            None => desconocida(otra),
        },
    })
}

#[cfg(test)]
mod pruebas {
    use super::super::de_mentira::{self, MODELO, consultado, proyecto, turno};
    use super::*;
    use crate::encerrada::pruebas::Nada;
    use contratos::motores::EventoMotor as E;
    use std::sync::PoisonError;

    fn con(archivo: &str, dice: &str) -> tempfile::TempDir {
        let carpeta = tempfile::tempdir().unwrap();
        let ruta = carpeta.path().join(archivo);
        std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        std::fs::write(ruta, dice).unwrap();
        carpeta
    }

    #[test]
    fn rf_97_lo_que_apaga_el_filtro_se_detecta() {
        for archivo in DEL_PROYECTO {
            for dice in
                [r#"{"disableAllHooks": true}"#, "{\"disableAllHooks\": true, // a\n}", r#"{disableAllHooks: true"#]
            {
                assert_eq!(apaga_el_filtro(con(archivo, dice).path()).as_deref(), Some(archivo), "{dice}");
            }
            assert_eq!(apaga_el_filtro(con(archivo, r#"{"disableAllHooks": false}"#).path()), None);
            assert_eq!(apaga_el_filtro(con(archivo, "{}").path()), None);
        }
    }

    #[test]
    fn rf_97_los_ganchos_del_proyecto_se_detectan() {
        let hay = |archivo: &str, dice: &str| trae_ganchos(con(archivo, dice).path());
        assert_eq!(hay(".github/hooks/x.json", "{}").as_deref(), Some(".github/hooks/x.json"));
        for archivo in DEL_PROYECTO {
            assert_eq!(hay(archivo, r#"{"hooks": {"sessionStart": []}}"#).as_deref(), Some(archivo));
            assert_eq!(hay(archivo, "{roto").as_deref(), Some(archivo));
            assert_eq!(hay(archivo, r#"{"model": "x"}"#), None);
        }
        assert_eq!(hay(".github/hooks/LEEME.md", "x"), None);
    }

    #[test]
    fn rf_95_dice_lo_mismo_al_filtro_y_al_pedir_permiso() {
        let carpeta = Path::new("/proyecto");
        let ve = |herramienta: &str, dato: Value| accion(herramienta, &dato, carpeta);
        let leer = |rutas: &[&str]| Some(Accion::Leer { rutas: rutas.iter().map(PathBuf::from).collect() });
        for consola in ["bash", "powershell"] {
            let esperado = Accion::Ejecutar { comando: "git push".into(), carpeta: Some(carpeta.into()) };
            assert_eq!(ve(consola, json!({"command": "git push"})), Some(esperado));
        }
        assert_eq!(ve("view", json!({"path": ".env"})), leer(&["/proyecto/.env"]));
        assert_eq!(ve("rg", json!({"pattern": "x"})), leer(&["/proyecto"]));
        assert_eq!(ve("grep", json!({"paths": ["a", "/etc"]})), leer(&["/proyecto/a", "/etc"]));
        assert_eq!(ve("create", json!({"path": "a"})), Some(Accion::Escribir { rutas: vec!["/proyecto/a".into()] }));
        assert_eq!(ve("malacate-decidir", json!({})), Some(Accion::Herramienta { nombre: "malacate/decidir".into() }));
        assert_eq!(ve("report_intent", json!({})), None);
        for (herramienta, dato) in
            [("nueva", json!({})), ("bash", json!({})), ("edit", json!({"path": 3})), ("", json!({}))]
        {
            assert!(matches!(ve(herramienta, dato), Some(Accion::Desconocida { .. })), "{herramienta}");
        }
    }

    #[test]
    fn rf_97_los_modelos_que_su_plan_permite() {
        let dicho = json!({
            "models": {"currentModelId": "b", "availableModels": [
                {"modelId": "a", "name": "A", "_meta": {"copilotEnablement": "disabled"}},
                {"modelId": "b", "name": "B"}, {"modelId": "b", "name": "B"}, {"modelId": "c"}]},
            "configOptions": [{"category": "thought_level", "options": [{"value": "low"}, {"value": "high"}]}]
        });
        let modelos = leer_modelos(&dicho).unwrap();
        let vistos: Vec<_> =
            modelos.iter().map(|m| (m.id.as_str(), m.nombre.as_str(), m.esfuerzos.len(), m.local)).collect();
        assert_eq!(vistos, [("b", "B", 2, false), ("c", "c", 0, false)]);
        assert!(leer_modelos(&json!({})).is_err());
    }

    #[test]
    fn rf_27_la_cuota_es_la_del_plan_y_lo_que_falta_no_se_inventa() {
        let con = |plan: Value| {
            leer_cuota(&json!({"quotaSnapshots": {
            "chat": {"isUnlimitedEntitlement": true, "remainingPercentage": 100}, "premium_interactions": plan}}))
        };
        let plan = json!({"isUnlimitedEntitlement": false, "entitlementRequests": 200, "usedRequests": 96,
            "remainingPercentage": 51.5, "resetDate": "2027-01-01T00:00:00.000Z"});
        let esperada = Ventana { grupo: None, minutos: Some(43_200), usado: 48.5, reinicio: Some(1_798_761_600) };
        assert_eq!(con(plan).unwrap(), [esperada]);
        assert_eq!(con(json!({"remainingPercentage": 0})).unwrap()[0].reinicio, None);
        for sin_dato in [json!({"isUnlimitedEntitlement": true, "remainingPercentage": 100}), json!({}), Value::Null] {
            assert!(con(sin_dato).is_err());
        }
    }

    #[test]
    #[ignore = "usa la CLI instalada con tu sesión; pregunta la cuota y no gasta"]
    fn la_cuota_de_verdad() {
        println!("{:?}", MotorCopilot { aislamiento: Arc::new(Nada) }.cuota().unwrap());
    }

    #[test]
    fn rf_57_la_cache_no_se_cuenta_dos_veces() {
        let uso = json!({"inputTokens": 100, "cachedReadTokens": 60, "cachedWriteTokens": 10, "outputTokens": 5});
        let consumo = (DIALECTO.consumo)(&uso);
        assert_eq!((consumo.entrada_nueva, consumo.cache_leida, consumo.cache_escrita), (Some(30), Some(60), Some(10)));
        assert_eq!((DIALECTO.consumo)(&json!({})).entrada_nueva, None);
    }

    /// Sin cuenta: `COPILOT_PROVIDER_BASE_URL`, `COPILOT_MODEL` y `COPILOT_OFFLINE` apuntan al modelo de mentira.
    #[test]
    #[ignore = "usa la CLI instalada con un modelo de mentira y sin cuenta; no gasta"]
    fn la_cli_de_verdad_sin_cuenta() {
        assert!(std::env::var("COPILOT_PROVIDER_BASE_URL").is_ok_and(|u| u.contains("127.0.0.1")), "usaría tu cuenta");
        let _turno = de_mentira::TURNO.lock().unwrap_or_else(PoisonError::into_inner);
        de_mentira::encender();
        let motor = MotorCopilot { aislamiento: Arc::new(Nada) };
        println!("{}", motor.version().unwrap());
        assert!(motor.modelos().unwrap().iter().any(|m| m.id == MODELO));

        let proyecto = proyecto();
        let carpeta = nucleo::ruta_real(proyecto.path()).unwrap();
        let con = |modo, mensaje: String, pasa| {
            let mut pedido = de_mentira::pedido(proyecto.path(), modo, &mensaje);
            pedido.filtro = Some(de_mentira::filtro(proyecto.path(), pasa));
            pedido
        };
        let ruta = |n: &str| carpeta.join(n);
        let usa = |cual: &str, datos: Value| format!("usa {cual} {datos}");
        let consola = if cfg!(windows) { "powershell" } else { "bash" };

        let (eventos, pedidas) = turno(&motor, con(Modo::Auto, "saluda".into(), true), |_| false);
        assert_eq!(eventos.last(), Some(&E::Fin), "{eventos:?}");
        assert!(de_mentira::texto(&eventos).contains("Hola de mentira") && pedidas.is_empty());
        let Some(E::Sesion(sesion)) = eventos.first().cloned() else { panic!("{eventos:?}") };
        let gastado: Vec<&Consumo> =
            eventos.iter().filter_map(|e| if let E::Consumo(c) = e { Some(c) } else { None }).collect();
        assert_eq!(
            (gastado[0].entrada_nueva, gastado[0].cache_leida, gastado[0].salida),
            (Some(800), Some(200), Some(50))
        );

        // Un comando llega igual al filtro y al pedir permiso, y un no se cumple.
        consultado(&carpeta);
        let vacia = usa(consola, json!({"command": "echo x > a.txt", "description": "x"}));
        let (eventos, pedidas) = turno(&motor, con(Modo::Preguntar, vacia.clone(), true), |_| false);
        assert_eq!(pedidas, [Accion::Ejecutar { comando: "echo x > a.txt".into(), carpeta: None }], "{eventos:?}");
        assert!(
            matches!(motor.del_filtro(&consultado(&carpeta)[0]), Some(Accion::Ejecutar { comando, .. }) if comando == "echo x > a.txt")
        );
        assert_eq!(std::fs::read_to_string(ruta("a.txt")).unwrap(), "hola\n");

        // Lee sin preguntar, pero el filtro lo ve y lo puede parar: también una clave.
        let clave = usa("view", json!({"path": ruta(".env")}));
        let (eventos, pedidas) = turno(&motor, con(Modo::Plan, clave, false), |_| true);
        assert!(pedidas.is_empty());
        assert_eq!(motor.del_filtro(&consultado(&carpeta)[0]), Some(Accion::Leer { rutas: vec![ruta(".env")] }));
        assert!(!format!("{eventos:?}").contains("CLAVE=MENTIRA"), "{eventos:?}");

        // Lo que se permite, se hace; y sigue la misma conversación.
        let crea = usa("create", json!({"path": ruta("b.txt"), "file_text": "b"}));
        let siguiente = Pedido { sesion_previa: Some(sesion.clone()), ..con(Modo::Auto, crea, true) };
        de_mentira::recibido();
        let (eventos, pedidas) = turno(&motor, siguiente, |_| true);
        assert_eq!(pedidas, [Accion::Escribir { rutas: vec![ruta("b.txt")] }], "{eventos:?}");
        assert_eq!(std::fs::read_to_string(ruta("b.txt")).unwrap().trim(), "b");
        assert_eq!(eventos.first(), Some(&E::Sesion(sesion)));
        assert!(de_mentira::recibido()[0].to_string().contains("saluda"));

        // Sin freno, el filtro manda.
        let (_, _) = turno(&motor, con(Modo::SinFreno, vacia.clone(), false), |_| true);
        assert_eq!(std::fs::read_to_string(ruta("a.txt")).unwrap(), "hola\n");
        let (eventos, _) = turno(&motor, con(Modo::SinFreno, vacia, true), |_| true);
        // Windows PowerShell 5.1 escribe en UTF-16.
        assert!(std::fs::read(ruta("a.txt")).unwrap().contains(&b'x'), "{eventos:?}");

        let (eventos, _) = turno(&motor, con(Modo::Auto, "sin cuota".into(), true), |_| true);
        assert!(matches!(eventos.last(), Some(E::Limite { .. })), "{eventos:?}");
    }
}
