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
    }});
    let archivos = [
        (".claude.json", servidores.to_string()),
        (".claude/settings.json", json!({"enabledPlugins": {"revisor@equipo": true}}).to_string()),
        (".codex/config.toml", "[mcp_servers.documentos]\ncommand = \"uvx\"\nargs = [\"documentos\"]\n".into()),
        (
            ".claude/skills/recibos/SKILL.md",
            "---\nname: Recibos\ndescription: Escribe recibos con IVA y folio\n---\nUsa siempre centavos.\n".into(),
        ),
    ];
    for (ruta, texto) in archivos {
        let ruta = casa.join(ruta);
        let _ = ruta.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(ruta, texto));
    }
    casa
}
