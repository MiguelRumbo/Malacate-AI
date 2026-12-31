//! IAs simuladas, para usar la ventana sin gastar cuota: MALACATE_SIMULADO=1.

use crate::taller::Motores;
use consumo::Registros;
use contratos::capacidades::{Complemento, DeCuenta};
use contratos::motores::*;
use contratos::permisos::{Accion, Modo, Opcion, Pregunta};
use contratos::proyectos::Proyecto;
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::sleep;
use std::time::Duration;

struct Simulada(Ia);

struct Turno {
    pasos: VecDeque<EventoMotor>,
    espera: Option<String>,
    /// Lo que todavía se está pidiendo a la app.
    vienen: Option<Receiver<Vec<EventoMotor>>>,
}

pub fn motores() -> Motores {
    Ia::TODAS.map(|ia| Arc::new(Simulada(ia)) as Arc<dyn Motor>).into()
}

/// Las de los proyectos al abrir: de ahí salen las conversaciones «de fuera».
static CARPETAS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Inventadas: las de verdad no se leen en modo simulado.
fn de_antes(ia: Ia) -> Vec<(Previa, Vec<Intercambio>)> {
    let carpetas = CARPETAS.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let dia = 86_400_000;
    let una = |n: i64, titulo: &str, carpetas: Vec<PathBuf>, pide: &str, dijo: &str| {
        let movida = nucleo::ahora() - n * dia;
        let respuesta = vec![Dicha::Accion("Bash: npm test".into()), Dicha::Texto(dijo.into())];
        let dichas = vec![Intercambio { cuando: movida, persona: pide.into(), modelo: None, partes: respuesta }];
        (Previa { id: format!("{ia:?}-{n}").to_lowercase(), titulo: titulo.into(), carpetas, movida }, dichas)
    };
    let mut todas = Vec::new();
    for (n, carpeta) in (1..).zip(&carpetas) {
        match ia {
            Ia::Claude => {
                let pide = "¿Por qué el total no incluye el envío?";
                todas.push(una(
                    n,
                    "El total sin el envío",
                    vec![carpeta.clone()],
                    pide,
                    "Se sumaba antes de elegir la dirección. Ya lo corregí.",
                ));
            }
            Ia::Codex => {
                let pide = "Haz que el recibo salga en PDF";
                todas.push(una(
                    n + 4,
                    "Recibo en PDF",
                    vec![carpeta.join("src")],
                    pide,
                    "Listo. El recibo se baja desde el pedido.",
                ));
            }
            _ => {}
        }
    }
    match ia {
        Ia::Claude if carpetas.len() > 1 => {
            todas.push(una(
                20,
                "Los mismos colores en los dos",
                carpetas[..2].to_vec(),
                "Usa los mismos colores en los dos",
                "Los puse en los dos.",
            ));
        }
        Ia::OpenCode => {
            let suelta = std::env::temp_dir().join("borrador");
            todas.push(una(
                9,
                "Ideas para el catálogo",
                vec![suelta],
                "Dame ideas para el catálogo",
                "Tres secciones: café, equipo y regalos.",
            ));
        }
        _ => {}
    }
    todas
}

/// Aparte de los de verdad, que en modo simulado no se tocan.
pub fn registros(datos: &Path) -> Registros {
    Registros { claude: Some(datos.join("registros/claude")), codex: Some(datos.join("registros/codex")) }
}

/// Unas sesiones de hace días, para probar «Lo de antes de Malacate».
pub fn inventar_registros(datos: &Path, proyectos: &[Proyecto]) {
    *CARPETAS.lock().unwrap_or_else(PoisonError::into_inner) = proyectos.iter().map(|p| p.carpeta.clone()).collect();
    let hoy = nucleo::ahora() / 86_400_000;
    for proyecto in proyectos {
        let cwd = proyecto.carpeta.display().to_string();
        let nombre: String = cwd.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        let lineas: Vec<String> = (1..=12)
            .flat_map(|n| {
                let fecha = format!("{}T1{}:20:00.000Z", dia(hoy - 3 * n), n % 9);
                let comun = json!({"sessionId": format!("s{}", n / 3), "cwd": cwd, "timestamp": fecha});
                let mut pide = comun.clone();
                pide["type"] = json!("user");
                let mut responde = comun;
                responde["type"] = json!("assistant");
                responde["message"] = json!({"id": format!("m{n}"), "model": "claude-sonnet-5-6", "usage": {
                    "input_tokens": 900 * n, "cache_read_input_tokens": 30_000 * n,
                    "cache_creation_input_tokens": 2_000 * n, "output_tokens": 700 * n}});
                [pide.to_string(), responde.to_string()]
            })
            .collect();
        let carpeta = datos.join("registros/claude").join(nombre);
        let _ = std::fs::create_dir_all(&carpeta)
            .and_then(|()| std::fs::write(carpeta.join("inventada.jsonl"), lineas.join("\n")));
    }
}

/// Días desde 1970 a «2026-12-24».
fn dia(dias: i64) -> String {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{m:02}-{d:02}", yoe + era * 400 + i64::from(m <= 2))
}

fn texto(que: &str) -> EventoMotor {
    EventoMotor::Texto(que.into())
}

/// «corrige» en el objetivo: pide cambios hasta que alguien haya cambiado dos veces el archivo de prueba. «inconforme»: siempre.
/// Cuenta los cambios de mentira, con las rutas y las fotos que Malacate le nombró.
fn recorrido(ia: Ia, pedido: &Pedido) -> Option<Vec<EventoMotor>> {
    if !pedido.mensaje.contains("Cuéntame el recorrido") {
        return None;
    }
    let rutas: Vec<&str> =
        pedido.mensaje.lines().filter_map(|l| l.strip_prefix("- ")?.split(" (+").next()).take(4).collect();
    let foto = pedido.mensaje.split_once("Capturas que se tomaron: «").and_then(|(_, r)| r.split('»').next());
    let archivos = |r: &[&str]| r.iter().map(|r| json!({"ruta": r, "desde": 1, "hasta": 3})).collect::<Vec<_>>();
    let mitad = rutas.len().div_ceil(2);
    let dicho = json!({
        "resumen": "La tienda ya dice el total antes de pagar, y los precios se guardan en un solo lugar.",
        "pasos": [
            {"titulo": "El botón de pago dice cuánto vas a pagar", "captura": foto, "archivos": archivos(&rutas[..mitad]),
                "porque": "Antes solo decía «Pagar» y había que buscar el total arriba."},
            {"titulo": "Los precios viven en un solo archivo", "captura": null, "archivos": archivos(&rutas[mitad..]),
                "porque": "Estaban repetidos y podían no coincidir. No se nota al usarla."},
        ],
        "probar": ["Abre la tienda y agrega dos cosas.", "Mira que el botón diga la suma."],
        "cuidado": ["No se probó con más de cien artículos."],
    });
    let respuesta = match ia {
        Ia::Claude | Ia::Codex => EventoMotor::ConFormato(dicho.to_string()),
        _ => texto(&dicho.to_string()),
    };
    Some(vec![texto("Leo lo que cambió.\n\n"), respuesta])
}

fn veredicto(ia: Ia, pedido: &Pedido) -> Option<Vec<EventoMotor>> {
    let mensaje = pedido.mensaje.rsplit("Mensaje actual:").next().unwrap_or_default();
    if !mensaje.contains("VEREDICTO:") {
        return None;
    }
    let archivo = pedido.carpeta.join("malacate-demo.md");
    let veces = std::fs::read_to_string(archivo).map_or(0, |t| t.lines().count().saturating_sub(1));
    let dicho = if mensaje.contains("inconforme") || mensaje.contains("corrige") && veces < 2 {
        "- El botón de pago no dice el total.\n\nVEREDICTO: CORREGIR\n"
    } else {
        "No encontré nada que rompa algo.\n\nVEREDICTO: BIEN\n"
    };
    let mut pasos = vec![texto("Leo los cambios de esta copia.\n\n")];
    // Las que hablan ACP contestan con texto, como las de verdad.
    if pedido.formato.is_some() && matches!(ia, Ia::Claude | Ia::Codex) {
        let corrige = dicho.contains("CORREGIR");
        let dictamen = serde_json::json!({
            "veredicto": if corrige { "CORREGIR" } else { "BIEN" },
            "hallazgos": if corrige { vec!["El botón de pago no dice el total."] } else { vec![] },
        });
        pasos.push(EventoMotor::ConFormato(dictamen.to_string()));
    } else {
        pasos.push(texto(dicho));
    }
    Some(pasos)
}

/// Separa los renglones de los archivos como lo haría una IA, pero solo por unas palabras. `None`: no se le pide eso.
fn interpretar(ia: Ia, mensaje: &str) -> Option<Vec<EventoMotor>> {
    let (encargo, datos) = mensaje.split_once("\n<archivos>\n")?;
    if !encargo.starts_with("Clasifica") {
        return None;
    }
    let archivos: Value = serde_json::from_str(datos.split("\n</archivos>").next()?).ok()?;
    let renglones = archivos.as_array()?.iter().flat_map(|a| {
        let texto = a["contenido"].as_str().unwrap_or_default();
        let sueltos = texto.lines().map(str::trim).filter_map(|l| l.strip_prefix("- "));
        sueltos.map(|l| (a["archivo"].clone(), l.to_string())).collect::<Vec<_>>()
    });
    let hallazgos: Vec<Value> = renglones
        .map(|(archivo, linea)| {
            let baja = linea.to_lowercase();
            let hay = |claves: &[&str]| claves.iter().any(|c| baja.contains(c));
            let patron = linea.split('`').nth(1).unwrap_or_default();
            let clase = if hay(&["nunca", "never", "prohibido", "no toques"]) {
                "bloqueo"
            } else if hay(&["sin preguntar", "without asking"]) && !patron.is_empty() {
                "permiso"
            } else {
                "instruccion"
            };
            json!({"archivo": archivo, "clase": clase, "cita": linea, "texto": linea.replace('`', ""), "patron": patron})
        })
        .collect();
    let respuesta = json!({ "hallazgos": hallazgos }).to_string();
    let consumo = Consumo {
        modelo: Some("grande".into()),
        entrada_nueva: Some(mensaje.len() as u64 / 4),
        cache_leida: Some(14_000),
        salida: Some(respuesta.len() as u64 / 4),
        ..Consumo::default()
    };
    // Las que hablan ACP contestan con texto, como las de verdad.
    let dicho = match ia {
        Ia::Claude | Ia::Codex => EventoMotor::ConFormato(respuesta),
        _ => texto(&format!("```json\n{respuesta}\n```")),
    };
    // Unos segundos, para que se vea trabajar.
    let piensa = (0..12).map(|_| texto(" "));
    Some(piensa.chain([dicho, EventoMotor::Consumo(consumo)]).collect())
}

/// Lo que la de verdad diría que cargó, y con «abre CLAUDE.md», lo que abre.
fn leer_archivos(ia: Ia, pedido: &Pedido) -> Vec<EventoMotor> {
    let hay = |ruta: &&str| pedido.carpeta.join(ruta).is_file();
    let mut pasos = Vec::new();
    if ia == Ia::Claude {
        let suyos: Vec<_> = ["CLAUDE.md", "CLAUDE.local.md"].into_iter().filter(hay).collect();
        let suyos = if suyos.is_empty() { ["AGENTS.md"].into_iter().filter(hay).collect() } else { suyos };
        let mut rutas: Vec<_> = suyos.into_iter().map(|r| pedido.carpeta.join(r)).collect();
        let textos: String = rutas.iter().filter_map(|r| std::fs::read_to_string(r).ok()).collect();
        rutas.extend(
            textos.split_whitespace().filter_map(|p| p.strip_prefix('@')).filter(hay).map(|r| pedido.carpeta.join(r)),
        );
        pasos.extend((!rutas.is_empty()).then_some(EventoMotor::Leyo { rutas, sola: true }));
    }
    let mensaje = pedido.mensaje.rsplit("Mensaje actual:").next().unwrap_or_default();
    let pedida = mensaje.split_whitespace().skip_while(|p| !p.eq_ignore_ascii_case("abre")).nth(1).unwrap_or_default();
    if pedida.ends_with(".md") && hay(&pedida) {
        pasos.push(EventoMotor::AccionInicia { id: "l1".into(), que: format!("Read: {pedida}") });
        pasos.push(EventoMotor::AccionTermina { id: "l1".into(), bien: true, salida: "Leído".into() });
        pasos.push(EventoMotor::Leyo { rutas: vec![pedida.into()], sola: false });
    }
    pasos
}

fn guion(ia: Ia, mensaje: &str) -> Vec<EventoMotor> {
    // Lo de antes es el paquete: habla de lo que pasó, no de lo que se pide.
    let mensaje = mensaje.rsplit("Mensaje actual:").next().unwrap_or_default();
    // Al relevar no repite el límite: la que entra lo termina.
    let mensaje = mensaje.split("Lo que pidió ").next().unwrap_or_default().to_lowercase();
    let limite = |segundos| EventoMotor::Limite {
        reinicio: Some(nucleo::ahora() / 1000 + segundos),
        detalle: "límite simulado".into(),
    };
    let accion = |id: &str, que: &str, bien, salida: &str| {
        [
            EventoMotor::AccionInicia { id: id.into(), que: que.into() },
            EventoMotor::AccionTermina { id: id.into(), bien, salida: salida.into() },
        ]
    };
    if mensaje.contains("publica") {
        let accion = Accion::Ejecutar { comando: "git push origin main".into(), carpeta: None };
        vec![
            texto("Los cambios están listos. Falta publicarlos.\n\n"),
            EventoMotor::Permiso(SolicitudPermiso { id: "p1".into(), accion }),
        ]
    } else if mensaje.contains("comando") {
        // Uno que el freno no conoce: se puede permitir siempre.
        let accion = Accion::Ejecutar { comando: "python3 precios.py".into(), carpeta: None };
        vec![texto("Reviso los precios.\n\n"), EventoMotor::Permiso(SolicitudPermiso { id: "p1".into(), accion })]
    } else if mensaje.contains("pregunta") {
        let opcion = |nombre: &str, detalle: &str| Opcion { nombre: nombre.into(), detalle: detalle.into() };
        let preguntas = vec![
            Pregunta {
                titulo: "Pago".into(),
                texto: "¿Qué formas de pago pongo?".into(),
                opciones: vec![
                    opcion("Tarjeta", "La más usada; cobra comisión"),
                    opcion("Transferencia", "Sin comisión, y tarda un día"),
                    opcion("Efectivo", "Solo al recoger"),
                ],
                varias: true,
            },
            Pregunta {
                titulo: "Botón".into(),
                texto: "¿Qué dice el botón?".into(),
                opciones: vec![opcion("Pagar", ""), opcion("Comprar ahora", "")],
                varias: false,
            },
        ];
        // «pregunta algo corto»: una sola, que se contesta con un botón.
        let preguntas = if mensaje.contains("corto") { preguntas[1..].to_vec() } else { preguntas };
        let accion = Accion::Preguntar { preguntas };
        vec![texto("Me falta saber algo.\n\n"), EventoMotor::Permiso(SolicitudPermiso { id: "p1".into(), accion })]
    } else if mensaje.contains("largo") {
        (1..=40)
            .map(|n| texto(&format!("{n}. Una línea más de una respuesta larga, para probar **Detener**.\n")))
            .collect()
    } else if mensaje.contains("cuota") {
        vec![texto("Empiezo a revisar.\n"), limite(3600)]
    } else if mensaje.contains("espera") {
        vec![texto("Empiezo a revisar.\n"), limite(12)]
    } else if mensaje.contains("falla") {
        vec![texto("Empiezo a revisar.\n"), EventoMotor::Error("La IA simulada se cerró".into())]
    } else if mensaje.contains("cambia") {
        let mut pasos = vec![texto("Hago el cambio en la copia de este hilo.\n\n")];
        pasos.extend(accion("a1", "Edit: malacate-demo.md", true, "Guardado"));
        pasos.extend(accion("a2", "Bash: cargo test", true, "12 pruebas pasan"));
        pasos.push(texto("Listo. Míralo en **Cambios**.\n"));
        // Una IA se nombra a sí misma a cada rato: al comparar a ciegas no debe leerse.
        pasos.push(texto(&format!("Lo hizo {ia} simulada.\n")));
        pasos
    } else {
        let mut pasos = vec![texto("Reviso el proyecto y te digo qué encontré.\n\n")];
        pasos.extend(accion("a1", "cargo test", true, "12 pruebas pasan"));
        pasos.extend([
            texto("## Resultado\n\nTodo pasa. Hay **dos** cosas por mejorar:\n\n"),
            texto("- El botón de pago no dice el total.\n- Falta probar `carrito/pagar.ts`.\n"),
            EventoMotor::Contexto { usados: 42_000, ventana: Some(200_000) },
            EventoMotor::Consumo(Consumo {
                modelo: Some("grande".into()),
                entrada_nueva: Some(1_200),
                cache_leida: Some(40_000),
                salida: Some(800),
                ..Consumo::default()
            }),
        ]);
        pasos
    }
}

/// Solo toca la copia de un hilo: en la carpeta de la persona nunca escribe.
fn cambiar(ia: Ia, pedido: &Pedido) {
    let mensaje = pedido.mensaje.rsplit("Mensaje actual:").next().unwrap_or_default().to_lowercase();
    let en_copia = pedido.carpeta.ancestors().nth(2).is_some_and(|c| c.ends_with("Malacate"));
    if !en_copia || pedido.modo == Modo::Plan || !mensaje.contains("cambia") {
        return;
    }
    let archivo = pedido.carpeta.join("malacate-demo.md");
    if archivo.is_symlink() {
        return;
    }
    let antes = std::fs::read_to_string(&archivo).unwrap_or_else(|_| "# Cambios de prueba\n".into());
    let vez = antes.lines().count();
    let _ = std::fs::write(&archivo, format!("{antes}{vez}. Lo escribió {:?} simulada.\n", ia));
}

/// Pide como lo haría una CLI: todo por el mismo puente, con la llave del turno.
fn pedir(servidor: &ServidorAyudantes, pedidos: Vec<(&str, Value)>) -> Vec<EventoMotor> {
    let entrada: String = pedidos
        .iter()
        .map(|(herramienta, argumentos)| {
            let parametros = json!({"name": herramienta, "arguments": argumentos});
            format!("{}\n", json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": parametros}))
        })
        .collect();
    let mut salida = Vec::new();
    if let Some(llave) = &servidor.llave {
        let _ = delegacion::puente(llave, entrada.as_bytes(), &mut salida);
    }
    let mut respuestas = salida.split(|b| *b == b'\n').map(|l| serde_json::from_slice::<Value>(l).unwrap_or_default());
    let eventos = pedidos.into_iter().flat_map(|(herramienta, argumentos)| {
        let resultado = respuestas.next().unwrap_or_default()["result"].take();
        let id = format!("{herramienta} {argumentos}");
        [
            EventoMotor::AccionInicia { id: id.clone(), que: format!("malacate/{herramienta}") },
            EventoMotor::AccionTermina {
                id,
                bien: resultado["isError"] != true && !resultado.is_null(),
                salida: resultado["content"][0]["text"].as_str().unwrap_or("Sin respuesta").into(),
            },
        ]
    });
    eventos.collect()
}

/// Un mensaje a las herramientas de Malacate.
fn hablar(servidor: Option<&ServidorAyudantes>, mensaje: &Value) -> Option<Value> {
    // La llave se lee una vez: con el primer mensaje, su archivo desaparece.
    static LEIDA: std::sync::Mutex<Option<(std::path::PathBuf, String)>> = std::sync::Mutex::new(None);
    let archivo = servidor?.llave.as_ref()?;
    let mut leida = LEIDA.lock().ok()?;
    if leida.as_ref().is_none_or(|(de, _)| de != archivo) {
        *leida = Some((archivo.clone(), std::fs::read_to_string(archivo).ok()?));
    }
    let secreto = leida.as_ref()?.1.clone();
    drop(leida);
    let (puerto, llave) = secreto.split_once('\n')?;
    let mut conexion = std::net::TcpStream::connect(("127.0.0.1", puerto.parse().ok()?)).ok()?;
    conexion.write_all(format!("{llave}{mensaje}\n").as_bytes()).ok()?;
    let mut respuesta = String::new();
    conexion.read_to_string(&mut respuesta).ok()?;
    serde_json::from_str(&respuesta).ok()
}

/// Usa una herramienta y lo cuenta como lo haría una IA.
fn usar(servidor: Option<&ServidorAyudantes>, nombre: &str, datos: &Value) -> (bool, Vec<EventoMotor>) {
    let parametros = json!({"name": nombre, "arguments": datos});
    let llamada = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": parametros});
    let resultado = hablar(servidor, &llamada).unwrap_or_default()["result"].take();
    let salida = resultado["content"][0]["text"].as_str().unwrap_or("Sin respuesta").to_string();
    let bien = resultado["isError"] == false;
    let id = format!("{nombre} {datos}");
    let pasos = vec![
        EventoMotor::AccionInicia { id: id.clone(), que: format!("malacate/{nombre}") },
        EventoMotor::AccionTermina { id, bien, salida },
    ];
    (bien, pasos)
}

/// «conector»: usa la primera herramienta de un conector que le hayan dado.
fn con_conector(servidor: Option<&ServidorAyudantes>, avisar: &dyn Fn(Vec<EventoMotor>)) {
    const NINGUNO: &str = "No tengo ningún conector. Enciende uno en **Equipo**, **Integraciones**, y dámelo.\n";
    let lista = hablar(servidor, &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})).unwrap_or_default();
    let nombre = |h: &Value| h["name"].as_str().filter(|n| n.contains("__")).map(String::from);
    let Some(nombre) = lista["result"]["tools"].as_array().into_iter().flatten().find_map(nombre) else {
        return avisar(vec![texto(NINGUNO)]);
    };
    let (bien, mut pasos) = usar(servidor, &nombre, &json!({"texto": "ayer"}));
    pasos.push(texto(if bien { "Listo, eso dice el conector.\n" } else { "No lo pude usar. Sigo sin él.\n" }));
    avisar(pasos);
}

/// «navega localhost:3000 escribe 2 hola pulsa 3»: abre esa página y hace eso, en ese orden.
fn con_navegador(servidor: Option<&ServidorAyudantes>, mensaje: &str, avisar: &dyn Fn(Vec<EventoMotor>)) {
    let mut palabras =
        mensaje.split_whitespace().skip_while(|p| !p.to_lowercase().contains("navega")).skip(1).peekable();
    let Some(lugar) = palabras.next() else {
        return avisar(vec![texto("Dime a dónde: por ejemplo, «navega localhost:3000 pulsa 1».\n")]);
    };
    let direccion = if lugar.contains("://") { lugar.to_string() } else { format!("http://{lugar}") };
    let mut pedidos = vec![("navegador_abrir", json!({"direccion": direccion}))];
    while let Some(que) = palabras.next() {
        let elemento = palabras.peek().and_then(|n| n.parse::<u64>().ok());
        if que == "entra" {
            pedidos.push(("navegador_entrar", json!({})));
            continue;
        }
        if que == "captura" {
            let momento = palabras.next().unwrap_or("despues");
            let nombre = palabras.next().unwrap_or("Portada");
            pedidos.push(("navegador_capturar", json!({"nombre": nombre, "momento": momento})));
            continue;
        }
        match (que, elemento) {
            ("pulsa", Some(n)) => pedidos.push(("navegador_pulsar", json!({"elemento": n}))),
            ("escribe", Some(n)) => {
                palabras.next();
                let campo = json!({"elemento": n, "texto": palabras.next().unwrap_or_default()});
                pedidos.push(("navegador_escribir", json!({"campos": [campo]})));
            }
            _ => {}
        }
    }
    for (nombre, datos) in pedidos {
        let (bien, pasos) = usar(servidor, nombre, &datos);
        avisar(pasos);
        if !bien {
            return avisar(vec![texto("No pude seguir en la página.\n")]);
        }
    }
    avisar(vec![texto("Listo, ya hice eso en la página.\n")]);
}

/// «ventana pulsa 200 300 teclas s,x,2,Enter escribe hola borra»: pide una ventana y hace eso, en ese orden.
fn con_escritorio(servidor: Option<&ServidorAyudantes>, mensaje: &str, avisar: &dyn Fn(Vec<EventoMotor>)) {
    const NADA: &str = "No me prestaste ninguna ventana, o esto está apagado en **Ajustes**. Sigo sin ella.\n";
    let numero = |dice: &str| dice.split("Captura ").nth(1)?.split(',').next()?.parse::<u64>().ok();
    let hacer = |cual: &str, datos: Value| {
        let (bien, pasos) = usar(servidor, &format!("escritorio_{cual}"), &datos);
        let dice = pasos.iter().find_map(|p| match p {
            EventoMotor::AccionTermina { salida, .. } if bien => numero(salida),
            _ => None,
        });
        avisar(pasos);
        dice
    };
    let Some(mut captura) = hacer("pedir", json!({"para": "La app que quieras, para probar esto"})) else {
        return avisar(vec![texto(NADA)]);
    };
    let mut palabras = mensaje.split_whitespace().skip_while(|p| !p.to_lowercase().contains("ventana")).skip(1);
    while let Some(que) = palabras.next() {
        let mut dato = || palabras.next().unwrap_or_default().to_string();
        let mut punto = || dato().parse::<f64>().unwrap_or(0.0);
        let (cual, mut datos) = match que {
            "pulsa" => ("pulsar", json!({"x": punto(), "y": punto(), "que": "Pulsar donde me dijiste"})),
            "borra" => ("teclas", json!({"teclas": ["Supr"], "que": "Borrar lo elegido"})),
            "teclas" => {
                let teclas: Vec<String> = dato().split(',').map(String::from).collect();
                ("teclas", json!({"teclas": teclas, "que": "Pulsar las teclas que me dijiste"}))
            }
            "escribe" => ("escribir", json!({"texto": dato(), "que": "Escribir lo que me dijiste"})),
            _ => continue,
        };
        datos["captura"] = captura.into();
        match hacer(cual, datos) {
            Some(nueva) => captura = nueva,
            None => return avisar(vec![texto("No pude seguir en la ventana.\n")]),
        }
    }
    avisar(vec![texto("Listo, ya hice eso en la ventana.\n")]);
}

/// «usa tus skills»: como si hubiera usado una skill suelta, una de un plugin y un conector. Antigravity no dice los
/// tokens de cada respuesta.
fn con_skills(ia: Ia, pedido: &Pedido) -> Vec<EventoMotor> {
    let consumo = |entrada_nueva, cache_leida, salida| Consumo {
        modelo: Some("grande".into()),
        entrada_nueva: Some(entrada_nueva),
        cache_leida: Some(cache_leida),
        salida,
        ..Consumo::default()
    };
    let uso = |clase, nombre: &str, tokens| UsoAnotado {
        clase,
        nombre: nombre.into(),
        plugin: None,
        subagente: None,
        veces: 1,
        fallas: 0,
        herramientas: Vec::new(),
        tokens: matches!(ia, Ia::Claude | Ia::Codex).then(|| vec![tokens]),
    };
    let suya = pedido.skills.first().map_or("recibos", |s| &s.nombre);
    let mut usos = vec![
        uso(ClaseDeUso::Skill, suya, consumo(9_000, 180_000, Some(4_000))),
        UsoAnotado {
            plugin: Some("tienda".into()),
            ..uso(ClaseDeUso::Skill, "facturas", consumo(3_000, 60_000, Some(1_500)))
        },
        uso(ClaseDeUso::Plugin, "tienda", consumo(3_000, 60_000, Some(1_500))),
        UsoAnotado {
            veces: 3,
            fallas: 1,
            herramientas: vec![("buscar".into(), 2), ("apartar".into(), 1)],
            ..uso(ClaseDeUso::Conector, "Inventario", consumo(2_000, 40_000, Some(700)))
        },
    ];
    if ia == Ia::Claude {
        usos.push(uso(ClaseDeUso::Subagente, "lector", consumo(5_000, 20_000, None)));
        let heredada = uso(ClaseDeUso::Skill, suya, consumo(5_000, 20_000, None));
        usos.push(UsoAnotado { subagente: Some("lector".into()), veces: 0, ..heredada });
    }
    let mut pasos = vec![texto("Uso una skill, un plugin y un conector, de mentira.\n")];
    pasos.push(EventoMotor::Consumo(consumo(21_000, 320_000, Some(8_000))));
    pasos.extend(usos.into_iter().map(EventoMotor::Uso));
    pasos
}

/// «docker web registros», «docker web reiniciar», «docker web ls /», «consulta Tienda SELECT 1»: usa lo prestado.
fn con_extension(servidor: Option<&ServidorAyudantes>, mensaje: &str, avisar: &dyn Fn(Vec<EventoMotor>)) {
    let mut partes = mensaje.trim().splitn(3, ' ');
    let (que, nombre, resto) = (partes.next().unwrap_or_default(), partes.next(), partes.next().unwrap_or_default());
    let Some(nombre) = nombre else {
        return avisar(vec![texto("Dime con cuál: por ejemplo, «docker web registros».\n")]);
    };
    let (herramienta, datos) = if que.eq_ignore_ascii_case("docker") {
        match resto.trim() {
            "" | "registros" => ("extension_docker_registros", json!({"contenedor": nombre})),
            orden @ ("encender" | "detener" | "reiniciar") => {
                ("extension_docker_mover", json!({"contenedor": nombre, "orden": orden}))
            }
            comando => ("extension_docker_ejecutar", json!({"contenedor": nombre, "comando": comando})),
        }
    } else {
        let lee = resto.trim_start().get(..6).is_some_and(|p| p.eq_ignore_ascii_case("select"));
        let cual = if lee { "extension_bases_consultar" } else { "extension_bases_cambiar" };
        (cual, json!({"conexion": nombre, "consulta": resto}))
    };
    let (bien, mut pasos) = usar(servidor, herramienta, &datos);
    pasos.push(texto(if bien { "Listo, eso contestó.\n" } else { "No lo pude usar. Sigo sin eso.\n" }));
    avisar(pasos);
}

/// Compila de mentira: le pregunta a Malacate como lo haría la CLI y tarda un rato.
fn compilar(llave: PathBuf) -> Box<dyn Sesion> {
    let (enviar, vienen) = mpsc::channel();
    std::thread::spawn(move || {
        let que = "Bash: cargo build".to_string();
        let _ = enviar.send(vec![EventoMotor::AccionInicia { id: "compila".into(), que }]);
        let dicho = json!({"comando": "cargo build"}).to_string();
        let bien = delegacion::filtro(&llave, dicho.as_bytes()).is_ok();
        sleep(Duration::from_secs(if bien { 12 } else { 0 }));
        let salida = if bien { "Finished (de mentira)" } else { "No se corrió" }.to_string();
        let fin = EventoMotor::AccionTermina { id: "compila".into(), bien, salida };
        let _ = enviar.send(vec![fin, texto("Compilado, sin errores.\n")]);
    });
    let pasos = [EventoMotor::Sesion("simulada".into()), texto("Compilo el proyecto.\n\n")];
    Box::new(Turno { pasos: pasos.into(), espera: None, vienen: Some(vienen) })
}

fn con_ayudantes(mensaje: &str, servidor: &ServidorAyudantes) -> Option<Vec<EventoMotor>> {
    let mensaje = mensaje.rsplit("Mensaje actual:").next().unwrap_or_default().to_lowercase();
    if mensaje.contains("ayuda") {
        let revisar = json!({"tarea": "revisar", "titulo": "Revisar el pago", "solo_lectura": true,
            "objetivo": "Busca errores en el pago, en un texto largo."});
        let hacer = json!({"tarea": "implementar", "titulo": "Total en el botón", "solo_lectura": false,
            "objetivo": "Muestra el total en el botón de pago."});
        let mut pasos = vec![texto("Esto se puede repartir. Pido dos ayudantes.\n\n")];
        pasos.extend(pedir(servidor, vec![("delegar", revisar), ("delegar", hacer)]));
        pasos.push(texto("Quedaron trabajando. Te aviso cuando terminen.\n"));
        Some(pasos)
    } else if mensaje.contains("recuerda") {
        let decision = json!({"texto": "Los precios siempre incluyen IVA y se guardan en centavos."});
        let mut pasos = vec![texto("Esto lo deberían saber todas. Lo propongo para la memoria del proyecto.\n\n")];
        pasos.extend(pedir(servidor, vec![("proponer_recuerdo", decision)]));
        Some(pasos)
    } else if mensaje.contains("divide") {
        let partes = json!({"partes": [
            {"titulo": "Pago con tarjeta", "objetivo": "Agrega el pago con tarjeta.", "tarea": "implementar",
             "archivos": ["app.js"]},
            {"titulo": "Pantalla de recibo", "objetivo": "Diseña el recibo.", "tarea": "diseno", "archivos": ["recibo"]},
        ]});
        let mut pasos = vec![texto("Son dos partes que no se estorban.\n\n")];
        pasos.extend(pedir(servidor, vec![("abrir_hilos", partes)]));
        Some(pasos)
    } else {
        None
    }
}

impl Motor for Simulada {
    fn ia(&self) -> Ia {
        self.0
    }
    fn modos(&self) -> Vec<Modo> {
        if self.0 == Ia::Antigravity {
            vec![Modo::Plan, Modo::Auto]
        } else {
            vec![Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno]
        }
    }
    fn dice_que_carga(&self) -> bool {
        matches!(self.0, Ia::Claude | Ia::Codex)
    }
    fn version(&self) -> Result<String, ErrorMotor> {
        Ok("simulada".into())
    }
    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        let modelo = |id: &str, nombre: &str, esfuerzos: &[&str]| Modelo {
            id: id.into(),
            nombre: nombre.into(),
            esfuerzos: esfuerzos.iter().map(|e| e.to_string()).collect(),
            local: id.starts_with("ollama/"),
        };
        if self.0 == Ia::OpenCode {
            return Ok(vec![
                modelo("ollama/de-prueba:7b", "De prueba 7B · Ollama", &[]),
                modelo("openrouter/abierto", "Abierto · openrouter", &["low", "high"]),
            ]);
        }
        Ok(vec![modelo("grande", "Grande", &["low", "medium", "high"]), modelo("ligero", "Ligero", &[])])
    }
    fn de_cuenta(&self) -> Result<Vec<DeCuenta>, ErrorMotor> {
        let uno = |nombre: &str, listo| DeCuenta {
            id: format!("inventado-{}", nombre.to_lowercase()),
            nombre: nombre.into(),
            direccion: format!("https://{}.example/mcp", nombre.to_lowercase()),
            listo,
        };
        Ok(match self.0 {
            Ia::Claude => vec![uno("Notas", true), uno("Mapas", true), uno("Correo", false)],
            Ia::Codex => vec![uno("Notas", true)],
            _ => Vec::new(),
        })
    }
    fn complementos(&self) -> Result<Option<Vec<Complemento>>, ErrorMotor> {
        let uno = |nombre: &str| Complemento { id: format!("{nombre}@openai-curated-remote"), encendido: true };
        Ok((self.0 == Ia::Codex).then(|| vec![uno("tablero"), uno("facturas")]))
    }
    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        let vuelve = nucleo::ahora() / 1000 + 7200;
        let ventana = |grupo: Option<&str>, minutos, usado| Ventana {
            grupo: grupo.map(String::from),
            minutos: Some(minutos),
            usado,
            reinicio: Some(vuelve + i64::from(minutos) * 30),
        };
        Ok(match self.0 {
            Ia::Claude => {
                vec![ventana(None, 300, 62.0), ventana(None, 10_080, 41.0), ventana(Some("Opus"), 10_080, 88.0)]
            }
            // Sin ventana de 5 horas: no todas las cuentas la tienen.
            Ia::Codex => vec![ventana(None, 10_080, 22.0)],
            Ia::Antigravity => vec![
                ventana(Some("Gemini"), 300, 12.0),
                ventana(Some("Gemini"), 10_080, 8.0),
                ventana(Some("Claude y GPT"), 300, 0.0),
            ],
            Ia::OpenCode | Ia::Copilot => return Err(ErrorMotor::NoDisponible("no informa su cuota".into())),
        })
    }
    fn filtra(&self) -> bool {
        true
    }
    fn del_filtro(&self, dicho: &str) -> Option<Accion> {
        let comando = serde_json::from_str::<Value>(dicho).ok()?["comando"].as_str()?.to_string();
        Some(Accion::Ejecutar { comando, carpeta: None })
    }
    fn previas(&self) -> Result<Option<Vec<Previa>>, ErrorMotor> {
        let suyas = || de_antes(self.0).into_iter().map(|(previa, _)| previa).collect();
        Ok((self.0 != Ia::Antigravity).then(suyas))
    }
    fn previa(&self, id: &str) -> Result<(Previa, Vec<Intercambio>), ErrorMotor> {
        let suya = de_antes(self.0).into_iter().find(|(previa, _)| previa.id == id);
        suya.ok_or_else(|| ErrorMotor::NoDisponible("Ya no está".into()))
    }
    fn iniciar(&self, mut pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        // Lo que se le explica de Malacate no es lo que se le pide.
        if let Some((_, resto)) = pedido.mensaje.split_once("</malacate>\n\n") {
            pedido.mensaje = resto.into();
        }
        if let Some(pasos) = interpretar(self.0, &pedido.mensaje) {
            return Ok(Box::new(Turno { pasos: pasos.into(), espera: None, vienen: None }));
        }
        cambiar(self.0, &pedido);
        let mensaje = pedido.mensaje.rsplit("Mensaje actual:").next().unwrap_or_default().to_string();
        let pide = mensaje.to_lowercase();
        let primera = pide.split_whitespace().next().unwrap_or_default();
        if let Some(filtro) = pedido.filtro.clone().filter(|_| pide.contains("compila")) {
            return Ok(compilar(filtro.llave));
        }
        let extension = ["docker", "consulta"].contains(&primera);
        let (navega, ventana) = (pide.contains("navega"), pide.contains("ventana"));
        if extension || navega || ventana || pide.contains("conector") {
            // Aparte: la respuesta espera a la persona, y a ella se le pregunta desde el turno.
            let (enviar, vienen) = mpsc::channel();
            std::thread::spawn(move || {
                let avisar = |pasos| drop(enviar.send(pasos));
                match (extension, navega, ventana) {
                    (true, ..) => con_extension(pedido.ayudantes.as_ref(), &mensaje, &avisar),
                    (_, true, _) => con_navegador(pedido.ayudantes.as_ref(), &mensaje, &avisar),
                    (_, _, true) => con_escritorio(pedido.ayudantes.as_ref(), &mensaje, &avisar),
                    _ => con_conector(pedido.ayudantes.as_ref(), &avisar),
                }
            });
            let dice = match (extension, navega, ventana) {
                (true, ..) => "Uso lo que me prestaste.\n\n",
                (_, true, _) => "Abro la página.\n\n",
                (_, _, true) => "Te pido la ventana.\n\n",
                _ => "Busco en tus conectores.\n\n",
            };
            let pasos = [EventoMotor::Sesion("simulada".into()), texto(dice)];
            return Ok(Box::new(Turno { pasos: pasos.into(), espera: None, vienen: Some(vienen) }));
        }
        let mut pasos = VecDeque::from([EventoMotor::Sesion("simulada".into())]);
        if let Some(revision) = &pedido.revisor {
            let que = format!("Revisor simulado ({:?}): el botón de pago no dice el total.\n", revision.cual);
            pasos.extend([texto(&que), EventoMotor::Fin]);
            return Ok(Box::new(Turno { pasos, espera: None, vienen: None }));
        }
        pasos.extend(leer_archivos(self.0, &pedido));
        if !pedido.imagenes.is_empty() {
            let pesan = pedido.imagenes.iter().filter_map(|r| std::fs::metadata(r).ok()).map(|m| m.len()).sum::<u64>();
            let varias = pedido.imagenes.len();
            pasos.push_back(texto(&format!(
                "Imágenes que recibí: {varias} ({pesan} bytes). De mentira, no las veo.\n\n"
            )));
        }
        if mensaje.to_lowercase().contains("skill") {
            pasos.extend(con_skills(self.0, &pedido));
            return Ok(Box::new(Turno { pasos, espera: None, vienen: None }));
        }
        let repartido = pedido.ayudantes.as_ref().and_then(|a| con_ayudantes(&pedido.mensaje, a));
        let pasos_de = || {
            veredicto(self.0, &pedido)
                .or_else(|| recorrido(self.0, &pedido))
                .unwrap_or_else(|| guion(self.0, &pedido.mensaje))
        };
        pasos.extend(repartido.unwrap_or_else(pasos_de));
        Ok(Box::new(Turno { pasos, espera: None, vienen: None }))
    }
}

impl Sesion for Turno {
    fn siguiente(&mut self, espera: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
        sleep(espera.min(Duration::from_millis(250)));
        if self.espera.is_some() {
            return Ok(None);
        }
        if self.pasos.is_empty()
            && let Some(vienen) = &self.vienen
        {
            match vienen.try_recv() {
                Ok(pasos) => self.pasos.extend(pasos),
                Err(TryRecvError::Empty) => return Ok(None),
                Err(TryRecvError::Disconnected) => self.vienen = None,
            }
        }
        let paso = self.pasos.pop_front().unwrap_or(EventoMotor::Fin);
        if let EventoMotor::Permiso(solicitud) = &paso {
            self.espera = Some(solicitud.id.clone());
        }
        Ok(Some(paso))
    }
    fn agregar(&mut self, id: &str, texto_: &str) -> Result<bool, ErrorMotor> {
        self.pasos.retain(|p| *p != EventoMotor::Fin);
        self.pasos.push_front(EventoMotor::Agregado(id.into()));
        self.pasos.push_back(texto(&format!("\n\nTambién tomo en cuenta: «{texto_}».\n")));
        Ok(true)
    }
    fn responder(&mut self, permiso: &str, decision: Decision) -> Result<(), ErrorMotor> {
        self.espera.take_if(|e| e == permiso).ok_or(ErrorMotor::PermisoVencido)?;
        self.pasos.push_back(match decision {
            Decision::Permitir => texto("Listo, quedó hecho (de mentira).\n"),
            Decision::Contestar(r) => {
                let dichas: Vec<String> = r.iter().map(|una| una.join(" y ")).collect();
                texto(&format!("Va con: {}.\n", dichas.join("; ")))
            }
            Decision::Negar { .. } => texto("De acuerdo, no hice nada.\n"),
        });
        Ok(())
    }
    fn interrumpir(&mut self) -> Result<(), ErrorMotor> {
        self.espera = None;
        self.pasos.clear();
        self.vienen = None;
        Ok(())
    }
}
