//! Un conector inventado, para probar las integraciones sin instalar nada: MALACATE_SIMULADO=1. Es este mismo programa,
//! abierto como cualquier otro conector.

use contratos::capacidades::{Capacidades, FichaConector};
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

pub const ARGUMENTO: &str = "conector-de-prueba";

pub fn atender() {
    let mut salida = std::io::stdout();
    for linea in std::io::stdin().lock().lines().map_while(Result::ok) {
        let mensaje: Value = serde_json::from_str(&linea).unwrap_or_default();
        let Some(id) = mensaje.get("id") else { continue };
        let resultado = match mensaje["method"].as_str() {
            Some("initialize") => json!({"protocolVersion": "2025-06-18", "capabilities": {"tools": {}},
                "serverInfo": {"name": "pedidos", "version": "1"}}),
            Some("tools/list") => {
                let entrada = json!({"type": "object", "properties": {"texto": {"type": "string"}}});
                json!({"tools": [
                    {"name": "buscar_pedidos", "description": "Busca pedidos por fecha o cliente", "inputSchema": entrada},
                    {"name": "crear_pedido", "description": "Crea un pedido nuevo", "inputSchema": entrada},
                ]})
            }
            Some("tools/call") => {
                let texto = "Pedido 1041, Ana, $320\nPedido 1042, Beto, $180\nPedido 1043, Caro, $95";
                json!({"content": [{"type": "text", "text": texto}], "isError": false})
            }
            _ => json!({}),
        };
        let respuesta = json!({"jsonrpc": "2.0", "id": id, "result": resultado});
        if writeln!(salida, "{respuesta}").and_then(|()| salida.flush()).is_err() {
            return;
        }
    }
}

/// Apagado, como cualquiera. Si ya hay alguno, no se agrega.
pub fn poner(capacidades: &dyn Capacidades) {
    let Ok(programa) = std::env::current_exe() else { return };
    let ficha = FichaConector {
        nombre: "Pedidos de prueba".into(),
        para_que: "Inventados, para probar".into(),
        programa: programa.display().to_string(),
        argumentos: vec![ARGUMENTO.into()],
        variables: Vec::new(),
    };
    if capacidades.conectores(0).is_ok_and(|c| c.is_empty()) {
        let _ = capacidades.crear(0, &ficha, &[]);
    }
}

/// Una carpeta personal inventada, con lo que tendría cada CLI: en modo simulado no se lee la de verdad.
pub fn casa(datos: &Path) -> PathBuf {
    let casa = datos.join("casa-inventada");
    let servidores = json!({"mcpServers": {
        "github": {"command": "npx", "args": ["-y", "servidor-github"], "env": {"GITHUB_TOKEN": "x"}},
        "notas": {"type": "http", "url": "https://notas.example/mcp"},
    }, "oauthAccount": {"organizationUuid": "aaaa", "accountUuid": "bbbb"}});
    let suyo = |cual: &str| casa.join(".claude/plugins/cache/equipo").join(cual).display().to_string();
    let instalados = json!({"plugins": {
        "revisor@equipo": [{"installPath": suyo("revisor")}], "viejo@equipo": [{"installPath": suyo("viejo")}],
    }});
    let puestos = json!({"enabledPlugins": {"revisor@equipo": true, "viejo@equipo": false}}).to_string();
    let hoja = |nombre: &str, para: &str| format!("---\nname: {nombre}\ndescription: {para}\n---\nHazlo por partes.\n");
    let revisar = hoja("revisar", "Revisa un cambio antes de entregarlo");
    let planear = hoja("planear", "Parte un encargo en pasos que se pueden comprobar");
    let mut archivos = vec![
        (".claude.json".to_string(), servidores.to_string()),
        (".claude/settings.json".into(), puestos),
        (".claude/plugins/installed_plugins.json".into(), instalados.to_string()),
        (".claude/plugins/cache/equipo/viejo/skills/copiar/SKILL.md".into(), hoja("copiar", "Copia un texto")),
        (
            ".claude/plugins/cache/equipo/revisor/.mcp.json".into(),
            json!({"mcpServers": {"tablero": {"command": "npx", "args": ["-y", "tablero"]}}}).to_string(),
        ),
        (".claude/CLAUDE.md".into(), "Contesta en español.\n".into()),
        (
            ".codex/config.toml".into(),
            "[plugins.\"revisor@equipo\"]\nenabled = true\n[mcp_servers.documentos]\ncommand = \"uvx\"\nargs = [\"documentos\"]\n"
                .into(),
        ),
        (
            ".codex/agents/explorador.toml".into(),
            "name = \"explorador\"\ndescription = \"Busca en el código sin cambiarlo\"\ndeveloper_instructions = \"Solo lee.\"\n"
                .into(),
        ),
        (".claude/skills/recibos/SKILL.md".into(), hoja("Recibos", "Escribe recibos con IVA y folio")),
        // Lo que Claude Code baja de la cuenta.
        (".claude/skills/synced/aaaa_bbbb/manifest.json".into(), "{}".into()),
        (".claude/skills/synced/aaaa_bbbb/actas/SKILL.md".into(), hoja("actas", "Convierte notas de una reunión en un acta")),
        (".claude/plugins/synced/aaaa_bbbb/manifest.json".into(), "{}".into()),
        (".claude/plugins/synced/aaaa_bbbb/marca/.claude-plugin/plugin.json".into(), json!({"name": "marca"}).to_string()),
        (".claude/plugins/synced/aaaa_bbbb/marca/skills/tono/SKILL.md".into(), hoja("tono", "Escribe con el tono de la marca")),
        (".agents/skills/bitacora/SKILL.md".into(), hoja("bitacora", "Anota lo que se decidió y por qué")),
        // El que Codex baja de la cuenta de ChatGPT, y uno de la app de Antigravity.
        (
            ".codex/plugins/cache/openai-curated-remote/tablero/1.0.0/.codex-plugin/plugin.json".into(),
            json!({"name": "tablero", "description": "Lleva los pendientes del equipo en un tablero"}).to_string(),
        ),
        (
            ".codex/plugins/cache/openai-curated-remote/tablero/1.0.0/skills/ordenar/SKILL.md".into(),
            hoja("ordenar", "Ordena los pendientes por urgencia"),
        ),
        (
            ".gemini/config/plugins/calendario/plugin.json".into(),
            json!({"name": "calendario", "description": "Consulta y acomoda tu agenda"}).to_string(),
        ),
        (
            ".gemini/config/plugins/calendario/mcp_config.json".into(),
            json!({"mcpServers": {"agenda": {"serverUrl": "https://agenda.example/mcp"}}}).to_string(),
        ),
        (".gemini/config/plugins/calendario/skills/citas/SKILL.md".into(), hoja("citas", "Busca un hueco para una cita")),
        (".gemini/config/plugins/calendario/agents/organizador.md".into(), hoja("organizador", "Acomoda tu semana")),
        (".gemini/skills/minuta/SKILL.md".into(), hoja("minuta", "Resume una junta en acuerdos")),
        (".config/opencode/agent/probador.md".into(), hoja("probador", "Corre las pruebas y dice qué falló")),
    ];
    for plugin in [".claude/plugins/cache/equipo/revisor", ".codex/plugins/cache/equipo/revisor/1.0.0"] {
        archivos.extend([
            (format!("{plugin}/skills/revisar/SKILL.md"), revisar.clone()),
            (format!("{plugin}/skills/planear/SKILL.md"), planear.clone()),
            (format!("{plugin}/agents/lector.md"), hoja("lector", "Lee un módulo y lo resume")),
        ]);
    }
    for (ruta, texto) in archivos {
        let ruta = casa.join(ruta);
        let _ = ruta.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(ruta, texto));
    }
    casa
}
