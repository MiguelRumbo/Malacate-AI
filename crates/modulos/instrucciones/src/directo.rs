//! Lo que se entiende sin gastar: los agentes y los permisos ya vienen con una forma fija.

use contratos::agentes::{Ficha, Figura};
use contratos::instrucciones::{ClaseDeArchivo, QueDice};
use contratos::permisos::Modo;
use contratos::reparto::Tarea;
use nucleo::{cabecera, campo};
use serde_json::Value;

pub const NOMBRE: usize = 40;

/// Cada cosa que dice el archivo, con sus palabras exactas si las hay.
pub fn entender(ruta: &str, clase: ClaseDeArchivo, texto: &str) -> Vec<(QueDice, String)> {
    match clase {
        ClaseDeArchivo::Agente => {
            agente(ruta, texto).map(|f| (QueDice::Agente(f), String::new())).into_iter().collect()
        }
        ClaseDeArchivo::Permisos => permisos(texto),
        _ => Vec::new(),
    }
}

pub fn agente(ruta: &str, texto: &str) -> Option<Ficha> {
    let (nombre, detalle, cuerpo, herramientas) = if ruta.to_lowercase().ends_with(".toml") {
        let dato = |clave| de_toml(texto, clave);
        (dato("name"), dato("description"), dato("developer_instructions")?, None)
    } else {
        let (lineas, cuerpo) = cabecera(texto);
        let dato = |clave| campo(&lineas, clave);
        // Sin nombre no es un agente: puede ser un texto suelto en esa carpeta.
        (Some(dato("name")?), dato("description"), cuerpo.to_string(), dato("tools"))
    };
    let archivo = ruta.rsplit('/').next()?.rsplit_once('.')?.0;
    let nombre = nombre.unwrap_or(archivo.into());
    let nombre: String = nombre.chars().filter(|c| !c.is_control()).take(NOMBRE).collect();
    let instrucciones = [detalle.unwrap_or_default().trim(), cuerpo.trim()].join("\n\n").trim().to_string();
    if nombre.trim().is_empty() || instrucciones.is_empty() {
        return None;
    }
    Some(Ficha {
        figura: figura(&nombre),
        tarea: tarea(&format!("{nombre} {}", instrucciones.lines().next().unwrap_or_default())),
        // Lo que pida de más el archivo no cuenta: Auto es lo más, y nunca más que quien lo llama.
        modo: if herramientas.is_some_and(|h| solo_mira(&h)) { Modo::Plan } else { Modo::Auto },
        nombre,
        instrucciones,
        ia: None,
    })
}

fn solo_mira(herramientas: &str) -> bool {
    let cambia = ["edit", "write", "bash", "run_command", "replace", "notebook", "*"];
    let herramientas = herramientas.to_lowercase();
    !cambia.iter().any(|c| herramientas.contains(c))
}

/// Siempre la misma para el mismo nombre.
fn figura(nombre: &str) -> Figura {
    use Figura::*;
    let todas = [Estrella, Cuadrado, Circulo, Gota, Hoja, Rombo, Hexagono, Triangulo];
    todas[(crate::huella(nombre) % todas.len() as u64) as usize]
}

/// Por su nombre y su descripción. Solo sirve para el reparto, y la persona la puede cambiar.
fn tarea(texto: &str) -> Tarea {
    let texto = texto.to_lowercase();
    let casos: &[(&[&str], Tarea)] = &[
        (&["review", "revis", "audit"], Tarea::Revisar),
        (&["debug", "depur", "bug"], Tarea::Depurar),
        (&["test", "prueba", "qa"], Tarea::Pruebas),
        (&["document", "docs", "readme"], Tarea::Documentar),
        (&["plan", "archit", "arquit"], Tarea::Planear),
        (&["refactor", "simplif", "reorgan"], Tarea::Reorganizar),
        (&["research", "investig", "explor"], Tarea::Investigar),
        (&["design", "diseñ", "frontend"], Tarea::Diseno),
    ];
    casos.iter().find(|(claves, _)| claves.iter().any(|c| texto.contains(c))).map_or(Tarea::Implementar, |(_, t)| *t)
}

/// Un texto de la primera tabla: `clave = "…"` o entre tres comillas.
fn de_toml(texto: &str, clave: &str) -> Option<String> {
    let mut resto = texto;
    'linea: while !resto.is_empty() {
        let (linea, sigue) = resto.split_once('\n').unwrap_or((resto, ""));
        if linea.trim_start().starts_with('[') {
            return None;
        }
        let Some((nombre, valor)) = linea.split_once('=') else {
            resto = sigue;
            continue;
        };
        let (suya, valor) = (nombre.trim() == clave, valor.trim());
        for comillas in ["\"\"\"", "'''"] {
            if valor.starts_with(comillas) {
                // Lo de adentro puede parecer otra clave.
                let (_, dentro) = resto.split_once(comillas)?;
                let (dentro, despues) = dentro.split_once(comillas)?;
                if suya {
                    return Some(dentro.trim().replace("\\\"", "\""));
                }
                resto = despues.split_once('\n').map_or("", |(_, r)| r);
                continue 'linea;
            }
        }
        if suya {
            let literal = valor.strip_prefix('\'').and_then(|v| v.split('\'').next()).map(String::from);
            return literal.or_else(|| serde_json::from_str(valor).ok());
        }
        resto = sigue;
    }
    None
}

/// Lo que Claude Code tiene prohibido, por preguntar o permitido en `.claude/settings.json`.
fn permisos(texto: &str) -> Vec<(QueDice, String)> {
    let datos: Value = serde_json::from_str(texto).unwrap_or_default();
    let lista = |cual: &str| {
        let reglas = datos["permissions"][cual].as_array().cloned().unwrap_or_default();
        reglas.into_iter().filter_map(|r| r.as_str().map(String::from)).collect::<Vec<_>>()
    };
    let bloqueo = |regla: String, dice: &str| {
        let bloqueo = QueDice::Bloqueo { texto: format!("{dice}: {regla}"), freno: freno(&regla) };
        (bloqueo, regla)
    };
    let prohibe = lista("deny").into_iter().map(|r| bloqueo(r, "Prohibido para Claude Code"));
    let pregunta = lista("ask").into_iter().map(|r| bloqueo(r, "Claude Code debe preguntar"));
    // Uno con comodín abriría más de lo que dice.
    let permite = lista("allow").into_iter().filter_map(|r| {
        let comando = r.strip_prefix("Bash(")?.strip_suffix(')')?.trim().to_string();
        (!comando.is_empty() && !comando.contains('*')).then_some((QueDice::Permiso { comando }, r))
    });
    prohibe.chain(pregunta).chain(permite).collect()
}

/// `Bash(git push:*)` es «git push»; `Read(./secretos/**)`, «secretos/».
fn freno(regla: &str) -> Option<String> {
    let (_, dentro) = regla.strip_suffix(')')?.split_once('(')?;
    let dentro = dentro.strip_prefix("domain:").unwrap_or(dentro);
    let fijo = dentro.split('*').find(|p| p.chars().any(char::is_alphanumeric))?;
    let fijo = fijo.trim_start_matches(['.', '/', '~']).trim_end_matches([':', ' ']);
    // `./.env` pierde su punto con los demás.
    let fijo = if dentro.contains(&format!("/.{fijo}")) || dentro.starts_with(&format!(".{fijo}")) {
        format!(".{fijo}")
    } else {
        fijo.to_string()
    };
    crate::freno_util(&fijo)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_86_lee_los_agentes_de_las_tres() {
        let de = |ruta: &str, texto: &str| agente(ruta, texto).unwrap();
        let claude = de(
            ".claude/agents/r.md",
            "---\nname: code-reviewer\ndescription: Revisa cambios\ntools: Read, Grep\npermissionMode: bypassPermissions\n---\nBusca errores.\n",
        );
        assert_eq!((claude.nombre.as_str(), claude.tarea, claude.modo), ("code-reviewer", Tarea::Revisar, Modo::Plan));
        assert_eq!(claude.instrucciones, "Revisa cambios\n\nBusca errores.");
        let codex = de(
            ".codex/agents/t.toml",
            "name = \"tester\"\ndescription = 'Escribe pruebas'\nmodel = \"x\"\ndeveloper_instructions = \"\"\"\nname = \"otro\"\nPrueba todo.\n\"\"\"\n",
        );
        assert_eq!((codex.nombre.as_str(), codex.tarea, codex.modo), ("tester", Tarea::Pruebas, Modo::Auto));
        assert_eq!(codex.instrucciones, "Escribe pruebas\n\nname = \"otro\"\nPrueba todo.");
        assert!(agente(".claude/agents/README.md", "# Cómo se usan").is_none());
        assert!(agente(".codex/agents/x.toml", "name = \"x\"\n[features]\ndeveloper_instructions = \"y\"").is_none());
    }

    #[test]
    fn rf_86_lee_los_permisos_de_claude_code() {
        let texto = r#"{"permissions":{"deny":["Bash(git push:*)","Read(./.env)","Read(./secretos/**)","WebFetch"],
            "ask":["Bash(npm publish)"],"allow":["Bash(npm test)","Bash(npm run *)","Read"]}}"#;
        let frenos: Vec<Option<String>> = permisos(texto)
            .into_iter()
            .filter_map(|(q, _)| match q {
                QueDice::Bloqueo { freno, .. } => Some(freno),
                _ => None,
            })
            .collect();
        let espera = [Some("git push"), Some(".env"), Some("secretos/"), None, Some("npm publish")];
        assert_eq!(frenos, espera.map(|f| f.map(String::from)));
        let permite: Vec<_> =
            permisos(texto).into_iter().filter(|(q, _)| matches!(q, QueDice::Permiso { .. })).collect();
        assert_eq!(permite, [(QueDice::Permiso { comando: "npm test".into() }, "Bash(npm test)".into())]);
        assert!(permisos("esto no es json").is_empty());
    }
}
