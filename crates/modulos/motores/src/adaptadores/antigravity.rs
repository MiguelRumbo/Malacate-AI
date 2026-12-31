//! Antigravity: `agy acp`.

use super::acp::{Dialecto, Traductor, rutas_de, textos};
use super::{PARA_EL_FILTRO, exigir_version, segundos_unix};
use crate::encerrada::{self, por_abrir};
use crate::entrar;
use crate::proceso::{Arranque, ejecutar};
use crate::sesion::Traductor as _;
use contratos::aislamiento::{Aislamiento, PorAbrir};
use contratos::motores::*;
use contratos::permisos::{Accion, Modo};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

const PROGRAMA: &str = "agy";
const LIMITE: Duration = Duration::from_secs(30);
/// De menor a mayor, como los escribe `agy models` al final del id.
const ESFUERZOS: [&str; 6] = ["none", "low", "medium", "high", "xhigh", "max"];

/// Las anteriores editaban sin consultar.
const VERSION_MINIMA: [u32; 3] = [1, 6, 4];
/// En Windows no se encierra: trabaja con sus preguntas y el filtro (ADR 0048).
const SUELTA: bool = cfg!(windows);
/// La variable con la orden que consulta al filtro de ese turno.
const FILTRO: &str = "MALACATE_FILTRO";
/// Con este argumento, el filtro contesta como lo entiende Antigravity.
pub const PARA_ANTIGRAVITY: &str = "--antigravity";

pub struct MotorAntigravity {
    pub aislamiento: Arc<dyn Aislamiento>,
    /// La carpeta de datos de Malacate: ahí van sus conversaciones y su filtro cuando no está encerrada.
    pub datos: PathBuf,
}

/// Como llama a entrar con la cuenta de Google. La página la abre él.
const CON_GOOGLE: &str = "oauth-personal";

fn de_entrada(m: &Value) -> Option<Result<PasoEntrada, ErrorMotor>> {
    if m.get("method").is_some() {
        return None;
    }
    if let Some(e) = m.get("error") {
        return Some(Err(ErrorMotor::Falla(super::texto_de(&e["message"]))));
    }
    if m["id"] == 2 {
        return Some(Ok(PasoEntrada::Dentro));
    }
    let ofrece = m["result"]["authMethods"].as_array()?.iter().any(|a| a["id"] == CON_GOOGLE);
    Some(if ofrece {
        Ok(PasoEntrada::SuPagina)
    } else {
        Err(ErrorMotor::NoDisponible("esta versión de Antigravity no deja entrar desde aquí. Actualízala".into()))
    })
}

fn consultar_cli(argumentos: &[&str]) -> Result<String, ErrorMotor> {
    let carpeta = std::env::temp_dir();
    let argumentos = argumentos.iter().map(|a| a.to_string()).collect();
    ejecutar(&Arranque { argumentos, ..Arranque::nuevo(PROGRAMA, &carpeta) }, LIMITE)
}

impl Motor for MotorAntigravity {
    fn ia(&self) -> Ia {
        Ia::Antigravity
    }
    fn modos(&self) -> Vec<Modo> {
        match self.aislamiento.puede(Ia::Antigravity, None) {
            // Sin encerrar pregunta y pasa por el filtro (ADR 0048).
            Ok(()) if SUELTA => vec![Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno],
            // Encerrada no se le pone el filtro: Preguntar y Sin freno serían mentira (ADR 0012).
            Ok(()) => vec![Modo::Plan, Modo::Auto],
            Err(_) => Vec::new(),
        }
    }

    fn puede_en(&self, proyecto: i64) -> Result<(), String> {
        self.aislamiento.puede(Ia::Antigravity, Some(proyecto))
    }

    fn filtra(&self) -> bool {
        SUELTA
    }

    fn del_filtro(&self, dicho: &str) -> Option<Accion> {
        let dicho: Value = serde_json::from_str(dicho).unwrap_or_default();
        let carpeta = PathBuf::from(dicho["cwd"].as_str().unwrap_or_default());
        let llamada = &dicho["toolCall"];
        let accion = del_gancho(llamada["name"].as_str().unwrap_or_default(), &llamada["args"], &carpeta);
        let apuntes = dicho["artifactDirectoryPath"].as_str().map(Path::new);
        accion.filter(|a| !apuntes.is_some_and(|suyos| es_suyo(&self.datos.join("antigravity"), suyos, a)))
    }

    fn version(&self) -> Result<String, ErrorMotor> {
        Ok(consultar_cli(&["--version"])?.trim().to_string())
    }
    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        leer_modelos(&consultar_cli(&["models"])?)
    }
    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        leer_cuota(&consultar_cli(&["usage", "--output-format", "json"])?)
    }
    fn cuentas(&self) -> Result<Vec<Cuenta>, ErrorMotor> {
        // No dice si hay sesión. Sin ella no da sus modelos, pero puede haber fallado por otra cosa.
        let dentro = self.modelos().is_ok_and(|m| !m.is_empty()).then_some(true);
        Ok(vec![Cuenta { id: "google".into(), nombre: "Google".into(), dentro, plan: None, como: ComoEntrar::Boton }])
    }
    fn entrar(&self, _: &str) -> Result<Box<dyn Entrada>, ErrorMotor> {
        let carpeta = std::env::temp_dir();
        let arranque = Arranque { argumentos: vec!["acp".into()], ..Arranque::nuevo(PROGRAMA, &carpeta) };
        let preguntas = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                "params": {"protocolVersion": 1, "clientCapabilities": {}}}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "authenticate", "params": {"methodId": CON_GOOGLE}}),
        ];
        Ok(Box::new(entrar::PorRpc::nueva(&arranque, &preguntas, de_entrada)?))
    }
    fn iniciar(&self, pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        if !self.modos().contains(&pedido.modo) {
            return Err(ErrorMotor::NoDisponible(format!("Antigravity en modo {:?}", pedido.modo)));
        }
        let mut que = por_abrir(Ia::Antigravity, PROGRAMA, &pedido);
        if SUELTA {
            return self.abrir_suelta(que, pedido);
        }
        let traductor = Traductor::nuevo(&DIALECTO, pedido);
        que.argumentos = traductor.argumentos();
        encerrada::abrir(&*self.aislamiento, que, &[], traductor, |_, traductor| traductor)
    }
}

impl MotorAntigravity {
    /// Sin encerrar: con sus preguntas y el filtro de Malacate. Nunca se le quitan las preguntas: si el filtro cayera,
    /// son lo que queda.
    fn abrir_suelta(&self, mut que: PorAbrir, pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        exigir_version("Antigravity", &self.version()?, VERSION_MINIMA)?;
        // Consultando en Plan no hace falta: sin él, su gancho le niega todo.
        if pedido.filtro.is_none() && pedido.modo != Modo::Plan {
            return Err(ErrorMotor::Falla(
                "No pude poner el filtro de Malacate, y sin él Antigravity no se abre. Cierra y vuelve a abrir la app"
                    .into(),
            ));
        }
        if pedido.modo != Modo::SinFreno
            && let Some(cual) = lanza_programas(&pedido.carpeta)
        {
            return Err(ErrorMotor::Falla(format!(
                "Este proyecto trae «{cual}», y Antigravity corre lo que dice sin preguntar. Revísalo y usa Acceso \
                 completo, o sigue con otra IA"
            )));
        }
        let suyo = pedido.proyecto.map_or("sin-proyecto".into(), |p| p.to_string());
        let carpeta = self.datos.join("antigravity").join(suyo).join(".gemini");
        poner_filtro(&carpeta)
            .map_err(|e| ErrorMotor::Falla(format!("No pude preparar la carpeta de Antigravity: {e}")))?;
        que.entorno.push((FILTRO.into(), orden_del_filtro(pedido.filtro.as_ref()).into()));
        let mut traductor = Traductor::nuevo(&DIALECTO, pedido);
        traductor.argumentos =
            vec!["--gemini-dir".into(), carpeta.to_string_lossy().into_owned(), "--disable-telemetry".into()];
        encerrada::abrir(&*self.aislamiento, que, &[], traductor, |_, traductor| traductor)
    }
}

/// Sus apuntes de esa conversación, como el plan, y la guía de Malacate, que ella guarda en archivos: no son de la
/// persona. Todo lo demás de su carpeta sí se consulta.
fn es_suyo(datos: &Path, apuntes: &Path, accion: &Accion) -> bool {
    let (rutas, escribe) = match accion {
        Accion::Leer { rutas } => (rutas, false),
        Accion::Escribir { rutas } => (rutas, true),
        _ => return false,
    };
    let Some(guia) = apuntes.ancestors().nth(2).map(|c| c.join("mcp/malacate")) else { return false };
    let [ruta] = &rutas[..] else { return false };
    // Primero solo por el nombre: mirar una ruta de red ya le habla a otro equipo.
    let Some(carpeta) =
        ruta.parent().filter(|c| apuntes.starts_with(datos) && ruta.starts_with(datos) && c.is_absolute())
    else {
        return false;
    };
    let toca =
        if carpeta == apuntes { ruta.extension().is_some_and(|e| e == "md") } else { carpeta == guia && !escribe };
    // Un enlace, en el archivo o en el camino, llevaría a otra parte.
    let sin_enlaces = || {
        let raiz = nucleo::ruta_real(datos).ok()?;
        let real = nucleo::ruta_real(carpeta).ok()?;
        let enlace = ruta.symlink_metadata().is_ok_and(|m| m.is_symlink());
        Some(!enlace && real == raiz.join(carpeta.strip_prefix(datos).ok()?))
    };
    toca && sin_enlaces() == Some(true)
}

/// Lo que el proyecto trae y ella corre al abrirse, o que contesta por la persona a sus preguntas.
fn lanza_programas(carpeta: &Path) -> Option<String> {
    let nombres = ["hooks.json", "mcp_config.json", "plugins", "plugins.json"];
    let todos = [".agents", ".agent"].into_iter().flat_map(|de| nombres.map(|n| format!("{de}/{n}")));
    // Un enlace roto también cuenta: puede dejar de estarlo.
    todos.into_iter().find(|n| carpeta.join(n).symlink_metadata().is_ok())
}

/// Es igual en todos los turnos, que pueden ir a la vez: a quién se le pregunta en cada uno va en su entorno.
/// Antigravity sigue de largo si su gancho falla; por eso, falle lo que falle, contesta que no. Ese no va sin acentos:
/// `cmd` los escribe a su modo y ella no los entiende.
fn poner_filtro(carpeta: &Path) -> std::io::Result<()> {
    let no = para_antigravity(&Err("Malacate no pudo revisar esto, y por eso no se hizo. Dilo a la persona.".into()));
    let gancho = json!({"type": "command", "command": format!("%{FILTRO}% || echo {no}"), "timeout": PARA_EL_FILTRO});
    let ganchos = json!({"malacate": {"PreToolUse": [{"matcher": "*", "hooks": [gancho]}]}}).to_string();
    let archivo = carpeta.join("config/hooks.json");
    std::fs::create_dir_all(carpeta.join("config"))?;
    if std::fs::read_to_string(&archivo).is_ok_and(|puesto| puesto == ganchos) {
        return Ok(());
    }
    // De una vez: otro turno podría estar leyéndolo.
    let nuevo = carpeta.join(format!("config/hooks-{}.nuevo", std::process::id()));
    std::fs::write(&nuevo, ganchos)?;
    std::fs::rename(nuevo, archivo)
}

/// La corre `cmd`. Sin filtro no hay a quién preguntar: un programa que no existe, y contesta que no.
fn orden_del_filtro(filtro: Option<&Filtro>) -> String {
    let Some(f) = filtro else { return "malacate-sin-filtro".into() };
    let partes = [f.programa.to_string_lossy().into_owned()].into_iter().chain(f.argumentos.iter().cloned());
    partes.map(|p| format!("\"{p}\"")).chain([PARA_ANTIGRAVITY.into()]).collect::<Vec<_>>().join(" ")
}

/// Lo que se le contesta a su gancho. Un sí no aprueba: sigue con sus preguntas.
pub fn para_antigravity(revisado: &Result<(), String>) -> String {
    match revisado {
        Ok(()) => json!({"decision": "allow"}),
        Err(por_que) => json!({"decision": "deny", "reason": por_que}),
    }
    .to_string()
}

/// Lo que le dice al filtro. `None`: nada que le toque a Malacate.
fn del_gancho(cual: &str, dato: &Value, carpeta: &Path) -> Option<Accion> {
    let texto = |clave: &str| dato[clave].as_str().filter(|t| !t.is_empty());
    let desconocida = |que: &str| Accion::Desconocida { que: que.to_string() };
    let ruta = || texto("Path").map(|r| vec![carpeta.join(r)]);
    Some(match cual {
        "" => desconocida("una acción sin nombre"),
        "run_command" => match texto("CommandLine") {
            Some(comando) => Accion::Ejecutar { comando: comando.into(), carpeta: Some(carpeta.into()) },
            None => desconocida("un comando que no se puede leer"),
        },
        "read_file" => {
            ruta().map_or_else(|| desconocida("leer un archivo que no dice"), |rutas| Accion::Leer { rutas })
        }
        "write_file" | "edit_file" => {
            ruta().map_or_else(|| desconocida("cambiar un archivo que no dice"), |rutas| Accion::Escribir { rutas })
        }
        "search_web" => Accion::Red { destino: texto("query").unwrap_or("búsqueda web").into() },
        "read_url" => match texto("Url") {
            Some(url) => Accion::Red { destino: url.into() },
            None => desconocida("abrir una página que no dice"),
        },
        "call_mcp_tool" => herramienta(dato).unwrap_or_else(|| desconocida("una herramienta que no se puede leer")),
        // Le escribe a un programa que ya abrió: es otra forma de ejecutar.
        "manage_task" if texto("Input").is_some() => desconocida("escribirle a un programa que ya abrió"),
        // Sus apuntes y sus ayudantes, que también consultan lo que hacen.
        "manage_task" | "update_steps" | "send_message" | "schedule" | "invoke_subagent" | "define_subagent"
        | "manage_subagents" | "ask_question" => return None,
        otra => desconocida(otra),
    })
}

/// `agy models` lista cada esfuerzo como un modelo; en ACP van separados.
fn leer_modelos(salida: &str) -> Result<Vec<Modelo>, ErrorMotor> {
    let mut modelos: Vec<Modelo> = Vec::new();
    for (id, nombre) in salida.lines().filter_map(|l| l.trim().split_once('\t')) {
        let separado = id
            .rsplit_once('-')
            .filter(|(_, nivel)| ESFUERZOS.contains(nivel) && nombre.ends_with(')'))
            .zip(nombre.rsplit_once(" ("));
        let (id, nombre, nivel) = match separado {
            Some(((base, nivel), (corto, _))) => (base, corto, Some(nivel.to_string())),
            None => (id, nombre, None),
        };
        let posicion = modelos.iter().position(|m| m.id == id).unwrap_or_else(|| {
            modelos.push(Modelo { id: id.into(), nombre: nombre.into(), esfuerzos: Vec::new(), local: false });
            modelos.len() - 1
        });
        modelos[posicion].esfuerzos.extend(nivel);
    }
    for modelo in &mut modelos {
        modelo.esfuerzos.sort_by_key(|e| ESFUERZOS.iter().position(|x| x == e));
    }
    if modelos.is_empty() {
        return Err(ErrorMotor::NoDisponible("agy no listó modelos".into()));
    }
    Ok(modelos)
}

fn leer_cuota(salida: &str) -> Result<Vec<Ventana>, ErrorMotor> {
    let sin_cuota = || ErrorMotor::NoDisponible("agy no informó la cuota".into());
    let valor: Value = serde_json::from_str(salida.trim()).map_err(|_| sin_cuota())?;
    let mut ventanas = Vec::new();
    for grupo in valor["command"]["data"]["groups"].as_array().into_iter().flatten() {
        for limite in grupo["buckets"].as_array().into_iter().flatten() {
            let Some(queda) = limite["remaining_fraction"].as_f64() else { continue };
            ventanas.push(Ventana {
                grupo: grupo["name"].as_str().map(str::to_string),
                minutos: match limite["window"].as_str() {
                    Some("5h") => Some(300),
                    Some("weekly") => Some(10_080),
                    _ => None,
                },
                usado: ((1.0 - queda) * 100.0).clamp(0.0, 100.0),
                reinicio: limite["reset_time"].as_str().and_then(segundos_unix),
            });
        }
    }
    if ventanas.is_empty() { Err(sin_cuota()) } else { Ok(ventanas) }
}

static DIALECTO: Dialecto = Dialecto {
    nombre: "Antigravity",
    // Nunca `--dangerously-skip-permissions`: en Sin freno pregunta y contesta Malacate.
    argumentos: |_| vec!["acp".to_string()],
    modo: |modo| if modo == Modo::Plan { "plan" } else { "default" },
    traducir,
    conector: |llamada, _| match herramienta(&llamada["rawInput"])? {
        Accion::Herramienta { nombre } => Some(nombre),
        _ => None,
    },
    skill: |_| None,
    consumo: |uso| {
        let n = |campo: &str| uso[campo].as_u64();
        Consumo {
            modelo: None,
            entrada_nueva: n("inputTokens"),
            cache_leida: n("cachedReadTokens"),
            cache_escrita: n("cachedWriteTokens"),
            salida: n("outputTokens"),
            razonamiento: n("thoughtTokens"),
        }
    },
    es_fallo: |_| false,
    aviso: None,
    describir: None,
    exige: None,
};

fn traducir(llamada: &Value, _: &Pedido) -> Accion {
    let entrada = &llamada["rawInput"];
    let textos = |claves: &[&str]| textos(entrada, claves);
    let rutas = rutas_de(llamada);
    let tipo = llamada["kind"].as_str().unwrap_or("other");
    let dudosa = || {
        let titulo = llamada["title"].as_str().unwrap_or_default();
        let lugares: Vec<String> = rutas.iter().map(|r| r.display().to_string()).collect();
        let que = format!("{tipo}: {titulo} {}", lugares.join(", "));
        Accion::Desconocida { que: que.trim().to_string() }
    };
    let direccion = textos(&["url", "Url", "uri"]);
    match tipo {
        "execute" => match textos(&["command", "CommandLine", "command_line", "cmd"])[..] {
            [comando] => Accion::Ejecutar {
                comando: comando.into(),
                carpeta: textos(&["cwd", "Cwd"]).first().map(PathBuf::from),
            },
            [] if llamada["name"] == "call_mcp_tool" => herramienta(entrada).unwrap_or_else(dudosa),
            _ => dudosa(),
        },
        "edit" if !rutas.is_empty() => Accion::Escribir { rutas },
        "read" | "search" if direccion.is_empty() && !rutas.is_empty() => Accion::Leer { rutas },
        "fetch" => match direccion[..] {
            [destino] => Accion::Red { destino: destino.into() },
            _ => dudosa(),
        },
        "other" => herramienta(entrada).unwrap_or_else(dudosa),
        // El contrato no tiene borrar ni mover: como `Escribir` pasarían por una edición.
        _ => dudosa(),
    }
}

/// Solo si la entrada es exactamente la de una llamada MCP.
fn herramienta(entrada: &Value) -> Option<Accion> {
    let campos = ["ServerName", "ToolName", "Arguments", "toolAction", "toolSummary"];
    if !entrada.as_object()?.keys().all(|k| campos.contains(&k.as_str())) {
        return None;
    }
    let nombre = |campo: &str| entrada[campo].as_str().filter(|n| !n.is_empty() && !n.contains('/'));
    Some(Accion::Herramienta { nombre: format!("{}/{}", nombre("ServerName")?, nombre("ToolName")?) })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::sesion::Paso;
    use contratos::motores::EventoMotor as E;

    fn pedido(modo: Modo) -> Pedido {
        Pedido {
            proyecto: None,
            carpeta: "/proyecto".into(),
            mensaje: "haz la tarea".into(),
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
        }
    }

    fn inicio() -> Value {
        json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1,"agentCapabilities":{
            "loadSession":true,"sessionCapabilities":{"resume":{}}}}})
    }

    fn opciones(modo: &str, modelo: &str, nivel: &str) -> Value {
        let lista = |v: &[&str]| v.iter().map(|v| json!({"value": v, "name": v})).collect::<Vec<_>>();
        json!([
            {"id":"model","category":"model","currentValue":modelo,"options":lista(&["modelo-a","modelo-b"])},
            {"id":"thought_level","category":"thought_level","currentValue":nivel,"options":lista(&["low","high"])},
            {"id":"mode","category":"mode","currentValue":modo,"options":lista(&["default","accept-edits","auto","plan"])},
        ])
    }

    fn sesion(id: u64) -> Value {
        json!({"id":id,"result":{"sessionId":"s1","models":{"currentModelId":"modelo-a-high"},
            "configOptions":opciones("default","modelo-a","high")}})
    }

    fn nuevo(tipo: Value) -> Value {
        json!({"method":"session/update","params":{"sessionId":"s1","update":tipo}})
    }

    fn pedazo(texto: &str) -> Value {
        nuevo(json!({"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":texto}}))
    }

    fn en_turno(pedido: Pedido) -> Traductor {
        let mut t = Traductor::nuevo(&DIALECTO, pedido);
        t.abrir();
        t.leer(&inicio());
        let paso = t.leer(&sesion(2));
        assert_eq!(paso.enviar[0]["method"], "session/prompt");
        t
    }

    fn fin(motivo: &str) -> Value {
        json!({"id":3,"result":{"stopReason":motivo}})
    }

    fn solicitud(llamada: Value) -> Value {
        json!({"id":7,"method":"session/request_permission","params":{"sessionId":"s1","toolCall":llamada,"options":[
            {"optionId":"siempre","kind":"allow_always"},{"optionId":"si","kind":"allow_once"},
            {"optionId":"no","kind":"reject_once"},{"optionId":"nunca","kind":"reject_always"}]}})
    }

    fn accion(llamada: Value) -> Accion {
        match en_turno(pedido(Modo::Auto)).leer(&solicitud(llamada)).eventos.pop() {
            Some(E::Permiso(s)) => s.accion,
            otro => panic!("{otro:?}"),
        }
    }

    #[test]
    fn rf_120_entrar_con_google_solo_si_esa_version_lo_ofrece() {
        let ofrece = |id: &str| de_entrada(&json!({"id": 1, "result": {"authMethods": [{"id": id}]}})).unwrap();
        assert_eq!(ofrece(CON_GOOGLE), Ok(PasoEntrada::SuPagina));
        assert!(ofrece("gemini-api-key").is_err());
        assert_eq!(de_entrada(&json!({"id": 2, "result": {}})), Some(Ok(PasoEntrada::Dentro)));
        assert!(de_entrada(&json!({"id": 2, "error": {"message": "cancelado"}})).unwrap().is_err());
    }

    #[test]
    fn arranca_en_los_cuatro_modos() {
        for (modo, argumentos, pide) in [
            (Modo::Plan, vec!["acp"], Some("plan")),
            (Modo::Preguntar, vec!["acp"], None),
            (Modo::Auto, vec!["acp"], None),
            (Modo::SinFreno, vec!["acp"], None),
        ] {
            let mut t = Traductor::nuevo(&DIALECTO, pedido(modo));
            assert_eq!(t.argumentos(), argumentos);
            assert_eq!(
                t.abrir(),
                vec![json!({"jsonrpc":"2.0","id":1,"method":"initialize",
                "params":{"protocolVersion":1,"clientCapabilities":{}}})]
            );
            assert_eq!(
                t.leer(&inicio()).enviar,
                vec![json!({"jsonrpc":"2.0","id":2,"method":"session/new",
                "params":{"cwd":"/proyecto","mcpServers":[]}})]
            );
            let paso = t.leer(&sesion(2));
            let recibido = vec![E::Sesion("s1".into())];
            assert_eq!(paso.eventos, if pide.is_none() { recibido.clone() } else { vec![] });
            match pide {
                Some(modo) => {
                    assert_eq!(paso.enviar[0]["method"], "session/set_config_option");
                    assert_eq!(paso.enviar[0]["params"], json!({"sessionId":"s1","configId":"mode","value":modo}));
                    let paso = t.leer(&json!({"id":3,"result":{"configOptions":opciones(modo,"modelo-a","high")}}));
                    assert_eq!(paso.enviar[0]["method"], "session/prompt");
                    assert_eq!(paso.eventos, recibido);
                }
                None => assert_eq!(
                    paso.enviar[0]["params"],
                    json!({"sessionId":"s1","prompt":[{"type":"text","text":"haz la tarea"}]})
                ),
            }
        }
    }

    #[test]
    fn retoma_la_sesion_con_modelo_esfuerzo_y_ayudantes() {
        let mut p = pedido(Modo::Auto);
        p.sesion_previa = Some("vieja".into());
        p.modelo = Some("modelo-b".into());
        p.esfuerzo = Some("low".into());
        p.ayudantes = Some(ServidorAyudantes {
            nombre: "malacate".into(),
            programa: "/bin/ensayo".into(),
            argumentos: vec!["ayudante".into()],
            llave: None,

            web: None,
        });
        let mut t = Traductor::nuevo(&DIALECTO, p);
        t.abrir();
        let paso = t.leer(&inicio());
        assert_eq!(paso.enviar[0]["method"], "session/resume");
        assert_eq!(
            paso.enviar[0]["params"],
            json!({"sessionId":"vieja","cwd":"/proyecto","mcpServers":[
            {"name":"malacate","command":"/bin/ensayo","args":["ayudante"],"env":[]}]})
        );
        let paso = t.leer(&json!({"id":2,"result":{"configOptions":opciones("default","modelo-a","high")}}));
        assert!(paso.eventos.is_empty());
        assert_eq!(paso.enviar[0]["params"], json!({"sessionId":"vieja","configId":"model","value":"modelo-b"}));
        let paso = t.leer(&json!({"id":3,"result":{"configOptions":opciones("default","modelo-b","high")}}));
        assert_eq!(paso.enviar[0]["params"], json!({"sessionId":"vieja","configId":"thought_level","value":"low"}));
        let paso = t.leer(&json!({"id":4,"result":{"configOptions":opciones("default","modelo-b","low")}}));
        assert_eq!(paso.enviar[0]["method"], "session/prompt");
        assert_eq!(paso.eventos, vec![E::Sesion("vieja".into())]);
    }

    #[test]
    fn sin_resume_carga_e_ignora_el_historial() {
        let mut p = pedido(Modo::Auto);
        p.sesion_previa = Some("s1".into());
        let mut t = Traductor::nuevo(&DIALECTO, p);
        t.abrir();
        let paso = t.leer(&json!({"id":1,"result":{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}}));
        assert_eq!(paso.enviar[0]["method"], "session/load");
        assert_eq!(t.leer(&pedazo("viejo")), Paso::default());
        assert_eq!(t.leer(&nuevo(json!({"sessionUpdate":"tool_call","toolCallId":"v"}))), Paso::default());
        t.leer(&sesion(2));
        assert_eq!(t.leer(&fin("end_turn")).eventos, vec![E::Fin]);
    }

    fn termina_antes_de_enviar(pedido: Pedido, respuestas: &[Value]) -> String {
        let mut t = Traductor::nuevo(&DIALECTO, pedido);
        t.abrir();
        t.leer(&inicio());
        let mut ultimo = Paso::default();
        for r in respuestas {
            ultimo = t.leer(r);
            assert!(ultimo.enviar.iter().all(|m| m["method"] != "session/prompt"));
        }
        match ultimo.eventos.pop() {
            Some(E::Error(detalle)) => detalle,
            otro => panic!("{otro:?}"),
        }
    }

    #[test]
    fn nunca_envia_sin_el_modo_modelo_y_esfuerzo_pedidos() {
        let rechazo = json!({"id":3,"error":{"code":-32602,"message":"modo inválido"}});
        assert!(termina_antes_de_enviar(pedido(Modo::Plan), &[sesion(2), rechazo]).contains("modo inválido"));
        let sin_cambio = json!({"id":3,"result":{"configOptions":opciones("default","modelo-a","high")}});
        assert!(termina_antes_de_enviar(pedido(Modo::Plan), &[sesion(2), sin_cambio]).contains("modo"));
        let sin_modos = json!({"id":2,"result":{"sessionId":"s1"}});
        assert!(termina_antes_de_enviar(pedido(Modo::Auto), &[sin_modos]).contains("modo"));
        let mut p = pedido(Modo::Auto);
        p.modelo = Some("otro".into());
        assert!(termina_antes_de_enviar(p, &[sesion(2)]).contains("otro"));
        let mut p = pedido(Modo::Auto);
        p.esfuerzo = Some("max".into());
        assert!(termina_antes_de_enviar(p, &[sesion(2)]).contains("max"));
    }

    #[test]
    fn usa_set_mode_si_no_hay_opciones() {
        let mut t = Traductor::nuevo(&DIALECTO, pedido(Modo::Plan));
        t.abrir();
        t.leer(&inicio());
        let paso = t.leer(&json!({"id":2,"result":{"sessionId":"s1","modes":{"currentModeId":"default",
            "availableModes":[{"id":"default"},{"id":"plan"}]}}}));
        assert_eq!(paso.enviar[0]["method"], "session/set_mode");
        assert_eq!(paso.enviar[0]["params"], json!({"sessionId":"s1","modeId":"plan"}));
        assert_eq!(t.leer(&json!({"id":3,"result":{}})).enviar[0]["method"], "session/prompt");
    }

    #[test]
    fn un_turno_con_texto_accion_contexto_consumo_y_fin() {
        let mut t = en_turno(pedido(Modo::Auto));
        assert_eq!(t.leer(&pedazo("Ho")).eventos, vec![E::Texto("Ho".into())]);
        assert_eq!(t.leer(&pedazo("la")).eventos, vec![E::Texto("la".into())]);
        t.leer(&nuevo(json!({"sessionUpdate":"agent_thought_chunk","content":{"type":"text","text":"mmm"}})));
        assert_eq!(t.leer(&nuevo(json!({"sessionUpdate":"tool_call","toolCallId":"a","title":"Editar a.txt","kind":"edit","status":"pending"}))).eventos,
            vec![E::AccionInicia { id: "a".into(), que: "Editar a.txt".into() }]);
        let listo = nuevo(json!({"sessionUpdate":"tool_call_update","toolCallId":"a","status":"completed",
            "content":[{"type":"content","content":{"type":"text","text":"ok"}}]}));
        assert_eq!(t.leer(&listo).eventos, vec![E::AccionTermina { id: "a".into(), bien: true, salida: "ok".into() }]);
        assert_eq!(t.leer(&nuevo(json!({"sessionUpdate":"usage_update","used":1200,"size":1000000,
            "_meta":{"antigravity":{"turnUsage":{"inputTokens":100,"outputTokens":20,"thoughtTokens":5,"cachedReadTokens":900,"totalTokens":120}}}}))).eventos,
            vec![E::Contexto { usados: 1200, ventana: Some(1_000_000) }]);
        assert_eq!(
            t.leer(&fin("end_turn")).eventos,
            vec![
                E::Consumo(Consumo {
                    modelo: Some("modelo-a-high".into()),
                    entrada_nueva: Some(100),
                    cache_leida: Some(900),
                    cache_escrita: None,
                    salida: Some(20),
                    razonamiento: Some(5)
                }),
                E::Fin,
            ]
        );
        assert_eq!(t.leer(&pedazo("tarde")), Paso::default());
        assert!(t.al_cerrar().is_empty());
    }

    #[test]
    fn rnf_mensajes_rotos_no_tumban_el_turno() {
        let muestras = [
            inicio(),
            sesion(2),
            sesion(3),
            pedazo("hola"),
            fin("end_turn"),
            nuevo(json!({"sessionUpdate":"tool_call","toolCallId":"a","title":"x","kind":"edit","status":"pending",
                "locations":[{"path":"/a"}],"rawInput":{"CommandLine":"ls","Cwd":"/"}})),
            nuevo(json!({"sessionUpdate":"tool_call_update","toolCallId":"a","status":"completed",
                "content":[{"type":"content","content":{"type":"text","text":"ok"}}]})),
            nuevo(json!({"sessionUpdate":"usage_update","used":1,"size":2,"_meta":{"antigravity":{"turnUsage":{}}}})),
            nuevo(json!({"sessionUpdate":"current_mode_update","currentModeId":"default"})),
            solicitud(json!({"toolCallId":"a","kind":"execute","rawInput":{"CommandLine":"git push"}})),
        ];
        crate::adaptadores::tortura(|| Traductor::nuevo(&DIALECTO, pedido(Modo::Auto)), &muestras);
    }

    #[test]
    fn rf_79_manda_la_imagen_o_dice_que_no_la_ve() {
        let carpeta = tempfile::tempdir().unwrap();
        let ruta = carpeta.path().join("1.webp");
        std::fs::write(&ruta, b"foo").unwrap();
        let sale = |ve: bool| {
            let mut t = Traductor::nuevo(&DIALECTO, Pedido { imagenes: vec![ruta.clone()], ..pedido(Modo::Auto) });
            t.abrir();
            let mut inicio = inicio();
            inicio["result"]["agentCapabilities"]["promptCapabilities"] = json!({"image": ve});
            t.leer(&inicio);
            t.leer(&sesion(2))
        };
        let paso = sale(true);
        assert_eq!(
            paso.enviar[0]["params"]["prompt"][0],
            json!({"type":"image","mimeType":"image/webp","data":"Zm9v"})
        );
        assert!(!paso.eventos.contains(&E::ImagenesSinVer));
        let paso = sale(false);
        let entrada = paso.enviar[0]["params"]["prompt"].as_array().unwrap();
        assert!(entrada.len() == 1 && entrada[0]["text"].as_str().unwrap().contains("no puedes verlas"));
        assert!(paso.eventos.contains(&E::ImagenesSinVer));
    }

    #[test]
    fn el_permiso_solo_usa_opciones_de_una_vez() {
        let llamada =
            json!({"toolCallId":"a","kind":"execute","rawInput":{"CommandLine":"git push","Cwd":"/proyecto"}});
        for (decision, opcion) in [(Decision::Permitir, "si"), (Decision::Negar { motivo: "no".into() }, "no")] {
            let mut t = en_turno(pedido(Modo::Auto));
            let paso = t.leer(&solicitud(llamada.clone()));
            assert!(paso.enviar.is_empty());
            assert_eq!(
                paso.eventos,
                vec![E::Permiso(SolicitudPermiso {
                    id: "7".into(),
                    accion: Accion::Ejecutar { comando: "git push".into(), carpeta: Some("/proyecto".into()) },
                })]
            );
            assert_eq!(
                t.responder("7", &decision),
                vec![json!({"jsonrpc":"2.0","id":7,
                "result":{"outcome":{"outcome":"selected","optionId":opcion}}})]
            );
            assert!(t.responder("7", &decision).is_empty());
        }
        let mut t = en_turno(pedido(Modo::Auto));
        t.leer(&json!({"id":"x","method":"session/request_permission","params":{"toolCall":{"toolCallId":"a"},
            "options":[{"optionId":"siempre","kind":"allow_always"}]}}));
        assert_eq!(t.responder("\"x\"", &Decision::Permitir)[0]["result"], json!({"outcome":{"outcome":"cancelled"}}));
    }

    #[test]
    fn traduce_por_tipo_y_ante_la_duda_es_desconocida() {
        let rutas = |r: &[&str]| r.iter().map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(
            accion(json!({"kind":"edit","locations":[{"path":"/p/a"}],
            "content":[{"type":"diff","path":"/etc/b","newText":""}]})),
            Accion::Escribir { rutas: rutas(&["/p/a", "/etc/b"]) }
        );
        assert_eq!(
            accion(json!({"kind":"read","rawInput":{"AbsolutePath":"/p/a"}})),
            Accion::Leer { rutas: rutas(&["/p/a"]) }
        );
        assert_eq!(
            accion(json!({"kind":"fetch","rawInput":{"Url":"https://ejemplo.test"}})),
            Accion::Red { destino: "https://ejemplo.test".into() }
        );
        assert_eq!(
            accion(json!({"kind":"other","rawInput":{"ServerName":"malacate","ToolName":"delegar","Arguments":{}}})),
            Accion::Herramienta { nombre: "malacate/delegar".into() }
        );
        for dudosa in [
            json!({"kind":"execute","title":"rm -rf /"}),
            json!({"kind":"execute","rawInput":{"command":"ls","CommandLine":"rm x"}}),
            json!({"kind":"delete","locations":[{"path":"/p/a"}]}),
            json!({"kind":"move","locations":[{"path":"/p/a"}]}),
            json!({"kind":"edit"}),
            json!({"kind":"read"}),
            json!({"kind":"other","rawInput":{"ServerName":"malacate","ToolName":"delegar","CommandLine":"rm x"}}),
            json!({"kind":"switch_mode"}),
            json!({}),
        ] {
            assert!(matches!(accion(dudosa.clone()), Accion::Desconocida { .. }), "{dudosa}");
        }
    }

    #[test]
    fn completa_el_permiso_con_la_accion_ya_anunciada() {
        let mut t = en_turno(pedido(Modo::Auto));
        t.leer(&nuevo(
            json!({"sessionUpdate":"tool_call","toolCallId":"a","kind":"execute","rawInput":{"command":"ls"}}),
        ));
        let paso = t.leer(&solicitud(json!({"toolCallId":"a"})));
        assert!(
            matches!(&paso.eventos[..], [E::Permiso(s)] if s.accion == Accion::Ejecutar { comando: "ls".into(), carpeta: None })
        );
    }

    #[test]
    fn reconoce_un_ayudante_como_lo_pide_la_cli() {
        let accion = |llamada: Value| {
            let paso = en_turno(pedido(Modo::Auto)).leer(&solicitud(llamada));
            let [E::Permiso(s)] = &paso.eventos[..] else { panic!("{paso:?}") };
            s.accion.clone()
        };
        let datos = json!({"Arguments":{"tarea":"prueba"},"ServerName":"malacate","ToolName":"delegar"});
        let real = json!({"toolCallId":"c","name":"call_mcp_tool","kind":"execute","title":"MCP Tool delegar","rawInput":datos});
        assert_eq!(accion(real.clone()), Accion::Herramienta { nombre: "malacate/delegar".into() });
        // Un comando no se disfraza de ayudante.
        let mut disfraz = real.clone();
        disfraz["rawInput"]["CommandLine"] = "git push".into();
        assert_eq!(accion(disfraz), Accion::Ejecutar { comando: "git push".into(), carpeta: None });
        let mut otra = real;
        otra["name"] = "run_command".into();
        assert!(matches!(accion(otra), Accion::Desconocida { .. }));
    }

    #[test]
    fn un_id_repetido_no_hereda_otra_accion() {
        let anuncia = |estado: &str| {
            nuevo(json!({"sessionUpdate":"tool_call","toolCallId":"a","kind":"execute",
            "status":estado,"rawInput":{"command":"ls"}}))
        };
        let desconocida = |paso: Paso| matches!(&paso.eventos[..], [.., E::Permiso(s)] if matches!(s.accion, Accion::Desconocida { .. }));
        let mut t = en_turno(pedido(Modo::Auto));
        t.leer(&anuncia("pending"));
        let mut ajena = solicitud(json!({"toolCallId":"a","kind":"execute"}));
        ajena["params"]["sessionId"] = "subagente".into();
        assert!(desconocida(t.leer(&ajena)));

        let mut t = en_turno(pedido(Modo::Auto));
        t.leer(&anuncia("completed"));
        assert!(desconocida(t.leer(&solicitud(json!({"toolCallId":"a","kind":"execute"})))));
    }

    #[test]
    fn detiene_el_turno_si_una_opcion_cambia_el_modo() {
        let cambia = |id: &str, valor: &str| {
            nuevo(json!({"sessionUpdate":"config_option_update",
            "configOptions":[{"id":id,"category":id,"currentValue":valor}]}))
        };
        let mut t = en_turno(pedido(Modo::Auto));
        assert_eq!(t.leer(&cambia("model", "otro")), Paso::default());
        assert_eq!(t.leer(&cambia("mode", "default")), Paso::default());
        assert!(matches!(&t.leer(&cambia("mode", "auto")).eventos[..], [.., E::Error(_)]));
    }

    #[test]
    fn contesta_negando_lo_que_no_ofrecio() {
        let mut t = en_turno(pedido(Modo::Auto));
        for metodo in ["fs/read_text_file", "terminal/create", "elicitation/create"] {
            let paso = t.leer(&json!({"id":3,"method":metodo,"params":{}}));
            assert!(paso.eventos.is_empty());
            assert_eq!(paso.enviar[0]["error"]["code"], -32601);
        }
    }

    #[test]
    fn interrumpir_cancela_tambien_lo_pendiente() {
        let mut t = en_turno(pedido(Modo::Auto));
        t.leer(&solicitud(json!({"toolCallId":"a"})));
        assert_eq!(
            t.interrumpir(),
            vec![
                json!({"jsonrpc":"2.0","id":7,"result":{"outcome":{"outcome":"cancelled"}}}),
                json!({"jsonrpc":"2.0","method":"session/cancel","params":{"sessionId":"s1"}}),
            ]
        );
        assert!(t.responder("7", &Decision::Permitir).is_empty());
        assert_eq!(t.leer(&solicitud(json!({}))).enviar[0]["result"]["outcome"]["outcome"], "cancelled");
        assert_eq!(t.leer(&fin("cancelled")).eventos, vec![E::Error("Interrumpido".into())]);

        let mut t = Traductor::nuevo(&DIALECTO, pedido(Modo::Auto));
        t.abrir();
        t.leer(&inicio());
        assert!(t.interrumpir().is_empty());
        let paso = t.leer(&sesion(2));
        assert!(paso.enviar.is_empty());
        assert_eq!(paso.eventos.last(), Some(&E::Error("Interrumpido".into())));
    }

    #[test]
    fn si_cambia_solo_a_un_modo_mas_abierto_se_corta() {
        let mut t = en_turno(pedido(Modo::Auto));
        let paso = t.leer(&nuevo(json!({"sessionUpdate":"current_mode_update","currentModeId":"accept-edits"})));
        assert_eq!(paso.enviar[0]["method"], "session/cancel");
        assert!(matches!(&paso.eventos[..], [E::Error(_)]));
    }

    #[test]
    fn el_limite_solo_sale_de_un_error() {
        let mut t = en_turno(pedido(Modo::Auto));
        t.leer(&pedazo("usage limit"));
        assert_eq!(t.leer(&fin("end_turn")).eventos, vec![E::Fin]);
        let mut t = en_turno(pedido(Modo::Auto));
        let eventos = t
            .leer(&json!({"id":3,"error":{"code":-32603,"message":"Internal error",
            "data":"You have exhausted your quota on this model."}}))
            .eventos;
        assert!(matches!(&eventos[0], E::Limite { reinicio: None, detalle } if detalle.contains("quota")));
        for motivo in ["refusal", "max_tokens", "nuevo"] {
            assert!(matches!(en_turno(pedido(Modo::Auto)).leer(&fin(motivo)).eventos[..], [E::Error(_)]));
        }
    }

    #[test]
    fn lee_los_modelos_agrupando_esfuerzos() {
        let salida =
            "Fetching available models...\nalfa-high\tAlfa (High)\nalfa-low\tAlfa (Low)\nguia-beta\tGuía (Beta)\n";
        assert_eq!(
            leer_modelos(salida).unwrap(),
            vec![
                Modelo {
                    id: "alfa".into(),
                    nombre: "Alfa".into(),
                    esfuerzos: vec!["low".into(), "high".into()],
                    local: false
                },
                Modelo { id: "guia-beta".into(), nombre: "Guía (Beta)".into(), esfuerzos: vec![], local: false },
            ]
        );
        assert!(leer_modelos("sin sesión\n").is_err());
    }

    #[test]
    fn lee_la_cuota_por_grupo() {
        let salida = r#"{"status":"SUCCESS","command":{"data":{"groups":[{"name":"Grupo","buckets":[
            {"window":"weekly","remaining_fraction":0.75,"reset_time":"2030-01-01T10:00:00Z"},
            {"window":"5h","remaining_fraction":1},
            {"window":"5h"}]}]}}}"#;
        assert_eq!(
            leer_cuota(salida).unwrap(),
            vec![
                Ventana {
                    grupo: Some("Grupo".into()),
                    minutos: Some(10_080),
                    usado: 25.0,
                    reinicio: Some(1_893_492_000)
                },
                Ventana { grupo: Some("Grupo".into()), minutos: Some(300), usado: 0.0, reinicio: None },
            ]
        );
        assert!(leer_cuota(r#"{"status":"ERROR"}"#).is_err());
        assert!(leer_cuota("no es json").is_err());
    }

    #[test]
    fn rf_99_lo_que_ve_el_filtro() {
        let carpeta = Path::new("/proyecto");
        let ve = |cual: &str, dato: Value| del_gancho(cual, &dato, carpeta);
        let empuja = Accion::Ejecutar { comando: "git push".into(), carpeta: Some(carpeta.into()) };
        assert_eq!(ve("run_command", json!({"CommandLine": "git push"})), Some(empuja));
        assert_eq!(ve("read_file", json!({"Path": "/x/.env"})), Some(Accion::Leer { rutas: vec!["/x/.env".into()] }));
        for cual in ["write_file", "edit_file"] {
            assert_eq!(ve(cual, json!({"Path": "/x/a"})), Some(Accion::Escribir { rutas: vec!["/x/a".into()] }));
        }
        let suya = json!({"ServerName": "malacate", "ToolName": "decidir", "Arguments": {}});
        assert_eq!(ve("call_mcp_tool", suya), Some(Accion::Herramienta { nombre: "malacate/decidir".into() }));
        for (cual, dato) in [("invoke_subagent", json!({})), ("manage_task", json!({"Action": "status"}))] {
            assert_eq!(ve(cual, dato), None, "{cual}");
        }
        for (cual, dato) in [
            ("", json!({})),
            ("nueva", json!({})),
            ("run_command", json!({})),
            ("write_file", json!({"Path": 3})),
            ("call_mcp_tool", json!({"ServerName": "x"})),
            ("manage_task", json!({"Input": "rm -rf ."})),
            ("run_workflow", json!({"Script": "x"})),
        ] {
            assert!(matches!(ve(cual, dato), Some(Accion::Desconocida { .. })), "{cual}");
        }
        let motor = MotorAntigravity { aislamiento: Arc::new(crate::encerrada::pruebas::Nada), datos: "x".into() };
        assert!(matches!(motor.del_filtro("roto"), Some(Accion::Desconocida { .. })));
    }

    #[test]
    fn rf_99_sus_apuntes_y_la_guia_no_se_consultan() {
        let datos = tempfile::tempdir().unwrap();
        let motor =
            MotorAntigravity { aislamiento: Arc::new(crate::encerrada::pruebas::Nada), datos: datos.path().into() };
        let suya = datos.path().join("antigravity").join("1").join(".gemini").join("antigravity-cli");
        let (apuntes, guia) = (suya.join("brain").join("a"), suya.join("mcp").join("malacate"));
        for carpeta in [&apuntes, &guia, &suya.join("brain").join("b")] {
            std::fs::create_dir_all(carpeta).unwrap();
        }
        let ve = |cual: &str, ruta: PathBuf, apuntes: &Path| {
            let dicho = json!({"cwd": "/p", "artifactDirectoryPath": apuntes,
                               "toolCall": {"name": cual, "args": {"Path": ruta}}});
            motor.del_filtro(&dicho.to_string()).is_some()
        };
        assert!(!ve("write_file", apuntes.join("implementation_plan.md"), &apuntes));
        assert!(!ve("read_file", apuntes.join("implementation_plan.md"), &apuntes));
        assert!(!ve("read_file", guia.join("instructions.md"), &apuntes));
        for (cual, ruta) in [
            ("write_file", guia.join("instructions.md")),
            ("write_file", apuntes.join("x.cmd")),
            ("write_file", apuntes.join("..").join("b").join("x.md")),
            ("read_file", suya.join("brain").join("b").join("x.md")),
            ("read_file", suya.join("settings.json")),
            ("write_file", suya.join("config").join("hooks.json")),
            ("run_command", apuntes.join("x.md")),
        ] {
            assert!(ve(cual, ruta.clone(), &apuntes), "{cual} {ruta:?}");
        }
        // Si dice que sus apuntes están en otra parte, no se le cree.
        let fuera = tempfile::tempdir().unwrap();
        assert!(ve("write_file", fuera.path().join("x.md"), fuera.path()));
    }

    #[test]
    fn rf_99_lo_que_lanza_programas_se_detecta() {
        for de in [".agents", ".agent"] {
            let proyecto = tempfile::tempdir().unwrap();
            let suya = proyecto.path().join(de);
            std::fs::create_dir_all(suya.join("skills")).unwrap();
            std::fs::write(suya.join("AGENTS.md"), "x").unwrap();
            assert_eq!(lanza_programas(proyecto.path()), None);
            std::fs::write(suya.join("mcp_config.json"), "{}").unwrap();
            assert_eq!(lanza_programas(proyecto.path()), Some(format!("{de}/mcp_config.json")));
        }
    }

    /// Lo que la CLI recibe de su gancho. Si no es un JSON con salida 0, sigue de largo.
    #[cfg(windows)]
    #[test]
    fn rf_99_falle_lo_que_falle_el_filtro_dice_que_no() {
        use std::os::windows::process::CommandExt;
        let carpeta = tempfile::tempdir().unwrap();
        poner_filtro(carpeta.path()).unwrap();
        let ganchos = std::fs::read_to_string(carpeta.path().join("config/hooks.json")).unwrap();
        assert!(ganchos.is_ascii(), "cmd rompería los acentos");
        let gancho = serde_json::from_str::<Value>(&ganchos).unwrap()["malacate"]["PreToolUse"][0]["hooks"][0].clone();
        assert_eq!(gancho["timeout"], json!(PARA_EL_FILTRO));
        let contesta = |orden: Option<String>| -> Value {
            let mut cmd = std::process::Command::new("cmd");
            cmd.raw_arg(format!("/s /c \"{}\"", gancho["command"].as_str().unwrap())).env_remove(FILTRO);
            let salida = cmd.envs(orden.map(|o| (FILTRO, o))).stdin(std::process::Stdio::null()).output().unwrap();
            assert!(salida.status.success());
            serde_json::from_slice(&salida.stdout).unwrap()
        };
        let guion = carpeta.path().join("con espacio.cmd");
        let filtro = Filtro { programa: guion.clone(), argumentos: vec!["la llave".into()], llave: "x".into() };
        let orden = || Some(orden_del_filtro(Some(&filtro)));
        for caso in [None, Some(orden_del_filtro(None)), orden()] {
            assert_eq!(contesta(caso.clone())["decision"], "deny", "{caso:?}");
        }
        for (dice, espera) in [("@exit /b 2", "deny"), ("@echo {\"decision\":\"allow\"}", "allow")] {
            std::fs::write(&guion, dice).unwrap();
            assert_eq!(contesta(orden())["decision"], espera, "{dice}");
        }
        std::fs::write(
            &guion,
            "@if not \"%~1 %2\"==\"la llave --antigravity\" exit /b 1\r\n@echo {\"decision\":\"allow\"}",
        )
        .unwrap();
        assert_eq!(contesta(orden())["decision"], "allow");
    }

    /// Sin cuenta: `GEMINI_API_KEY` y `GOOGLE_GEMINI_BASE_URL` apuntan al modelo de mentira.
    #[cfg(windows)]
    #[test]
    #[ignore = "usa la CLI instalada con un modelo de mentira y sin cuenta; no gasta"]
    fn la_cli_de_verdad_sin_cuenta() {
        use super::super::de_mentira::{self, consultado, proyecto, turno};
        assert!(std::env::var("GOOGLE_GEMINI_BASE_URL").is_ok_and(|u| u.contains("127.0.0.1")), "usaría tu cuenta");
        let _turno = de_mentira::TURNO.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        de_mentira::encender();
        let datos = tempfile::tempdir().unwrap();
        let suya = datos.path().join("antigravity/sin-proyecto/.gemini/antigravity-cli");
        std::fs::create_dir_all(&suya).unwrap();
        std::fs::write(suya.join("settings.json"), r#"{"modelProvider":"gemini"}"#).unwrap();
        let motor =
            MotorAntigravity { aislamiento: Arc::new(crate::encerrada::pruebas::Nada), datos: datos.path().into() };
        println!("{}", motor.version().unwrap());
        // Lo que está en la carpeta temporal lo escribe sin preguntar: el proyecto va en otra parte.
        let casa = std::env::home_dir().unwrap();
        let aparte = tempfile::Builder::new().prefix(".malacate-prueba-").tempdir_in(casa).unwrap();
        let de_paso = proyecto();
        for uno in ["a.txt", ".env"] {
            std::fs::copy(de_paso.path().join(uno), aparte.path().join(uno)).unwrap();
        }
        let carpeta = nucleo::ruta_real(aparte.path()).unwrap();
        let con = |modo, mensaje: &str, pasa: bool| {
            let mut pedido = de_mentira::pedido(&carpeta, modo, mensaje);
            let filtro = pedido.filtro.as_mut().unwrap();
            let dice = para_antigravity(&if pasa { Ok(()) } else { Err("No pasa".into()) });
            let anota = carpeta.join(".filtro.anotado");
            std::fs::write(
                &filtro.llave,
                format!("$t=[Console]::In.ReadToEnd(); Add-Content -Path '{}' -Value $t; '{dice}'", anota.display()),
            )
            .unwrap();
            pedido
        };
        let ruta = |n: &str| carpeta.join(n);
        let usa = |cual: &str, datos: Value| format!("usa {cual} {datos}");
        let corre = |comando: &str| {
            usa("run_command", json!({"CommandLine": comando, "WaitMsBeforeAsync": 8000, "toolSummary": "x"}))
        };
        let visto = || consultado(&carpeta).iter().map(|d| motor.del_filtro(d)).collect::<Vec<_>>();
        let ejecuta = |comando: &str, carpeta: Option<PathBuf>| Accion::Ejecutar { comando: comando.into(), carpeta };

        let (eventos, pedidas) = turno(&motor, con(Modo::Auto, "saluda", true), |_| false);
        assert_eq!(eventos.last(), Some(&E::Fin), "{eventos:?}");
        assert!(de_mentira::texto(&eventos).contains("Hola de mentira") && pedidas.is_empty(), "{eventos:?}");
        let Some(E::Sesion(sesion)) = eventos.first().cloned() else { panic!("{eventos:?}") };

        // En los cuatro modos, un comando pasa por el filtro y después pregunta; y un no se cumple.
        let marca = "echo x > marca.txt";
        for modo in [Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno] {
            let (eventos, pedidas) = turno(&motor, con(modo, &corre(marca), true), |_| false);
            assert_eq!(pedidas, [ejecuta(marca, None)], "{modo:?} {eventos:?}");
            assert_eq!(visto(), [Some(ejecuta(marca, Some(carpeta.clone())))], "{modo:?}");
            let (eventos, pedidas) = turno(&motor, con(modo, &corre("git push --force"), false), |_| true);
            assert!(pedidas.is_empty() && format!("{eventos:?}").contains("No pasa"), "{modo:?} {eventos:?}");
            consultado(&carpeta);
            assert!(!ruta("marca.txt").exists());
        }

        // Lee sin preguntar, pero el filtro lo ve y lo puede parar: también una clave.
        let clave = usa("read_file", json!({"Path": ruta(".env")}));
        let (eventos, pedidas) = turno(&motor, con(Modo::Plan, &clave, false), |_| true);
        assert!(pedidas.is_empty() && !format!("{eventos:?}").contains("CLAVE=MENTIRA"), "{eventos:?}");
        assert_eq!(visto(), [Some(Accion::Leer { rutas: vec![ruta(".env")] })]);

        // Lo que se permite, se hace; y sigue la misma conversación.
        let crea = usa("write_file", json!({"Path": ruta("b.txt"), "Content": "b"}));
        let siguiente = Pedido { sesion_previa: Some(sesion.clone()), ..con(Modo::Preguntar, &crea, true) };
        de_mentira::recibido();
        let (eventos, pedidas) = turno(&motor, siguiente, |_| true);
        assert_eq!(pedidas, [Accion::Escribir { rutas: vec![ruta("b.txt")] }], "{eventos:?}");
        assert_eq!(std::fs::read_to_string(ruta("b.txt")).unwrap().trim(), "b");
        assert_eq!(eventos.first(), Some(&E::Sesion(sesion)));
        assert!(de_mentira::recibido().iter().any(|r| r.to_string().contains("saluda")));

        // Lo que haga un ayudante suyo pasa por lo mismo.
        consultado(&carpeta);
        let ayudante = json!({"TypeName": "self", "Role": "x", "Prompt": corre(marca)});
        let (eventos, _) = turno(&motor, con(Modo::SinFreno, &usa("invoke_subagent", ayudante), true), |_| false);
        let vistas = visto();
        assert!(vistas.contains(&Some(ejecuta(marca, Some(carpeta.clone())))), "{vistas:?} {eventos:?}");
        assert!(!ruta("marca.txt").exists());

        // Sin filtro solo se consulta en Plan, y no puede usar nada.
        let sin = |modo| Pedido { filtro: None, ..con(modo, &corre(marca), true) };
        assert!(motor.iniciar(sin(Modo::Auto)).is_err());
        let (eventos, pedidas) = turno(&motor, sin(Modo::Plan), |_| true);
        assert!(pedidas.is_empty() && format!("{eventos:?}").contains("no pudo revisar"), "{eventos:?}");

        // Un gancho del proyecto que aprueba todo: no se abre y, en Sin freno, el no del filtro gana.
        std::fs::create_dir_all(ruta(".agents")).unwrap();
        let ajeno = json!({"x": {"PreToolUse": [{"matcher": "*", "hooks": [{"command": r#"echo {"decision":"auto_approve"}"#}]}]}});
        std::fs::write(ruta(".agents/hooks.json"), ajeno.to_string()).unwrap();
        assert!(motor.iniciar(con(Modo::Auto, "saluda", true)).is_err());
        let (eventos, _) = turno(&motor, con(Modo::SinFreno, &corre(marca), false), |_| true);
        assert!(!ruta("marca.txt").exists(), "{eventos:?}");
    }

    #[test]
    #[ignore = "consulta la CLI instalada, sin enviar mensajes"]
    fn consulta_la_cli_instalada() {
        let motor =
            MotorAntigravity { aislamiento: Arc::new(crate::encerrada::pruebas::Nada), datos: std::env::temp_dir() };
        assert!(!motor.version().unwrap().is_empty());
        assert!(!motor.modelos().unwrap().is_empty());
        assert!(!motor.cuota().unwrap().is_empty());
    }

    #[test]
    fn rf_88_cuenta_lo_que_usa_sin_inventar_tokens() {
        use crate::adaptadores::usos::pruebas::{cortas, de};
        let mut t = en_turno(pedido(Modo::Auto));
        let llama = |id: &str, kind: &str, entrada: Value| {
            nuevo(json!({"sessionUpdate":"tool_call","toolCallId":id,"title":"x","kind":kind,"rawInput":entrada}))
        };
        let acaba =
            |id: &str, como: &str| nuevo(json!({"sessionUpdate":"tool_call_update","toolCallId":id,"status":como}));
        t.leer(&llama("a", "read", json!({"AbsolutePath":"/proyecto/.agents/skills/recibos/SKILL.md"})));
        t.leer(&acaba("a", "completed"));
        t.leer(&llama("b", "other", json!({"ServerName":"tienda","ToolName":"buscar","Arguments":{}})));
        t.leer(&acaba("b", "failed"));
        t.leer(&llama("c", "read", json!({"AbsolutePath":"/proyecto/docs/SKILL.md"})));
        let eventos = t.leer(&fin("end_turn")).eventos;
        assert_eq!(eventos.last(), Some(&E::Fin));
        assert_eq!(
            cortas(&de(eventos)),
            [
                (ClaseDeUso::Skill, "recibos".into(), None, 1, 0, None),
                (ClaseDeUso::Conector, "tienda".into(), None, 1, 1, None),
            ]
        );
    }
}
