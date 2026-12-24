//! Servidor MCP mínimo por entrada y salida estándar, con una herramienta que devuelve un texto fijo.

use serde_json::{Value, json};
use std::io::{BufRead, Write};

pub fn atender(entrada: impl BufRead, mut salida: impl Write, respuesta: &str) -> std::io::Result<()> {
    for linea in entrada.lines() {
        let Ok(mensaje) = serde_json::from_str::<Value>(&linea?) else { continue };
        // Las notificaciones no llevan id y no se contestan.
        let Some(id) = mensaje.get("id") else { continue };
        let resultado = match mensaje["method"].as_str() {
            Some("initialize") => json!({
                "protocolVersion": mensaje["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"),
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "malacate", "version": env!("CARGO_PKG_VERSION")},
            }),
            Some("ping") => json!({}),
            Some("tools/list") => json!({"tools": [{
                "name": "delegar",
                "description": "Pide a otra IA que haga una tarea y devuelve su respuesta.",
                "inputSchema": {
                    "type": "object",
                    "properties": {"tarea": {"type": "string", "description": "Qué debe hacer"}},
                    "required": ["tarea"],
                },
            }]}),
            Some("tools/call") if mensaje["params"]["name"] == "delegar" => {
                json!({"content": [{"type": "text", "text": respuesta}]})
            }
            _ => {
                let error = json!({"code": -32601, "message": "No existe"});
                writeln!(salida, "{}", json!({"jsonrpc": "2.0", "id": id, "error": error}))?;
                salida.flush()?;
                continue;
            }
        };
        writeln!(salida, "{}", json!({"jsonrpc": "2.0", "id": id, "result": resultado}))?;
        salida.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn presenta_y_atiende_su_herramienta() {
        let entrada = r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
esto no es json
{"jsonrpc":"2.0","id":"a","method":"tools/list"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"delegar","arguments":{"tarea":"x"}}}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"borrar"}}"#;
        let mut salida = Vec::new();
        atender(entrada.as_bytes(), &mut salida, "SEÑAL").unwrap();
        let lineas: Vec<Value> =
            String::from_utf8(salida).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(lineas.len(), 4);
        assert_eq!(lineas[1]["result"]["tools"][0]["name"], "delegar");
        assert_eq!(lineas[1]["id"], "a");
        assert_eq!(lineas[2]["result"]["content"][0]["text"], "SEÑAL");
        assert_eq!(lineas[3]["error"]["code"], -32601);
    }
}
