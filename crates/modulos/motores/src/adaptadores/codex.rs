//! Codex: `codex app-server`, JSON-RPC por líneas.

use crate::adaptadores::usos::{Cual, PRINCIPAL, Usos, de_malacate, skill_de};
use crate::adaptadores::{EnVivo, es_limite, texto_de};
use crate::encerrada::{self, por_abrir};
use crate::proceso::{Arranque, consultar, ejecutar};
use crate::sesion::{Paso, Traductor as _};
use contratos::aislamiento::Aislamiento;
use contratos::motores::*;
use contratos::permisos::{Accion, Modo};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

const PROGRAMA: &str = "codex";
/// Si Malacate corre dentro de otro Codex, estas le harían creer que ya está encerrado.
const QUITAR: &[&str] = &["CODEX_SANDBOX", "CODEX_SANDBOX_NETWORK_DISABLED", "CODEX_THREAD_ID", "CODEX_CI"];
const LIMITE: Duration = Duration::from_secs(30);
/// Las anteriores a menudo callan cuando su encierro bloquea un comando.
const VERSION_MINIMA: (u32, u32) = (0, 179);

pub struct MotorCodex {
    pub aislamiento: Arc<dyn Aislamiento>,
}

impl Motor for MotorCodex {
    fn ia(&self) -> Ia {
        Ia::Codex
    }

    fn modos(&self) -> Vec<Modo> {
        vec![Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno]
    }

    fn sin_internet(&self, modo: Modo) -> bool {
        modo != Modo::SinFreno
    }

    fn dice_que_carga(&self) -> bool {
        true
    }

    fn version(&self) -> Result<String, ErrorMotor> {
        let carpeta = std::env::temp_dir();
        let arranque = Arranque {
            programa: PROGRAMA,
            argumentos: vec!["--version".into()],
            carpeta: &carpeta,
            quitar_entorno: QUITAR,
            entorno: None,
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
        if escribe(pedido.modo) {
            exigir_version(&self.version()?)?;
        }
        // Codex busca la confianza del proyecto por la ruta real.
        pedido.carpeta = nucleo::ruta_real(&pedido.carpeta)
            .map_err(|e| ErrorMotor::Falla(format!("No pude abrir la carpeta: {e}")))?;
        let mut que = por_abrir(Ia::Codex, PROGRAMA, &pedido);
        que.lecturas.extend(pedido.imagenes.iter().cloned());
        que.encierro_propio = pedido.modo != Modo::SinFreno;
        let traductor = Traductor::nuevo(pedido);
        que.argumentos = traductor.argumentos();
        encerrada::abrir(&*self.aislamiento, que, QUITAR, traductor, |encerrado, mut traductor| {
            traductor.nota = Some(encerrado.nota.clone());
            traductor
        })
    }
}

/// Los modos en que se espera que cambie el proyecto, y consultando.
fn escribe(modo: Modo) -> bool {
    matches!(modo, Modo::Preguntar | Modo::Auto)
}

/// Una versión que no se entiende se acepta: será más nueva que este código.
fn exigir_version(version: &str) -> Result<(), ErrorMotor> {
    let numero = version.split_whitespace().last().unwrap_or_default();
    let mut partes = numero.split('.').map(str::parse::<u32>);
    let (Some(Ok(mayor)), Some(Ok(menor))) = (partes.next(), partes.next()) else { return Ok(()) };
    if (mayor, menor) >= VERSION_MINIMA {
        return Ok(());
    }
    let (a, b) = VERSION_MINIMA;
    Err(ErrorMotor::Falla(format!(
        "Actualiza Codex: tienes la {numero} y hace falta la {a}.{b}.0 o una posterior. Las anteriores pueden dejar un \
         archivo sin escribir y no decirlo. Se actualiza con «codex update»"
    )))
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
        entorno: None,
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
type UsoAnotado = [Option<u64>; 5];

/// Codex cuenta la caché dentro de la entrada.
fn uso_de(dato: &Value) -> UsoAnotado {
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
const AVISO: &str = "Tu entorno solo deja leer este proyecto. Para crear, cambiar o borrar archivos usa siempre \
    `apply_patch`: pide el permiso por ti. No los escribas con comandos ni con programas, porque el entorno los bloquea. \
    Para cualquier comando que publique, instale, compile, pruebe, use la red o toque algo fuera del proyecto, pide permiso \
    de ejecutarlo fuera del entorno desde el primer intento. Lo que está fuera del proyecto se ve como si no existiera: si un \
    comando dice que algo no existe, no se encuentra o es de solo lectura, no lo creas ni termines ahí; hazlo pidiendo permiso. \
    Pedirlo es lo normal en cada turno: nunca digas que no puedes o que no tienes autorización sin haberlo pedido. Si te lo \
    niegan, no busques otra forma.";

/// Se le dice a mitad del turno, una sola vez, cuando el encierro le bloquea algo.
const EMPUJE: &str = "Aviso de Malacate, no de la persona: tu entorno bloqueó ese comando y no llegaste a pedir permiso. Si el \
    encargo lo necesita, pídelo ahora: los archivos con `apply_patch`; lo demás, repitiendo el comando con permiso de \
    ejecutarlo fuera del entorno. No lo repitas si era para leer una contraseña o una llave.";

const SIN_PEDIR: &str = "Codex terminó con algo pendiente: su entorno le bloqueó una acción y no pidió permiso para hacerla. \
    Es la última que falló aquí arriba. Con «Continuar» lo intenta otra vez";

/// Codex no lo dice aparte: se reconoce por su aviso o por el del sistema. Un comando de varios pasos puede acabar
/// bien aunque uno se bloqueara; uno que solo lee puede mostrar ese texto sin que nada fallara.
fn bloqueado(item: &Value, salida: &str) -> bool {
    let acciones = lista(&item["commandActions"]);
    let lee = |a: &Value| matches!(a["type"].as_str(), Some("read" | "listFiles" | "search"));
    item["type"] == "commandExecution"
        && (acciones.is_empty() || !acciones.iter().all(lee))
        && (salida == "Command denied by sandbox" || salida.to_lowercase().contains(": read-only file system"))
}

/// Instalado con npm, lo que se abre es un guion y el programa de verdad está en otro paquete de `@openai`.
fn instalacion(programa: &Path) -> Option<&Path> {
    programa.ancestors().find(|a| a.ends_with("node_modules/@openai")).or(programa.parent())
}

fn archivos_del_perfil(lecturas: &[PathBuf]) -> String {
    let negados: Vec<String> = NEGADOS.iter().map(|n| format!(r#"{}="deny""#, toml(n))).collect();
    // Codex se lanza a sí mismo dentro de su encierro.
    let propia = crate::proceso::buscar(PROGRAMA)
        .and_then(|p| nucleo::ruta_real(&p).map_err(|e| ErrorMotor::Falla(e.to_string())));
    let propia = propia
        .ok()
        .and_then(|p| Some(format!(r#"{}="read","#, toml(&instalacion(&p)?.to_string_lossy()))))
        .unwrap_or_default();
    let negados = negados.join(",");
    let lecturas: String =
        lecturas.iter().map(|l| format!(r#"{}={{"."="read",{negados}}},"#, toml(&l.to_string_lossy()))).collect();
    format!(r#"{{":minimal"="read",{propia}{lecturas}":project_roots"={{"."="read",{negados}}}}}"#)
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
    /// Los ids de las preguntas, en orden.
    Preguntas(Vec<String>),
}

struct Traductor {
    pedido: Pedido,
    /// Lo que Malacate le dice de su bloqueo, si lo tiene.
    nota: Option<String>,
    hilo: Option<String>,
    turno: Option<String>,
    modelo: Option<String>,
    interrumpido: bool,
    falta_sesion: bool,
    terminado: bool,
    permisos: HashMap<String, (Value, Respuesta)>,
    /// Lo que ya se dijo de cada mensaje sin terminar.
    en_vivo: HashMap<String, EnVivo>,
    /// Su último mensaje entero.
    ultimo: String,
    /// Rutas de cada cambio de archivos, por hilo e item.
    cambios: HashMap<(String, String), Vec<PathBuf>>,
    iniciadas: HashSet<String>,
    /// El encierro bloqueó algo y Codex todavía no pide permiso.
    bloqueo: bool,
    empujado: bool,
    ventanas: Vec<Ventana>,
    /// Total del hilo antes de este turno, si se conoce.
    base: Option<UsoAnotado>,
    total: Option<UsoAnotado>,
    /// Suma de `last`, por si no llega la base.
    suma: UsoAnotado,
    usos: Usos,
}

impl Traductor {
    fn nuevo(pedido: Pedido) -> Self {
        Self {
            // Un hilo nuevo parte de cero.
            base: pedido.sesion_previa.is_none().then_some([Some(0); 5]),
            modelo: pedido.modelo.clone(),
            pedido,
            nota: None,
            hilo: None,
            turno: None,
            interrumpido: false,
            falta_sesion: false,
            terminado: false,
            permisos: HashMap::new(),
            en_vivo: HashMap::new(),
            ultimo: String::new(),
            cambios: HashMap::new(),
            iniciadas: HashSet::new(),
            bloqueo: false,
            empujado: false,
            ventanas: Vec::new(),
            total: None,
            suma: [None; 5],
            usos: Usos::default(),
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
        let eventos = self.consumo().into_iter().chain(self.usos.sacar()).chain([fin]).collect();
        Paso { eventos, enviar: Vec::new() }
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
            // Un fallo al interrumpir o al empujar no cambia nada: el turno sigue su curso.
            if m["id"] == 4 || m["id"] == 5 {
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
        let cargo: Vec<PathBuf> = hilo["instructionSources"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(PathBuf::from)
            .collect();
        let cargo: Vec<EventoMotor> =
            (!cargo.is_empty()).then_some(EventoMotor::Leyo { rutas: cargo, sola: true }).into_iter().collect();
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
        if let Some(Revision { cual: Revisor::Codigo, desde }) = &self.pedido.revisor {
            let sobre = match desde {
                Some(commit) => json!({"type": "baseBranch", "branch": commit}),
                None => json!({"type": "uncommittedChanges"}),
            };
            let params = json!({"threadId": id, "target": sobre, "delivery": "inline"});
            let enviar = vec![json!({"id": 3, "method": "review/start", "params": params})];
            return Paso { eventos: cargo, enviar };
        }
        let plan = if self.pedido.modo == Modo::Plan { "plan" } else { "default" };
        let mut ajustes = json!({"model": modelo});
        let mut entrada: Vec<Value> =
            self.pedido.imagenes.iter().map(|ruta| json!({"type": "localImage", "path": ruta})).collect();
        entrada.push(json!({"type": "text", "text": self.pedido.mensaje}));
        let mut params = json!({
            "threadId": id,
            "input": entrada,
            "cwd": self.pedido.carpeta,
            "model": modelo,
            "approvalPolicy": self.aprobacion(),
            "approvalsReviewer": "user",
        });
        self.encerrar(&mut params, "sandboxPolicy", json!({"type": "dangerFullAccess"}));
        let avisos: Vec<&str> = self.frenado().then_some(AVISO).into_iter().chain(self.nota.as_deref()).collect();
        if !avisos.is_empty() {
            // En cada turno: las instrucciones de la conversación no llegan al modelo cuando se retoma.
            params["additionalContext"] = json!({"malacate": {"value": avisos.join("\n\n"), "kind": "application"}});
        }
        if let Some(esfuerzo) = &self.pedido.esfuerzo {
            params["effort"] = json!(esfuerzo);
            ajustes["reasoning_effort"] = json!(esfuerzo);
        }
        if let Some(formato) = &self.pedido.formato {
            params["outputSchema"] = serde_json::from_str(formato).unwrap_or_default();
        }
        // El modo de colaboración se queda en el hilo, así que se dice en cada turno.
        params["collaborationMode"] = json!({"mode": plan, "settings": ajustes});
        Paso { eventos: cargo, enviar: vec![json!({"id": 3, "method": "turn/start", "params": params})] }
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
            "item/tool/requestUserInput" => {
                // Una contraseña no se pide por aquí: quedaría en la conversación.
                let secreta = p["questions"].as_array().is_some_and(|l| l.iter().any(|q| q["isSecret"] == true));
                let preguntas = super::preguntas(&p["questions"], |_| false).filter(|_| !secreta);
                let ids = p["questions"].as_array().into_iter().flatten().map(|q| texto_de(&q["id"])).collect();
                match preguntas {
                    Some(preguntas) => (Accion::Preguntar { preguntas }, Respuesta::Preguntas(ids)),
                    None => return contestar(json!({"answers": {}})),
                }
            }
            "mcpServer/elicitation/request" => return contestar(json!({"action": "decline"})),
            "item/tool/call" => return contestar(json!({"success": false, "contentItems": []})),
            _ => {
                let error = json!({"code": -32601, "message": "Malacate no atiende esta petición"});
                return Paso { eventos: Vec::new(), enviar: vec![json!({"id": id, "error": error})] };
            }
        };
        if self.hilo.as_deref() == p["threadId"].as_str() {
            self.bloqueo = false;
        }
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
        if matches!(metodo, "item/started" | "item/completed") {
            self.anotar_uso(item, &id);
        }
        match metodo {
            "turn/started" => return self.turno_abierto(&p["turn"]["id"]),
            "item/started" => {
                if let Some(que) = que_hace(item) {
                    self.iniciadas.insert(id.clone());
                    return solo(vec![EventoMotor::AccionInicia { id, que }]);
                }
            }
            // Con formato llega un JSON: a pedazos no se entiende.
            "item/agentMessage/delta" if self.pedido.formato.is_some() => {}
            "item/agentMessage/delta" => {
                let vivo = self.en_vivo.entry(texto_de(&p["itemId"])).or_default();
                return solo(vivo.pedazo(&texto_de(&p["delta"])).into_iter().collect());
            }
            // Lo que encontró el revisor. A veces lo dijo antes como mensaje.
            "item/completed" if item["type"] == "exitedReviewMode" => {
                let dicho = texto_de(&item["review"]);
                let repite = self.ultimo.trim() == dicho.trim();
                return solo(
                    (!repite && !dicho.trim().is_empty()).then_some(EventoMotor::Texto(dicho)).into_iter().collect(),
                );
            }
            "item/completed" => {
                if matches!(item["type"].as_str(), Some("agentMessage" | "plan")) {
                    let dicho = texto_de(&item["text"]);
                    self.ultimo.clone_from(&dicho);
                    if self.pedido.formato.is_some()
                        && serde_json::from_str::<Value>(&dicho).is_ok_and(|v| v.is_object())
                    {
                        return solo(vec![EventoMotor::ConFormato(dicho)]);
                    }
                    // El plan no llega a pedazos.
                    let mut vivo = self.en_vivo.remove(&id).unwrap_or_default();
                    return solo(vivo.entero(&dicho).into_iter().collect());
                }
                let Some(que) = que_hace(item) else { return Paso::default() };
                let mut eventos = Vec::new();
                if !self.iniciadas.remove(&id) {
                    eventos.push(EventoMotor::AccionInicia { id: id.clone(), que });
                }
                let salida = [&item["aggregatedOutput"], &item["error"]["message"]].map(texto_de).concat();
                let bloqueado = bloqueado(item, &salida);
                let bien = !bloqueado && item["status"].as_str().is_none_or(|s| s == "completed");
                self.usos.termina(&id, bien);
                let enviar = if bloqueado { self.anotar_bloqueo() } else { Vec::new() };
                eventos.push(EventoMotor::AccionTermina { id, bien, salida });
                let acciones = item["commandActions"].as_array().into_iter().flatten().filter(|a| a["type"] == "read");
                let rutas: Vec<PathBuf> = acciones.filter_map(|a| a["path"].as_str()).map(PathBuf::from).collect();
                eventos.extend((bien && !rutas.is_empty()).then_some(EventoMotor::Leyo { rutas, sola: false }));
                return Paso { eventos, enviar };
            }
            "model/rerouted" => self.modelo = texto(&p["toModel"]).or(self.modelo.take()),
            "thread/tokenUsage/updated" => return solo(self.uso(p)),
            "error" if p["willRetry"] == false => return self.fallo_de_turno(&p["error"]),
            "turn/completed" => {
                return match p["turn"]["status"].as_str() {
                    Some("completed") if self.bloqueo => self.error(SIN_PEDIR),
                    Some("completed") => self.terminar(EventoMotor::Fin),
                    Some("interrupted") => self.error("Interrumpido"),
                    _ => self.fallo_de_turno(&p["turn"]["error"]),
                };
            }
            _ => {}
        }
        Paso::default()
    }

    /// En Plan no se espera que escriba: ahí un bloqueo no deja nada pendiente.
    fn anotar_bloqueo(&mut self) -> Vec<Value> {
        self.bloqueo = escribe(self.pedido.modo);
        if !self.bloqueo || self.empujado || self.interrumpido {
            return Vec::new();
        }
        self.empujado = true;
        let input = json!([{"type": "text", "text": EMPUJE}]);
        let params = json!({"threadId": self.hilo, "expectedTurnId": self.turno, "input": input});
        vec![json!({"id": 5, "method": "turn/steer", "params": params})]
    }

    /// Codex no avisa cuando usa una skill: se sabe porque lee su `SKILL.md`.
    fn anotar_uso(&mut self, item: &Value, id: &str) {
        let t = |campo: &str| item[campo].as_str().unwrap_or_default();
        match t("type") {
            "mcpToolCall" => {
                let propio = self.pedido.ayudantes.as_ref().is_some_and(|a| nombre_mcp(&a.nombre) == t("server"));
                let (cual, herramienta) = if propio {
                    de_malacate(t("tool"), &self.pedido.ofrecidas)
                } else {
                    let cual = Cual::nuevo(ClaseDeUso::Conector, t("server"), item["pluginId"].as_str());
                    (cual, t("tool").to_string())
                };
                self.usos.usa(PRINCIPAL, id, cual, Some(&herramienta));
            }
            "commandExecution" => {
                let leidas = lista(&item["commandActions"]).iter().filter(|a| a["type"] == "read");
                let rutas = leidas.filter_map(|a| a["path"].as_str()).map(|r| self.pedido.carpeta.join(r));
                let cual = rutas.filter_map(|r| skill_de(&r, &self.pedido.skills, true)).next();
                if let Some(cual) = cual {
                    self.usos.lee_skill(PRINCIPAL, id, cual);
                }
            }
            // No dice de qué tipo es ni, en este hilo, lo que gasta.
            "collabToolCall" if t("tool").to_lowercase().contains("spawn") => {
                self.usos.usa(PRINCIPAL, id, Cual::nuevo(ClaseDeUso::Subagente, "", None), None);
                self.usos.termina(id, t("status") != "failed");
            }
            _ => {}
        }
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
            let antes = self.total.or(self.base);
            let [entrada_nueva, cache_leida, cache_escrita, salida, razonamiento] = match antes {
                Some(antes) => std::array::from_fn(|i| total[i].map(|t| t.saturating_sub(antes[i].unwrap_or(0)))),
                None => ultimo,
            };
            let modelo = self.modelo.clone();
            let respuesta = Consumo { modelo, entrada_nueva, cache_leida, cache_escrita, salida, razonamiento };
            self.usos.respuesta(PRINCIPAL, &respuesta);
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
                format!("permissions.{PERFIL}.filesystem={}", archivos_del_perfil(&self.pedido.lecturas)),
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
                // Una herramienta de un conector espera a que la persona la permita.
                format!("{clave}.tool_timeout_sec={}", contratos::delegacion::ESPERA_MAXIMA.as_secs() + 60),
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
                Decision::Contestar(_) => json!({"decision": "denied"}),
            },
            Respuesta::Preguntas(ids) => {
                let dadas = if let Decision::Contestar(r) = decision { r.as_slice() } else { &[] };
                let pares = ids.into_iter().zip(dadas).map(|(id, r)| (id, json!({"answers": r})));
                json!({"answers": pares.collect::<serde_json::Map<_, _>>()})
            }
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
        if self.terminado { Vec::new() } else { self.consumo().into_iter().chain(self.usos.sacar()).collect() }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn pedido(modo: Modo) -> Pedido {
        Pedido {
            proyecto: None,
            carpeta: "/tmp/proyecto".into(),
            mensaje: "arregla la suma".into(),
            modo,
            modelo: Some("modelo-x".into()),
            esfuerzo: Some("high".into()),
            sesion_previa: None,
            ayudantes: None,
            lecturas: Vec::new(),
            imagenes: Vec::new(),
            formato: None,
            revisor: None,
            skills: Vec::new(),
            ofrecidas: Vec::new(),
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

    #[test]
    fn rf_79_las_imagenes_van_antes_del_texto() {
        let mut t = Traductor::nuevo(Pedido { imagenes: vec!["/datos/1.png".into()], ..pedido(Modo::Auto) });
        t.abrir();
        t.leer(&json!({"id": 1, "result": {"config": {}}}));
        let entrada = &t.leer(&hilo_abierto()).enviar[0]["params"]["input"];
        assert_eq!(entrada[0], json!({"type": "localImage", "path": "/datos/1.png"}));
        assert_eq!(entrada[1]["type"], "text");
    }

    #[test]
    fn rf_82_el_revisor_mira_lo_que_se_le_dice_y_cuenta_una_vez() {
        let abre = |cual, desde: Option<&str>| {
            let revisor = Some(Revision { cual, desde: desde.map(String::from) });
            let mut t = Traductor::nuevo(Pedido { revisor, ..pedido(Modo::Plan) });
            t.abrir();
            t.leer(&json!({"id": 1, "result": {"config": {}}}));
            let enviar = t.leer(&hilo_abierto()).enviar.remove(0);
            (t, enviar)
        };
        let (_, enviar) = abre(Revisor::Codigo, Some("abc"));
        assert_eq!(enviar["method"], "review/start");
        assert_eq!(enviar["params"]["target"], json!({"type": "baseBranch", "branch": "abc"}));
        // No trae uno de seguridad: lo hace como cualquier mensaje.
        assert_eq!(abre(Revisor::Seguridad, None).1["method"], "turn/start");

        let (mut t, enviar) = abre(Revisor::Codigo, None);
        assert_eq!(enviar["params"]["target"]["type"], "uncommittedChanges");
        t.leer(&json!({"id": 3, "result": {"turn": {"id": "t1"}}}));
        let mut sale = |texto: &str| {
            let item = json!({"type": "exitedReviewMode", "id": "r", "review": texto});
            aviso(&mut t, "item/completed", json!({ "item": item }))
        };
        assert_eq!(sale("Falta el total"), [EventoMotor::Texto("Falta el total".into())]);
        let dicho = json!({"item": {"type": "agentMessage", "id": "m", "text": "Otra cosa"}});
        aviso(&mut t, "item/completed", dicho);
        let item = json!({"type": "exitedReviewMode", "id": "r", "review": "Otra cosa\n"});
        assert!(aviso(&mut t, "item/completed", json!({ "item": item })).is_empty());
    }

    #[test]
    fn rnf_mensajes_rotos_no_tumban_el_turno() {
        let item = |v: Value| json!({"method": "item/completed", "params": {"threadId": "h1", "item": v}});
        let muestras = [
            json!({"id": 1, "result": {"config": {"mcp_servers": {"otro": {}}}}}),
            hilo_abierto(),
            json!({"id": 3, "result": {"turn": {"id": "t1"}}}),
            json!({"id": 3, "error": {"code": -1, "message": "usage limit", "data": {"codexErrorInfo": "x"}}}),
            item(json!({"type": "agentMessage", "id": "m", "text": "hola"})),
            item(json!({"type": "commandExecution", "id": "c", "command": "ls", "status": "failed", "exitCode": 1,
                "aggregatedOutput": "Operation not permitted"})),
            item(
                json!({"type": "fileChange", "id": "f", "changes": [{"path": "/a", "kind": {"type": "add"}, "diff": "+"}]}),
            ),
            item(json!({"type": "exitedReviewMode", "id": "r", "review": "x"})),
            json!({"method": "item/agentMessage/delta", "params": {"itemId": "m", "delta": "ho"}}),
            json!({"id": 9, "method": "item/commandExecution/requestApproval", "params": {"threadId": "h1", "itemId": "c",
                "command": "ls", "cwd": "/", "commandActions": [{"type": "read", "path": "/a"}]}}),
            json!({"id": 10, "method": "item/fileChange/requestApproval", "params": {"itemId": "f"}}),
            json!({"id": 11, "method": "item/tool/requestUserInput", "params": {"questions": [{"id": "q", "question": "?",
                "header": "h", "options": [{"label": "a", "description": "b"}]}]}}),
            json!({"method": "thread/tokenUsage/updated", "params": {"tokenUsage": {"total": uso(9, 8, 7, 6),
                "last": uso(1, 1, 1, 1), "modelContextWindow": 9}}}),
            json!({"method": "turn/completed", "params": {"turn": {"id": "t1", "status": "completed"}}}),
        ];
        crate::adaptadores::tortura(|| Traductor::nuevo(pedido(Modo::Preguntar)), &muestras);
    }

    #[test]
    fn rf_87_dice_lo_que_cargo_y_lo_que_abrio() {
        let mut t = Traductor::nuevo(pedido(Modo::Auto));
        t.abrir();
        t.leer(&json!({"id": 1, "result": {"config": {}}}));
        let mut abierto = hilo_abierto();
        abierto["result"]["instructionSources"] = json!(["/p/AGENTS.md"]);
        assert_eq!(t.leer(&abierto).eventos, [EventoMotor::Leyo { rutas: vec!["/p/AGENTS.md".into()], sola: true }]);
        t.leer(&json!({"id": 3, "result": {"turn": {"id": "t1"}}}));
        let mut corre = |estado: &str| {
            let item = json!({"type": "commandExecution", "id": estado, "command": "cat a.md; ls", "status": estado,
                "commandActions": [{"type": "read", "command": "cat a.md", "name": "a.md", "path": "/p/a.md"},
                    {"type": "listFiles", "command": "ls", "path": null}]});
            aviso(&mut t, "item/completed", json!({ "item": item })).pop()
        };
        assert_eq!(corre("completed"), Some(EventoMotor::Leyo { rutas: vec!["/p/a.md".into()], sola: false }));
        assert!(matches!(corre("declined"), Some(EventoMotor::AccionTermina { bien: false, .. })));
    }

    #[test]
    fn rf_80_la_respuesta_con_formato_llega_entera() {
        let mut t = en_turno(Pedido { formato: Some(r#"{"type":"object"}"#.into()), ..pedido(Modo::Auto) });
        assert!(aviso(&mut t, "item/agentMessage/delta", json!({"itemId": "m", "delta": "{\"a\""})).is_empty());
        let mut dice = |texto: &str| {
            aviso(&mut t, "item/completed", json!({"item": {"type": "agentMessage", "id": "m", "text": texto}}))
        };
        assert_eq!(dice("Reviso."), [EventoMotor::Texto("Reviso.".into())]);
        assert_eq!(dice(r#"{"a":1}"#), [EventoMotor::ConFormato(r#"{"a":1}"#.into())]);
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

            let paso = t.leer(&json!({"id": 1, "result": {"config": {}}}));
            let hilo = &paso.enviar[0];
            assert_eq!(hilo["method"], "thread/start");
            assert_eq!(hilo["params"]["cwd"], "/tmp/proyecto");
            assert_eq!(hilo["params"]["model"], "modelo-x");
            assert_eq!(hilo["params"]["permissions"], perfil);
            // Las de la persona las pone el propio Codex; las de Malacate van en cada turno.
            assert!(hilo["params"].get("developerInstructions").is_none());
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
            assert_eq!(p["additionalContext"]["malacate"]["value"] == AVISO, frenado);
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
            llave: None,
        });
        let mut t = Traductor::nuevo(p);
        let args = t.argumentos();
        for esperado in [
            r#"mcp_servers.malacate.command="/opt/mi app/ensayo""#,
            r#"mcp_servers.malacate.args=["ayudante","con \"comillas\"\u007f"]"#,
            "mcp_servers.malacate.tool_timeout_sec=1740",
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
        let pedazo = json!({"itemId": "m", "delta": "Lis"});
        assert_eq!(aviso(&mut t, "item/agentMessage/delta", pedazo), vec![EventoMotor::Texto("Lis".into())]);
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
        assert_eq!(aviso(&mut t, "item/completed", json!({"item": texto})), vec![EventoMotor::Texto("to".into())]);
        let cierre = fin(&mut t, json!({"id": "t1", "status": "completed"}));
        assert!(matches!(&cierre[..], [EventoMotor::Uso(u), EventoMotor::Fin] if u.fallas == 1 && u.tokens.is_none()));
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
    fn rf_77_una_pregunta_vuelve_con_lo_que_se_contesto() {
        let mut t = en_turno(pedido(Modo::Auto));
        let pregunta = |id: &str, secreta: bool| {
            json!({"id": id, "header": "Color", "question": "¿Cuál?", "isOther": true, "isSecret": secreta,
                "options": [{"label": "Rojo", "description": ""}]})
        };
        let metodo = "item/tool/requestUserInput";
        let paso = pide(&mut t, json!(8), metodo, json!({"questions": [pregunta("a", false), pregunta("b", false)]}));
        assert!(paso.enviar.is_empty() && matches!(&paso.eventos[..], [EventoMotor::Permiso(_)]), "{paso:?}");
        let dicho = Decision::Contestar(vec![vec!["Rojo".into()], vec!["Otro".into()]]);
        let answers = json!({"a": {"answers": ["Rojo"]}, "b": {"answers": ["Otro"]}});
        assert_eq!(t.responder("8", &dicho), vec![json!({"id": 8, "result": {"answers": answers}})]);
        // Sin contestar, y una que pide una contraseña.
        pide(&mut t, json!(9), metodo, json!({"questions": [pregunta("a", false)]}));
        let no = Decision::Negar { motivo: "no".into() };
        assert_eq!(t.responder("9", &no), vec![json!({"id": 9, "result": {"answers": {}}})]);
        let paso = pide(&mut t, json!(10), metodo, json!({"questions": [pregunta("a", true)]}));
        assert!(paso.eventos.is_empty() && paso.enviar == vec![json!({"id": 10, "result": {"answers": {}}})]);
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

    fn bloqueo(t: &mut Traductor, id: &str) -> Paso {
        // Muestra de Codex 0.180.
        let item = json!({"type": "commandExecution", "id": id, "status": "failed", "exitCode": 1, "commandActions": [],
            "command": "/bin/bash -lc 'echo trece > guia/13.md'", "aggregatedOutput": "Command denied by sandbox"});
        t.leer(&json!({"method": "item/completed", "params": {"threadId": "h1", "turnId": "t1", "item": item}}))
    }

    #[test]
    fn un_bloqueo_sin_pedir_permiso_no_es_un_turno_terminado() {
        for modo in [Modo::Auto, Modo::Preguntar] {
            let mut t = en_turno(pedido(modo));
            let paso = bloqueo(&mut t, "c1");
            assert!(matches!(&paso.eventos[..],
                [EventoMotor::AccionInicia { que, .. }, EventoMotor::AccionTermina { bien: false, .. }]
                if que.contains("guia/13.md")));
            assert_eq!(paso.enviar[0]["method"], "turn/steer");
            assert_eq!(paso.enviar[0]["params"]["threadId"], "h1");
            assert_eq!(paso.enviar[0]["params"]["expectedTurnId"], "t1");
            // Si el turno ya acababa, Codex lo rechaza y no pasa nada.
            assert_eq!(t.leer(&json!({"id": 5, "error": {"code": -1, "message": "no active turn"}})), Paso::default());
            // Una sola vez: no puede gastar sin fin.
            assert!(bloqueo(&mut t, "c2").enviar.is_empty());
            let fin = fin(&mut t, json!({"id": "t1", "status": "completed"}));
            assert_eq!(fin, vec![EventoMotor::Error(SIN_PEDIR.into())]);
        }
    }

    #[test]
    fn tras_pedir_permiso_el_turno_termina_bien() {
        for respuesta in [Decision::Permitir, Decision::Negar { motivo: "no".into() }] {
            let mut t = en_turno(pedido(Modo::Auto));
            bloqueo(&mut t, "c1");
            // El permiso de un subagente no resuelve lo de este hilo.
            pide(&mut t, json!(1), "item/fileChange/requestApproval", json!({"threadId": "hijo", "itemId": "f"}));
            assert!(t.bloqueo);
            pide(&mut t, json!(2), "item/fileChange/requestApproval", json!({"threadId": "h1", "itemId": "f"}));
            assert_eq!(t.responder("2", &respuesta).len(), 1);
            assert_eq!(fin(&mut t, json!({"id": "t1", "status": "completed"})), vec![EventoMotor::Fin]);
        }
    }

    #[test]
    fn reconoce_lo_que_bloqueo_el_encierro() {
        let caso = |acciones: Value, salida: &str| {
            bloqueado(&json!({"type": "commandExecution", "commandActions": acciones}), salida)
        };
        let otro = json!([{"type": "unknown", "command": "x"}]);
        for salida in [
            "Command denied by sandbox",
            "/bin/bash: line 1: guia/13.md: Read-only file system\nlisto\n",
            "Error: EROFS: read-only file system, open 'guia/13.md'",
        ] {
            assert!(caso(otro.clone(), salida) && caso(json!([]), salida), "{salida}");
        }
        assert!(!caso(otro, "cat: guia/13.md: No such file or directory"));
        assert!(!caso(json!([{"type": "read"}, {"type": "search"}]), "notas.md: a: Read-only file system"));
        // En Plan no tenía que escribir.
        let mut t = en_turno(pedido(Modo::Plan));
        assert!(bloqueo(&mut t, "c1").enviar.is_empty());
        assert_eq!(fin(&mut t, json!({"id": "t1", "status": "completed"})), vec![EventoMotor::Fin]);
    }

    #[test]
    fn deja_leer_la_instalacion_de_codex_y_nada_mas() {
        for (programa, carpeta) in [
            ("/usr/lib/node_modules/@openai/codex/bin/codex.js", "/usr/lib/node_modules/@openai"),
            ("/home/ana/.codex/packages/codex", "/home/ana/.codex/packages"),
        ] {
            assert_eq!(instalacion(Path::new(programa)), Some(Path::new(carpeta)));
        }
    }

    #[test]
    fn pide_una_version_que_avise_de_los_bloqueos() {
        for vieja in ["codex-cli 0.172.0", "codex-cli 0.178.3"] {
            assert!(
                matches!(exigir_version(vieja), Err(ErrorMotor::Falla(d)) if d.contains("codex update")),
                "{vieja}"
            );
        }
        for sirve in ["codex-cli 0.179.0", "codex-cli 0.180.0-alpha.2", "codex-cli 1.0.0", "otra cosa", ""] {
            assert_eq!(exigir_version(sirve), Ok(()), "{sirve}");
        }
    }

    /// Un Codex de mentira que escribe por el camino bloqueado. `despues`: qué hace después de que se lo avisan.
    #[cfg(unix)]
    fn codex_simulado(despues: &str) -> Vec<EventoMotor> {
        let abierto = hilo_abierto();
        let item = json!({"type": "commandExecution", "id": "c1", "status": "failed", "commandActions": [],
            "command": "echo trece > guia/13.md", "aggregatedOutput": "Command denied by sandbox"});
        let cambio = json!({"type": "fileChange", "id": "f1", "status": "inProgress",
            "changes": [{"path": "guia/13.md", "kind": {"type": "add"}, "diff": "trece"}]});
        let hecho = json!({"type": "fileChange", "id": "f1", "status": "completed", "changes": cambio["changes"]});
        let de = |metodo: &str, clave: &str, dato: &Value| json!({"method": metodo, "params": {"threadId": "h1", "turnId": "t1", clave: dato}});
        let guion = format!(
            r#"d() {{ printf '%s\n' "$1"; }}
            read a; read b; read c; d '{{"id":1,"result":{{"config":{{}}}}}}'
            read hilo; d '{abierto}'
            read turno; d '{{"id":3,"result":{{"turn":{{"id":"t1"}}}}}}'
            d '{bloqueo}'
            read empuje; case "$empuje" in *turn/steer*apply_patch*) ;; *) exit 1;; esac
            if [ {despues} = pide ]; then
                d '{inicia}'; d '{{"id":8,"method":"item/fileChange/requestApproval","params":{{"threadId":"h1","itemId":"f1"}}}}'
                read si; case "$si" in *accept*) d '{acaba}';; esac
            fi
            d '{fin}'; read nada"#,
            bloqueo = de("item/completed", "item", &item),
            inicia = de("item/started", "item", &cambio),
            acaba = de("item/completed", "item", &hecho),
            fin = de("turn/completed", "turn", &json!({"id": "t1", "status": "completed"})),
        );
        let traductor = Traductor::nuevo(pedido(Modo::Auto));
        let argumentos = vec!["-c".into(), guion];
        let carpeta = Path::new("/");
        let arranque = Arranque { programa: "sh", argumentos, carpeta, quitar_entorno: &[], entorno: None };
        let mut s = crate::sesion::SesionCli::abrir_con(&arranque, traductor).unwrap();
        let mut eventos = Vec::new();
        while let Ok(Some(evento)) = s.siguiente(Duration::from_secs(10)) {
            if let EventoMotor::Permiso(p) = &evento {
                assert_eq!(p.accion, Accion::Escribir { rutas: vec!["guia/13.md".into()] });
                s.responder(&p.id, Decision::Permitir).unwrap();
            }
            eventos.push(evento);
        }
        eventos
    }

    #[cfg(unix)]
    #[test]
    fn un_codex_simulado_sigue_tras_el_aviso_o_queda_pendiente() {
        let eventos = codex_simulado("pide");
        assert!(eventos.iter().any(|e| matches!(e, EventoMotor::Permiso(_))), "{eventos:?}");
        assert!(eventos.iter().any(|e| matches!(e, EventoMotor::AccionTermina { id, bien: true, .. } if id == "f1")));
        assert_eq!(eventos.last(), Some(&EventoMotor::Fin));

        let eventos = codex_simulado("se_rinde");
        assert!(eventos.iter().any(|e| matches!(e, EventoMotor::AccionTermina { bien: false, .. })), "{eventos:?}");
        assert_eq!(eventos.last(), Some(&EventoMotor::Error(SIN_PEDIR.into())));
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
        let motor = MotorCodex { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
        println!("{}", motor.version().unwrap());
        for m in motor.modelos().unwrap() {
            println!("{} {:?}", m.id, m.esfuerzos);
        }
        println!("{:?}", motor.cuota().unwrap());
    }

    #[test]
    fn rf_88_anota_conectores_y_las_skills_que_lee() {
        use crate::adaptadores::usos::pruebas::{cortas, de};
        use ClaseDeUso::*;
        let mut t = en_turno(pedido(Modo::Auto));
        let gasta = |t: &mut Traductor, total: [u64; 2], ultimo: u64| {
            let dato = json!({"total": uso(total[0], 0, 0, total[1]), "last": uso(ultimo, 0, 0, 1)});
            aviso(t, "thread/tokenUsage/updated", json!({"tokenUsage": dato}));
        };
        let lee = json!({"id": "c1", "type": "commandExecution", "command": "cat SKILL.md", "status": "completed",
            "commandActions": [{"type": "read", "name": "SKILL.md", "path": ".agents/skills/recibos/SKILL.md"}]});
        let busca = json!({"id": "h", "type": "mcpToolCall", "server": "tienda", "tool": "buscar", "status": "failed",
            "pluginId": "caja"});
        let abre = json!({"id": "s", "type": "collabToolCall", "tool": "spawnAgent", "status": "completed"});
        aviso(&mut t, "item/started", json!({"item": lee}));
        aviso(&mut t, "item/completed", json!({"item": lee}));
        gasta(&mut t, [10, 1], 10);
        // Repetido por un cambio de cuota: no es otra respuesta.
        gasta(&mut t, [10, 1], 10);
        aviso(&mut t, "item/started", json!({"item": busca}));
        gasta(&mut t, [110, 2], 100);
        aviso(&mut t, "item/completed", json!({"item": busca}));
        aviso(&mut t, "item/completed", json!({"item": abre}));
        gasta(&mut t, [1_110, 5], 1_000);
        let eventos = fin(&mut t, json!({"status": "completed"}));
        assert_eq!(eventos.last(), Some(&EventoMotor::Fin));
        let usos = de(eventos);
        assert_eq!(
            cortas(&usos),
            [
                (Skill, "recibos".into(), None, 1, 0, Some(1_100)),
                (Conector, "tienda".into(), None, 1, 1, Some(1_000)),
                (Plugin, "caja".into(), None, 1, 1, Some(1_000)),
                (Subagente, String::new(), None, 1, 0, Some(0)),
            ]
        );
        assert_eq!(usos[1].tokens.as_ref().unwrap()[0].salida, Some(3));
    }
}
