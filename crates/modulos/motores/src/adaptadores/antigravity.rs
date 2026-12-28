//! Antigravity: `agy acp`.

use super::acp::{Dialecto, Traductor, rutas_de, textos};
use super::segundos_unix;
use crate::encerrada::{self, por_abrir};
use crate::proceso::{Arranque, ejecutar};
use crate::sesion::Traductor as _;
use contratos::aislamiento::Aislamiento;
use contratos::motores::*;
use contratos::permisos::{Accion, Modo};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const PROGRAMA: &str = "agy";
const LIMITE: Duration = Duration::from_secs(30);
/// De menor a mayor, como los escribe `agy models` al final del id.
const ESFUERZOS: [&str; 6] = ["none", "low", "medium", "high", "xhigh", "max"];

pub struct MotorAntigravity {
    pub aislamiento: Arc<dyn Aislamiento>,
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
        // Edita sin consultar: sin encierro no se ofrece, y Preguntar sería mentira. Sin freno también lo sería:
        // sigue encerrada (ADR 0012).
        if self.aislamiento.puede(Ia::Antigravity).is_ok() { vec![Modo::Plan, Modo::Auto] } else { Vec::new() }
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
    fn iniciar(&self, pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        if !self.modos().contains(&pedido.modo) {
            return Err(ErrorMotor::NoDisponible(format!("Antigravity en modo {:?}", pedido.modo)));
        }
        let mut que = por_abrir(Ia::Antigravity, PROGRAMA, &pedido);
        let traductor = Traductor::nuevo(&DIALECTO, pedido);
        que.argumentos = traductor.argumentos();
        encerrada::abrir(&*self.aislamiento, que, &[], traductor, |_, traductor| traductor)
    }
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
    argumentos: |pedido| {
        let mut argumentos = vec!["acp".to_string()];
        if pedido.modo == Modo::SinFreno {
            argumentos.push("--dangerously-skip-permissions".into());
        }
        argumentos
    },
    // En Sin freno quien quita las preguntas es la bandera de arranque.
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
    use serde_json::json;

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
    fn arranca_en_los_cuatro_modos() {
        for (modo, argumentos, pide) in [
            (Modo::Plan, vec!["acp"], Some("plan")),
            (Modo::Preguntar, vec!["acp"], None),
            (Modo::Auto, vec!["acp"], None),
            (Modo::SinFreno, vec!["acp", "--dangerously-skip-permissions"], None),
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
    #[ignore = "consulta la CLI instalada, sin enviar mensajes"]
    fn consulta_la_cli_instalada() {
        let motor = MotorAntigravity { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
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
