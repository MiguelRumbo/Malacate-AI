//! Codex: `codex app-server`, JSON-RPC por líneas.

use crate::adaptadores::{es_limite, texto_de};
use crate::proceso::{Arranque, consultar, ejecutar};
use crate::sesion::{Paso, SesionCli, Traductor as _};
use contratos::motores::*;
use contratos::permisos::{Accion, Modo};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;

const PROGRAMA: &str = "codex";
/// Si Malacate corre dentro de otro Codex, estas le harían creer que ya está encerrado.
const QUITAR: &[&str] = &["CODEX_SANDBOX", "CODEX_SANDBOX_NETWORK_DISABLED", "CODEX_THREAD_ID", "CODEX_CI"];
const LIMITE: Duration = Duration::from_secs(30);

pub struct MotorCodex;

impl Motor for MotorCodex {
    fn ia(&self) -> Ia {
        Ia::Codex
    }

    fn modos(&self) -> Vec<Modo> {
        vec![Modo::Plan, Modo::Preguntar, Modo::Auto]
    }

    fn version(&self) -> Result<String, ErrorMotor> {
        let carpeta = std::env::temp_dir();
        let arranque = Arranque {
            programa: PROGRAMA,
            argumentos: vec!["--version".into()],
            carpeta: &carpeta,
            quitar_entorno: QUITAR,
        };
        Ok(ejecutar(&arranque, LIMITE)?.trim().to_string())
    }

    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        let mut modelos = Vec::new();
        let mut cursor = None::<String>;
        // Tope por si la CLI repitiera la misma página.
        for _ in 0..20 {
            let params = json!({"includeHidden": false, "limit": 100, "cursor": cursor});
            let (pagina, sigue) = preguntar("model/list", params, leer_modelos)?;
            modelos.extend(pagina);
            cursor = sigue;
            if cursor.is_none() {
                break;
            }
        }
        Ok(modelos)
    }

    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        preguntar("account/rateLimits/read", Value::Null, leer_cuota)
    }

    fn iniciar(&self, mut pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        // Codex busca la confianza del proyecto por la ruta real.
        pedido.carpeta =
            pedido.carpeta.canonicalize().map_err(|e| ErrorMotor::Falla(format!("No pude abrir la carpeta: {e}")))?;
        let carpeta = pedido.carpeta.clone();
        Ok(Box::new(SesionCli::abrir(PROGRAMA, &carpeta, QUITAR, Traductor::nuevo(pedido))?))
    }
}

fn saludo() -> [Value; 2] {
    let cliente = json!({"name": "malacate", "title": "Malacate", "version": env!("CARGO_PKG_VERSION")});
    let params = json!({"clientInfo": cliente, "capabilities": {"experimentalApi": true}});
    [json!({"id": 0, "method": "initialize", "params": params}), json!({"method": "initialized"})]
}

/// Una pregunta sin abrir conversaciones.
fn preguntar<T>(metodo: &str, params: Value, leer: fn(&Value) -> T) -> Result<T, ErrorMotor> {
    let carpeta = std::env::temp_dir();
    let arranque = Arranque {
        programa: PROGRAMA,
        argumentos: vec!["app-server".into()],
        carpeta: &carpeta,
        quitar_entorno: QUITAR,
    };
    let [inicio, listo] = saludo();
    let pregunta = json!({"id": 1, "method": metodo, "params": params});
    consultar(&arranque, &[inicio, listo, pregunta], LIMITE, |m| {
        if m["id"] != 1 || m.get("method").is_some() {
            return None;
        }
        Some(match m["error"]["message"].as_str() {
            Some(e) if e.contains("authentication") => Err(ErrorMotor::SinSesion),
            Some(e) => Err(ErrorMotor::NoDisponible(e.to_string())),
            None => Ok(leer(&m["result"])),
        })
    })
}

fn lista(valor: &Value) -> &[Value] {
    valor.as_array().map_or(&[], Vec::as_slice)
}

fn texto(valor: &Value) -> Option<String> {
    valor.as_str().map(str::to_string)
}

fn leer_modelos(resultado: &Value) -> (Vec<Modelo>, Option<String>) {
    let modelos = lista(&resultado["data"])
        .iter()
        .filter(|m| m["hidden"] != true)
        .filter_map(|m| {
            let id = m["model"].as_str().or_else(|| m["id"].as_str())?;
            Some(Modelo {
                id: id.to_string(),
                nombre: m["displayName"].as_str().unwrap_or(id).to_string(),
                esfuerzos: lista(&m["supportedReasoningEfforts"])
                    .iter()
                    .filter_map(|e| texto(&e["reasoningEffort"]))
                    .collect(),
            })
        })
        .collect();
    (modelos, texto(&resultado["nextCursor"]))
}

fn ventanas_de(cubo: &Value) -> impl Iterator<Item = Ventana> + '_ {
    // «codex» es el límite común; los demás son de modelos aparte.
    let grupo = cubo["limitId"]
        .as_str()
        .filter(|id| *id != "codex")
        .map(|id| cubo["limitName"].as_str().unwrap_or(id).to_string());
    ["primary", "secondary"].into_iter().filter_map(move |cual| {
        let v = &cubo[cual];
        Some(Ventana {
            grupo: grupo.clone(),
            minutos: v["windowDurationMins"].as_u64().and_then(|m| u32::try_from(m).ok()),
            usado: v["usedPercent"].as_f64()?,
            reinicio: v["resetsAt"].as_i64(),
        })
    })
}

fn leer_cuota(resultado: &Value) -> Vec<Ventana> {
    let mut ventanas: Vec<Ventana> = match resultado["rateLimitsByLimitId"].as_object() {
        Some(cubos) if !cubos.is_empty() => cubos.values().flat_map(ventanas_de).collect(),
        _ => ventanas_de(&resultado["rateLimits"]).collect(),
    };
    ventanas.sort_by(|a, b| (&a.grupo, a.minutos).cmp(&(&b.grupo, b.minutos)));
    ventanas
}

/// Entrada nueva, caché leída, caché escrita, salida y razonamiento.
type Uso = [Option<u64>; 5];

/// Codex cuenta la caché dentro de la entrada.
fn uso_de(dato: &Value) -> Uso {
    let n = |campo: &str| dato[campo].as_u64();
    let (leida, escrita) = (n("cachedInputTokens"), n("cacheWriteInputTokens"));
    let nueva = n("inputTokens").map(|e| e.saturating_sub(leida.unwrap_or(0)).saturating_sub(escrita.unwrap_or(0)));
    [nueva, leida, escrita, n("outputTokens"), n("reasoningOutputTokens")]
}

/// Texto TOML para un `-c`. JSON escapa igual salvo el carácter DEL.
fn toml(valor: &str) -> String {
    Value::from(valor).to_string().replace('\u{7f}', "\\u007f")
}

/// `None` para lo que no es una acción, como el razonamiento.
fn que_hace(item: &Value) -> Option<String> {
    let t = |campo: &str| item[campo].as_str().unwrap_or_default();
    Some(match item["type"].as_str()? {
        "commandExecution" => format!("comando: {}", t("command").chars().take(400).collect::<String>()),
        "fileChange" => {
            let cambios: Vec<String> = lista(&item["changes"])
                .iter()
                .map(|c| {
                    let tipo = match c["kind"]["type"].as_str() {
                        Some("add") => "creó",
                        Some("delete") => "borró",
                        _ => "cambió",
                    };
                    format!("{tipo} {}", c["path"].as_str().unwrap_or("?"))
                })
                .collect();
            format!("archivos: {}", cambios.join(", "))
        }
        "mcpToolCall" => format!("herramienta: {}/{}", t("server"), t("tool")),
        "webSearch" => format!("búsqueda: {}", t("query")),
        _ => return None,
    })
}

/// Solo deja leer el proyecto y el sistema. Todo cambio y toda otra lectura se consultan.
const PERFIL: &str = "malacate";
const NEGADOS: &[&str] = &[
    "**/.env",
    "**/.env.*",
    "**/*.env",
    "**/*.pem",
    "**/*.key",
    "**/*.p12",
    "**/*.pfx",
    "**/id_rsa*",
    "**/id_dsa*",
    "**/id_ecdsa*",
    "**/id_ed25519*",
    "**/.npmrc",
    "**/.netrc",
    "**/.pypirc",
    "**/.pgpass",
    "**/.git-credentials",
    "**/credentials",
    "**/credentials.json",
    "**/terraform.tfstate*",
];

/// Sin esto cree que lo que no ve no existe, y se rinde en vez de pedir permiso.
const AVISO: &str = "Tu entorno solo deja leer este proyecto. Para cualquier comando que publique, instale, compile, pruebe, \
    use la red, escriba archivos o toque algo fuera del proyecto, pide permiso de ejecutarlo fuera del entorno desde el primer \
    intento. Lo que está fuera del proyecto se ve como si no existiera: si un comando dice que algo no existe o no se encuentra, \
    no lo creas ni termines ahí; repite ese mismo comando pidiendo permiso. Pedirlo es lo normal en cada turno: nunca digas \
    que no tienes autorización sin haberlo pedido. Si te lo niegan, no busques otra forma.";

fn archivos_del_perfil() -> String {
    let negados: Vec<String> = NEGADOS.iter().map(|n| format!(r#"{}="deny""#, toml(n))).collect();
    // Codex se lanza a sí mismo dentro de su encierro.
    let propia =
        crate::proceso::buscar(PROGRAMA).and_then(|p| p.canonicalize().map_err(|e| ErrorMotor::Falla(e.to_string())));
    let propia = propia
        .ok()
        .and_then(|p| Some(format!(r#"{}="read","#, toml(&p.parent()?.to_string_lossy()))))
        .unwrap_or_default();
    format!(r#"{{":minimal"="read",{propia}":project_roots"={{"."="read",{}}}}}"#, negados.join(","))
}

/// Rutas de un cambio. Vacío si borra o mueve: eso no es solo escribir.
fn rutas_de(cambios: &Value) -> Vec<PathBuf> {
    let cambios = lista(cambios);
    if cambios.iter().any(|c| c["kind"]["type"] == "delete" || !c["kind"]["move_path"].is_null()) {
        return Vec::new();
    }
    cambios.iter().filter_map(|c| c["path"].as_str().map(PathBuf::from)).collect()
}

fn accion_de_comando(p: &Value) -> Accion {
    let red = &p["networkApprovalContext"];
    if let Some(host) = red["host"].as_str() {
        let protocolo = red["protocol"].as_str().unwrap_or("red");
        return Accion::Red { destino: format!("{protocolo}://{host}") };
    }
    let extra = &p["additionalPermissions"];
    match p["command"].as_str() {
        Some(comando) if extra.is_null() && p["kind"] != "writeStdin" => {
            Accion::Ejecutar { comando: comando.to_string(), carpeta: p["cwd"].as_str().map(PathBuf::from) }
        }
        comando => Accion::Desconocida {
            que: format!("comando «{}» {} {}", comando.unwrap_or("?"), texto_de(&p["kind"]), texto_de(extra)),
        },
    }
}

/// Lo que hay que saber para contestar un permiso.
enum Respuesta {
    Decision,
    Perfil(Value),
    Antigua,
}

struct Traductor {
    pedido: Pedido,
    hilo: Option<String>,
    turno: Option<String>,
    modelo: Option<String>,
    interrumpido: bool,
    falta_sesion: bool,
    terminado: bool,
    permisos: HashMap<String, (Value, Respuesta)>,
    /// Rutas de cada cambio de archivos, por hilo e item.
    cambios: HashMap<(String, String), Vec<PathBuf>>,
    iniciadas: HashSet<String>,
    ventanas: Vec<Ventana>,
    /// Total del hilo antes de este turno, si se conoce.
    base: Option<Uso>,
    total: Option<Uso>,
    /// Suma de `last`, por si no llega la base.
    suma: Uso,
}

impl Traductor {
    fn nuevo(pedido: Pedido) -> Self {
        Self {
            // Un hilo nuevo parte de cero.
            base: pedido.sesion_previa.is_none().then_some([Some(0); 5]),
            modelo: pedido.modelo.clone(),
            pedido,
            hilo: None,
            turno: None,
            interrumpido: false,
            falta_sesion: false,
            terminado: false,
            permisos: HashMap::new(),
            cambios: HashMap::new(),
            iniciadas: HashSet::new(),
            ventanas: Vec::new(),
            total: None,
            suma: [None; 5],
        }
    }

    fn frenado(&self) -> bool {
        self.pedido.modo != Modo::SinFreno
    }

    fn aprobacion(&self) -> &'static str {
        if self.frenado() { "on-request" } else { "never" }
    }

    fn encerrar(&self, params: &mut Value, sin_freno: &str, politica: Value) {
        if self.frenado() {
            params["permissions"] = json!(PERFIL);
        } else {
            params[sin_freno] = politica;
        }
    }

    fn consumo(&self) -> Option<EventoMotor> {
        self.total?;
        let [entrada_nueva, cache_leida, cache_escrita, salida, razonamiento] = match (self.base, self.total) {
            (Some(base), Some(total)) => {
                std::array::from_fn(|i| total[i].map(|t| t.saturating_sub(base[i].unwrap_or(0))))
            }
            _ => self.suma,
        };
        let modelo = self.modelo.clone();
        let consumo = Consumo { modelo, entrada_nueva, cache_leida, cache_escrita, salida, razonamiento };
        // Solo la línea base, sin ninguna petición de este turno.
        (self.suma != [None; 5]).then_some(EventoMotor::Consumo(consumo))
    }

    fn terminar(&mut self, fin: EventoMotor) -> Paso {
        self.terminado = true;
        Paso { eventos: self.consumo().into_iter().chain([fin]).collect(), enviar: Vec::new() }
    }

    fn error(&mut self, detalle: impl Into<String>) -> Paso {
        self.terminar(EventoMotor::Error(detalle.into()))
    }

    fn fallo(&mut self, error: &Value, es_un_limite: bool) -> Paso {
        let detalle = error["message"].as_str().unwrap_or("Codex no pudo terminar el turno").to_string();
        if !es_un_limite {
            return self.error(detalle);
        }
        let reinicio = self.ventanas.iter().filter(|v| v.usado >= 100.0).filter_map(|v| v.reinicio).max();
        self.terminar(EventoMotor::Limite { reinicio, detalle })
    }

    fn fallo_de_turno(&mut self, error: &Value) -> Paso {
        self.falta_sesion = error["codexErrorInfo"] == "unauthorized";
        let limite = matches!(
            error["codexErrorInfo"].as_str(),
            Some(
                "usageLimitExceeded"
                    | "rateLimitExceeded"
                    | "apiKeySpendLimitExceeded"
                    | "projectSpendLimitExceeded"
                    | "organizationSpendLimitExceeded"
            )
        );
        self.fallo(error, limite)
    }

    fn respuesta(&mut self, m: &Value) -> Paso {
        if let Some(error) = m.get("error") {
            // Un fallo al interrumpir no cambia nada: el turno sigue su curso.
            if m["id"] == 4 {
                return Paso::default();
            }
            let limite = es_limite(error["message"].as_str().unwrap_or_default());
            return self.fallo(error, limite);
        }
        let resultado = &m["result"];
        match m["id"].as_u64() {
            Some(1) => self.abrir_hilo(&resultado["config"]),
            Some(2) => self.abrir_turno(resultado),
            Some(3) => self.turno_abierto(&resultado["turn"]["id"]),
            _ => Paso::default(),
        }
    }

    /// Los servidores MCP personales pueden tener herramientas que se aprueban solas.
    fn abrir_hilo(&mut self, config: &Value) -> Paso {
        let mut apagar = Map::new();
        let propio = self.pedido.ayudantes.as_ref().map(|a| nombre_mcp(&a.nombre));
        if let Some(servidores) = config["mcp_servers"].as_object().filter(|_| self.frenado()) {
            for nombre in servidores.keys().filter(|n| Some(*n) != propio.as_ref()) {
                // La clave con puntos no admite un punto dentro del nombre.
                if nombre.contains('.') {
                    return self.error(format!("No pude desactivar el servidor MCP «{nombre}»; cambia su nombre"));
                }
                apagar.insert(format!("mcp_servers.{nombre}.enabled"), false.into());
            }
        }
        let mut params = json!({
            "cwd": self.pedido.carpeta,
            "approvalPolicy": self.aprobacion(),
            "approvalsReviewer": "user",
        });
        if let Some(modelo) = &self.pedido.modelo {
            params["model"] = json!(modelo);
        }
        self.encerrar(&mut params, "sandbox", json!("danger-full-access"));
        if self.frenado() {
            // Lo que la persona ya le pedía a Codex se conserva.
            let propias = config["developer_instructions"].as_str().unwrap_or_default();
            params["developerInstructions"] = json!(format!("{propias}\n\n{AVISO}").trim());
        }
        if !apagar.is_empty() {
            params["config"] = apagar.into();
        }
        let metodo = match &self.pedido.sesion_previa {
            Some(sesion) => {
                params["threadId"] = json!(sesion);
                params["excludeTurns"] = json!(true);
                "thread/resume"
            }
            None => "thread/start",
        };
        Paso { eventos: Vec::new(), enviar: vec![json!({"id": 2, "method": metodo, "params": params})] }
    }

    fn abrir_turno(&mut self, hilo: &Value) -> Paso {
        let (Some(id), Some(modelo)) = (texto(&hilo["thread"]["id"]), texto(&hilo["model"])) else {
            return self.error("Codex no informó la conversación abierta");
        };
        // Una política administrada puede cambiar lo pedido sin avisar.
        if self.frenado() && (hilo["approvalsReviewer"] != "user" || hilo["approvalPolicy"] != self.aprobacion()) {
            return self.error("Codex no aceptó consultar los permisos a Malacate");
        }
        if self.frenado() && hilo["activePermissionProfile"]["id"] != PERFIL {
            return self.error("Codex no aceptó limitarse al proyecto");
        }
        self.hilo = Some(id.clone());
        self.modelo = Some(modelo.clone());
        if self.interrumpido {
            return self.error("Interrumpido");
        }
        let plan = if self.pedido.modo == Modo::Plan { "plan" } else { "default" };
        let mut ajustes = json!({"model": modelo});
        let mut params = json!({
            "threadId": id,
            "input": [{"type": "text", "text": self.pedido.mensaje}],
            "cwd": self.pedido.carpeta,
            "model": modelo,
            "approvalPolicy": self.aprobacion(),
            "approvalsReviewer": "user",
        });
        self.encerrar(&mut params, "sandboxPolicy", json!({"type": "dangerFullAccess"}));
        if let Some(esfuerzo) = &self.pedido.esfuerzo {
            params["effort"] = json!(esfuerzo);
            ajustes["reasoning_effort"] = json!(esfuerzo);
        }
        // El modo de colaboración se queda en el hilo, así que se dice en cada turno.
        params["collaborationMode"] = json!({"mode": plan, "settings": ajustes});
        Paso { eventos: Vec::new(), enviar: vec![json!({"id": 3, "method": "turn/start", "params": params})] }
    }

    fn turno_abierto(&mut self, id: &Value) -> Paso {
        if self.turno.is_some() {
            return Paso::default();
        }
        self.turno = texto(id);
        let enviar = if self.interrumpido { self.interrumpir() } else { Vec::new() };
        // Hasta aquí Codex no tenía el mensaje, solo una conversación abierta.
        Paso { eventos: self.hilo.clone().map(EventoMotor::Sesion).into_iter().collect(), enviar }
    }

    fn peticion(&mut self, id: &Value, metodo: &str, p: &Value) -> Paso {
        let contestar =
            |resultado: Value| Paso { eventos: Vec::new(), enviar: vec![json!({"id": id, "result": resultado})] };
        let (accion, respuesta) = match metodo {
            "item/commandExecution/requestApproval" => (accion_de_comando(p), Respuesta::Decision),
            "item/fileChange/requestApproval" => {
                let clave = (texto_de(&p["threadId"]), texto_de(&p["itemId"]));
                let accion = match self.cambios.get(&clave) {
                    Some(rutas) if !rutas.is_empty() && p["grantRoot"].is_null() => {
                        Accion::Escribir { rutas: rutas.clone() }
                    }
                    _ => Accion::Desconocida {
                        que: format!("cambio que borra, mueve o no dice sus archivos {}", texto_de(&p["grantRoot"])),
                    },
                };
                (accion, Respuesta::Decision)
            }
            "item/permissions/requestApproval" => {
                let que = format!("más permisos: {} {}", p["permissions"], texto_de(&p["reason"]));
                (Accion::Desconocida { que }, Respuesta::Perfil(p["permissions"].clone()))
            }
            "applyPatchApproval" | "execCommandApproval" => {
                (Accion::Desconocida { que: format!("{metodo}: {p}") }, Respuesta::Antigua)
            }
            "item/tool/requestUserInput" => return contestar(json!({"answers": {}})),
            "mcpServer/elicitation/request" => return contestar(json!({"action": "decline"})),
            "item/tool/call" => return contestar(json!({"success": false, "contentItems": []})),
            _ => {
                let error = json!({"code": -32601, "message": "Malacate no atiende esta petición"});
                return Paso { eventos: Vec::new(), enviar: vec![json!({"id": id, "error": error})] };
            }
        };
        // Se conserva el id tal cual: la respuesta debe llevar el mismo tipo.
        let clave = id.to_string();
        self.permisos.insert(clave.clone(), (id.clone(), respuesta));
        let permiso = EventoMotor::Permiso(SolicitudPermiso { id: clave, accion });
        Paso { eventos: vec![permiso], enviar: Vec::new() }
    }

    fn aviso(&mut self, metodo: &str, p: &Value) -> Paso {
        let solo = |eventos: Vec<EventoMotor>| Paso { eventos, enviar: Vec::new() };
        // Las rutas se guardan de cualquier hilo: un subagente también pide permiso.
        let clave = |item: &Value| (texto_de(&p["threadId"]), texto_de(item));
        match metodo {
            "item/started" | "item/completed" if p["item"]["type"] == "fileChange" => {
                self.cambios.insert(clave(&p["item"]["id"]), rutas_de(&p["item"]["changes"]));
            }
            "item/fileChange/patchUpdated" => {
                self.cambios.insert(clave(&p["itemId"]), rutas_de(&p["changes"]));
            }
            "account/rateLimits/updated" => {
                for nueva in ventanas_de(&p["rateLimits"]) {
                    self.ventanas.retain(|v| (&v.grupo, v.minutos) != (&nueva.grupo, nueva.minutos));
                    self.ventanas.push(nueva);
                }
                return solo(vec![EventoMotor::Cuota(self.ventanas.clone())]);
            }
            _ => {}
        }
        // Lo demás de otros hilos, como los subagentes, no es de este turno.
        if p["threadId"].as_str().is_some_and(|h| self.hilo.as_deref() != Some(h)) {
            return Paso::default();
        }
        let item = &p["item"];
        let id = texto_de(&item["id"]);
        match metodo {
            "turn/started" => return self.turno_abierto(&p["turn"]["id"]),
            "item/started" => {
                if let Some(que) = que_hace(item) {
                    self.iniciadas.insert(id.clone());
                    return solo(vec![EventoMotor::AccionInicia { id, que }]);
                }
            }
            "item/completed" => {
                if matches!(item["type"].as_str(), Some("agentMessage" | "plan")) {
                    let dicho = texto(&item["text"]).filter(|t| !t.trim().is_empty());
                    return solo(dicho.map(EventoMotor::Texto).into_iter().collect());
                }
                let Some(que) = que_hace(item) else { return Paso::default() };
                let mut eventos = Vec::new();
                if !self.iniciadas.remove(&id) {
                    eventos.push(EventoMotor::AccionInicia { id: id.clone(), que });
                }
                let salida = [&item["aggregatedOutput"], &item["error"]["message"]].map(texto_de).concat();
                let bien = item["status"].as_str().is_none_or(|s| s == "completed");
                eventos.push(EventoMotor::AccionTermina { id, bien, salida });
                return solo(eventos);
            }
            "model/rerouted" => self.modelo = texto(&p["toModel"]).or(self.modelo.take()),
            "thread/tokenUsage/updated" => return solo(self.uso(p)),
            "error" if p["willRetry"] == false => return self.fallo_de_turno(&p["error"]),
            "turn/completed" => {
                return match p["turn"]["status"].as_str() {
                    Some("completed") => self.terminar(EventoMotor::Fin),
                    Some("interrupted") => self.error("Interrumpido"),
                    _ => self.fallo_de_turno(&p["turn"]["error"]),
                };
            }
            _ => {}
        }
        Paso::default()
    }

    fn uso(&mut self, p: &Value) -> Vec<EventoMotor> {
        let dato = &p["tokenUsage"];
        let total = uso_de(&dato["total"]);
        // Antes de nuestro turno solo llega lo que el hilo ya llevaba gastado.
        if self.turno.is_none() || p["turnId"].as_str() != self.turno.as_deref() {
            self.base = Some(total);
            self.total = Some(total);
            return Vec::new();
        }
        if self.total != Some(total) {
            let ultimo = uso_de(&dato["last"]);
            self.suma = std::array::from_fn(|i| match (self.suma[i], ultimo[i]) {
                (None, None) => None,
                (a, b) => Some(a.unwrap_or(0) + b.unwrap_or(0)),
            });
            self.total = Some(total);
        }
        let usados = dato["last"]["inputTokens"].as_u64();
        usados
            .map(|usados| EventoMotor::Contexto { usados, ventana: dato["modelContextWindow"].as_u64() })
            .into_iter()
            .collect()
    }
}

/// El nombre va dentro de una clave con puntos.
fn nombre_mcp(nombre: &str) -> String {
    nombre.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect()
}

impl crate::sesion::Traductor for Traductor {
    fn falta_sesion(&self) -> bool {
        self.falta_sesion
    }
    fn argumentos(&self) -> Vec<String> {
        let mut argumentos = vec!["app-server".to_string()];
        // Sin confianza no se cargan la configuración ni las reglas del repo, y Codex no la guarda.
        let carpeta = toml(&self.pedido.carpeta.to_string_lossy());
        let mut ajustes = vec![format!(r#"projects={{{carpeta}={{trust_level="untrusted"}}}}"#)];
        if self.frenado() {
            // Los hooks, conectores y complementos personales podrían aprobar o actuar solos.
            for funcion in ["hooks", "apps", "plugins"] {
                argumentos.extend(["--disable".into(), funcion.into()]);
            }
            ajustes.extend([
                r#"approval_policy="on-request""#.into(),
                r#"approvals_reviewer="user""#.into(),
                format!("default_permissions={}", toml(PERFIL)),
                format!("permissions.{PERFIL}.filesystem={}", archivos_del_perfil()),
                // Su búsqueda web no consulta.
                r#"web_search="disabled""#.into(),
            ]);
        }
        if let Some(a) = &self.pedido.ayudantes {
            let clave = format!("mcp_servers.{}", nombre_mcp(&a.nombre));
            let lista: Vec<String> = a.argumentos.iter().map(|x| toml(x)).collect();
            ajustes.extend([
                format!("{clave}.command={}", toml(&a.programa.to_string_lossy())),
                format!("{clave}.args=[{}]", lista.join(",")),
                format!("{clave}.tool_timeout_sec=600"),
                // Es el servidor de Malacate: delegar no necesita otra pregunta.
                format!(r#"{clave}.default_tools_approval_mode="approve""#),
            ]);
        }
        argumentos.extend(ajustes.into_iter().flat_map(|a| ["-c".to_string(), a]));
        argumentos
    }

    fn abrir(&mut self) -> Vec<Value> {
        let [inicio, listo] = saludo();
        let leer = json!({"id": 1, "method": "config/read", "params": {"cwd": self.pedido.carpeta}});
        vec![inicio, listo, leer]
    }

    fn leer(&mut self, m: &Value) -> Paso {
        if self.terminado {
            return Paso::default();
        }
        match (m["method"].as_str(), m.get("id")) {
            (Some(metodo), Some(id)) => self.peticion(id, metodo, &m["params"]),
            (Some(metodo), None) => self.aviso(metodo, &m["params"]),
            (None, Some(_)) => self.respuesta(m),
            (None, None) => Paso::default(),
        }
    }

    fn responder(&mut self, permiso: &str, decision: &Decision) -> Vec<Value> {
        let Some((id, respuesta)) = self.permisos.remove(permiso) else { return Vec::new() };
        let si = *decision == Decision::Permitir;
        let resultado = match respuesta {
            Respuesta::Decision => json!({"decision": if si { "accept" } else { "decline" }}),
            Respuesta::Perfil(pedido) => {
                json!({"permissions": if si { pedido } else { json!({}) }, "scope": "turn"})
            }
            Respuesta::Antigua => match decision {
                Decision::Permitir => json!({"decision": "approved"}),
                Decision::Negar { motivo } => json!({"decision": {"denied": {"rejection": motivo}}}),
            },
        };
        vec![json!({"id": id, "result": resultado})]
    }

    fn interrumpir(&mut self) -> Vec<Value> {
        self.interrumpido = true;
        match (&self.hilo, &self.turno) {
            (Some(hilo), Some(turno)) => {
                vec![json!({"id": 4, "method": "turn/interrupt", "params": {"threadId": hilo, "turnId": turno}})]
            }
            _ => Vec::new(),
        }
    }

    fn al_cerrar(&mut self) -> Vec<EventoMotor> {
        if self.terminado { Vec::new() } else { self.consumo().into_iter().collect() }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn pedido(modo: Modo) -> Pedido {
        Pedido {
            carpeta: "/tmp/proyecto".into(),
            mensaje: "arregla la suma".into(),
            modo,
            modelo: Some("modelo-x".into()),
            esfuerzo: Some("high".into()),
            sesion_previa: None,
            ayudantes: None,
        }
    }

    fn hilo_abierto() -> Value {
        json!({"id": 2, "result": {"thread": {"id": "h1"}, "model": "modelo-x",
            "approvalPolicy": "on-request", "approvalsReviewer": "user",
            "activePermissionProfile": {"id": "malacate"}}})
    }

    #[test]
    fn sin_el_perfil_el_turno_no_empieza() {
        for perfil in [Value::Null, json!({"id": ":workspace"})] {
            let mut t = Traductor::nuevo(pedido(Modo::Auto));
            t.abrir();
            t.leer(&json!({"id": 1, "result": {"config": {}}}));
            let mut abierto = hilo_abierto();
            abierto["result"]["activePermissionProfile"] = perfil;
            let paso = t.leer(&abierto);
            assert!(paso.enviar.is_empty());
            assert!(matches!(&paso.eventos[..], [EventoMotor::Error(_)]));
        }
    }

    /// Con `thread/start` y `turn/start` ya respondidos.
    fn en_turno(pedido: Pedido) -> Traductor {
        let mut t = Traductor::nuevo(pedido);
        t.abrir();
        t.leer(&json!({"id": 0, "result": {}}));
        t.leer(&json!({"id": 1, "result": {"config": {}}}));
        t.leer(&hilo_abierto());
        t.leer(&json!({"id": 3, "result": {"turn": {"id": "t1"}}}));
        t
    }

    fn aviso(t: &mut Traductor, metodo: &str, mut params: Value) -> Vec<EventoMotor> {
        for (clave, valor) in [("threadId", "h1"), ("turnId", "t1")] {
            if params.get(clave).is_none() {
                params[clave] = json!(valor);
            }
        }
        t.leer(&json!({"method": metodo, "params": params})).eventos
    }

    fn fin(t: &mut Traductor, turno: Value) -> Vec<EventoMotor> {
        aviso(t, "turn/completed", json!({"turn": turno}))
    }

    fn uso(entrada: u64, leida: u64, escrita: u64, salida: u64) -> Value {
        json!({"inputTokens": entrada, "cachedInputTokens": leida, "cacheWriteInputTokens": escrita,
            "outputTokens": salida, "reasoningOutputTokens": 1, "totalTokens": entrada + salida})
    }

    fn consumo(eventos: &[EventoMotor]) -> Vec<&Consumo> {
        eventos.iter().filter_map(|e| if let EventoMotor::Consumo(c) = e { Some(c) } else { None }).collect()
    }

    #[test]
    fn arranque_en_los_cuatro_modos() {
        let casos = [
            (Modo::Plan, "on-request", "plan"),
            (Modo::Preguntar, "on-request", "default"),
            (Modo::Auto, "on-request", "default"),
            (Modo::SinFreno, "never", "default"),
        ];
        for (modo, aprobacion, colaboracion) in casos {
            let mut t = Traductor::nuevo(pedido(modo));
            let args = t.argumentos();
            assert_eq!(args[0], "app-server");
            let lleva = |a: &str| args.iter().any(|x| x == a);
            assert!(lleva(r#"projects={"/tmp/proyecto"={trust_level="untrusted"}}"#), "{args:?}");
            let frenado = modo != Modo::SinFreno;
            assert_eq!(lleva("hooks"), frenado);
            assert_eq!(lleva(r#"approvals_reviewer="user""#), frenado);
            assert_eq!(lleva(r#"default_permissions="malacate""#), frenado);
            assert_eq!(args.iter().any(|a| a.contains(r#""."="read","**/.env"="deny""#)), frenado);
            let perfil = if frenado { json!("malacate") } else { Value::Null };

            let abrir = t.abrir();
            assert_eq!(abrir[0]["method"], "initialize");
            assert_eq!(abrir[0]["params"]["capabilities"]["experimentalApi"], true);
            assert_eq!(abrir[1], json!({"method": "initialized"}));
            assert_eq!(abrir[2]["method"], "config/read");

            let paso = t.leer(&json!({"id": 1, "result": {"config": {"developer_instructions": "mías"}}}));
            let hilo = &paso.enviar[0];
            assert_eq!(hilo["method"], "thread/start");
            assert_eq!(hilo["params"]["cwd"], "/tmp/proyecto");
            assert_eq!(hilo["params"]["model"], "modelo-x");
            assert_eq!(hilo["params"]["permissions"], perfil);
            assert_eq!(hilo["params"]["developerInstructions"] == format!("mías\n\n{AVISO}"), frenado);
            assert_eq!(hilo["params"]["sandbox"] == "danger-full-access", !frenado);
            assert_eq!(hilo["params"]["approvalPolicy"], aprobacion);
            assert_eq!(hilo["params"]["approvalsReviewer"], "user");

            let mut abierto = hilo_abierto();
            abierto["result"]["approvalPolicy"] = json!(aprobacion);
            let paso = t.leer(&abierto);
            assert!(paso.eventos.is_empty());
            let turno = &paso.enviar[0];
            assert_eq!(turno["method"], "turn/start");
            let p = &turno["params"];
            assert_eq!(p["threadId"], "h1");
            assert_eq!(p["input"], json!([{"type": "text", "text": "arregla la suma"}]));
            assert_eq!(p["model"], "modelo-x");
            assert_eq!(p["effort"], "high");
            assert_eq!(p["approvalPolicy"], aprobacion);
            assert_eq!(p["permissions"], perfil);
            assert_eq!(p["sandboxPolicy"]["type"] == "dangerFullAccess", !frenado);
            assert_eq!(p["collaborationMode"]["mode"], colaboracion);
            assert_eq!(p["collaborationMode"]["settings"], json!({"model": "modelo-x", "reasoning_effort": "high"}));
            let abierto = t.leer(&json!({"id": 3, "result": {"turn": {"id": "t1"}}}));
            assert_eq!(abierto.eventos, vec![EventoMotor::Sesion("h1".into())]);
        }
    }

    #[test]
    fn retoma_la_sesion_y_entrega_los_ayudantes() {
        let mut p = pedido(Modo::Auto);
        p.sesion_previa = Some("h1".into());
        p.ayudantes = Some(ServidorAyudantes {
            nombre: "malacate".into(),
            programa: "/opt/mi app/ensayo".into(),
            argumentos: vec!["ayudante".into(), "con \"comillas\"\u{7f}".into()],
        });
        let mut t = Traductor::nuevo(p);
        let args = t.argumentos();
        for esperado in [
            r#"mcp_servers.malacate.command="/opt/mi app/ensayo""#,
            r#"mcp_servers.malacate.args=["ayudante","con \"comillas\"\u007f"]"#,
            "mcp_servers.malacate.tool_timeout_sec=600",
            r#"mcp_servers.malacate.default_tools_approval_mode="approve""#,
        ] {
            assert!(args.iter().any(|a| a == esperado), "{esperado} en {args:?}");
        }
        t.abrir();
        let paso = t.leer(&json!({"id": 1, "result": {"config": {"mcp_servers": {"ajeno": {}, "malacate": {}}}}}));
        assert_eq!(paso.enviar[0]["method"], "thread/resume");
        assert_eq!(paso.enviar[0]["params"]["threadId"], "h1");
        assert_eq!(paso.enviar[0]["params"]["config"], json!({"mcp_servers.ajeno.enabled": false}));
    }

    #[test]
    fn lo_que_no_se_puede_frenar_no_arranca() {
        for respuesta in [
            json!({"id": 1, "result": {"config": {"mcp_servers": {"con.punto": {}}}}}),
            json!({"id": 1, "error": {"code": -1, "message": "no"}}),
        ] {
            let mut t = Traductor::nuevo(pedido(Modo::Auto));
            let paso = t.leer(&respuesta);
            assert!(paso.enviar.is_empty());
            assert!(matches!(&paso.eventos[..], [EventoMotor::Error(_)]), "{paso:?}");
        }
        let mut abierto = hilo_abierto();
        abierto["result"]["approvalsReviewer"] = json!("auto_review");
        let paso = Traductor::nuevo(pedido(Modo::Auto)).leer(&abierto);
        assert!(paso.enviar.is_empty());
        assert!(matches!(&paso.eventos[..], [EventoMotor::Error(_)]), "{paso:?}");
    }

    #[test]
    fn un_error_al_abrir_termina_el_turno() {
        for id in [0, 2, 3] {
            let mut t = Traductor::nuevo(pedido(Modo::Auto));
            let paso = t.leer(&json!({"id": id, "error": {"code": -1, "message": "modelo desconocido"}}));
            assert_eq!(paso.eventos, vec![EventoMotor::Error("modelo desconocido".into())]);
            let mut t = Traductor::nuevo(pedido(Modo::Auto));
            let paso = t.leer(&json!({"id": id, "error": {"code": -1, "message": "usage limit reached"}}));
            assert!(matches!(&paso.eventos[..], [EventoMotor::Limite { reinicio: None, .. }]));
        }
    }

    #[test]
    fn un_turno_con_texto_accion_consumo_y_fin() {
        let mut t = en_turno(pedido(Modo::Auto));
        assert!(aviso(&mut t, "item/agentMessage/delta", json!({"itemId": "m", "delta": "Lis"})).is_empty());
        assert!(aviso(&mut t, "algo/nuevo", json!({})).is_empty());
        let comando = json!({"type": "commandExecution", "id": "c1", "command": "npm test", "status": "inProgress"});
        assert_eq!(
            aviso(&mut t, "item/started", json!({"item": comando})),
            vec![EventoMotor::AccionInicia { id: "c1".into(), que: "comando: npm test".into() }]
        );
        let hecho = json!({"type": "commandExecution", "id": "c1", "command": "npm test", "status": "completed",
            "aggregatedOutput": "ok"});
        assert_eq!(
            aviso(&mut t, "item/completed", json!({"item": hecho})),
            vec![EventoMotor::AccionTermina { id: "c1".into(), bien: true, salida: "ok".into() }]
        );
        let busqueda = json!({"type": "webSearch", "id": "w1", "query": "suma en rust"});
        assert_eq!(aviso(&mut t, "item/completed", json!({"item": busqueda})).len(), 2);
        let herramienta = json!({"type": "mcpToolCall", "id": "h", "server": "malacate", "tool": "delegar",
            "status": "failed", "error": {"message": "se cayó"}});
        assert_eq!(
            aviso(&mut t, "item/completed", json!({"item": herramienta})),
            vec![
                EventoMotor::AccionInicia { id: "h".into(), que: "herramienta: malacate/delegar".into() },
                EventoMotor::AccionTermina { id: "h".into(), bien: false, salida: "se cayó".into() },
            ]
        );
        let texto = json!({"type": "agentMessage", "id": "m", "text": "Listo"});
        assert_eq!(aviso(&mut t, "item/completed", json!({"item": texto})), vec![EventoMotor::Texto("Listo".into())]);
        assert_eq!(fin(&mut t, json!({"id": "t1", "status": "completed"})), vec![EventoMotor::Fin]);
    }

    #[test]
    fn lo_de_otro_hilo_no_toca_el_turno() {
        let mut t = en_turno(pedido(Modo::Auto));
        let ajeno = json!({"threadId": "hijo", "turn": {"id": "x", "status": "completed"}});
        assert!(aviso(&mut t, "turn/completed", ajeno).is_empty());
        let texto = json!({"threadId": "hijo", "item": {"type": "agentMessage", "id": "m", "text": "soy otro"}});
        assert!(aviso(&mut t, "item/completed", texto).is_empty());
    }

    #[test]
    fn consumo_sin_repetir_la_cache() {
        let mut t = en_turno(pedido(Modo::Auto));
        let avisar = |t: &mut Traductor, total: Value, last: Value| {
            let dato = json!({"tokenUsage": {"total": total, "last": last, "modelContextWindow": 2000}});
            aviso(t, "thread/tokenUsage/updated", dato)
        };
        assert_eq!(
            avisar(&mut t, uso(100, 60, 10, 5), uso(100, 60, 10, 5)),
            vec![EventoMotor::Contexto { usados: 100, ventana: Some(2000) }]
        );
        avisar(&mut t, uso(300, 200, 10, 12), uso(200, 140, 0, 7));
        // Repetida: no cuenta dos veces.
        avisar(&mut t, uso(300, 200, 10, 12), uso(200, 140, 0, 7));
        let eventos = fin(&mut t, json!({"id": "t1", "status": "completed"}));
        assert_eq!(
            consumo(&eventos),
            vec![&Consumo {
                modelo: Some("modelo-x".into()),
                entrada_nueva: Some(90),
                cache_leida: Some(200),
                cache_escrita: Some(10),
                salida: Some(12),
                razonamiento: Some(1),
            }]
        );
        assert_eq!(eventos.last(), Some(&EventoMotor::Fin));
    }

    #[test]
    fn en_un_hilo_reanudado_resta_la_linea_base() {
        let con_base = |base: bool| {
            let mut p = pedido(Modo::Auto);
            p.sesion_previa = Some("h1".into());
            let mut t = en_turno(p);
            if base {
                let previo =
                    json!({"turnId": "viejo", "tokenUsage": {"total": uso(1000, 0, 0, 50), "last": uso(400, 0, 0, 9)}});
                assert!(aviso(&mut t, "thread/tokenUsage/updated", previo).is_empty());
            }
            let dato = json!({"tokenUsage": {"total": uso(1100, 0, 0, 60), "last": uso(100, 0, 0, 10)}});
            aviso(&mut t, "thread/tokenUsage/updated", dato);
            let eventos = fin(&mut t, json!({"id": "t1", "status": "completed"}));
            let c = consumo(&eventos)[0].clone();
            (c.entrada_nueva, c.salida)
        };
        assert_eq!(con_base(true), (Some(100), Some(10)));
        assert_eq!(con_base(false), (Some(100), Some(10)));
    }

    #[test]
    fn sin_cache_escrita_informada_queda_sin_dato() {
        let mut t = en_turno(pedido(Modo::Auto));
        let mut ultimo = uso(100, 60, 0, 5);
        ultimo.as_object_mut().unwrap().remove("cacheWriteInputTokens");
        aviso(&mut t, "thread/tokenUsage/updated", json!({"tokenUsage": {"total": ultimo, "last": ultimo}}));
        let eventos = t.al_cerrar();
        assert_eq!((consumo(&eventos)[0].entrada_nueva, consumo(&eventos)[0].cache_escrita), (Some(40), None));
    }

    fn pide(t: &mut Traductor, id: Value, metodo: &str, params: Value) -> Paso {
        t.leer(&json!({"id": id, "method": metodo, "params": params}))
    }

    fn accion(paso: &Paso) -> Accion {
        match &paso.eventos[..] {
            [EventoMotor::Permiso(p)] => p.accion.clone(),
            otro => panic!("{otro:?}"),
        }
    }

    #[test]
    fn un_comando_pide_permiso_y_se_responde_con_su_id() {
        let mut t = en_turno(pedido(Modo::Auto));
        let params = json!({"itemId": "c1", "command": "git push", "cwd": "/tmp/proyecto"});
        let paso = pide(&mut t, json!(7), "item/commandExecution/requestApproval", params.clone());
        assert!(paso.enviar.is_empty());
        assert_eq!(
            accion(&paso),
            Accion::Ejecutar { comando: "git push".into(), carpeta: Some("/tmp/proyecto".into()) }
        );
        assert_eq!(t.responder("7", &Decision::Permitir), vec![json!({"id": 7, "result": {"decision": "accept"}})]);
        assert!(t.responder("7", &Decision::Permitir).is_empty());

        let paso = pide(&mut t, json!("abc"), "item/commandExecution/requestApproval", params);
        let EventoMotor::Permiso(p) = &paso.eventos[0] else { panic!() };
        let no = Decision::Negar { motivo: "no".into() };
        assert_eq!(t.responder(&p.id, &no), vec![json!({"id": "abc", "result": {"decision": "decline"}})]);
    }

    #[test]
    fn la_red_y_los_permisos_extra_se_notan() {
        let mut t = en_turno(pedido(Modo::Auto));
        let red = json!({"itemId": "c", "command": "curl x", "networkApprovalContext": {"host": "ejemplo.com", "protocol": "https"}});
        let paso = pide(&mut t, json!(1), "item/commandExecution/requestApproval", red);
        assert_eq!(accion(&paso), Accion::Red { destino: "https://ejemplo.com".into() });
        for params in [
            json!({"itemId": "c", "command": "ls", "additionalPermissions": {"fileSystem": {"write": ["/"]}}}),
            json!({"itemId": "c", "command": "y", "kind": "writeStdin"}),
            json!({"itemId": "c"}),
        ] {
            let paso = pide(&mut t, json!(2), "item/commandExecution/requestApproval", params);
            assert!(matches!(accion(&paso), Accion::Desconocida { .. }), "{paso:?}");
        }
    }

    #[test]
    fn un_cambio_de_archivos_usa_las_rutas_del_item() {
        let mut t = en_turno(pedido(Modo::Preguntar));
        let item = json!({"type": "fileChange", "id": "f1", "status": "inProgress", "changes": [
            {"path": "/tmp/proyecto/a.rs", "kind": {"type": "add"}, "diff": ""},
            {"path": "/tmp/proyecto/b.rs", "kind": {"type": "update", "move_path": null}, "diff": ""}]});
        assert_eq!(aviso(&mut t, "item/started", json!({"item": item})).len(), 1);
        let paso = pide(&mut t, json!(1), "item/fileChange/requestApproval", json!({"threadId": "h1", "itemId": "f1"}));
        let rutas = ["/tmp/proyecto/a.rs", "/tmp/proyecto/b.rs"].map(PathBuf::from).to_vec();
        assert_eq!(accion(&paso), Accion::Escribir { rutas });

        for clase in [json!({"type": "delete"}), json!({"type": "update", "move_path": "/tmp/proyecto/c.rs"})] {
            let cambios = json!([{"path": "/tmp/proyecto/a.rs", "kind": clase, "diff": ""}]);
            aviso(&mut t, "item/fileChange/patchUpdated", json!({"itemId": "f1", "changes": cambios}));
            let paso =
                pide(&mut t, json!(2), "item/fileChange/requestApproval", json!({"threadId": "h1", "itemId": "f1"}));
            assert!(matches!(accion(&paso), Accion::Desconocida { .. }), "{paso:?}");
        }

        for params in
            [json!({"threadId": "h1", "itemId": "nada"}), json!({"threadId": "h1", "itemId": "f1", "grantRoot": "/"})]
        {
            let paso = pide(&mut t, json!(3), "item/fileChange/requestApproval", params);
            assert!(matches!(accion(&paso), Accion::Desconocida { .. }));
        }
    }

    #[test]
    fn otros_permisos_son_desconocidos() {
        let mut t = en_turno(pedido(Modo::Auto));
        let permisos = json!({"network": {"enabled": true}});
        let paso = pide(
            &mut t,
            json!(1),
            "item/permissions/requestApproval",
            json!({"itemId": "p", "cwd": "/tmp", "permissions": permisos}),
        );
        assert!(matches!(accion(&paso), Accion::Desconocida { que } if que.contains("network")));
        assert_eq!(
            t.responder("1", &Decision::Permitir),
            vec![json!({"id": 1, "result": {"permissions": permisos, "scope": "turn"}})]
        );
        pide(&mut t, json!(2), "item/permissions/requestApproval", json!({"permissions": permisos}));
        let no = Decision::Negar { motivo: "no".into() };
        assert_eq!(t.responder("2", &no), vec![json!({"id": 2, "result": {"permissions": {}, "scope": "turn"}})]);

        let paso = pide(&mut t, json!(3), "execCommandApproval", json!({"command": ["ls"]}));
        assert!(matches!(accion(&paso), Accion::Desconocida { .. }));
        assert_eq!(
            t.responder("3", &no),
            vec![json!({"id": 3, "result": {"decision": {"denied": {"rejection": "no"}}}})]
        );
    }

    #[test]
    fn lo_que_no_es_permiso_se_niega_sin_congelar() {
        let mut t = en_turno(pedido(Modo::Auto));
        let casos = [
            ("item/tool/requestUserInput", json!({"answers": {}})),
            ("mcpServer/elicitation/request", json!({"action": "decline"})),
            ("item/tool/call", json!({"success": false, "contentItems": []})),
        ];
        for (metodo, respuesta) in casos {
            let paso = pide(&mut t, json!(5), metodo, json!({}));
            assert!(paso.eventos.is_empty());
            assert_eq!(paso.enviar, vec![json!({"id": 5, "result": respuesta})]);
        }
        let paso = pide(&mut t, json!(6), "algo/raro", json!({}));
        assert_eq!(paso.enviar[0]["id"], 6);
        assert_eq!(paso.enviar[0]["error"]["code"], -32601);
    }

    #[test]
    fn el_limite_sale_del_codigo_de_error() {
        let mut t = en_turno(pedido(Modo::Auto));
        let cuota = |usado: u64, reinicio: i64| {
            json!({"rateLimits": {"limitId": "codex",
                "primary": {"usedPercent": usado, "windowDurationMins": 300, "resetsAt": reinicio},
                "secondary": {"usedPercent": 30, "windowDurationMins": 10080, "resetsAt": 9}}})
        };
        let eventos =
            t.leer(&json!({"method": "account/rateLimits/updated", "params": cuota(100, 1_900_000_000)})).eventos;
        assert!(matches!(&eventos[..], [EventoMotor::Cuota(v)] if v.len() == 2));
        let error = json!({"message": "You've hit your usage limit.", "codexErrorInfo": "usageLimitExceeded"});
        assert!(aviso(&mut t, "error", json!({"error": error, "willRetry": true})).is_empty());
        assert_eq!(
            fin(&mut t, json!({"id": "t1", "status": "failed", "error": error})),
            vec![EventoMotor::Limite { reinicio: Some(1_900_000_000), detalle: "You've hit your usage limit.".into() }]
        );

        let mut t = en_turno(pedido(Modo::Auto));
        let eventos = aviso(&mut t, "error", json!({"error": error, "willRetry": false}));
        assert!(matches!(&eventos[..], [EventoMotor::Limite { reinicio: None, .. }]));
        assert!(fin(&mut t, json!({"id": "t1", "status": "failed", "error": error})).is_empty());
    }

    #[test]
    fn hablar_de_limites_no_es_un_limite() {
        let mut t = en_turno(pedido(Modo::Auto));
        let texto = json!({"type": "agentMessage", "id": "m", "text": "usage limit"});
        assert_eq!(
            aviso(&mut t, "item/completed", json!({"item": texto})),
            vec![EventoMotor::Texto("usage limit".into())]
        );
        let otro = json!({"message": "usage limit en el texto", "codexErrorInfo": "serverOverloaded"});
        assert_eq!(
            fin(&mut t, json!({"id": "t1", "status": "failed", "error": otro})),
            vec![EventoMotor::Error("usage limit en el texto".into())]
        );
        assert!(!t.falta_sesion());
        let error = json!({"message": "401", "codexErrorInfo": "unauthorized"});
        let mut t = en_turno(pedido(Modo::Auto));
        fin(&mut t, json!({"id": "t1", "status": "failed", "error": error}));
        assert!(t.falta_sesion());
    }

    #[test]
    fn interrumpir_antes_y_durante_el_turno() {
        let mut t = en_turno(pedido(Modo::Auto));
        assert_eq!(
            t.interrumpir(),
            vec![json!({"id": 4, "method": "turn/interrupt", "params": {"threadId": "h1", "turnId": "t1"}})]
        );
        assert_eq!(
            fin(&mut t, json!({"id": "t1", "status": "interrupted"})),
            vec![EventoMotor::Error("Interrumpido".into())]
        );

        let mut t = Traductor::nuevo(pedido(Modo::Auto));
        assert!(t.interrumpir().is_empty());
        let paso = t.leer(&hilo_abierto());
        assert!(paso.enviar.is_empty());
        // Sin `Sesion`: Codex abrió la conversación pero no recibió el mensaje.
        assert_eq!(paso.eventos, vec![EventoMotor::Error("Interrumpido".into())]);

        let mut t = Traductor::nuevo(pedido(Modo::Auto));
        t.leer(&hilo_abierto());
        assert!(t.interrumpir().is_empty());
        let paso = t.leer(&json!({"id": 3, "result": {"turn": {"id": "t1"}}}));
        assert_eq!(paso.enviar[0]["method"], "turn/interrupt");
    }

    #[test]
    fn lee_modelos_y_cuota() {
        let (modelos, sigue) = leer_modelos(&json!({"nextCursor": "p2", "data": [
            {"id": "a", "model": "modelo-a", "displayName": "Modelo A", "hidden": false,
             "supportedReasoningEfforts": [{"reasoningEffort": "low", "description": ""}, {"reasoningEffort": "high", "description": ""}]},
            {"id": "oculto", "model": "oculto", "displayName": "Oculto", "hidden": true, "supportedReasoningEfforts": []}]}));
        assert_eq!(sigue.as_deref(), Some("p2"));
        assert_eq!(
            modelos,
            vec![Modelo {
                id: "modelo-a".into(),
                nombre: "Modelo A".into(),
                esfuerzos: vec!["low".into(), "high".into()]
            }]
        );

        let cubo = |id: &str, usado: u64, minutos: u64| {
            json!({"limitId": id,
            "primary": {"usedPercent": usado, "windowDurationMins": minutos, "resetsAt": 1_900_000_000}, "secondary": null})
        };
        let ventanas = leer_cuota(&json!({"rateLimits": cubo("codex", 12, 300),
            "rateLimitsByLimitId": {"codex": cubo("codex", 12, 300), "otro": cubo("otro", 3, 10080)}}));
        let ventana = |grupo: Option<&str>, minutos, usado| Ventana {
            grupo: grupo.map(str::to_string),
            minutos: Some(minutos),
            usado,
            reinicio: Some(1_900_000_000),
        };
        assert_eq!(ventanas, vec![ventana(None, 300, 12.0), ventana(Some("otro"), 10080, 3.0)]);
        assert_eq!(leer_cuota(&json!({"rateLimits": cubo("codex", 5, 300)})), vec![ventana(None, 300, 5.0)]);
    }

    #[test]
    #[ignore = "usa la CLI instalada; no envía mensajes"]
    fn consulta_la_cli_instalada() {
        let motor = MotorCodex;
        println!("{}", motor.version().unwrap());
        for m in motor.modelos().unwrap() {
            println!("{} {:?}", m.id, m.esfuerzos);
        }
        println!("{:?}", motor.cuota().unwrap());
    }
}
