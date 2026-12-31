//! Claude Code: `claude -p` con `stream-json` en ambos sentidos.

use super::usos::{Cual, PRINCIPAL, Usos, de_malacate, skill_de};
use super::{EnVivo, PARA_EL_FILTRO, con_o_sin_filtro, exigir_version, imagenes, leidos_por, segundos_unix, texto_de};
use crate::encerrada::{self, por_abrir};
use crate::previas;
use crate::proceso::{self, Arranque, Llegada, Proceso};
use crate::sesion::{Paso, Traductor as _};
use contratos::aislamiento::Aislamiento;
use contratos::capacidades::DeCuenta;
use contratos::motores::*;
use contratos::permisos::{Accion, Modo, Pregunta};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const PROGRAMA: &str = "claude";
const LIMITE: Duration = Duration::from_secs(30);
/// Las anteriores no saben detener la acción si el filtro falla.
const VERSION_MINIMA: [u32; 3] = [2, 1, 358];

/// Las que Claude Code pone a sus propios hijos. Las de inicio de sesión no se tocan.
const QUITAR: &[&str] = &[
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_HOST_SESSION_ID",
    "CLAUDE_CODE_EXECPATH",
    "CLAUDE_CODE_SIMPLE",
    "CLAUDE_CODE_SAFE_MODE",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_SDK_HAS_HOST_AUTH_REFRESH",
    "CLAUDE_AGENT_SDK_VERSION",
    "CLAUDE_AGENT_SDK_MCP_NO_PREFIX",
    "CLAUDE_PID",
    "CLAUDE_EFFORT",
    "MCP_CONNECTION_NONBLOCKING",
];

/// Una regla `ask` gana a cualquier `allow` de la persona o del proyecto.
const CONSULTAR: &[&str] = &[
    "Bash",
    "PowerShell",
    "Monitor",
    "Edit",
    "Write",
    "NotebookEdit",
    "Read",
    "Glob",
    "Grep",
    "WebFetch",
    "WebSearch",
    "Artifact",
    "RemoteTrigger",
    "SendMessage",
    "CronCreate",
    "mcp__*",
];

/// Sacan algo del equipo o dejan algo corriendo después del turno. De las demás que no se conocen decide su propio modo.
const HACIA_AFUERA: &[&str] = &["Artifact", "RemoteTrigger", "SendMessage", "CronCreate"];

/// Las del servidor de ayudantes (`delegacion`). Sus límites los pone la app: consultarlas sería pedir un sí por llamada.
const DE_AYUDANTES: &[&str] = &[
    "delegar",
    "estado",
    "resultado",
    "abrir_hilos",
    "ver_hilos",
    "ver_cambios",
    "escribir_a_hilo",
    "detener_hilo",
    "proponer_recuerdo",
    "leer_conversacion",
];

/// Así nombra la CLI a los conectores de la cuenta: `claude_ai_Google_Drive`. Con `--strict-mcp-config` solo están los que
/// eligió la persona.
const DE_LA_CUENTA: &str = "claude_ai_";

/// Como lo lee la persona.
fn de_la_cuenta(servidor: &str) -> Option<String> {
    let suyo = servidor.strip_prefix(DE_LA_CUENTA)?.replace('_', " ");
    Some(format!("{} · cuenta de Claude", suyo.trim()))
}

/// Con esta pregunta dice qué archivos de instrucciones cargó. No incluye los de una subcarpeta que carga después.
const MEMORIA: &str = "memoria";

pub struct MotorClaude {
    pub aislamiento: Arc<dyn Aislamiento>,
}

impl Motor for MotorClaude {
    fn ia(&self) -> Ia {
        Ia::Claude
    }

    fn modos(&self) -> Vec<Modo> {
        vec![Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno]
    }

    fn dice_que_carga(&self) -> bool {
        true
    }

    fn version(&self) -> Result<String, ErrorMotor> {
        let carpeta = std::env::temp_dir();
        let arranque = arranque(vec!["--version".into()], &carpeta);
        Ok(proceso::ejecutar(&arranque, LIMITE)?.trim().to_string())
    }

    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        leer_modelos(&preguntar("initialize")?)
    }

    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        leer_cuota(&preguntar("get_usage")?)
    }

    fn filtra(&self) -> bool {
        true
    }

    fn de_cuenta(&self) -> Result<Vec<DeCuenta>, ErrorMotor> {
        // Sin sus ganchos ni programas: solo se conectan los que están en internet, y ninguno se usa.
        let ajustes = json!({"disableAllHooks": true,
            "allowedMcpServers": [{"serverUrl": "https://*"}, {"serverCommand": ["malacate-ninguno"]}]});
        let mut argumentos = base();
        argumentos.extend(["--no-session-persistence", "--settings"].map(String::from));
        argumentos.push(ajustes.to_string());
        let carpeta = std::env::temp_dir();
        // Al abrir baja también las skills de la cuenta. Con esto las baja aunque nadie le escriba (ADR 0071).
        let bajando = [("CLAUDE_CODE_SYNC_SKILLS".into(), "1".into())];
        let mut proceso = Proceso::abrir(&Arranque { agregar_entorno: &bajando, ..arranque(argumentos, &carpeta) })?;
        let suya = previas::claude::suya();
        let bajo = || suya.as_deref().is_none_or(|c| nucleo::de_la_cuenta_de_claude(c, "skills").is_some());
        proceso.enviar(&control("inicio", "initialize"));
        proceso.enviar(&control("dato", "mcp_status"));
        let hasta = Instant::now() + LIMITE;
        loop {
            match proceso.recibir(hasta.saturating_duration_since(Instant::now())) {
                Llegada::Mensaje(m) if sin_sesion(&m) => return Err(ErrorMotor::SinSesion),
                Llegada::Mensaje(m) if m["response"]["request_id"] == "dato" => {
                    let (suyos, sigue) = leer_de_cuenta(&m["response"]["response"]);
                    let falta = hasta.saturating_duration_since(Instant::now());
                    if falta < LIMITE / 10 || !sigue && (bajo() || falta < LIMITE / 2) {
                        return Ok(suyos);
                    }
                    std::thread::sleep(Duration::from_millis(700));
                    proceso.enviar(&control("dato", "mcp_status"));
                }
                Llegada::Mensaje(_) => {}
                Llegada::Cerro => return Err(ErrorMotor::NoDisponible(proceso.motivo())),
                Llegada::Nada => return Err(ErrorMotor::NoDisponible(format!("{PROGRAMA} no respondió"))),
            }
        }
    }

    fn del_filtro(&self, dicho: &str) -> Option<Accion> {
        let dicho: Value = serde_json::from_str(dicho).unwrap_or_default();
        let herramienta = dicho["tool_name"].as_str().unwrap_or_default();
        let carpeta = PathBuf::from(dicho["cwd"].as_str().unwrap_or_default());
        match accion(herramienta, &dicho["tool_input"], &carpeta) {
            // Sin sus datos no se sabe qué hace.
            Accion::Desconocida { .. }
                if !herramienta.is_empty() && ![CONSULTAR, HACIA_AFUERA].concat().contains(&herramienta) =>
            {
                None
            }
            Accion::Ejecutar { comando, .. } => Some(Accion::Ejecutar { comando, carpeta: Some(carpeta) }),
            accion => Some(accion),
        }
    }

    fn iniciar(&self, mut pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        con_o_sin_filtro(&mut pedido)?;
        if pedido.filtro.is_some() {
            exigir_version("Claude", &self.version()?, VERSION_MINIMA)?;
        }
        let mut que = por_abrir(Ia::Claude, PROGRAMA, &pedido);
        let traductor = Traductor::nuevo(pedido);
        que.argumentos = traductor.argumentos();
        encerrada::abrir(&*self.aislamiento, que, QUITAR, traductor, |encerrado, mut traductor| {
            let Some(encerrado) = encerrado else { return traductor };
            let mut nota = encerrado.nota.clone();
            if cfg!(windows) {
                // La consola de Git no abre ahí adentro (ADR 0042): que no lo intente.
                encerrado.argumentos.extend(["--disallowedTools".into(), "Bash".into()]);
                nota = format!("{nota}\n{DEL_CINCO}");
                traductor.sin_codigo = true;
            }
            encerrado.argumentos.extend(["--append-system-prompt".into(), nota]);
            traductor
        })
    }

    fn previas(&self) -> Result<Option<Vec<Previa>>, ErrorMotor> {
        Ok(Some(previas::claude::carpeta().map(|c| previas::claude::todas(&c)).unwrap_or_default()))
    }

    fn previa(&self, id: &str) -> Result<(Previa, Vec<Intercambio>), ErrorMotor> {
        let carpeta = previas::claude::carpeta().ok_or_else(|| previas::no_esta(id))?;
        previas::claude::una(&carpeta, id)
    }
}

/// Encerrada en Windows, la consola por la que Claude abre PowerShell se cae al terminar y todo dice esto, salga como salga.
const CINCO: &str = "Exit code 5";
const DEL_CINCO: &str = "Aquí PowerShell siempre dice «Exit code 5», aunque el comando salga bien: no lo tomes como falla. Si \
    necesitas saber cómo terminó un programa, escribe $LASTEXITCODE al final.";
const SIN_REVISAR: &str = "Malacate no pudo revisar esto y no se hizo.";
const SIN_SABER: &str = "(Dentro del bloqueo, Windows no dice si terminó bien.)";

fn arranque(argumentos: Vec<String>, carpeta: &std::path::Path) -> Arranque<'_> {
    Arranque { argumentos, quitar_entorno: QUITAR, ..Arranque::nuevo(PROGRAMA, carpeta) }
}

fn base() -> Vec<String> {
    ["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"].map(String::from).to_vec()
}

fn control(id: &str, subtipo: &str) -> Value {
    json!({"type":"control_request","request_id":id,"request":{"subtype":subtipo}})
}

fn mensaje_de(contenido: Value) -> Value {
    json!({"type":"user","session_id":"","parent_tool_use_id":null,"message":{"role":"user","content":contenido}})
}

fn respuesta(id: &str, datos: Value) -> Value {
    json!({"type":"control_response","response":{"subtype":"success","request_id":id,"response":datos}})
}

/// Una petición de control sin conversación. `--safe-mode` evita cargar hooks y servidores ajenos.
fn preguntar(subtipo: &str) -> Result<Value, ErrorMotor> {
    let mut argumentos = base();
    argumentos.extend(["--no-session-persistence", "--safe-mode", "--strict-mcp-config"].map(String::from));
    let mut preguntas = vec![control("inicio", "initialize")];
    let buscada = if subtipo == "initialize" {
        "inicio"
    } else {
        preguntas.push(control("dato", subtipo));
        "dato"
    };
    let carpeta = std::env::temp_dir();
    proceso::consultar(&arranque(argumentos, &carpeta), &preguntas, LIMITE, |m| {
        let r = &m["response"];
        (m["type"] == "control_response" && r["request_id"] == buscada).then(|| {
            if r["subtype"] == "success" {
                Ok(r["response"].clone())
            } else {
                Err(ErrorMotor::NoDisponible(texto_de(&r["error"])))
            }
        })
    })
}

fn leer_modelos(respuesta: &Value) -> Result<Vec<Modelo>, ErrorMotor> {
    let lista =
        respuesta["models"].as_array().ok_or_else(|| ErrorMotor::NoDisponible("sin lista de modelos".into()))?;
    Ok(lista
        .iter()
        .filter_map(|m| {
            let id = m["value"].as_str()?.to_string();
            let nombre = m["displayName"].as_str().unwrap_or(&id).to_string();
            let niveles = m["supportedEffortLevels"].as_array().into_iter().flatten();
            let esfuerzos = niveles.filter_map(|n| n.as_str().map(String::from)).collect();
            Some(Modelo { id, nombre, esfuerzos, local: false })
        })
        .collect())
}

/// Lo dice al saludar. Con una clave de API sí hay sesión, y ningún conector.
fn sin_sesion(mensaje: &Value) -> bool {
    mensaje["response"]["request_id"] == "inicio" && mensaje["response"]["response"]["account"]["tokenSource"] == "none"
}

/// Los que hay, y si todavía le falta: pide la lista por su lado, y después se conecta a cada uno.
fn leer_de_cuenta(estado: &Value) -> (Vec<DeCuenta>, bool) {
    let mut sigue = estado["connectorsPending"] == true;
    let uno = |s: &Value| {
        if s["scope"] != "claudeai" && s["source"] != "claudeai" {
            return None;
        }
        let estado = s["status"].as_str().unwrap_or_default();
        let suyo = DeCuenta {
            id: s["config"]["id"].as_str()?.into(),
            nombre: s["name"].as_str()?.trim_start_matches("claude.ai ").into(),
            direccion: s["config"]["url"].as_str()?.into(),
            listo: !["needs-auth", "failed", "disabled"].contains(&estado),
        };
        sigue |= estado == "pending";
        Some(suyo)
    };
    let suyos = estado["mcpServers"].as_array().into_iter().flatten().filter_map(uno).collect();
    (suyos, sigue)
}

fn leer_cuota(respuesta: &Value) -> Result<Vec<Ventana>, ErrorMotor> {
    let cuotas = &respuesta["rate_limits"];
    let ventana = |grupo: Option<&str>, minutos, usado: &Value, reinicio: &Value| {
        Some(Ventana {
            grupo: grupo.map(String::from),
            minutos,
            usado: usado.as_f64()?,
            reinicio: reinicio.as_str().and_then(segundos_unix),
        })
    };
    let mut ventanas: Vec<Ventana> = cuotas["limits"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|l| {
            let clase = l["kind"].as_str()?;
            let minutos = if clase == "session" { Some(300) } else { clase.starts_with("weekly").then_some(10_080) };
            let modelo = &l["scope"]["model"];
            let grupo = modelo["display_name"].as_str().or_else(|| modelo["id"].as_str());
            ventana(grupo, minutos, &l["percent"], &l["resets_at"])
        })
        .collect();
    if ventanas.is_empty() {
        ventanas = [
            ("five_hour", None, 300),
            ("seven_day", None, 10_080),
            ("seven_day_opus", Some("opus"), 10_080),
            ("seven_day_sonnet", Some("sonnet"), 10_080),
        ]
        .into_iter()
        .filter_map(|(clave, grupo, minutos)| {
            ventana(grupo, Some(minutos), &cuotas[clave]["utilization"], &cuotas[clave]["resets_at"])
        })
        .collect();
    }
    if ventanas.is_empty() {
        return Err(ErrorMotor::NoDisponible("la CLI no informa la cuota de esta cuenta".into()));
    }
    Ok(ventanas)
}

fn preguntas(entrada: &Value) -> Option<Vec<Pregunta>> {
    super::preguntas(&entrada["questions"], |p| p["multiSelect"] == true)
}

/// Cómo espera la CLI lo que se contestó: la misma entrada, con cada respuesta bajo el texto de su pregunta.
fn contestada(mut entrada: Value, respuestas: &[Vec<String>]) -> Value {
    let textos = entrada["questions"].as_array().into_iter().flatten().filter_map(|p| p["question"].as_str());
    let pares = textos.zip(respuestas).map(|(texto, r)| (texto.to_string(), Value::String(r.join(", "))));
    let answers = Value::Object(pares.collect());
    if let Some(entrada) = entrada.as_object_mut() {
        entrada.insert("answers".into(), answers);
    }
    entrada
}

/// Dicho igual que las demás IAs.
fn accion(herramienta: &str, entrada: &Value, carpeta: &Path) -> Accion {
    let dato = |clave: &str| entrada[clave].as_str();
    let desconocida = || Accion::Desconocida { que: herramienta.to_string() };
    // Sin ruta propia, buscan en la carpeta; un patrón absoluto o con `..` debe verse.
    let ruta = || dato("path").map_or_else(|| carpeta.to_path_buf(), PathBuf::from);
    match herramienta {
        // `Monitor` corre un comando y lo sigue.
        "Bash" | "PowerShell" | "Monitor" => {
            dato("command").map_or_else(desconocida, |c| Accion::Ejecutar { comando: c.to_string(), carpeta: None })
        }
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => dato("file_path")
            .or_else(|| dato("notebook_path"))
            .map_or_else(desconocida, |r| Accion::Escribir { rutas: vec![r.into()] }),
        "Read" => dato("file_path").map_or_else(desconocida, |r| Accion::Leer { rutas: vec![r.into()] }),
        "Glob" => Accion::Leer { rutas: vec![ruta().join(dato("pattern").unwrap_or_default())] },
        "Grep" | "LS" => Accion::Leer { rutas: vec![ruta()] },
        "WebFetch" => dato("url").map_or_else(desconocida, |u| Accion::Red { destino: u.to_string() }),
        "WebSearch" => Accion::Red { destino: dato("query").unwrap_or("búsqueda web").to_string() },
        _ => match herramienta.strip_prefix("mcp__").and_then(|r| r.split_once("__")) {
            Some((servidor, nombre)) if servidor.starts_with(DE_LA_CUENTA) => Accion::Conector {
                conector: de_la_cuenta(servidor).unwrap_or_default(),
                herramienta: nombre.into(),
                datos: entrada.to_string(),
            },
            Some((servidor, nombre)) => Accion::Herramienta { nombre: format!("{servidor}/{nombre}") },
            None => desconocida(),
        },
    }
}

struct Traductor {
    pedido: Pedido,
    sesion: Option<String>,
    modelo: Option<String>,
    /// Entrada de cada permiso pendiente: al permitir hay que devolverla igual.
    pendientes: HashMap<String, Value>,
    /// La CLI avisó que rechazó una petición; su reinicio, si lo dijo.
    rechazo: Option<Option<i64>>,
    /// Última respuesta del hilo principal: modelo y tokens que ocupan la conversación.
    contexto: Option<(String, u64)>,
    interrumpido: bool,
    falta_sesion: bool,
    en_vivo: EnVivo,
    /// La acción con que entrega la respuesta con formato.
    entrega: Option<String>,
    usos: Usos,
    /// La respuesta en marcha de la principal y de cada subagente: su id y sus tokens.
    abiertas: HashMap<String, (String, Consumo)>,
    /// Los que la CLI cargó.
    plugins: Vec<String>,
    /// Los archivos que enseña cada acción sin terminar.
    leyendo: HashMap<String, Vec<PathBuf>>,
    /// Lo que corre no dice si terminó bien.
    sin_codigo: bool,
    /// Lo que se le mandó a medio turno y todavía no toma.
    agregado: Option<String>,
    /// El turno acabó sin que lo tomara: la CLI sigue con eso, y este final ya no es el último.
    final_guardado: Option<Value>,
    /// Lo que informó cada final anterior, cuando no viene acumulado.
    gastado: Vec<Consumo>,
}

/// La CLI devuelve este id cuando toma el mensaje.
fn uuid_de(id: &str) -> String {
    format!("00000000-0000-4000-8000-{:0>12}", id.chars().filter(char::is_ascii_hexdigit).collect::<String>())
}

/// Lo que tarda en empezar con un mensaje que quedó en su fila.
const PARA_TOMARLO: Duration = Duration::from_secs(20);

impl Traductor {
    fn nuevo(pedido: Pedido) -> Self {
        Self {
            pedido,
            sesion: None,
            modelo: None,
            pendientes: HashMap::new(),
            rechazo: None,
            contexto: None,
            interrumpido: false,
            falta_sesion: false,
            en_vivo: EnVivo::default(),
            entrega: None,
            usos: Usos::default(),
            abiertas: HashMap::new(),
            plugins: Vec::new(),
            leyendo: HashMap::new(),
            sin_codigo: false,
            agregado: None,
            final_guardado: None,
            gastado: Vec::new(),
        }
    }

    fn peticion(&mut self, mensaje: &Value, paso: &mut Paso) {
        let id = mensaje["request_id"].as_str().unwrap_or_default();
        let pide = &mensaje["request"];
        if pide["subtype"] != "can_use_tool" {
            paso.enviar.push(json!({"type":"control_response","response":
                {"subtype":"error","request_id":id,"error":"Malacate no atiende esta petición"}}));
            return;
        }
        if self.pendientes.remove(id).is_some() {
            paso.enviar.push(respuesta(id, json!({"behavior":"deny","message":"Petición repetida"})));
            return;
        }
        let herramienta = pide["tool_name"].as_str().unwrap_or_default();
        let motivo = match herramienta {
            "ExitPlanMode" if self.pedido.modo == Modo::Plan => {
                Some("Sigue en modo plan: entrega el plan en tu respuesta.")
            }
            _ => None,
        };
        if let Some(motivo) = motivo {
            paso.enviar.push(respuesta(id, json!({"behavior":"deny","message":motivo})));
            return;
        }
        if self.es_de_ayudantes(herramienta) {
            paso.enviar.push(respuesta(id, json!({"behavior":"allow","updatedInput":pide["input"]})));
            return;
        }
        let accion = match herramienta {
            "AskUserQuestion" => match preguntas(&pide["input"]) {
                Some(preguntas) => Accion::Preguntar { preguntas },
                None => {
                    let mensaje = json!({"behavior":"deny","message":"Haz la pregunta en tu respuesta."});
                    return paso.enviar.push(respuesta(id, mensaje));
                }
            },
            _ => accion(herramienta, &pide["input"], &self.pedido.carpeta),
        };
        self.pendientes.insert(id.to_string(), pide["input"].clone());
        paso.eventos.push(EventoMotor::Permiso(SolicitudPermiso { id: id.to_string(), accion }));
    }

    fn es_de_formato(&self, herramienta: &str) -> bool {
        self.pedido.formato.is_some() && herramienta == "StructuredOutput"
    }

    /// Nombre exacto y solo si el servidor se entregó en este turno. Con `--strict-mcp-config` no hay otro que pueda
    /// llamarse igual.
    fn es_de_ayudantes(&self, herramienta: &str) -> bool {
        self.pedido.ayudantes.as_ref().is_some_and(|a| {
            let propia = herramienta.strip_prefix("mcp__").and_then(|r| r.strip_prefix(a.nombre.as_str()));
            propia.and_then(|r| r.strip_prefix("__")).is_some_and(|h| DE_AYUDANTES.contains(&h))
        })
    }

    fn respuesta_de_la_ia(&mut self, mensaje: &Value, eventos: &mut Vec<EventoMotor>) {
        // Un error de la API llega con forma de respuesta. No la escribió la IA.
        if let Some(error) = mensaje["error"].as_str() {
            match error {
                "rate_limit" => _ = self.rechazo.get_or_insert(None),
                "authentication_failed" => self.falta_sesion = true,
                _ => {}
            }
            return;
        }
        let principal = mensaje["parent_tool_use_id"].is_null();
        let cuerpo = &mensaje["message"];
        let actor = quien(mensaje);
        self.abrir_respuesta(actor, cuerpo);
        if principal && let Some(modelo) = cuerpo["model"].as_str() {
            let usados: Vec<u64> = ["input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens"]
                .iter()
                .filter_map(|c| cuerpo["usage"][c].as_u64())
                .collect();
            if !usados.is_empty() {
                self.contexto = Some((modelo.to_string(), usados.iter().sum()));
            }
        }
        for bloque in cuerpo["content"].as_array().into_iter().flatten() {
            match bloque["type"].as_str() {
                Some("text") if principal => {
                    eventos.extend(bloque["text"].as_str().and_then(|t| self.en_vivo.entero(t)));
                }
                // Así entrega la respuesta con formato: llega entera al final.
                Some("tool_use") if self.es_de_formato(texto_de(&bloque["name"]).as_str()) => {
                    self.entrega = Some(texto_de(&bloque["id"]));
                }
                Some("tool_use") => {
                    self.anotar_uso(actor, bloque);
                    let (id, entrada) = (texto_de(&bloque["id"]), &bloque["input"]);
                    let lee = match bloque["name"].as_str() {
                        Some("Read") => entrada["file_path"].as_str().map(PathBuf::from).into_iter().collect(),
                        Some("Bash" | "PowerShell") => leidos_por(entrada["command"].as_str().unwrap_or_default()),
                        _ => Vec::new(),
                    };
                    if !lee.is_empty() {
                        self.leyendo.insert(id.clone(), lee);
                    }
                    let que = describir(bloque["name"].as_str().unwrap_or("acción"), entrada);
                    eventos.push(EventoMotor::AccionInicia { id, que });
                }
                _ => {}
            }
        }
    }

    /// Una respuesta llega en varios mensajes con el mismo id, y la salida que traen es provisional.
    fn abrir_respuesta(&mut self, actor: &str, cuerpo: &Value) {
        let id = texto_de(&cuerpo["id"]);
        // `<synthetic>`: lo escribió la CLI, no un modelo.
        let modelo = cuerpo["model"].as_str().filter(|m| !m.starts_with('<'));
        if modelo.is_none() || self.abiertas.get(actor).is_some_and(|(abierta, _)| *abierta == id) {
            return;
        }
        self.cerrar_respuesta(actor);
        let n = |campo: &str| cuerpo["usage"][campo].as_u64();
        let consumo = Consumo {
            modelo: modelo.map(String::from),
            entrada_nueva: n("input_tokens"),
            cache_leida: n("cache_read_input_tokens"),
            cache_escrita: n("cache_creation_input_tokens"),
            ..Consumo::default()
        };
        self.abiertas.insert(actor.into(), (id, consumo));
    }

    fn cerrar_respuesta(&mut self, actor: &str) {
        if let Some((_, consumo)) = self.abiertas.remove(actor) {
            self.usos.respuesta(actor, &consumo);
        }
    }

    fn sacar_usos(&mut self) -> Vec<EventoMotor> {
        for actor in self.abiertas.keys().cloned().collect::<Vec<_>>() {
            self.cerrar_respuesta(&actor);
        }
        self.usos.sacar()
    }

    /// «plugin:nombre», solo si ese plugin está cargado: una skill de una subcarpeta también lleva dos puntos.
    fn de_plugin(&self, clase: ClaseDeUso, nombre: &str) -> Cual {
        match nombre.split_once(':').filter(|(p, _)| self.plugins.iter().any(|x| x == p)) {
            Some((plugin, suyo)) => Cual::nuevo(clase, suyo, Some(plugin)),
            None => Cual::nuevo(clase, nombre, None),
        }
    }

    fn anotar_uso(&mut self, actor: &str, bloque: &Value) {
        let (id, entrada) = (texto_de(&bloque["id"]), &bloque["input"]);
        let herramienta = bloque["name"].as_str().unwrap_or_default();
        match herramienta {
            "Skill" => {
                let nombre = entrada["skill"].as_str().unwrap_or_default().trim_start_matches('/');
                let cual = self.de_plugin(ClaseDeUso::Skill, nombre);
                self.usos.usa(actor, &id, cual, None);
            }
            "Agent" | "Task" => {
                let tipo = entrada["subagent_type"].as_str().unwrap_or("general-purpose");
                let cual = self.de_plugin(ClaseDeUso::Subagente, tipo);
                self.usos.abre(actor, &id, cual);
            }
            "Read" => {
                let ruta = self.pedido.carpeta.join(entrada["file_path"].as_str().unwrap_or_default());
                if let Some(cual) = skill_de(&ruta, &self.pedido.skills, false) {
                    self.usos.lee_skill(actor, &id, cual);
                }
            }
            _ => {
                let Some((servidor, nombre)) = herramienta.strip_prefix("mcp__").and_then(|r| r.split_once("__"))
                else {
                    return;
                };
                let (cual, nombre) = if self.pedido.ayudantes.as_ref().is_some_and(|a| a.nombre == servidor) {
                    de_malacate(nombre, &self.pedido.ofrecidas)
                } else {
                    (self.servidor(servidor), nombre.to_string())
                };
                self.usos.usa(actor, &id, cual, Some(&nombre));
            }
        }
    }

    /// El de un plugin se llama `plugin_<plugin>_<servidor>`.
    fn servidor(&self, nombre: &str) -> Cual {
        let llano = |p: &str| -> String {
            p.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect()
        };
        let suyo = nombre.strip_prefix("plugin_").and_then(|resto| {
            let sin = |p: &String| Some((p.clone(), resto.strip_prefix(&llano(p))?.strip_prefix('_')?));
            self.plugins.iter().find_map(sin)
        });
        match suyo {
            Some((plugin, servidor)) => Cual::nuevo(ClaseDeUso::Conector, servidor, Some(&plugin)),
            None => Cual::nuevo(ClaseDeUso::Conector, &de_la_cuenta(nombre).unwrap_or(nombre.into()), None),
        }
    }

    /// Lo que la CLI cargó, y la skill que se pidió escribiendo «/nombre»: de esa no avisa después.
    fn al_iniciar(&mut self, mensaje: &Value) {
        self.modelo = mensaje["model"].as_str().map(String::from);
        let plugins = mensaje["plugins"].as_array().into_iter().flatten();
        self.plugins = plugins.filter_map(|p| p["name"].as_str().map(String::from)).collect();
        let orden = match &self.pedido.revisor {
            Some(revisor) => orden_de(revisor.cual),
            None => self.pedido.mensaje.split_whitespace().next().unwrap_or_default(),
        };
        let Some(nombre) = orden.strip_prefix('/') else { return };
        if mensaje["skills"].as_array().is_some_and(|s| s.iter().any(|s| s == nombre)) {
            let cual = self.de_plugin(ClaseDeUso::Skill, nombre);
            self.usos.usa(PRINCIPAL, orden, cual, None);
            self.usos.asentar(PRINCIPAL);
        }
    }

    /// El que se guardó esperando a que tomara lo agregado: no lo tomó.
    fn ultimo_final(&mut self) -> Vec<EventoMotor> {
        let mut eventos = Vec::new();
        if let Some(fin) = self.final_guardado.take() {
            self.final_del_turno(&fin, &mut eventos);
        }
        eventos
    }

    fn final_del_turno(&mut self, mensaje: &Value, eventos: &mut Vec<EventoMotor>) {
        if let Some((modelo, usados)) = &self.contexto {
            let ventana = mensaje["modelUsage"][modelo]["contextWindow"].as_u64();
            eventos.push(EventoMotor::Contexto { usados: *usados, ventana });
        }
        let mut consumos = self.consumos(mensaje);
        if !self.acumula(mensaje) {
            consumos = sumados(self.gastado.drain(..).chain(consumos).collect());
        }
        eventos.extend(consumos.into_iter().map(EventoMotor::Consumo));
        eventos.extend(self.sacar_usos());
        self.pendientes.clear();
        if mensaje["is_error"] != true {
            if self.pedido.formato.is_some() && mensaje["structured_output"].is_object() {
                eventos.push(EventoMotor::ConFormato(mensaje["structured_output"].to_string()));
            }
            eventos.push(EventoMotor::Fin);
            return;
        }
        let mut detalle = texto_de(&mensaje["result"]);
        if detalle.is_empty() {
            detalle = texto_de(&mensaje["errors"]);
        }
        if detalle.is_empty() {
            detalle = texto_de(&mensaje["subtype"]);
        }
        eventos.push(if self.interrumpido {
            EventoMotor::Error("Interrumpido".into())
        } else if let Some(reinicio) = self.rechazo {
            EventoMotor::Limite { reinicio, detalle }
        } else {
            EventoMotor::Error(detalle)
        });
    }

    /// Si lo que informa ya incluye los finales anteriores de esta sesión.
    fn acumula(&self, mensaje: &Value) -> bool {
        self.pedido.sesion_previa.is_none() && mensaje["modelUsage"].as_object().is_some_and(|m| !m.is_empty())
    }

    /// `modelUsage` cuenta subagentes pero, al reanudar, arrastra los turnos anteriores;
    /// entonces solo queda `usage`, que es del turno y no cuenta subagentes.
    fn consumos(&self, mensaje: &Value) -> Vec<Consumo> {
        let por_modelo = mensaje["modelUsage"].as_object().filter(|m| !m.is_empty());
        let lista: Vec<Consumo> = match por_modelo {
            Some(modelos) if self.pedido.sesion_previa.is_none() => modelos
                .iter()
                .map(|(modelo, u)| Consumo {
                    modelo: Some(modelo.clone()),
                    entrada_nueva: u["inputTokens"].as_u64(),
                    cache_leida: u["cacheReadInputTokens"].as_u64(),
                    cache_escrita: u["cacheCreationInputTokens"].as_u64(),
                    salida: u["outputTokens"].as_u64(),
                    razonamiento: u["thinkingTokens"].as_u64(),
                })
                .collect(),
            _ => {
                let u = &mensaje["usage"];
                vec![Consumo {
                    modelo: self.modelo.clone(),
                    entrada_nueva: u["input_tokens"].as_u64(),
                    cache_leida: u["cache_read_input_tokens"].as_u64(),
                    cache_escrita: u["cache_creation_input_tokens"].as_u64(),
                    salida: u["output_tokens"].as_u64(),
                    razonamiento: u["output_tokens_details"]["thinking_tokens"].as_u64(),
                }]
            }
        };
        // Un turno que no llegó al modelo informa ceros: no hay dato que guardar.
        lista
            .into_iter()
            .filter(|c| {
                [c.entrada_nueva, c.cache_leida, c.cache_escrita, c.salida].iter().any(|n| n.is_some_and(|n| n > 0))
            })
            .collect()
    }
}

/// Uno por modelo.
fn sumados(todos: Vec<Consumo>) -> Vec<Consumo> {
    let mas = |a: &mut Option<u64>, b: Option<u64>| *a = a.zip(b).map(|(a, b)| a + b).or(*a).or(b);
    todos.into_iter().fold(Vec::new(), |mut suma: Vec<Consumo>, c| {
        let Some(ya) = suma.iter_mut().find(|s| s.modelo == c.modelo) else {
            suma.push(c);
            return suma;
        };
        mas(&mut ya.entrada_nueva, c.entrada_nueva);
        mas(&mut ya.cache_leida, c.cache_leida);
        mas(&mut ya.cache_escrita, c.cache_escrita);
        mas(&mut ya.salida, c.salida);
        mas(&mut ya.razonamiento, c.razonamiento);
        suma
    })
}

/// El subagente que lo manda, por el id de la acción que lo abrió.
fn quien(mensaje: &Value) -> &str {
    mensaje["parent_tool_use_id"].as_str().unwrap_or(PRINCIPAL)
}

fn orden_de(revisor: Revisor) -> &'static str {
    match revisor {
        Revisor::Codigo => "/code-review",
        Revisor::Seguridad => "/security-review",
    }
}

/// Una de un servidor va como «servidor/herramienta», igual que en las otras CLI: `hilos` le pone el nombre que la persona
/// conoce.
pub(crate) fn describir(herramienta: &str, entrada: &Value) -> String {
    let de_servidor = herramienta.strip_prefix("mcp__").and_then(|r| r.split_once("__"));
    let nombrar = |(servidor, suya): (&str, &str)| match de_la_cuenta(servidor) {
        Some(conector) => format!("{conector}: {suya}"),
        None => format!("{servidor}/{suya}"),
    };
    let herramienta = &de_servidor.map_or(herramienta.to_string(), nombrar);
    let dato = ["command", "file_path", "notebook_path", "url", "query", "pattern", "description"]
        .iter()
        .find_map(|c| entrada[c].as_str());
    match dato {
        Some(dato) => format!("{herramienta}: {}", dato.lines().next().unwrap_or_default()),
        None => herramienta.to_string(),
    }
}

fn cuota_del_aviso(info: &Value) -> Option<Ventana> {
    let (grupo, minutos) = match info["rateLimitType"].as_str()? {
        "five_hour" => (None, 300),
        "seven_day" => (None, 10_080),
        "seven_day_opus" => (Some("opus"), 10_080),
        "seven_day_sonnet" => (Some("sonnet"), 10_080),
        _ => return None,
    };
    Some(Ventana {
        grupo: grupo.map(String::from),
        minutos: Some(minutos),
        // Aquí viene de 0 a 1 y puede pasarse; en `get_usage`, de 0 a 100.
        usado: (info["utilization"].as_f64()? * 100.0).min(100.0),
        reinicio: info["resetsAt"].as_i64(),
    })
}

/// El patrón de todo lo que hay en esa carpeta. Lo que un patrón leería como otra cosa vale por cualquier letra.
fn todo_lo_de(carpeta: &Path) -> String {
    let llana = carpeta.to_string_lossy().replace('\\', "/");
    format!("{}/**", llana.trim_end_matches('/').replace(['*', '?', '[', ']', '{', '}', '(', ')', '!', '+', '@'], "?"))
}

fn trae_hooks(carpeta: &Path) -> bool {
    let trae = |cual: &str| {
        let texto = std::fs::read_to_string(carpeta.join(".claude").join(cual));
        texto.is_ok_and(|t| serde_json::from_str::<Value>(&t).map_or(true, |v| !v["hooks"].is_null()))
    };
    trae("settings.json") || trae("settings.local.json")
}

impl crate::sesion::Traductor for Traductor {
    fn falta_sesion(&self) -> bool {
        self.falta_sesion
    }
    fn argumentos(&self) -> Vec<String> {
        let pedido = &self.pedido;
        let modo = match pedido.modo {
            Modo::Plan => "plan",
            Modo::Preguntar => "manual",
            Modo::Auto => "auto",
            Modo::SinFreno => "bypassPermissions",
        };
        // El turno acaba con el primer `result`: un subagente de fondo se quedaría a medias.
        // Cada comando parte de la carpeta: el freno resuelve las rutas desde ahí.
        let mut ajustes = json!({"env":{
            "CLAUDE_CODE_DISABLE_BACKGROUND_TASKS":"1",
            "CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR":"1",
        }});
        match &pedido.filtro {
            Some(f) => {
                // Sin consola de por medio: la de Git no abre dentro del bloqueo de Windows.
                let gancho = json!({"type":"command","command":f.programa,"args":f.argumentos,
                    "timeout":PARA_EL_FILTRO,"onFailure":"block"});
                ajustes["hooks"] = json!({"PreToolUse":[{"matcher":"*","hooks":[gancho]}]});
            }
            // Un hook ajeno puede contestar la consulta por Malacate.
            None => ajustes["disableAllHooks"] = true.into(),
        }
        if pedido.modo != Modo::SinFreno {
            ajustes["permissions"] = json!({"disableBypassPermissionsMode":"disable"});
            if pedido.modo != Modo::Auto {
                ajustes["permissions"]["ask"] = json!(CONSULTAR);
            }
            ajustes["disableSkillShellExecution"] = true.into();
            ajustes["sandbox"] = json!({"autoAllowBashIfSandboxed":false});
            ajustes["useAutoModeDuringPlan"] = false.into();
        }
        if pedido.sin_archivos {
            ajustes["claudeMdExcludes"] = json!([todo_lo_de(&pedido.carpeta)]);
        }
        let mut argumentos = base();
        // Correrían comandos del repositorio sin que nadie los pida. Así no se leen, y sus instrucciones sí.
        if pedido.filtro.is_some() && pedido.modo != Modo::SinFreno && trae_hooks(&pedido.carpeta) {
            if !pedido.sin_archivos {
                ajustes["env"]["CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD"] = "1".into();
            }
            let carpeta = pedido.carpeta.to_string_lossy().into_owned();
            argumentos.extend(["--setting-sources".into(), "user".into(), "--add-dir".into(), carpeta]);
        }
        // Solo los servidores de este turno: uno ajeno arranca programas sin consultar.
        argumentos.extend(
            // Cambiar de copia dejaría al freno mirando la carpeta equivocada.
            [
                "--disallowedTools",
                "EnterWorktree",
                "--permission-mode",
                modo,
                "--permission-prompt-tool",
                "stdio",
                "--strict-mcp-config",
                "--include-partial-messages",
                // Avisa cuando toma cada mensaje.
                "--replay-user-messages",
                "--settings",
            ]
            .map(String::from),
        );
        argumentos.push(ajustes.to_string());
        for (bandera, valor) in
            [("--model", &pedido.modelo), ("--effort", &pedido.esfuerzo), ("--resume", &pedido.sesion_previa)]
        {
            if let Some(valor) = valor {
                argumentos.extend([bandera.to_string(), valor.clone()]);
            }
        }
        let mut servidores = serde_json::Map::new();
        if let Some(a) = &pedido.ayudantes {
            servidores.insert(a.nombre.clone(), json!({"command":a.programa,"args":a.argumentos}));
        }
        // Nadie preguntaría sin el filtro: la CLI los usa sin pasar por Malacate.
        for suyo in pedido.de_cuenta.iter().filter(|_| pedido.filtro.is_some()) {
            let como = json!({"type":"claudeai-proxy","url":suyo.direccion,"id":suyo.id});
            servidores.insert(format!("claude.ai {}", suyo.nombre), como);
        }
        if !servidores.is_empty() {
            argumentos.extend(["--mcp-config".to_string(), json!({"mcpServers":servidores}).to_string()]);
        }
        if let Some(formato) = &pedido.formato {
            argumentos.extend(["--json-schema".to_string(), formato.clone()]);
        }
        argumentos
    }

    fn abrir(&mut self) -> Vec<Value> {
        if let Some(revisor) = &self.pedido.revisor {
            // Con algo delante, la CLI no lo toma como orden.
            return vec![control("inicio", "initialize"), mensaje_de(json!(orden_de(revisor.cual)))];
        }
        let mut contenido: Vec<Value> = imagenes(&self.pedido.imagenes)
            .into_iter()
            .map(|(tipo, datos)| json!({"type":"image","source":{"type":"base64","media_type":tipo,"data":datos}}))
            .collect();
        contenido.push(json!({"type":"text","text":self.pedido.mensaje}));
        // Sin imágenes va como siempre: las órdenes de la CLI solo se reconocen en un texto suelto.
        let contenido = if contenido.len() > 1 { contenido.into() } else { json!(self.pedido.mensaje) };
        // Al final: la contesta mientras trabaja, sin gastar y sin que el mensaje espere.
        vec![control("inicio", "initialize"), mensaje_de(contenido), control(MEMORIA, "get_context_usage")]
    }

    fn leer(&mut self, mensaje: &Value) -> Paso {
        let mut paso = Paso::default();
        if let Some(sesion) = mensaje["session_id"].as_str().filter(|s| !s.is_empty())
            && self.sesion.as_deref() != Some(sesion)
        {
            self.sesion = Some(sesion.to_string());
            paso.eventos.push(EventoMotor::Sesion(sesion.to_string()));
        }
        match mensaje["type"].as_str() {
            Some("system") if mensaje["subtype"] == "init" => {
                // Empieza otra vez: es con lo que tenía en fila.
                if let Some(fin) = self.final_guardado.take() {
                    if !self.acumula(&fin) {
                        self.gastado.extend(self.consumos(&fin));
                    }
                    paso.eventos.extend(self.agregado.take().map(EventoMotor::Agregado));
                }
                self.al_iniciar(mensaje)
            }
            Some("user") if mensaje["isReplay"] == true => {
                let suyo = self.agregado.take_if(|id| mensaje["uuid"] == uuid_de(id));
                paso.eventos.extend(suyo.map(EventoMotor::Agregado));
            }
            // Aquí sí viene cuánto escribió.
            Some("stream_event") if mensaje["event"]["type"] == "message_delta" => {
                if let Some((_, consumo)) = self.abiertas.get_mut(quien(mensaje)) {
                    consumo.salida = mensaje["event"]["usage"]["output_tokens"].as_u64();
                }
            }
            Some("stream_event") if mensaje["parent_tool_use_id"].is_null() => {
                let pedazo = &mensaje["event"]["delta"];
                if pedazo["type"] == "text_delta" {
                    paso.eventos.extend(self.en_vivo.pedazo(pedazo["text"].as_str().unwrap_or_default()));
                }
            }
            Some("assistant") => self.respuesta_de_la_ia(mensaje, &mut paso.eventos),
            Some("user") => {
                for bloque in mensaje["message"]["content"].as_array().into_iter().flatten() {
                    let mut salida = texto_de(&bloque["content"]);
                    let sin_saber = self.sin_codigo && salida.starts_with(CINCO);
                    if sin_saber {
                        salida.replace_range(..CINCO.len(), SIN_SABER);
                    }
                    // Lo que detuvo el filtro llega con la orden con que se abrió. Interesa el motivo.
                    if salida.starts_with("PreToolUse:")
                        && let Some((_, motivo)) = salida.split_once("]: ")
                    {
                        let roto = motivo.contains("onFailure is");
                        salida = if roto { SIN_REVISAR } else { motivo.trim_end() }.to_string();
                    }
                    let bien = bloque["is_error"] != true || sin_saber;
                    if bloque["type"] == "tool_result" {
                        self.usos.termina(&texto_de(&bloque["tool_use_id"]), bien);
                    }
                    let leidos = self.leyendo.remove(&texto_de(&bloque["tool_use_id"])).filter(|_| bien);
                    paso.eventos.extend(leidos.map(|rutas| EventoMotor::Leyo { rutas, sola: false }));
                    if bloque["type"] == "tool_result" && self.entrega != Some(texto_de(&bloque["tool_use_id"])) {
                        paso.eventos.push(EventoMotor::AccionTermina {
                            id: texto_de(&bloque["tool_use_id"]),
                            bien,
                            salida,
                        });
                    }
                }
            }
            Some("rate_limit_event") => {
                let info = &mensaje["rate_limit_info"];
                if info["status"] == "rejected" {
                    self.rechazo = Some(info["resetsAt"].as_i64());
                }
                paso.eventos.extend(cuota_del_aviso(info).map(|v| EventoMotor::Cuota(vec![v])));
            }
            Some("control_response") if mensaje["response"]["request_id"] == MEMORIA => {
                let archivos = mensaje["response"]["response"]["memoryFiles"].as_array().into_iter().flatten();
                let rutas: Vec<PathBuf> = archivos.filter_map(|a| a["path"].as_str()).map(PathBuf::from).collect();
                paso.eventos.extend((!rutas.is_empty()).then_some(EventoMotor::Leyo { rutas, sola: true }));
            }
            Some("control_request") => self.peticion(mensaje, &mut paso),
            Some("control_cancel_request") => {
                self.pendientes.remove(mensaje["request_id"].as_str().unwrap_or_default());
            }
            Some("result") if self.agregado.is_some() && !self.interrumpido && mensaje["is_error"] != true => {
                self.final_guardado = Some(mensaje.clone());
            }
            Some("result") => self.final_del_turno(mensaje, &mut paso.eventos),
            _ => {}
        }
        paso
    }

    fn responder(&mut self, permiso: &str, decision: &Decision) -> Vec<Value> {
        let Some(entrada) = self.pendientes.remove(permiso) else { return Vec::new() };
        let datos = match decision {
            Decision::Permitir => json!({"behavior":"allow","updatedInput":entrada}),
            Decision::Contestar(respuestas) => {
                json!({"behavior":"allow","updatedInput":contestada(entrada, respuestas)})
            }
            Decision::Negar { motivo } => json!({"behavior":"deny","message":motivo}),
        };
        vec![respuesta(permiso, datos)]
    }

    fn interrumpir(&mut self) -> Vec<Value> {
        self.interrumpido = true;
        vec![control("alto", "interrupt")]
    }

    fn agregar(&mut self, id: &str, texto: &str) -> Vec<Value> {
        // Un turno que acaba en formato, o de un revisor, contesta solo a lo que se le pidió.
        let cabe = self.pedido.formato.is_none() && self.pedido.revisor.is_none();
        if !cabe || self.interrumpido || self.agregado.is_some() || self.final_guardado.is_some() {
            return Vec::new();
        }
        self.agregado = Some(id.into());
        let mut mensaje = mensaje_de(json!(texto));
        mensaje["uuid"] = uuid_de(id).into();
        vec![mensaje]
    }

    fn en_silencio(&mut self, callada: Duration) -> Vec<EventoMotor> {
        if callada < PARA_TOMARLO {
            return Vec::new();
        }
        self.ultimo_final()
    }

    fn al_cerrar(&mut self) -> Vec<EventoMotor> {
        if self.final_guardado.is_some() {
            return self.ultimo_final();
        }
        let limite = self
            .rechazo
            .map(|reinicio| EventoMotor::Limite {
                reinicio, detalle: "Claude cerró tras rechazar la petición".into()
            });
        self.sacar_usos().into_iter().chain(limite).collect()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use contratos::permisos::{Accion, Modo};
    use serde_json::{Value, json};
    use std::path::PathBuf;
    use std::sync::Arc;

    fn pedido(modo: Modo) -> Pedido {
        Pedido {
            proyecto: None,
            carpeta: PathBuf::from("/proyecto"),
            mensaje: "arregla la suma".into(),
            modo,
            modelo: None,
            esfuerzo: None,
            sesion_previa: None,
            ayudantes: None,

            filtro: None,
            lecturas: Vec::new(),
            imagenes: Vec::new(),
            formato: None,
            revisor: None,
            skills: Vec::new(),
            ofrecidas: Vec::new(),
            de_cuenta: Vec::new(),
            sin_archivos: false,
        }
    }

    fn traductor(modo: Modo) -> Traductor {
        Traductor::nuevo(pedido(modo))
    }

    fn tras<'a>(argumentos: &'a [String], bandera: &str) -> Option<&'a str> {
        let i = argumentos.iter().position(|a| a == bandera)?;
        argumentos.get(i + 1).map(String::as_str)
    }

    fn ajustes(argumentos: &[String]) -> Value {
        serde_json::from_str(tras(argumentos, "--settings").unwrap()).unwrap()
    }

    fn lee(t: &mut Traductor, mensajes: &[Value]) -> Vec<EventoMotor> {
        mensajes.iter().flat_map(|m| t.leer(m).eventos).collect()
    }

    fn pide(id: &str, herramienta: &str, entrada: Value) -> Value {
        json!({"type":"control_request","request_id":id,"request":
            {"subtype":"can_use_tool","tool_name":herramienta,"input":entrada,"tool_use_id":"tu"}})
    }

    #[test]
    fn rf_37_las_herramientas_de_ayudantes_no_piden_permiso() {
        let con_ayudantes = |modo| {
            let mut p = pedido(modo);
            p.ayudantes = Some(ServidorAyudantes {
                nombre: "malacate".into(),
                programa: "/bin/malacate".into(),
                argumentos: vec!["ayudantes".into()],
                llave: None,

                web: None,
            });
            Traductor::nuevo(p)
        };
        let entrada = json!({"ayudante": 3});
        for modo in [Modo::Plan, Modo::Preguntar, Modo::Auto] {
            for herramienta in DE_AYUDANTES {
                let mut t = con_ayudantes(modo);
                let paso = t.leer(&pide("r1", &format!("mcp__malacate__{herramienta}"), entrada.clone()));
                assert!(paso.eventos.is_empty(), "{herramienta}");
                assert_eq!(paso.enviar, [respuesta("r1", json!({"behavior":"allow","updatedInput":entrada}))]);
            }
        }
        // Nada que solo se parezca.
        for herramienta in [
            "mcp__malacate__borrar",
            "mcp__malacate__delegar2",
            "mcp__malacate__delegar__x",
            "mcp__malacate2__delegar",
            "mcp__otro__delegar",
            "mcp__malacate_delegar",
            "mcp__plugin_x_malacate__delegar",
            "delegar",
        ] {
            let paso = con_ayudantes(Modo::Auto).leer(&pide("r1", herramienta, entrada.clone()));
            assert!(paso.enviar.is_empty() && matches!(paso.eventos[..], [EventoMotor::Permiso(_)]), "{herramienta}");
        }
        // Sin servidor entregado en este turno, ese nombre no es el nuestro.
        let paso = traductor(Modo::Auto).leer(&pide("r1", "mcp__malacate__delegar", entrada));
        assert!(paso.enviar.is_empty() && matches!(paso.eventos[..], [EventoMotor::Permiso(_)]));
    }

    #[test]
    fn arranca_en_los_cuatro_modos() {
        for (modo, bandera) in [
            (Modo::Plan, "plan"),
            (Modo::Preguntar, "manual"),
            (Modo::Auto, "auto"),
            (Modo::SinFreno, "bypassPermissions"),
        ] {
            let filtro = Filtro { programa: "/m".into(), argumentos: vec!["filtro".into()], llave: "/l".into() };
            let mut t = Traductor::nuevo(Pedido { filtro: Some(filtro), ..pedido(modo) });
            let a = t.argumentos();
            assert_eq!(a[0], "-p");
            assert_eq!(tras(&a, "--input-format"), Some("stream-json"));
            assert_eq!(tras(&a, "--output-format"), Some("stream-json"));
            assert_eq!(tras(&a, "--permission-mode"), Some(bandera));
            assert_eq!(tras(&a, "--permission-prompt-tool"), Some("stdio"));
            assert!(a.iter().any(|x| x == "--verbose") && a.iter().any(|x| x == "--strict-mcp-config"));
            for ausente in ["--model", "--effort", "--resume", "--mcp-config", "--setting-sources"] {
                assert!(!a.iter().any(|x| x == ausente), "{ausente}");
            }
            let s = ajustes(&a);
            let gancho = &s["hooks"]["PreToolUse"][0];
            assert_eq!((&gancho["matcher"], &gancho["hooks"][0]["onFailure"]), (&json!("*"), &json!("block")));
            assert_eq!(gancho["hooks"][0]["args"], json!(["filtro"]));
            assert!(s.get("disableAllHooks").is_none());
            assert_eq!(s["env"]["CLAUDE_CODE_DISABLE_BACKGROUND_TASKS"], "1");
            if modo == Modo::SinFreno {
                assert!(s.get("permissions").is_none());
            } else {
                for regla in ["Bash", "Edit", "Write", "NotebookEdit", "Read", "WebFetch", "WebSearch", "mcp__*"] {
                    let consulta = s["permissions"]["ask"].as_array().is_some_and(|a| a.iter().any(|r| r == regla));
                    assert_eq!(consulta, modo != Modo::Auto, "{regla}");
                }
                assert_eq!(s["sandbox"]["autoAllowBashIfSandboxed"], false);
                assert_eq!(s["useAutoModeDuringPlan"], false);
                assert_eq!(s["permissions"]["disableBypassPermissionsMode"], "disable");
            }
            let primeros = t.abrir();
            assert_eq!(primeros[0]["request"]["subtype"], "initialize");
            assert_eq!(primeros[1]["type"], "user");
            assert_eq!(primeros[1]["message"], json!({"role":"user","content":"arregla la suma"}));
        }
    }

    #[test]
    fn rf_95_los_hooks_del_repo_no_corren_y_sus_instrucciones_llegan() {
        let carpeta = tempfile::tempdir().unwrap();
        std::fs::create_dir(carpeta.path().join(".claude")).unwrap();
        let con = |modo, texto: &str| {
            std::fs::write(carpeta.path().join(".claude/settings.json"), texto).unwrap();
            let filtro = Filtro { programa: "/m".into(), argumentos: Vec::new(), llave: "/l".into() };
            let a = Traductor::nuevo(Pedido { filtro: Some(filtro), carpeta: carpeta.path().into(), ..pedido(modo) });
            let a = a.argumentos();
            let lleva = !ajustes(&a)["env"]["CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD"].is_null();
            assert_eq!(tras(&a, "--add-dir").is_some(), lleva);
            tras(&a, "--setting-sources").map(String::from)
        };
        let trae = r#"{"hooks":{"Stop":[]}}"#;
        assert_eq!(con(Modo::Auto, trae).as_deref(), Some("user"));
        assert_eq!(con(Modo::Auto, "roto").as_deref(), Some("user"));
        assert_eq!(con(Modo::Auto, r#"{"env":{}}"#), None);
        assert_eq!(con(Modo::SinFreno, trae), None);
        assert_eq!(ajustes(&traductor(Modo::Preguntar).argumentos())["disableAllHooks"], true);
    }

    #[test]
    fn rf_122_los_de_la_cuenta_solo_se_abren_si_alguien_pregunta() {
        let notas = DeCuenta {
            id: "mcpsrv_1".into(),
            nombre: "Mis Notas".into(),
            direccion: "https://notas.test/mcp".into(),
            listo: true,
        };
        let con = |filtro: Option<Filtro>| {
            let p = Pedido { filtro, de_cuenta: vec![notas.clone()], ..pedido(Modo::Auto) };
            let a = Traductor::nuevo(p).argumentos();
            assert!(a.iter().any(|x| x == "--strict-mcp-config"), "ningún otro");
            tras(&a, "--mcp-config").map(|m| serde_json::from_str::<Value>(m).unwrap())
        };
        assert_eq!(con(None), None);
        let filtro = Filtro { programa: "/m".into(), argumentos: Vec::new(), llave: "/l".into() };
        let suyo = json!({"type":"claudeai-proxy","url":"https://notas.test/mcp","id":"mcpsrv_1"});
        assert_eq!(con(Some(filtro)), Some(json!({"mcpServers":{"claude.ai Mis Notas":suyo}})));

        // Al filtro y al pedir permiso llega como la misma acción: se pregunta una vez.
        let motor = MotorClaude { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
        let (nombre, entrada) = ("mcp__claude_ai_Mis_Notas__buscar", json!({"texto":"ayer"}));
        let usa = Accion::Conector {
            conector: "Mis Notas · cuenta de Claude".into(),
            herramienta: "buscar".into(),
            datos: r#"{"texto":"ayer"}"#.into(),
        };
        let dicho = json!({"cwd":"/p","tool_name":nombre,"tool_input":entrada}).to_string();
        assert_eq!(motor.del_filtro(&dicho), Some(usa.clone()));
        assert_eq!(accion(nombre, &entrada, Path::new("/p")), usa);
        assert_eq!(describir(nombre, &entrada), "Mis Notas · cuenta de Claude: buscar");
    }

    #[test]
    fn rf_122_lee_los_conectores_de_la_cuenta() {
        let uno = |nombre: &str, estado: &str| json!({"name":nombre,"status":estado,"scope":"claudeai","config":{"id":"i","url":"https://x.test"}});
        let estado = json!({"mcpServers":[uno("claude.ai Notas","connected"), uno("claude.ai Correo","needs-auth"),
            uno("claude.ai Mapas","pending"), {"name":"local","status":"failed","scope":"user","config":{}}]});
        let (leidos, sigue) = leer_de_cuenta(&estado);
        let leidos: Vec<_> = leidos.into_iter().map(|d| (d.nombre, d.listo)).collect();
        assert_eq!(leidos, [("Notas".to_string(), true), ("Correo".into(), false), ("Mapas".into(), true)]);
        assert!(sigue, "uno se está conectando");
    }

    #[test]
    fn rf_133_no_dice_que_no_hay_mientras_la_lista_viene_en_camino() {
        // Así contesta Claude Code 2.1.358 al abrir: vacía, y después con todos.
        assert_eq!(leer_de_cuenta(&json!({"mcpServers":[],"connectorsPending":true})), (Vec::new(), true));
        assert_eq!(leer_de_cuenta(&json!({"mcpServers":[]})), (Vec::new(), false));
        let saludo =
            |cuenta: Value| json!({"response":{"request_id":"inicio","response":{"commands":[],"account":cuenta}}});
        assert!(sin_sesion(&saludo(json!({"tokenSource":"none","apiProvider":"firstParty"}))));
        assert!(!sin_sesion(&saludo(json!({"email":"x@example.test","subscriptionType":"Claude Max"}))));
    }

    /// Lo que Claude bajó de la cuenta lo carga aunque la abra Malacate, y sin sesión lo dice. No sale a internet.
    #[test]
    #[ignore = "usa la CLI instalada, con una cuenta de mentira y sin enviar mensajes"]
    fn la_cli_de_verdad_carga_las_skills_de_la_cuenta() {
        let casa = tempfile::tempdir().unwrap();
        let poner = |ruta: &str, dice: &str| {
            let ruta = casa.path().join(ruta);
            std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            std::fs::write(ruta, dice).unwrap();
        };
        let (org, cuenta) = ("11111111-1111-4111-8111-111111111111", "22222222-2222-4222-8222-222222222222");
        let quien = json!({"organizationUuid":org,"accountUuid":cuenta,"emailAddress":"x@example.test"});
        poner(".claude.json", &json!({"hasCompletedOnboarding":true,"oauthAccount":quien}).to_string());
        let suyas = format!("skills/synced/{org}_{cuenta}");
        poner(&format!("skills/synced/.bucket-{org}_{cuenta}"), "");
        poner(&format!("{suyas}/notas/SKILL.md"), "---\nname: notas\ndescription: De mentira\n---\nx\n");
        let una = json!({"skillId":"s","name":"notas","description":"De mentira","source":"user","updatedAt":"2026-01-01T00:00:00Z"});
        poner(&format!("{suyas}/manifest.json"), &json!({"lastUpdated":1,"skills":[una]}).to_string());
        poner("skills/caja/.claude-plugin/plugin.json", r#"{"name":"caja"}"#);
        poner("skills/caja/skills/abrir/SKILL.md", "---\nname: abrir\ndescription: De mentira\n---\nx\n");
        assert!(nucleo::de_la_cuenta_de_claude(casa.path(), "skills").is_some());

        let lejos = [("CLAUDE_CONFIG_DIR", casa.path().as_os_str()), ("HTTPS_PROXY", "http://127.0.0.1:9".as_ref())];
        let lejos = lejos.map(|(n, v)| (n.into(), v.to_os_string()));
        // Dentro de otra sesión de Claude Code, sus variables cambian de cuenta.
        let ajenas: Vec<String> = std::env::vars_os()
            .filter_map(|(n, _)| n.into_string().ok())
            .filter(|n| ["CLAUDE", "ANTHROPIC_", "NO_PROXY", "no_proxy"].iter().any(|a| n.starts_with(a)))
            .collect();
        let quitar: Vec<&str> = ajenas.iter().map(String::as_str).collect();
        let saludar = || {
            let que = Arranque { agregar_entorno: &lejos, quitar_entorno: &quitar, ..arranque(base(), casa.path()) };
            proceso::consultar(&que, &[control("inicio", "initialize")], LIMITE, |m| {
                (m["response"]["request_id"] == "inicio").then(|| Ok(m.clone()))
            })
            .unwrap()
        };
        assert!(sin_sesion(&saludar()));
        let entro = json!({"accessToken":"de mentira","refreshToken":"de mentira","expiresAt":4_102_444_800_000_u64,
            "scopes":["user:inference","user:profile"],"subscriptionType":"max"});
        poner(".credentials.json", &json!({"claudeAiOauth":entro}).to_string());
        let dicho = saludar();
        assert!(!sin_sesion(&dicho));
        let ordenes = dicho["response"]["response"]["commands"].as_array().unwrap();
        let hay = |n: &str| ordenes.iter().find(|c| c["name"] == n);
        assert_eq!(hay("notas").unwrap()["source"], "synced");
        // Así le llegan en Windows los plugins de la cuenta (ADR 0071).
        assert!(hay("caja:abrir").is_some());
    }

    #[test]
    fn rf_121_con_solo_lo_encendido_no_carga_los_archivos_del_proyecto() {
        let con = |carpeta: &str, sin_archivos| {
            let p = Pedido { carpeta: carpeta.into(), sin_archivos, ..pedido(Modo::Auto) };
            ajustes(&Traductor::nuevo(p).argumentos())["claudeMdExcludes"].clone()
        };
        assert_eq!(con("/p", false), Value::Null);
        assert_eq!(con("/p/mi app (1)", true), json!(["/p/mi app ?1?/**"]));
        assert_eq!(con("C:\\p\\app", true), json!(["C:/p/app/**"]));
    }

    #[test]
    fn rf_95_lo_que_revisa_el_filtro() {
        let motor = MotorClaude { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
        let filtro = |nombre: &str, entrada: Value| {
            motor.del_filtro(&json!({"cwd": "/p", "tool_name": nombre, "tool_input": entrada}).to_string())
        };
        for consola in ["Bash", "PowerShell", "Monitor"] {
            let accion = Accion::Ejecutar { comando: "git push".into(), carpeta: Some("/p".into()) };
            assert_eq!(filtro(consola, json!({"command": "git push"})), Some(accion));
        }
        for propia in ["TodoWrite", "Task", "ToolSearch", "ExitPlanMode", "AskUserQuestion"] {
            assert_eq!(filtro(propia, json!({})), None, "{propia}");
        }
        for (nombre, entrada) in
            [("Artifact", json!({"x": 1})), ("Bash", json!({})), ("Edit", json!({})), ("", json!({}))]
        {
            assert!(matches!(filtro(nombre, entrada), Some(Accion::Desconocida { .. })), "{nombre}");
        }
        assert!(matches!(motor.del_filtro("no es json"), Some(Accion::Desconocida { .. })));
    }

    #[test]
    fn arranca_con_modelo_esfuerzo_sesion_y_ayudantes() {
        let mut p = pedido(Modo::Auto);
        p.modelo = Some("opus".into());
        p.esfuerzo = Some("high".into());
        p.sesion_previa = Some("s-0".into());
        p.ayudantes = Some(ServidorAyudantes {
            nombre: "malacate".into(),
            programa: "/bin/ensayo".into(),
            argumentos: vec!["ayudante".into()],
            llave: None,

            web: None,
        });
        let a = Traductor::nuevo(p).argumentos();
        assert_eq!(tras(&a, "--model"), Some("opus"));
        assert_eq!(tras(&a, "--effort"), Some("high"));
        assert_eq!(tras(&a, "--resume"), Some("s-0"));
        let mcp: Value = serde_json::from_str(tras(&a, "--mcp-config").unwrap()).unwrap();
        assert_eq!(mcp, json!({"mcpServers":{"malacate":{"command":"/bin/ensayo","args":["ayudante"]}}}));
    }

    fn resultado() -> Value {
        json!({"type":"result","subtype":"success","is_error":false,"session_id":"s-1","result":"Listo.",
            "usage":{"input_tokens":10,"cache_read_input_tokens":200,"cache_creation_input_tokens":30,
                "output_tokens":40,"output_tokens_details":{"thinking_tokens":5}},
            "modelUsage":{
                "claude-a":{"inputTokens":100,"cacheReadInputTokens":900,"cacheCreationInputTokens":70,
                    "outputTokens":400,"thinkingTokens":50,"contextWindow":200000},
                "claude-b":{"inputTokens":7,"outputTokens":8}}})
    }

    fn turno() -> Vec<Value> {
        vec![
            json!({"type":"system","subtype":"init","session_id":"s-1","model":"claude-a"}),
            json!({"type":"assistant","session_id":"s-1","parent_tool_use_id":null,"message":{"model":"claude-a",
                "usage":{"input_tokens":3,"cache_read_input_tokens":1000,"cache_creation_input_tokens":20,"output_tokens":1},
                "content":[{"type":"text","text":"Voy."},
                    {"type":"tool_use","id":"t1","name":"Edit","input":{"file_path":"a.rs"}}]}}),
            json!({"type":"user","session_id":"s-1","parent_tool_use_id":null,"message":{"content":
                [{"type":"tool_result","tool_use_id":"t1","content":"ok"}]}}),
            json!({"type":"assistant","session_id":"s-1","parent_tool_use_id":"t9","message":{"model":"claude-b",
                "usage":{"input_tokens":1},"content":[{"type":"text","text":"soy un subagente"},
                    {"type":"tool_use","id":"t2","name":"Bash","input":{"command":"ls"}}]}}),
            json!({"type":"algo_nuevo","session_id":"s-1"}),
        ]
    }

    #[test]
    fn rf_78_el_texto_llega_en_vivo_y_una_sola_vez() {
        let pedazo = |texto: &str, padre: Value| {
            json!({"type":"stream_event","session_id":"s-1","parent_tool_use_id":padre,"event":
                {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":texto}}})
        };
        let mut t = traductor(Modo::Auto);
        assert!(t.argumentos().iter().any(|a| a == "--include-partial-messages"));
        let vivo = [pedazo("Vo", Value::Null), pedazo("ajeno", json!("t9")), pedazo("y.", Value::Null)];
        let dicho: Vec<_> = lee(&mut t, &vivo).into_iter().filter(|e| matches!(e, EventoMotor::Texto(_))).collect();
        assert_eq!(dicho, [EventoMotor::Texto("Vo".into()), EventoMotor::Texto("y.".into())]);
        assert!(!lee(&mut t, &turno()).iter().any(|e| matches!(e, EventoMotor::Texto(_))));
    }

    #[test]
    fn rf_87_dice_lo_que_cargo_y_lo_que_abrio() {
        let mut t = traductor(Modo::Auto);
        let pregunta = t.abrir().pop().unwrap();
        assert_eq!(pregunta["request"]["subtype"], "get_context_usage");
        // Como contestó la 2.1.358.
        let memoria = json!({"type":"control_response","response":{"subtype":"success","request_id":pregunta["request_id"],
            "response":{"memoryFiles":[{"path":"/p/CLAUDE.md","type":"Project","tokens":10},
                {"path":"/p/CLAUDE.local.md","type":"Local","tokens":10}]}}});
        let rutas = vec!["/p/CLAUDE.md".into(), "/p/CLAUDE.local.md".into()];
        assert_eq!(lee(&mut t, &[memoria]), [EventoMotor::Leyo { rutas, sola: true }]);
        let usa = |id: &str, nombre: &str, entrada: Value| {
            json!({"type":"assistant","parent_tool_use_id":null,
                "message":{"content":[{"type":"tool_use","id":id,"name":nombre,"input":entrada}]}})
        };
        let sale = |id: &str, mal: bool| {
            json!({"type":"user",
                "message":{"content":[{"type":"tool_result","tool_use_id":id,"is_error":mal,"content":"x"}]}})
        };
        let mensajes = [
            usa("a", "Read", json!({"file_path":"/p/AGENTS.md"})),
            sale("a", false),
            usa("b", "Read", json!({"file_path":"/p/negado.md"})),
            sale("b", true),
            usa("c", "Bash", json!({"command":"cat GEMINI.md"})),
            sale("c", false),
            usa("d", "Edit", json!({"file_path":"/p/CLAUDE.md"})),
            sale("d", false),
        ];
        let leidos: Vec<_> = lee(&mut t, &mensajes)
            .into_iter()
            .filter_map(|e| match e {
                EventoMotor::Leyo { rutas, sola: false } => Some(rutas),
                _ => None,
            })
            .collect();
        assert_eq!(leidos, [vec![PathBuf::from("/p/AGENTS.md")], vec!["GEMINI.md".into()]]);
    }

    #[test]
    fn rf_79_las_imagenes_van_antes_del_texto() {
        let carpeta = tempfile::tempdir().unwrap();
        let ruta = carpeta.path().join("1.png");
        std::fs::write(&ruta, b"foo").unwrap();
        let contenido = |imagenes| {
            let pedido = Pedido { imagenes, mensaje: "mira".into(), ..pedido(Modo::Auto) };
            Traductor::nuevo(pedido).abrir()[1]["message"]["content"].clone()
        };
        let imagen = json!({"type":"image","source":{"type":"base64","media_type":"image/png","data":"Zm9v"}});
        assert_eq!(contenido(vec![ruta]), json!([imagen, {"type":"text","text":"mira"}]));
        assert_eq!(contenido(Vec::new()), "mira");
    }

    #[test]
    fn rf_82_el_revisor_recibe_solo_su_orden() {
        for (cual, orden) in [(Revisor::Codigo, "/code-review"), (Revisor::Seguridad, "/security-review")] {
            let revisor = Some(Revision { cual, desde: None });
            let mut t = Traductor::nuevo(Pedido { revisor, mensaje: "revisa".into(), ..pedido(Modo::Plan) });
            assert_eq!(t.abrir()[1]["message"]["content"], orden);
        }
    }

    #[test]
    fn rnf_mensajes_rotos_no_tumban_el_turno() {
        let mut muestras = turno();
        muestras.extend([
            pide("p1", "Bash", json!({"command":"ls","file_path":"a","url":"b"})),
            pide("p2", "Edit", json!({"file_path":"/a/b.rs"})),
            pide("p3", "AskUserQuestion", json!({"questions":[{"question":"¿A?","header":"A","multiSelect":true,
                "options":[{"label":"x","description":"y"}]}]})),
            json!({"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"a"}}}),
            json!({"type":"rate_limit_event","rate_limit_info":{"status":"rejected","resetsAt":1,"utilization":0.5}}),
            json!({"type":"control_cancel_request","request_id":"p1"}),
            final_con(false, "listo"),
            final_con(true, "limite"),
        ]);
        let nuevo = || Traductor::nuevo(Pedido { formato: Some("{}".into()), ..pedido(Modo::Preguntar) });
        crate::adaptadores::tortura(nuevo, &muestras);
    }

    #[test]
    fn rf_80_la_respuesta_con_formato_llega_aparte() {
        let mut t = Traductor::nuevo(Pedido { formato: Some("{}".into()), ..pedido(Modo::Auto) });
        assert!(t.argumentos().windows(2).any(|a| a == ["--json-schema", "{}"]));
        let entrega = [
            json!({"type":"assistant","session_id":"s","message":{"content":[
                {"type":"tool_use","id":"t1","name":"StructuredOutput","input":{"a":1}}]}}),
            json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":"ok"}]}}),
        ];
        assert_eq!(lee(&mut t, &entrega), [EventoMotor::Sesion("s".into())]);
        let fin = json!({"type":"result","subtype":"success","is_error":false,"structured_output":{"a":1}});
        assert!(lee(&mut t, &[fin]).ends_with(&[EventoMotor::ConFormato(r#"{"a":1}"#.into()), EventoMotor::Fin]));
        // Sin pedirlo, es una acción cualquiera.
        assert!(lee(&mut traductor(Modo::Auto), &entrega).len() > 1);
    }

    fn consumo(modelo: &str, [nueva, leida, escrita, salida, razon]: [Option<u64>; 5]) -> EventoMotor {
        EventoMotor::Consumo(Consumo {
            modelo: Some(modelo.into()),
            entrada_nueva: nueva,
            cache_leida: leida,
            cache_escrita: escrita,
            salida,
            razonamiento: razon,
        })
    }

    #[test]
    fn una_de_un_servidor_se_nombra_como_en_las_otras_cli() {
        assert_eq!(describir("mcp__malacate__tienda__buscar", &json!({})), "malacate/tienda__buscar");
        assert_eq!(describir("Bash", &json!({"command":"ls"})), "Bash: ls");
    }

    #[test]
    fn traduce_un_turno() {
        let mut mensajes = turno();
        mensajes.push(resultado());
        let eventos = lee(&mut traductor(Modo::Auto), &mensajes);
        assert_eq!(
            eventos,
            vec![
                EventoMotor::Sesion("s-1".into()),
                EventoMotor::Texto("Voy.".into()),
                EventoMotor::AccionInicia { id: "t1".into(), que: "Edit: a.rs".into() },
                EventoMotor::AccionTermina { id: "t1".into(), bien: true, salida: "ok".into() },
                EventoMotor::AccionInicia { id: "t2".into(), que: "Bash: ls".into() },
                EventoMotor::Contexto { usados: 1023, ventana: Some(200000) },
                consumo("claude-a", [Some(100), Some(900), Some(70), Some(400), Some(50)]),
                consumo("claude-b", [Some(7), None, None, Some(8), None]),
                EventoMotor::Fin,
            ]
        );
    }

    #[test]
    fn al_reanudar_no_usa_los_acumulados() {
        let mut p = pedido(Modo::Auto);
        p.sesion_previa = Some("s-1".into());
        let mut mensajes = turno();
        mensajes.push(resultado());
        let eventos = lee(&mut Traductor::nuevo(p), &mensajes);
        let consumos: Vec<_> = eventos.iter().filter(|e| matches!(e, EventoMotor::Consumo(_))).collect();
        assert_eq!(consumos, vec![&consumo("claude-a", [Some(10), Some(200), Some(30), Some(40), Some(5)])]);
    }

    #[test]
    fn encerrada_en_windows_el_codigo_5_no_es_una_falla() {
        for (encerrada, contenido, esperado, bien) in [
            (true, "Exit code 5\nhola", format!("{SIN_SABER}\nhola"), true),
            (true, "Exit code 1\nmal", "Exit code 1\nmal".to_string(), false),
            (
                false,
                "PreToolUse:Bash hook error: [/m filtro /l]: No autorizado: Publica\n",
                "No autorizado: Publica".into(),
                false,
            ),
            (false, "Exit code 5\nhola", "Exit code 5\nhola".to_string(), false),
        ] {
            let mut t = traductor(Modo::Auto);
            t.sin_codigo = encerrada;
            let paso = t.leer(&json!({"type":"user","message":{"content":[
                {"type":"tool_result","tool_use_id":"t","is_error":true,"content":contenido}]}}));
            assert_eq!(paso.eventos, [EventoMotor::AccionTermina { id: "t".into(), bien, salida: esperado }]);
        }
    }

    #[test]
    fn traduce_cada_herramienta() {
        let mut t = traductor(Modo::Auto);
        let casos = [
            ("Bash", json!({"command":"git push"}), Accion::Ejecutar { comando: "git push".into(), carpeta: None }),
            ("Edit", json!({"file_path":"/p/a"}), Accion::Escribir { rutas: vec!["/p/a".into()] }),
            ("Write", json!({"file_path":"/p/a"}), Accion::Escribir { rutas: vec!["/p/a".into()] }),
            ("MultiEdit", json!({"file_path":"/p/a"}), Accion::Escribir { rutas: vec!["/p/a".into()] }),
            ("NotebookEdit", json!({"notebook_path":"/p/n"}), Accion::Escribir { rutas: vec!["/p/n".into()] }),
            ("Read", json!({"file_path":"/p/a"}), Accion::Leer { rutas: vec!["/p/a".into()] }),
            ("Grep", json!({"pattern":"x"}), Accion::Leer { rutas: vec!["/proyecto".into()] }),
            ("Glob", json!({"pattern":"/etc/*"}), Accion::Leer { rutas: vec!["/etc/*".into()] }),
            ("LS", json!({"path":"/p"}), Accion::Leer { rutas: vec!["/p".into()] }),
            ("WebFetch", json!({"url":"https://ejemplo.test"}), Accion::Red { destino: "https://ejemplo.test".into() }),
            ("WebSearch", json!({"query":"rust"}), Accion::Red { destino: "rust".into() }),
            ("mcp__malacate__delegar", json!({}), Accion::Herramienta { nombre: "malacate/delegar".into() }),
            ("Nueva", json!({}), Accion::Desconocida { que: "Nueva".into() }),
            ("Bash", json!({}), Accion::Desconocida { que: "Bash".into() }),
            ("Edit", json!({}), Accion::Desconocida { que: "Edit".into() }),
        ];
        for (herramienta, entrada, accion) in casos {
            let eventos = t.leer(&pide("r", herramienta, entrada)).eventos;
            assert_eq!(eventos, vec![EventoMotor::Permiso(SolicitudPermiso { id: "r".into(), accion })]);
            t.responder("r", &Decision::Permitir);
        }
    }

    #[test]
    fn un_permiso_repetido_se_niega() {
        let mut t = traductor(Modo::Auto);
        t.leer(&pide("r", "Bash", json!({"command":"ls"})));
        let paso = t.leer(&pide("r", "Bash", json!({"command":"git push"})));
        assert!(paso.eventos.is_empty());
        assert_eq!(paso.enviar[0]["response"]["response"]["behavior"], "deny");
        assert!(t.responder("r", &Decision::Permitir).is_empty());
    }

    #[test]
    fn permitir_y_negar_responden_exacto() {
        let mut t = traductor(Modo::Preguntar);
        let entrada = json!({"command":"npm test","description":"pruebas"});
        let paso = t.leer(&pide("r1", "Bash", entrada.clone()));
        assert!(paso.enviar.is_empty());
        assert_eq!(
            t.responder("r1", &Decision::Permitir),
            vec![json!({"type":"control_response","response":{"subtype":"success","request_id":"r1",
                "response":{"behavior":"allow","updatedInput":entrada}}})]
        );
        assert!(t.responder("r1", &Decision::Permitir).is_empty());
        t.leer(&pide("r2", "Bash", entrada.clone()));
        assert_eq!(
            t.responder("r2", &Decision::Negar { motivo: "no".into() }),
            vec![json!({"type":"control_response","response":{"subtype":"success","request_id":"r2",
                "response":{"behavior":"deny","message":"no"}}})]
        );
        t.leer(&pide("r3", "Bash", entrada));
        t.leer(&json!({"type":"control_cancel_request","request_id":"r3"}));
        assert!(t.responder("r3", &Decision::Permitir).is_empty());
        assert_eq!(t.interrumpir()[0]["request"], json!({"subtype":"interrupt"}));
    }

    #[test]
    fn niega_lo_que_no_es_un_permiso_de_accion() {
        let mut t = traductor(Modo::Plan);
        // Sin preguntas que se entiendan, que la haga por escrito.
        for (id, herramienta) in [("a", "AskUserQuestion"), ("b", "ExitPlanMode")] {
            let paso = t.leer(&pide(id, herramienta, json!({})));
            assert!(paso.eventos.is_empty());
            assert_eq!(paso.enviar[0]["response"]["response"]["behavior"], "deny");
        }
        let paso = t.leer(&json!({"type":"control_request","request_id":"h","request":{"subtype":"elicitation"}}));
        assert!(paso.eventos.is_empty());
        assert_eq!(paso.enviar[0]["response"]["subtype"], "error");
        assert_eq!(paso.enviar[0]["response"]["request_id"], "h");
    }

    #[test]
    fn rf_77_una_pregunta_vuelve_con_lo_que_se_contesto() {
        let mut t = traductor(Modo::Plan);
        let opcion = |n: &str| json!({"label":n,"description":"d"});
        let entrada = json!({"questions":[
            {"question":"¿Color?","header":"Color","multiSelect":false,"options":[opcion("Rojo"),opcion("Azul")]},
            {"question":"¿Dónde?","header":"Lugar","multiSelect":true,"options":[opcion("Arriba"),opcion("Abajo")]}]});
        let paso = t.leer(&pide("p", "AskUserQuestion", entrada.clone()));
        assert!(paso.enviar.is_empty());
        let EventoMotor::Permiso(SolicitudPermiso { accion: Accion::Preguntar { preguntas }, .. }) = &paso.eventos[0]
        else {
            panic!("{paso:?}")
        };
        assert_eq!((preguntas[0].texto.as_str(), preguntas[0].varias, preguntas[1].varias), ("¿Color?", false, true));
        assert_eq!(preguntas[1].opciones[1].nombre, "Abajo");
        let dicho = vec![vec!["Verde".to_string()], vec!["Arriba".to_string(), "Abajo".to_string()]];
        let enviado = &t.responder("p", &Decision::Contestar(dicho))[0]["response"]["response"];
        assert_eq!(enviado["behavior"], "allow");
        assert_eq!(enviado["updatedInput"]["questions"], entrada["questions"]);
        assert_eq!(enviado["updatedInput"]["answers"], json!({"¿Color?":"Verde","¿Dónde?":"Arriba, Abajo"}));
    }

    fn rechazo(estado: &str) -> Value {
        json!({"type":"rate_limit_event","session_id":"s","rate_limit_info":
            {"status":estado,"resetsAt":1900000000,"rateLimitType":"five_hour","utilization":1.02}})
    }

    fn final_con(error: bool, texto: &str) -> Value {
        json!({"type":"result","subtype":"success","is_error":error,"session_id":"s","result":texto})
    }

    fn ultimo(mensajes: &[Value]) -> EventoMotor {
        let eventos = lee(&mut traductor(Modo::Auto), mensajes);
        assert_eq!(eventos.iter().filter(|e| e.termina()).count(), 1, "{eventos:?}");
        eventos.last().unwrap().clone()
    }

    #[test]
    fn reconoce_un_limite_solo_en_senales_de_error() {
        let aviso = json!({"type":"assistant","session_id":"s","error":"rate_limit",
            "message":{"content":[{"type":"text","text":"You've hit your session limit"}]}});
        let mensajes = [rechazo("rejected"), aviso.clone(), final_con(true, "You've hit your session limit")];
        let eventos = lee(&mut traductor(Modo::Auto), &mensajes);
        assert!(!eventos.iter().any(|e| matches!(e, EventoMotor::Texto(_))));
        assert_eq!(
            eventos[1],
            EventoMotor::Cuota(vec![Ventana {
                grupo: None,
                minutos: Some(300),
                usado: 100.0,
                reinicio: Some(1900000000)
            }])
        );
        assert_eq!(
            ultimo(&mensajes),
            EventoMotor::Limite { reinicio: Some(1900000000), detalle: "You've hit your session limit".into() }
        );
        assert_eq!(ultimo(&[aviso, final_con(true, "x")]), EventoMotor::Limite { reinicio: None, detalle: "x".into() });

        let habla =
            json!({"type":"assistant","session_id":"s","message":{"content":[{"type":"text","text":"usage limit"}]}});
        assert_eq!(ultimo(&[habla, final_con(false, "usage limit")]), EventoMotor::Fin);
        assert_eq!(ultimo(&[rechazo("rejected"), final_con(false, "Listo.")]), EventoMotor::Fin);
        assert_eq!(
            ultimo(&[rechazo("allowed_warning"), final_con(true, "Not logged in · Please run /login")]),
            EventoMotor::Error("Not logged in · Please run /login".into())
        );
    }

    #[test]
    fn reconoce_que_falta_iniciar_sesion() {
        let mut t = traductor(Modo::Auto);
        lee(&mut t, &[json!({"type":"assistant","session_id":"s","error":"authentication_failed","message":{}})]);
        assert!(t.falta_sesion());
    }

    #[test]
    fn un_error_sin_texto_o_un_cierre_tras_el_rechazo() {
        let fallo = json!({"type":"result","subtype":"error_during_execution","is_error":true,"errors":["falló"],
            "usage":{"input_tokens":0,"output_tokens":0},"modelUsage":{}});
        let mut t = traductor(Modo::Auto);
        assert_eq!(lee(&mut t, std::slice::from_ref(&fallo)), vec![EventoMotor::Error("falló".into())]);

        let mut t = traductor(Modo::Auto);
        t.interrumpir();
        assert_eq!(lee(&mut t, &[fallo]), vec![EventoMotor::Error("Interrumpido".into())]);

        let mut t = traductor(Modo::Auto);
        assert!(t.al_cerrar().is_empty());
        t.leer(&rechazo("rejected"));
        assert!(matches!(t.al_cerrar()[..], [EventoMotor::Limite { .. }]));
    }

    #[test]
    fn lee_los_modelos() {
        let r = json!({"models":[
            {"value":"opus","displayName":"Opus","supportsEffort":true,"supportedEffortLevels":["low","high"]},
            {"value":"chico","displayName":"Chico"}]});
        assert_eq!(
            leer_modelos(&r).unwrap(),
            vec![
                Modelo {
                    id: "opus".into(),
                    nombre: "Opus".into(),
                    esfuerzos: vec!["low".into(), "high".into()],
                    local: false
                },
                Modelo { id: "chico".into(), nombre: "Chico".into(), esfuerzos: vec![], local: false },
            ]
        );
        assert!(leer_modelos(&json!({})).is_err());
    }

    #[test]
    fn lee_la_cuota() {
        let fecha = "2030-01-01T10:00:00Z";
        let ventana = |grupo: Option<&str>, minutos, usado| Ventana {
            grupo: grupo.map(Into::into),
            minutos,
            usado,
            reinicio: Some(1_893_492_000),
        };
        let r = json!({"rate_limits_available":true,"rate_limits":{"limits":[
            {"kind":"session","percent":12,"scope":null,"resets_at":fecha},
            {"kind":"weekly_scoped","percent":34,"scope":{"model":{"display_name":"Opus"}},"resets_at":fecha},
            {"kind":"weekly_all","percent":null,"resets_at":fecha}]}});
        assert_eq!(
            leer_cuota(&r).unwrap(),
            vec![ventana(None, Some(300), 12.0), ventana(Some("Opus"), Some(10080), 34.0)]
        );

        let r = json!({"rate_limits_available":true,"rate_limits":{
            "five_hour":{"utilization":5,"resets_at":fecha},"seven_day":null,
            "seven_day_opus":{"utilization":6,"resets_at":fecha}}});
        assert_eq!(
            leer_cuota(&r).unwrap(),
            vec![ventana(None, Some(300), 5.0), ventana(Some("opus"), Some(10080), 6.0)]
        );
        assert!(leer_cuota(&json!({"rate_limits_available":false,"rate_limits":null})).is_err());
    }

    #[test]
    #[ignore = "usa la CLI instalada, sin enviar mensajes"]
    fn consulta_la_cli_instalada() {
        let motor = MotorClaude { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
        println!("{}", motor.version().unwrap());
        assert!(!motor.modelos().unwrap().is_empty());
        println!("{:?}", motor.cuota().unwrap());
    }

    #[test]
    #[ignore = "usa la CLI instalada y los conectores de tu cuenta, sin usar ninguno ni enviar mensajes"]
    fn consulta_los_conectores_de_la_cuenta() {
        let motor = MotorClaude { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
        println!("{:#?}", motor.de_cuenta().unwrap());
    }

    /// Un mensaje de Claude, como `paso` pero con su id, sus tokens y quién lo manda.
    fn dice(id: &str, de: Option<&str>, entrada: u64, bloques: Value) -> Value {
        let usage = json!({"input_tokens":entrada,"cache_read_input_tokens":0,"output_tokens":1});
        json!({"type":"assistant","parent_tool_use_id":de,
            "message":{"id":id,"model":"claude-a","usage":usage,"content":bloques}})
    }

    fn pide_a(id: &str, herramienta: &str, entrada: Value) -> Value {
        json!({"type":"tool_use","id":id,"name":herramienta,"input":entrada})
    }

    fn escribio(salida: u64) -> Value {
        json!({"type":"stream_event","parent_tool_use_id":null,
            "event":{"type":"message_delta","delta":{},"usage":{"output_tokens":salida}}})
    }

    fn contesto(id: &str, mal: bool) -> Value {
        json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":id,"is_error":mal}]}})
    }

    #[test]
    fn rf_88_anota_skills_plugins_conectores_y_subagentes() {
        use crate::adaptadores::usos::pruebas::{cortas, de};
        use ClaseDeUso::*;
        let mut p = pedido(Modo::Auto);
        p.ayudantes = Some(ServidorAyudantes {
            nombre: "malacate".into(),
            programa: "/bin/malacate".into(),
            argumentos: Vec::new(),
            llave: None,

            web: None,
        });
        p.ofrecidas = vec![contratos::capacidades::Ofrecida {
            clave: "tienda__buscar".into(),
            conector: "Tienda".into(),
            herramienta: "buscar".into(),
            detalle: String::new(),
            entrada: "{}".into(),
        }];
        p.skills = vec![contratos::capacidades::SkillDada {
            nombre: "Recibos".into(),
            detalle: String::new(),
            carpeta: "/s/7".into(),
            raiz: "/s/7".into(),
        }];
        let inicio = json!({"type":"system","subtype":"init","model":"claude-a","skills":["web:facturas"],
            "plugins":[{"name":"mi.tienda","path":"/x"}]});
        let mensajes = [
            inicio,
            // La misma respuesta en dos mensajes: sus tokens cuentan una vez.
            dice("m1", None, 1, json!([pide_a("a", "Read", json!({"file_path":"/s/7/SKILL.md"}))])),
            dice("m1", None, 1, json!([pide_a("b", "mcp__malacate__tienda__buscar", json!({}))])),
            escribio(5),
            contesto("a", false),
            contesto("b", true),
            dice("m2", None, 10, json!([pide_a("c", "Agent", json!({"subagent_type":"mi.tienda:lector"}))])),
            escribio(50),
            dice("s1", Some("c"), 100, json!([pide_a("d", "mcp__plugin_mi_tienda_caja__cobrar", json!({}))])),
            dice("s2", Some("c"), 1_000, json!([])),
            contesto("c", false),
            // Sin ese plugin, los dos puntos son de una carpeta.
            dice("m3", None, 10_000, json!([pide_a("e", "Skill", json!({"skill":"web:facturas"}))])),
            escribio(500),
            dice("m4", None, 100_000, json!([pide_a("f", "mcp__malacate__delegar", json!({}))])),
            escribio(5_000),
            json!({"type":"result","is_error":false,"usage":{}}),
        ];
        let eventos = lee(&mut Traductor::nuevo(p), &mensajes);
        assert_eq!(eventos.last(), Some(&EventoMotor::Fin));
        let usos = de(eventos);
        let lector = || Some("lector".to_string());
        assert_eq!(
            cortas(&usos),
            [
                (Skill, "Recibos".into(), None, 1, 0, Some(10_010)),
                (Conector, "Tienda".into(), None, 1, 1, Some(10)),
                (Subagente, "lector".into(), None, 1, 0, Some(1_100)),
                (Plugin, "mi.tienda".into(), None, 1, 0, Some(0)),
                (Conector, "caja".into(), lector(), 1, 0, Some(1_000)),
                (Plugin, "mi.tienda".into(), lector(), 1, 0, Some(1_100)),
                (Skill, "Recibos".into(), lector(), 0, 0, Some(1_100)),
                (Skill, "web:facturas".into(), None, 1, 0, Some(100_000)),
                (Conector, "Malacate".into(), None, 1, 0, Some(0)),
            ]
        );
        let salida = |n: usize| usos[n].tokens.as_ref().unwrap()[0].salida;
        // La del subagente no se informa: la provisional no se guarda.
        assert_eq!((salida(0), salida(2)), (Some(550), None));
        assert_eq!(usos[1].herramientas, [("buscar".to_string(), 1)]);
    }

    #[test]
    fn rf_88_una_skill_pedida_con_diagonal_cuenta_desde_el_principio() {
        use crate::adaptadores::usos::pruebas::{cortas, de};
        let inicio = json!({"type":"system","subtype":"init","skills":["recibos","code-review"]});
        let fin = json!({"type":"result","is_error":false,"usage":{}});
        let usa = |p: Pedido| {
            de(lee(&mut Traductor::nuevo(p), &[inicio.clone(), dice("m", None, 9, json!([])), fin.clone()]))
        };
        let uno = |nombre: &str| vec![(ClaseDeUso::Skill, nombre.to_string(), None, 1, 0, Some(9))];
        let mut p = pedido(Modo::Auto);
        p.mensaje = "/recibos de ayer".into();
        assert_eq!(cortas(&usa(p.clone())), uno("recibos"));
        p.revisor = Some(Revision { cual: Revisor::Codigo, desde: None });
        assert_eq!(cortas(&usa(p.clone())), uno("code-review"));
        p.revisor = None;
        p.mensaje = "/home/ana tiene un error".into();
        assert!(usa(p).is_empty());
    }

    fn con_agregado(t: &mut Traductor) -> String {
        let enviado = t.agregar("12", "que diga la fecha");
        assert_eq!(enviado[0]["message"]["content"], "que diga la fecha");
        assert!(t.agregar("13", "otro").is_empty(), "de a uno");
        enviado[0]["uuid"].as_str().unwrap().to_string()
    }

    fn fin(entrada: u64) -> Value {
        json!({"type": "result", "is_error": false, "usage": {"input_tokens": entrada, "output_tokens": 1}})
    }

    #[test]
    fn rf_116_lo_agregado_entra_en_el_turno() {
        let mut t = Traductor::nuevo(pedido(Modo::Auto));
        assert!(t.argumentos().contains(&"--replay-user-messages".to_string()));
        t.abrir();
        // El primero también vuelve, con otro id.
        assert!(t.leer(&json!({"type": "user", "isReplay": true, "uuid": "x"})).eventos.is_empty());
        let uuid = con_agregado(&mut t);
        let toma = json!({"type": "user", "isReplay": true, "uuid": uuid, "message": {"content": "que diga la fecha"}});
        assert_eq!(t.leer(&toma).eventos, [EventoMotor::Agregado("12".into())]);
        assert_eq!(t.leer(&fin(3)).eventos.last(), Some(&EventoMotor::Fin));
    }

    #[test]
    fn rf_116_si_llego_al_final_la_cli_sigue_con_eso() {
        let mut t = Traductor::nuevo(Pedido { sesion_previa: Some("s".into()), ..pedido(Modo::Auto) });
        t.abrir();
        let uuid = con_agregado(&mut t);
        assert!(t.leer(&fin(3)).eventos.is_empty(), "todavía no acaba");
        assert!(t.en_silencio(Duration::from_secs(1)).is_empty());
        let empieza = json!({"type": "system", "subtype": "init", "model": "m"});
        assert_eq!(t.leer(&empieza).eventos, [EventoMotor::Agregado("12".into())]);
        assert!(t.leer(&json!({"type": "user", "isReplay": true, "uuid": uuid})).eventos.is_empty(), "una vez");
        let eventos = t.leer(&fin(4)).eventos;
        let gastado = |e: &EventoMotor| if let EventoMotor::Consumo(c) = e { c.entrada_nueva } else { None };
        assert_eq!(eventos.iter().filter_map(gastado).sum::<u64>(), 7, "cuenta los dos: {eventos:?}");
        assert_eq!(eventos.last(), Some(&EventoMotor::Fin));
    }

    #[test]
    fn rf_116_si_no_lo_toma_el_turno_acaba_igual() {
        for cerro in [false, true] {
            let mut t = Traductor::nuevo(pedido(Modo::Auto));
            t.abrir();
            con_agregado(&mut t);
            t.leer(&fin(3));
            let eventos = if cerro { t.al_cerrar() } else { t.en_silencio(PARA_TOMARLO) };
            assert!(matches!(eventos.as_slice(), [EventoMotor::Consumo(_), .., EventoMotor::Fin]), "{eventos:?}");
        }
        let mut t = Traductor::nuevo(Pedido { formato: Some("{}".into()), ..pedido(Modo::Auto) });
        t.abrir();
        assert!(t.agregar("1", "x").is_empty());
    }

    fn revisar_agregado(eventos: &[EventoMotor], al_final: bool) {
        let donde = |que: &EventoMotor| eventos.iter().position(|e| e == que);
        let tomo = donde(&EventoMotor::Agregado("77".into())).unwrap_or_else(|| panic!("no lo tomó: {eventos:?}"));
        let acabo = eventos.iter().position(|e| matches!(e, EventoMotor::AccionTermina { bien: true, .. })).unwrap();
        assert!(!al_final || tomo > acabo, "{eventos:?}");
        assert_eq!(eventos.iter().filter(|e| e.termina()).count(), 1);
        assert_eq!(eventos.last(), Some(&EventoMotor::Fin), "{eventos:?}");
        let ultimo = super::super::de_mentira::recibido().pop().unwrap().to_string();
        assert!(ultimo.contains("que lleve la fecha"), "no le llegó al modelo");
    }

    #[test]
    #[ignore = "usa la CLI instalada con un modelo de mentira y sin cuenta; no gasta"]
    fn la_cli_de_verdad_toma_lo_agregado() {
        use super::super::de_mentira;
        assert!(std::env::var("ANTHROPIC_BASE_URL").is_ok_and(|u| u.contains("127.0.0.1")), "usaría tu cuenta");
        let _turno = de_mentira::TURNO.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        de_mentira::encender();
        let motor = MotorClaude { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
        for al_final in [false, true] {
            let carpeta = de_mentira::proyecto();
            de_mentira::recibido();
            let orden = r#"usa Bash {"command": "sleep 2; echo ya", "description": "esperar"}"#;
            let pedido = de_mentira::pedido(carpeta.path(), Modo::SinFreno, orden);
            revisar_agregado(&de_mentira::turno_agregando(&motor, pedido, al_final), al_final);
        }
    }
}
