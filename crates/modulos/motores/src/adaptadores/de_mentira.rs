//! Un modelo de mentira para probar las CLI de verdad sin gastar: contesta como Ollama y como cualquiera compatible con
//! OpenAI, o como Gemini o Anthropic. El último renglón del mensaje que dice «usa <herramienta> {json}» pide esa herramienta.

use contratos::motores::*;
use contratos::permisos::{Accion, Modo};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

static ABIERTO: AtomicBool = AtomicBool::new(false);
pub const MODELO: &str = "mentira:1b";
/// Lo que recibió, para mirar qué le mandó la CLI.
static RECIBIDO: Mutex<Vec<Value>> = Mutex::new(Vec::new());
/// Las pruebas con las CLI van de una en una: comparten el servidor y la carpeta personal.
pub static TURNO: Mutex<()> = Mutex::new(());

pub fn recibido() -> Vec<Value> {
    std::mem::take(&mut *RECIBIDO.lock().unwrap())
}

/// En el puerto de Ollama, que es donde Malacate busca.
pub fn encender() {
    static ENCENDIDO: OnceLock<()> = OnceLock::new();
    ENCENDIDO.get_or_init(|| {
        let escucha = TcpListener::bind(("127.0.0.1", 11_434)).expect("el puerto 11434 está ocupado");
        thread::spawn(move || {
            for tubo in escucha.incoming().flatten() {
                thread::spawn(move || atender(tubo));
            }
        });
    });
}

fn atender(mut tubo: TcpStream) -> Option<()> {
    let mut lector = BufReader::new(tubo.try_clone().ok()?);
    let mut linea = String::new();
    lector.read_line(&mut linea).ok()?;
    let ruta = linea.split(' ').nth(1)?.to_string();
    let mut largo = 0;
    loop {
        linea.clear();
        lector.read_line(&mut linea).ok()?;
        if let Some((nombre, valor)) = linea.split_once(':')
            && nombre.eq_ignore_ascii_case("content-length")
        {
            largo = valor.trim().parse().ok()?;
        }
        if linea.trim().is_empty() {
            break;
        }
    }
    let mut cuerpo = vec![0; largo];
    lector.read_exact(&mut cuerpo).ok()?;
    let cuerpo: Value = serde_json::from_slice(&cuerpo).unwrap_or_default();
    let (codigo, tipo, dice) = contestar(&ruta, &cuerpo);
    let cabeza = format!(
        "HTTP/1.1 {codigo} x\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        dice.len()
    );
    tubo.write_all(cabeza.as_bytes()).and_then(|()| tubo.write_all(dice.as_bytes())).ok()
}

fn contestar(ruta: &str, cuerpo: &Value) -> (u16, &'static str, String) {
    let json = |v: Value| (200, "application/json", v.to_string());
    match ruta {
        "/api/tags" => return json(json!({"models": [{"name": MODELO}, {"name": "grande:cloud"}]})),
        "/api/show" => {
            let ficha = json!({"capabilities": ["completion", "tools"], "model_info": {"x.context_length": 32_768}});
            return json(ficha);
        }
        // Como Ollama: hasta que lo abren no dice con cuánto espacio.
        "/api/ps" => {
            let abiertos =
                if ABIERTO.load(SeqCst) { json!([{"name": MODELO, "context_length": 24_000}]) } else { json!([]) };
            return json(json!({"models": abiertos}));
        }
        "/api/generate" => {
            ABIERTO.store(true, SeqCst);
            return json(json!({"model": MODELO, "done": true, "done_reason": "load"}));
        }
        r if r.ends_with("/models") => return json(json!({"data": [{"id": MODELO, "object": "model"}]})),
        r if r.contains("/count_tokens") => return json(json!({"input_tokens": 10})),
        r if r.contains("/v1/messages") => return como_anthropic(cuerpo),
        r if r.ends_with("/responses") => return como_codex(cuerpo),
        r if r.contains("enerateContent") => return como_gemini(r, cuerpo),
        r if r.contains("/v1beta/") => return json(json!({"models": []})),
        r if r.ends_with("/chat/completions") => {}
        _ => return (404, "application/json", "{}".into()),
    }
    RECIBIDO.lock().unwrap().push(cuerpo.clone());
    let mensajes = cuerpo["messages"].as_array().cloned().unwrap_or_default();
    let ultimo = mensajes.last().cloned().unwrap_or_default();
    let dicho = match &ultimo["content"] {
        Value::String(t) => t.clone(),
        partes => {
            partes.as_array().into_iter().flatten().filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join("\n")
        }
    };
    if dicho.contains("sin cuota") {
        let error = json!({"error": {"message": "You exceeded your current quota", "code": "insufficient_quota"}});
        return (429, "application/json", error.to_string());
    }
    let ofrece = |cual: &str| cuerpo["tools"].as_array().into_iter().flatten().any(|t| t["function"]["name"] == cual);
    let pide = dicho
        .lines()
        .rev()
        // Copilot escribe el modo delante.
        .find_map(|l| l[l.find("usa ")? + 4..].trim().split_once(' '))
        .filter(|(cual, _)| ultimo["role"] == "user" && ofrece(cual));
    let (dice, fin) = match pide {
        Some((cual, datos)) => {
            static VEZ: Mutex<u32> = Mutex::new(0);
            let mut vez = VEZ.lock().unwrap();
            *vez += 1;
            let llamada = json!({"index": 0, "id": format!("llamada_{vez}"), "type": "function",
                "function": {"name": cual, "arguments": datos}});
            (json!({"role": "assistant", "content": null, "tool_calls": [llamada]}), "tool_calls")
        }
        None => {
            let texto = if ultimo["role"] == "user" { "Hola de mentira".into() } else { format!("Listo: {dicho}") };
            (json!({"role": "assistant", "content": texto}), "stop")
        }
    };
    let uso = json!({"prompt_tokens": 1_000, "completion_tokens": 50, "total_tokens": 1_050,
        "prompt_tokens_details": {"cached_tokens": 200}, "completion_tokens_details": {"reasoning_tokens": 10}});
    let con = |opciones: Value, uso: Value| {
        json!({"id": "x", "object": "chat.completion.chunk", "created": 1, "model": MODELO, "choices": opciones,
            "usage": uso})
    };
    if cuerpo["stream"] != true {
        let opcion = json!([{"index": 0, "message": dice, "finish_reason": fin}]);
        return json(con(opcion, uso));
    }
    let pedazos = [
        con(json!([{"index": 0, "delta": dice, "finish_reason": null}]), Value::Null),
        con(json!([{"index": 0, "delta": {}, "finish_reason": fin}]), Value::Null),
        con(json!([]), uso),
    ];
    let mut salida: String = pedazos.iter().map(|p| format!("data: {p}\n\n")).collect();
    salida.push_str("data: [DONE]\n\n");
    (200, "text/event-stream", salida)
}

/// Lo que pide el último mensaje, si se ofrece esa herramienta.
fn pide(dicho: &str, herramientas: &Value) -> Option<(String, Value)> {
    let ofrece = |cual: &str| herramientas.as_array().into_iter().flatten().any(|t| t["name"] == cual);
    dicho.lines().rev().find_map(|l| {
        let (cual, datos) = l[l.find("usa ")? + 4..].split_once(' ')?;
        let datos = serde_json::Deserializer::from_str(datos).into_iter::<Value>().next()?.ok()?;
        ofrece(cual).then(|| (cual.to_string(), datos))
    })
}

fn renglones(eventos: &[Value]) -> String {
    eventos.iter().map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap_or_default())).collect()
}

fn textos(partes: &Value) -> String {
    match partes {
        Value::String(t) => t.clone(),
        otras => {
            let suyos = otras.as_array().into_iter().flatten().filter_map(|p| p["text"].as_str());
            suyos.collect::<Vec<_>>().join("\n")
        }
    }
}

/// Lo que tarda en contestar un texto: da tiempo de agregarle algo mientras.
const PIENSA: Duration = Duration::from_millis(1_500);

fn como_anthropic(cuerpo: &Value) -> (u16, &'static str, String) {
    RECIBIDO.lock().unwrap().push(cuerpo.clone());
    let mensajes = cuerpo["messages"].as_array().cloned().unwrap_or_default();
    let ultimo = mensajes.iter().rev().find(|m| m["role"] == "user").cloned().unwrap_or_default();
    let respondio = ultimo["content"].as_array().into_iter().flatten().any(|p| p["type"] == "tool_result");
    let pide = pide(&textos(&ultimo["content"]), &cuerpo["tools"]).filter(|_| !respondio);
    let id = format!("toolu_{}", mensajes.len());
    let (bloque, trozo, fin) = match &pide {
        Some((cual, datos)) => (
            json!({"type": "tool_use", "id": id, "name": cual, "input": {}}),
            json!({"type": "input_json_delta", "partial_json": datos.to_string()}),
            "tool_use",
        ),
        None => {
            thread::sleep(PIENSA);
            (json!({"type": "text", "text": ""}), json!({"type": "text_delta", "text": "Hola de mentira"}), "end_turn")
        }
    };
    let uso = json!({"input_tokens": 1_000, "output_tokens": 50, "cache_read_input_tokens": 0,
        "cache_creation_input_tokens": 0});
    let mensaje = |contenido: Value, fin: Value| {
        json!({"id": "msg_1", "type": "message", "role": "assistant", "model": cuerpo["model"], "content": contenido,
            "stop_reason": fin, "stop_sequence": null, "usage": uso})
    };
    if cuerpo["stream"] != true {
        let entero = json!([{"type": "text", "text": "Hola de mentira"}]);
        return (200, "application/json", mensaje(entero, "end_turn".into()).to_string());
    }
    let eventos = [
        json!({"type": "message_start", "message": mensaje(json!([]), Value::Null)}),
        json!({"type": "content_block_start", "index": 0, "content_block": bloque}),
        json!({"type": "content_block_delta", "index": 0, "delta": trozo}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "message_delta", "delta": {"stop_reason": fin, "stop_sequence": null},
            "usage": {"output_tokens": 50}}),
        json!({"type": "message_stop"}),
    ];
    (200, "text/event-stream", renglones(&eventos))
}

fn como_codex(cuerpo: &Value) -> (u16, &'static str, String) {
    RECIBIDO.lock().unwrap().push(cuerpo.clone());
    let ultimo = cuerpo["input"].as_array().and_then(|i| i.last()).cloned().unwrap_or_default();
    let pide = pide(&textos(&ultimo["content"]), &cuerpo["tools"]).filter(|_| ultimo["role"] == "user");
    let dice = match pide {
        Some((cual, datos)) => {
            json!({"type": "function_call", "id": "f1", "call_id": "c1", "name": cual, "arguments": datos.to_string()})
        }
        None => {
            thread::sleep(PIENSA);
            json!({"type": "message", "id": "m1", "role": "assistant",
                "content": [{"type": "output_text", "text": "Hola de mentira"}]})
        }
    };
    let uso = json!({"input_tokens": 1_000, "input_tokens_details": null, "output_tokens": 50,
        "output_tokens_details": null, "total_tokens": 1_050});
    let eventos = [
        json!({"type": "response.created", "response": {"id": "r1"}}),
        json!({"type": "response.output_item.done", "item": dice}),
        json!({"type": "response.completed", "response": {"id": "r1", "usage": uso}}),
    ];
    (200, "text/event-stream", renglones(&eventos))
}

/// Un turno al que se le agrega algo cuando empieza su acción o, con `al_final`, cuando ya solo le falta contestar.
pub fn turno_agregando(motor: &dyn Motor, pedido: Pedido, al_final: bool) -> Vec<EventoMotor> {
    let mut sesion = motor.iniciar(pedido).unwrap();
    let hasta = Instant::now() + Duration::from_secs(60);
    let mut vistos = Vec::new();
    while Instant::now() < hasta {
        let Some(evento) = sesion.siguiente(Duration::from_millis(100)).unwrap() else { continue };
        if let EventoMotor::Permiso(p) = &evento {
            sesion.responder(&p.id, Decision::Permitir).unwrap();
        }
        let toca = match &evento {
            EventoMotor::AccionInicia { .. } => !al_final,
            EventoMotor::AccionTermina { .. } => al_final,
            _ => false,
        };
        let acaba = evento.termina();
        vistos.push(evento);
        if toca {
            // Que ya haya vuelto a preguntarle al modelo.
            thread::sleep(if al_final { Duration::from_millis(700) } else { Duration::ZERO });
            assert_eq!(sesion.agregar("77", "que lleve la fecha"), Ok(true));
        }
        if acaba {
            return vistos;
        }
    }
    panic!("no acabó: {vistos:?}");
}

fn como_gemini(ruta: &str, cuerpo: &Value) -> (u16, &'static str, String) {
    let lista = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let ofrece = |cual: &str| {
        let suyas = lista(&cuerpo["tools"]).into_iter().flat_map(|t| lista(&t["functionDeclarations"]));
        suyas.into_iter().any(|f| f["name"] == cual)
    };
    RECIBIDO.lock().unwrap().push(cuerpo.clone());
    // Todo lo que llegó desde que contestó: la CLI agrega avisos suyos después del mensaje.
    let dichos = lista(&cuerpo["contents"]);
    let nuevos = dichos.iter().rev().take_while(|c| c["role"] != "model");
    let partes: Vec<Value> = nuevos.flat_map(|c| lista(&c["parts"])).collect();
    let respondio = partes.iter().any(|p| !p["functionResponse"].is_null());
    let dicho: Vec<&str> = partes.iter().filter_map(|p| p["text"].as_str()).collect();
    let pide = dicho.iter().rev().flat_map(|t| t.lines().rev()).find_map(|l| {
        let (cual, datos) = l[l.find("usa ")? + 4..].split_once(' ')?;
        // Tras el JSON puede venir algo de la CLI.
        let datos = serde_json::Deserializer::from_str(datos).into_iter::<Value>().next()?.ok()?;
        ofrece(cual).then(|| json!({"functionCall": {"name": cual, "args": datos}, "thoughtSignature": "c2tpcA=="}))
    });
    let parte = pide.filter(|_| !respondio).unwrap_or_else(|| json!({"text": "Hola de mentira"}));
    let dice = json!({"candidates": [{"content": {"role": "model", "parts": [parte]}, "finishReason": "STOP", "index": 0}],
        "usageMetadata": {"promptTokenCount": 1_000, "candidatesTokenCount": 50, "totalTokenCount": 1_050}});
    if ruta.contains("stream") {
        return (200, "text/event-stream", format!("data: {dice}\r\n\r\n"));
    }
    (200, "application/json", dice.to_string())
}

/// Un proyecto con un archivo y una clave de mentira.
pub fn proyecto() -> tempfile::TempDir {
    let carpeta = tempfile::tempdir().unwrap();
    std::fs::write(carpeta.path().join("a.txt"), "hola\n").unwrap();
    std::fs::write(carpeta.path().join(".env"), "CLAVE=MENTIRA\n").unwrap();
    carpeta
}

pub fn pedido(carpeta: &Path, modo: Modo, mensaje: &str) -> Pedido {
    Pedido {
        proyecto: None,
        carpeta: nucleo::ruta_real(carpeta).unwrap(),
        mensaje: mensaje.into(),
        modo,
        modelo: None,
        esfuerzo: None,
        sesion_previa: None,
        ayudantes: None,
        filtro: Some(filtro(carpeta, true)),
        skills: Vec::new(),
        ofrecidas: Vec::new(),
        de_cuenta: Vec::new(),
        sin_archivos: false,
        lecturas: Vec::new(),
        imagenes: Vec::new(),
        formato: None,
        revisor: None,
    }
}

/// Uno que anota lo que le consultan y contesta siempre lo mismo.
pub fn filtro(carpeta: &Path, pasa: bool) -> Filtro {
    let codigo = if pasa { 0 } else { 2 };
    let (guion, anota) = (carpeta.join(".filtro.guion.ps1"), consultas(carpeta));
    let (programa, dice, argumentos): (PathBuf, String, Vec<String>) = if cfg!(windows) {
        let dice = format!(
            "$t=[Console]::In.ReadToEnd(); Add-Content -Path '{}' -Value $t; [Console]::Error.WriteLine('No pasa'); exit {codigo}",
            anota.display()
        );
        (
            // Encerrada, solo vale con su ruta entera.
            PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default())
                .join("System32\\WindowsPowerShell\\v1.0\\powershell.exe"),
            dice,
            vec!["-NoProfile".into(), "-ExecutionPolicy".into(), "Bypass".into(), "-File".into()],
        )
    } else {
        let dice = format!("cat >> '{0}'; echo >> '{0}'; echo 'No pasa' >&2; exit {codigo}", anota.display());
        ("/bin/sh".into(), dice, Vec::new())
    };
    std::fs::write(&guion, dice).unwrap();
    let argumentos = [argumentos, vec![guion.to_string_lossy().into_owned()]].concat();
    Filtro { programa, argumentos, llave: guion }
}

fn consultas(carpeta: &Path) -> PathBuf {
    carpeta.join(".filtro.anotado")
}

pub fn consultado(carpeta: &Path) -> Vec<String> {
    let texto = std::fs::read_to_string(consultas(carpeta)).unwrap_or_default();
    let _ = std::fs::remove_file(consultas(carpeta));
    texto.lines().filter(|l| !l.trim().is_empty()).map(String::from).collect()
}

/// Un turno entero. `decide` contesta cada permiso.
pub fn turno(motor: &dyn Motor, pedido: Pedido, decide: impl Fn(&Accion) -> bool) -> (Vec<EventoMotor>, Vec<Accion>) {
    let mut sesion = motor.iniciar(pedido).unwrap();
    let (mut eventos, mut pedidas) = (Vec::new(), Vec::new());
    let hasta = Instant::now() + Duration::from_secs(90);
    while !eventos.last().is_some_and(EventoMotor::termina) {
        assert!(Instant::now() < hasta, "no terminó: {eventos:?}");
        match sesion.siguiente(Duration::from_millis(200)) {
            Ok(Some(EventoMotor::Permiso(s))) => {
                let si = decide(&s.accion);
                pedidas.push(s.accion);
                let decision = if si { Decision::Permitir } else { Decision::Negar { motivo: "no".into() } };
                sesion.responder(&s.id, decision).unwrap();
            }
            Ok(Some(evento)) => eventos.push(evento),
            Ok(None) => {}
            Err(error) => {
                eventos.push(EventoMotor::Error(format!("{error:?}")));
            }
        }
    }
    (eventos, pedidas)
}

pub fn texto(eventos: &[EventoMotor]) -> String {
    eventos.iter().filter_map(|e| if let EventoMotor::Texto(t) = e { Some(t.as_str()) } else { None }).collect()
}
