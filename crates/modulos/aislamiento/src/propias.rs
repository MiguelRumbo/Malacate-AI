//! Lo que cada IA necesita ver de sí misma para funcionar: su sesión y sus gustos. Nada de los otros proyectos.

#[cfg(target_os = "linux")]
use crate::linux::{Propio, fijos};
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
    pub clave: &'static [(&'static str, &'static str)],
}

#[cfg(target_os = "linux")]
impl Propias {
    pub fn ninguna() -> Self {
        Self { propios: Vec::new(), clave: &[] }
    }
}

/// Con qué nombre guarda en Git. De su configuración no entra nada más: puede llevar llaves o lanzar programas.
pub fn identidad(casa: &Path) -> Option<String> {
    let dice = |clave: &str| {
        let salida =
            Command::new("git").args(["config", "--global", "--get", clave]).current_dir(casa).output().ok()?;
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
        Ia::Antigravity => &[],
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
    }
}

/// Si la persona apuntó su IA a otro servidor, ese también es suyo.
pub fn servidor_propio(ia: Ia) -> Option<(String, u16)> {
    let dicho = match ia {
        Ia::Claude => env::var("ANTHROPIC_BASE_URL"),
        Ia::Codex => env::var("OPENAI_BASE_URL"),
        Ia::Antigravity => return None,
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
    sesion_previa: Option<&str>,
) -> io::Result<Propias> {
    match ia {
        Ia::Claude => claude(casa, casa_propia, guarda, carpeta),
        Ia::Codex => codex(casa, casa_propia, guarda, sesion_previa),
        Ia::Antigravity => antigravity(casa, guarda, de_agy),
    }
}

fn de_su_lugar(variable: &str, casa: &Path, comun: &str) -> PathBuf {
    env::var_os(variable).filter(|v| !v.is_empty()).map_or_else(|| casa.join(comun), PathBuf::from)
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
    let sesion = real.join(".credentials.json");
    if sesion.is_file() {
        propios.push(Propio::Escribe { real: sesion, dentro: dentro.join(".credentials.json") });
    }
    if let Some(nombre) = carpeta_de_claude(carpeta) {
        let suya = real.join("projects").join(&nombre);
        fs::create_dir_all(&suya)?;
        propios.push(Propio::Escribe { real: suya, dentro: dentro.join("projects").join(nombre) });
    }
    Ok(Propias { propios, clave: &[] })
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
    propios.extend(fijos(Path::new("/dev/null/no"), &dentro, guarda, &["rules", "hooks.json", "plugins"])?);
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
    Ok(Propias { propios, clave: &[] })
}

/// Una conversación que empezó antes del encierro está con las demás: se copia solo esa.
fn traer_conversacion(de: &Path, a: &Path, id: &str) -> io::Result<()> {
    let mut pendientes = vec![de.to_path_buf()];
    while let Some(actual) = pendientes.pop() {
        for entrada in fs::read_dir(&actual).into_iter().flatten().flatten() {
            let ruta = entrada.path();
            if entrada.file_type().is_ok_and(|t| t.is_dir()) {
                pendientes.push(ruta);
            } else if entrada.file_name().to_string_lossy().contains(id) {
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
    let clave = &[("service", "gemini"), ("username", "antigravity")];
    Ok(Propias { propios, clave })
}

/// Donde guarda sus conversaciones y su sesión, en la carpeta personal de verdad y en la de mentira.
fn lugares(ia: Ia, casa: &Path, casa_propia: &Path) -> Option<(PathBuf, PathBuf)> {
    match ia {
        Ia::Claude => Some((de_su_lugar("CLAUDE_CONFIG_DIR", casa, ".claude"), casa_propia.join(".claude"))),
        Ia::Codex => Some((de_su_lugar("CODEX_HOME", casa, ".codex"), casa_propia.join(".codex"))),
        Ia::Antigravity => None,
    }
}

/// Una conversación que siguió encerrada, para retomarla sin bloqueo.
pub fn devolver_conversacion(ia: Ia, casa: &Path, casa_propia: &Path, id: &str) -> io::Result<()> {
    let limpia = id.len() >= 8 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let Some((real, propia)) = lugares(ia, casa, casa_propia).filter(|_| limpia) else { return Ok(()) };
    let donde = if ia == Ia::Codex { "sessions" } else { "projects" };
    traer_conversacion(&propia.join(donde), &real.join(donde), id)
}

/// Lo que en Windows no se puede montar en otra ruta: la IA trabaja con una carpeta suya, y su sesión va y viene.
#[cfg(any(windows, all(test, target_os = "linux")))]
pub mod copiada {
    use super::*;

    /// Cuántos archivos de gustos de la persona se copian como mucho.
    const ARCHIVOS: usize = 2_000;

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

    /// Devuelve las variables que le dicen dónde está lo suyo.
    pub fn preparar(
        ia: Ia,
        casa: &Path,
        casa_propia: &Path,
        carpeta: &Path,
        sesion_previa: Option<&str>,
    ) -> io::Result<Vec<(OsString, OsString)>> {
        let Some((real, propia)) = lugares(ia, casa, casa_propia) else { return Ok(Vec::new()) };
        nucleo::crear_carpeta(&propia)?;
        igualar_sesion(ia, casa, casa_propia)?;
        let (gustos, ajenos, conversaciones, variable): (&[&str], &[&str], _, _) = match ia {
            Ia::Claude => (
                &["CLAUDE.md", "commands", "agents", "skills", "rules", "output-styles"],
                &["settings.json", "settings.local.json", "hooks", "plugins"],
                "projects",
                "CLAUDE_CONFIG_DIR",
            ),
            _ => (
                &["AGENTS.md", "AGENTS.override.md", "prompts", "skills"],
                &["rules", "hooks.json", "plugins"],
                "sessions",
                "CODEX_HOME",
            ),
        };
        // Lo que dejó el turno anterior no manda en este.
        for nombre in gustos.iter().chain(ajenos) {
            let suyo = propia.join(nombre);
            let _ = if suyo.is_dir() { fs::remove_dir_all(suyo) } else { fs::remove_file(suyo) };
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
        } else {
            let config = fs::read_to_string(real.join("config.toml")).unwrap_or_default();
            escribir_privado(&propia.join("config.toml"), sin_servidores(&config).as_bytes())?;
        }
        if let Some(id) = sesion_previa.filter(|s| s.len() >= 8) {
            traer_conversacion(&real.join(conversaciones), &propia.join(conversaciones), id)?;
        }
        Ok(vec![(variable.into(), propia.into())])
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
}

#[cfg(test)]
mod pruebas {
    use super::*;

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
    fn rf_90_en_windows_la_sesion_renovada_no_se_pierde_ni_la_copia_manda() {
        let raiz = tempfile::tempdir().unwrap();
        let (casa, propia) = (raiz.path().join("casa"), raiz.path().join("propia"));
        let (real, copia) = (casa.join(".codex/auth.json"), propia.join(".codex/auth.json"));
        fs::create_dir_all(real.parent().unwrap()).unwrap();
        let con = |dia: u8, llave: &str| format!("{{\"last_refresh\":\"2026-01-{dia:02}\",\"k\":\"{llave}\"}}");
        fs::write(&real, con(1, "vieja")).unwrap();
        let preparar = || copiada::preparar(Ia::Codex, &casa, &propia, Path::new("/p"), None).unwrap();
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
}
