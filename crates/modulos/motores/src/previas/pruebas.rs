use super::*;
use nucleo::rusqlite::Connection;
use serde_json::{Value, json};
use std::fs;

fn lineas(archivo: &Path, todas: &[Value]) {
    fs::create_dir_all(archivo.parent().unwrap()).unwrap();
    fs::write(archivo, todas.iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap();
}

/// La persona, y lo que siguió.
fn contada(una: &[Intercambio]) -> Vec<(String, Vec<String>)> {
    let parte = |d: &Dicha| match d {
        Dicha::Texto(t) => t.clone(),
        Dicha::Accion(a) => format!("[{a}]"),
    };
    una.iter().map(|i| (i.persona.clone(), i.partes.iter().map(parte).collect())).collect()
}

fn asi(dice: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    dice.iter().map(|(p, r)| ((*p).into(), r.iter().map(|r| (*r).into()).collect())).collect()
}

const ID: &str = "11111111-aaaa-4bbb-8ccc-000000000001";

fn persona(id: &str, padre: Option<&str>, dice: impl Into<Value>) -> Value {
    json!({"type": "user", "uuid": id, "parentUuid": padre, "cwd": "/casa/tienda", "timestamp": "2026-12-30T10:00:00.000Z",
        "message": {"role": "user", "content": dice.into()}})
}

fn claude_dice(id: &str, padre: &str, bloque: Value) -> Value {
    json!({"type": "assistant", "uuid": id, "parentUuid": padre, "cwd": "/casa/tienda", "timestamp": "2026-12-30T10:00:05.000Z",
        "message": {"role": "assistant", "model": "claude-opus-5-5", "content": [bloque]}})
}

fn texto(t: &str) -> Value {
    json!({"type": "text", "text": t})
}

fn uso(comando: &str) -> Value {
    json!({"type": "tool_use", "id": "t", "name": "Bash", "input": {"command": comando}})
}

#[test]
fn rf_118_claude_cuenta_solo_lo_que_se_dijo_y_por_donde_quedo() {
    let raiz = tempfile::tempdir().unwrap();
    let mut con_cambio = persona("u3", Some("a2"), "Ahora en azul");
    con_cambio["cwd"] = "/casa/tienda/web".into();
    con_cambio["timestamp"] = "2026-12-31T09:00:00.000Z".into();
    let mut resumen = persona("r", Some("a1"), "Esta sesión continúa de otra");
    resumen["isCompactSummary"] = true.into();
    let mut lateral = persona("x1", None, "Encargo del ayudante");
    lateral["isSidechain"] = true.into();
    let mut salida = persona("s1", Some("a1"), json!([{"type": "tool_result", "content": "sk-ant-secreto"}]));
    salida["toolUseResult"] = json!({"stdout": "mucho"});
    lineas(
        &raiz.path().join("-casa-tienda").join(format!("{ID}.jsonl")),
        &[
            json!({"type": "queue-operation", "operation": "enqueue"}),
            persona(
                "u1",
                None,
                json!([texto("<system-reminder>hoy es martes</system-reminder>"), texto("Pinta el botón")]),
            ),
            json!({"type": "attachment", "uuid": "at", "parentUuid": "u1"}),
            // Dos a la vez: la salida cuelga de la primera, y la segunda queda en otra rama.
            claude_dice("a1", "at", uso("ls\n-la")),
            claude_dice("a1b", "at", uso("cat boton.css")),
            salida,
            claude_dice("a1c", "s1", texto("Quedó rojo.")),
            lateral,
            // Se arrepintió de este mensaje y lo escribió de otra forma.
            persona("u2", Some("a1c"), "En verde"),
            claude_dice("a2v", "u2", texto("Quedó verde.")),
            resumen,
            persona(
                "u2b",
                Some("a1c"),
                "<command-message>revisar</command-message><command-name>/revisar</command-name><command-args>el botón</command-args>",
            ),
            persona("u2c", Some("u2b"), "<local-command-stdout>nada</local-command-stdout>"),
            claude_dice("a2", "u2c", texto("Revisado.")),
            json!({"type": "ai-title", "aiTitle": "El color del botón"}),
            con_cambio,
            claude_dice("a3", "u3", texto("Quedó azul.")),
            json!({"type": "attachment", "uuid": "q", "parentUuid": "a3", "attachment": {"type": "queued_command", "prompt": "Más claro"}}),
            claude_dice("a4", "q", texto("Quedó celeste.")),
        ],
    );
    // Sin nada de la persona, de un ayudante, y con un nombre que no es de conversación.
    lineas(&raiz.path().join("-casa-tienda/22222222-aaaa.jsonl"), &[json!({"type": "summary", "summary": "Vacía"})]);
    lineas(&raiz.path().join(format!("-casa-tienda/{ID}/subagents/agent-1.jsonl")), &[persona("z", None, "Ayuda")]);

    let todas = claude::todas(raiz.path());
    let esperada = Previa {
        id: ID.into(),
        titulo: "El color del botón".into(),
        carpetas: vec!["/casa/tienda".into(), "/casa/tienda/web".into()],
        movida: nucleo::cuando_fue("2026-12-31T09:00:00").unwrap(),
    };
    assert_eq!(todas, std::slice::from_ref(&esperada));
    let (previa, dichas) = claude::una(raiz.path(), ID).unwrap();
    assert_eq!(previa, esperada);
    assert_eq!(
        contada(&dichas),
        asi(&[
            ("Pinta el botón", &["[Bash: ls]", "[Bash: cat boton.css]", "Quedó rojo."]),
            ("/revisar el botón", &["Revisado."]),
            ("Ahora en azul", &["Quedó azul."]),
            ("Más claro", &["Quedó celeste."]),
        ])
    );
    assert_eq!(dichas[0].modelo.as_deref(), Some("claude-opus-5-5"));
    for mal in ["../../../etc/passwd", "33333333-no-esta"] {
        assert!(claude::una(raiz.path(), mal).is_err());
    }
}

#[test]
fn rf_118_codex_da_su_lista_y_quita_las_de_malacate() {
    let hilo = |id: &str, de: &str| {
        json!({"id": id, "name": null, "preview": "Arregla\nel cobro", "cwd": "/casa/tienda", "originator": de, "updatedAt": 1_798_704_910,
            "parentThreadId": null, "ephemeral": false})
    };
    let mut ayudante = hilo("h3", "codex_cli_rs");
    ayudante["parentThreadId"] = "h1".into();
    let datos = json!({"data": [hilo("h1", "codex_cli_rs"), hilo("h2", "malacate"), ayudante], "nextCursor": "b"});
    let (todas, sigue) = codex::leer_lista(&datos);
    let esperada = Previa {
        id: "h1".into(),
        titulo: "Arregla el cobro".into(),
        carpetas: vec!["/casa/tienda".into()],
        movida: 1_798_704_910_000,
    };
    assert_eq!((todas, sigue.as_deref()), (vec![esperada.clone()], Some("b")));

    let mut completa = hilo("h1", "codex_cli_rs");
    completa["turns"] = json!([{"startedAt": 5, "items": [
        {"type": "userMessage", "content": [{"type": "text", "text": "Arregla el cobro"}, {"type": "localImage", "path": "/a.png"}]},
        {"type": "reasoning", "summary": ["pienso"]},
        {"type": "commandExecution", "command": "/bin/bash -lc 'ls'", "aggregatedOutput": "secreto"},
        {"type": "agentMessage", "text": "Listo."}]}]);
    let (previa, dichas) = codex::leer_una(&json!({"thread": completa})).unwrap();
    assert_eq!((previa, dichas[0].cuando), (esperada, 5000));
    assert_eq!(contada(&dichas), asi(&[("Arregla el cobro", &["[comando: ls]", "Listo."])]));
    assert_eq!(codex::leer_una(&json!({"thread": null})), None);
}

#[test]
fn rf_118_opencode_se_lee_de_su_base_sin_tocarla() {
    let raiz = tempfile::tempdir().unwrap();
    let base = raiz.path().join("opencode.db");
    assert_eq!(opencode::todas(&base), Ok(Vec::new()), "no la usa");
    let c = Connection::open(&base).unwrap();
    c.execute_batch(
        r#"CREATE TABLE session (id TEXT, parent_id TEXT, title TEXT, directory TEXT, time_updated INTEGER, revert TEXT);
        CREATE TABLE message (id TEXT, session_id TEXT, time_created INTEGER, data TEXT);
        CREATE TABLE part (id TEXT, message_id TEXT, data TEXT);
        INSERT INTO session VALUES ('ses_1', NULL, 'El cobro', '/casa/tienda', 9, '{"messageID":"m3"}'),
            ('ses_2', 'ses_1', 'Ayudante', '/casa/tienda', 9, NULL), ('ses_3', NULL, 'Vacía', '/casa/tienda', 9, NULL);
        INSERT INTO message VALUES ('m1', 'ses_1', 7, '{"role":"user"}'),
            ('m2', 'ses_1', 8, '{"role":"assistant","modelID":"kimi","path":{"cwd":"/casa/otra"}}'),
            ('m3', 'ses_1', 9, '{"role":"user"}'), ('x', 'ses_2', 9, '{"role":"user"}');
        INSERT INTO part VALUES ('p1', 'm1', '{"type":"text","text":"Arregla el cobro"}'),
            ('p2', 'm1', '{"type":"text","synthetic":true,"text":"archivo completo"}'),
            ('p3', 'm2', '{"type":"tool","tool":"bash","state":{"input":{"command":"ls"},"output":"secreto"}}'),
            ('p4', 'm2', '{"type":"text","text":"Listo."}'), ('p5', 'm3', '{"type":"text","text":"Me arrepentí"}');"#,
    )
    .unwrap();
    drop(c);
    let antes = fs::read(&base).unwrap();
    let esperada = Previa {
        id: "ses_1".into(),
        titulo: "El cobro".into(),
        carpetas: vec!["/casa/tienda".into(), "/casa/otra".into()],
        movida: 9,
    };
    assert_eq!(opencode::todas(&base), Ok(vec![esperada.clone()]));
    let (previa, dichas) = opencode::una(&base, "ses_1").unwrap();
    assert_eq!((previa, dichas[0].modelo.as_deref()), (esperada, Some("kimi")));
    assert_eq!(contada(&dichas), asi(&[("Arregla el cobro", &["[bash: ls]", "Listo."])]));
    assert!(opencode::una(&base, "ses_2").is_err() && opencode::una(&base, "nada").is_err());
    assert_eq!(fs::read(&base).unwrap(), antes);
    // Una versión con otra forma lo dice, no se inventa una lista vacía.
    Connection::open(&base).unwrap().execute_batch("ALTER TABLE session RENAME COLUMN directory TO donde").unwrap();
    assert!(opencode::todas(&base).is_err());
}

#[test]
fn rf_118_copilot_se_lee_de_su_carpeta() {
    let raiz = tempfile::tempdir().unwrap();
    let evento =
        |clase: &str, data: Value| json!({"type": clase, "timestamp": "2026-12-30T10:00:00.000Z", "data": data});
    lineas(
        &raiz.path().join(ID).join("events.jsonl"),
        &[
            evento("session.start", json!({"context": {"cwd": "/casa/tienda"}})),
            evento("user.message", json!({"content": "Arregla el cobro", "transformedContent": "<fecha/> Arregla"})),
            evento("user.message", json!({"content": "instrucciones de una skill", "source": "skill-pdf"})),
            evento(
                "assistant.message",
                json!({"model": "gpt", "content": "Voy.", "toolRequests": [{"name": "bash", "arguments": {"command": "ls"}}]}),
            ),
            evento("assistant.message", json!({"content": "soy ayudante", "parentToolCallId": "t"})),
            evento("tool.execution_complete", json!({"result": "secreto"})),
            evento("session.context_changed", json!({"cwd": "/casa/otra"})),
        ],
    );
    fs::write(raiz.path().join(ID).join("workspace.yaml"), "id: x\nname: \"El cobro\"\n").unwrap();
    fs::create_dir(raiz.path().join(".session-operation-locks")).unwrap();
    fs::create_dir(raiz.path().join("44444444-vacia")).unwrap();
    let todas = copilot::todas(raiz.path());
    assert_eq!(todas.len(), 1);
    assert_eq!((todas[0].titulo.as_str(), todas[0].carpetas.len()), ("El cobro", 2));
    let (_, dichas) = copilot::una(raiz.path(), ID).unwrap();
    assert_eq!(contada(&dichas), asi(&[("Arregla el cobro", &["Voy.", "[bash: ls]"])]));
    assert!(copilot::una(raiz.path(), "../fuera").is_err());
}

/// Con lo que dejaron las CLIs instaladas: `HOME`, `CODEX_HOME` y los demás dicen dónde.
#[test]
#[ignore = "lee las conversaciones de este equipo"]
fn rf_118_las_de_verdad() {
    use contratos::motores::Motor;
    let aislamiento = || std::sync::Arc::new(crate::encerrada::pruebas::Nada);
    let motores: [Box<dyn Motor>; 4] = [
        Box::new(crate::MotorClaude { aislamiento: aislamiento() }),
        Box::new(crate::MotorCodex { aislamiento: aislamiento() }),
        Box::new(crate::MotorOpenCode::nuevo(aislamiento())),
        Box::new(crate::MotorCopilot { aislamiento: aislamiento() }),
    ];
    for motor in motores {
        let todas = motor.previas().unwrap().unwrap();
        println!("{}: {}", motor.ia(), todas.len());
        for p in todas.iter().take(2) {
            println!("  {p:?}\n  {:?}", contada(&motor.previa(&p.id).unwrap().1));
        }
    }
}
