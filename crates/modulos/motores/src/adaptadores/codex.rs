//! Codex: `codex app-server`, JSON-RPC por líneas.

use crate::adaptadores::usos::{Cual, PRINCIPAL, Usos, de_malacate, skill_de};
use crate::adaptadores::{EnVivo, PARA_EL_FILTRO, con_o_sin_filtro, es_limite, exigir_version, texto_de};
use crate::encerrada::{self, por_abrir};
use crate::previas;
use crate::proceso::{Arranque, Llegada, Proceso, buscar, consultar, ejecutar};
use crate::sesion::{Paso, Traductor as _};
use contratos::aislamiento::Aislamiento;
use contratos::capacidades::{Complemento, DeCuenta};
use contratos::motores::*;
use contratos::permisos::{Accion, Modo};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const PROGRAMA: &str = "codex";
/// Si Malacate corre dentro de otro Codex, estas le harían creer que ya está encerrado.
const QUITAR: &[&str] = &["CODEX_SANDBOX", "CODEX_SANDBOX_NETWORK_DISABLED", "CODEX_THREAD_ID", "CODEX_CI"];
const LIMITE: Duration = Duration::from_secs(30);
/// Las anteriores a menudo callan cuando su encierro bloquea un comando, y no se probó el filtro en ellas.
const VERSION_MINIMA: [u32; 3] = [0, 180, 0];
/// Lo que se dice si el filtro no se pudo abrir. Codex solo se detiene si se le da un motivo. Sin acentos: los pierde.
const SIN_REVISAR: &str = "Malacate no pudo revisar esto y no se hizo. Avisa a la persona.";
/// Con ella recibe el conector su llave. Su nombre hace que Codex no se la pase a lo que corre.
const LLAVE: &str = "MALACATE_TOKEN";

/// De cien en cien. Más viejas que esas no se ofrecen.
const PAGINAS_DE_PREVIAS: usize = 20;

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

    fn dice_que_carga(&self) -> bool {
        true
    }

    fn version(&self) -> Result<String, ErrorMotor> {
        let carpeta = std::env::temp_dir();
        let arranque = Arranque {
            argumentos: vec!["--version".into()],
            quitar_entorno: QUITAR,
            ..Arranque::nuevo(PROGRAMA, &carpeta)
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

    fn filtra(&self) -> bool {
        true
    }

    fn de_cuenta(&self) -> Result<Vec<DeCuenta>, ErrorMotor> {
        // Sin sesión contestaría que no hay ninguno. Con una clave de API tampoco los hay, y sí hay cuenta.
        if preguntar("account/read", json!({}), |r| r["account"].is_null())? {
            return Err(ErrorMotor::SinSesion);
        }
        let (mut suyas, mut cursor) = (Vec::new(), None);
        for _ in 0..20 {
            let params = json!({"limit": 100, "cursor": cursor});
            let (pagina, sigue) = preguntar("app/list", params, leer_de_cuenta)?;
            suyas.extend(pagina);
            cursor = sigue;
            if cursor.is_none() {
                break;
            }
        }
        Ok(suyas)
    }

    fn complementos(&self) -> Result<Option<Vec<Complemento>>, ErrorMotor> {
        let mut proceso = Proceso::abrir(&servidor(&std::env::temp_dir()))?;
        let [inicio, listo] = saludo();
        let pregunta = json!({"id": 1, "method": "plugin/installed", "params": {}});
        [&inicio, &listo, &pregunta].into_iter().for_each(|m| proceso.enviar(m));
        let hasta = Instant::now() + LIMITE;
        loop {
            match proceso.recibir(hasta.saturating_duration_since(Instant::now())) {
                Llegada::Mensaje(m) if m["id"] == 1 && m.get("method").is_none() => {
                    if let Some(e) = m["error"]["message"].as_str() {
                        return Err(ErrorMotor::NoDisponible(e.into()));
                    }
                    let (suyos, faltan) = leer_complementos(&m["result"]);
                    // Los baja por su lado después de decir cuáles son. Si se cierra antes, se queda a medias.
                    if !faltan || hasta.saturating_duration_since(Instant::now()) < LIMITE / 2 {
                        return Ok(Some(suyos));
                    }
                    std::thread::sleep(Duration::from_millis(1500));
                    proceso.enviar(&pregunta);
                }
                Llegada::Mensaje(_) => {}
                Llegada::Cerro => return Err(ErrorMotor::NoDisponible(proceso.motivo())),
                Llegada::Nada => return Err(ErrorMotor::NoDisponible(format!("{PROGRAMA} no respondió"))),
            }
        }
    }

    fn del_filtro(&self, dicho: &str) -> Option<Accion> {
        let dicho: Value = serde_json::from_str(dicho).unwrap_or_default();
        let dato = &dicho["tool_input"];
        let carpeta = PathBuf::from(dicho["cwd"].as_str().unwrap_or_default());
        let desconocida = |que: &str| Accion::Desconocida { que: que.to_string() };
        Some(match dicho["tool_name"].as_str().unwrap_or_default() {
            "" => desconocida("una acción sin nombre"),
            "Bash" => match dato["command"].as_str() {
                Some(c) => Accion::Ejecutar { comando: c.into(), carpeta: Some(carpeta) },
                None => desconocida("un comando que no se puede leer"),
            },
            "apply_patch" => de_parche(dato["command"].as_str().unwrap_or_default(), &carpeta),
            "view_image" => match dato["path"].as_str() {
                Some(ruta) => Accion::Leer { rutas: vec![carpeta.join(ruta)] },
                None => desconocida("abrir una imagen"),
            },
            otra => {
                let (servidor, nombre) = otra.strip_prefix("mcp__")?.split_once("__")?;
                match de_la_cuenta(servidor, nombre) {
                    Some((conector, herramienta)) => {
                        Accion::Conector { conector, herramienta, datos: dato.to_string() }
                    }
                    None => Accion::Herramienta { nombre: format!("{servidor}/{nombre}") },
                }
            }
        })
    }

    fn iniciar(&self, mut pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        con_o_sin_filtro(&mut pedido)?;
        if pedido.filtro.is_some() || escribe(pedido.modo) {
            exigir_version("Codex", &self.version()?, VERSION_MINIMA)?;
        }
        // Codex busca la confianza del proyecto por la ruta real.
        pedido.carpeta = nucleo::ruta_real(&pedido.carpeta)
            .map_err(|e| ErrorMotor::Falla(format!("No pude abrir la carpeta: {e}")))?;
        let propio = buscar(PROGRAMA).ok().filter(|_| cfg!(windows)).and_then(|guion| el_de_npm(&guion));
        let programa = propio.map_or(PROGRAMA.into(), |p| p.to_string_lossy().into_owned());
        let mut que = por_abrir(Ia::Codex, &programa, &pedido);
        que.lecturas.extend(pedido.imagenes.iter().cloned());
        if let Some(web) = pedido.ayudantes.as_ref().and_then(|a| a.web.as_ref()) {
            que.entorno.push((LLAVE.into(), web.llave.clone().into()));
        }
        let mut traductor = Traductor::nuevo(pedido);
        // Los argumentos de encerrada. Si no lo queda, se vuelven a pedir.
        traductor.nota = Some(String::new());
        que.argumentos = traductor.argumentos();
        encerrada::abrir(&*self.aislamiento, que, QUITAR, traductor, |encerrado, mut traductor| {
            traductor.nota = encerrado.map(|e| e.nota.clone());
            traductor
        })
    }

    fn previas(&self) -> Result<Option<Vec<Previa>>, ErrorMotor> {
        let mut todas = Vec::new();
        let mut cursor = None::<String>;
        for _ in 0..PAGINAS_DE_PREVIAS {
            let params = json!({"limit": 100, "modelProviders": [], "cursor": cursor});
            let (pagina, sigue) = preguntar("thread/list", params, previas::codex::leer_lista)?;
            todas.extend(pagina);
            cursor = sigue;
            if cursor.is_none() {
                break;
            }
        }
        Ok(Some(todas))
    }

    fn previa(&self, id: &str) -> Result<(Previa, Vec<Intercambio>), ErrorMotor> {
        let params = json!({"threadId": id, "includeTurns": true});
        preguntar("thread/read", params, previas::codex::leer_una)?.ok_or_else(|| previas::no_esta(id))
    }
}

/// Los modos en que se espera que cambie el proyecto, y consultando.
fn escribe(modo: Modo) -> bool {
    matches!(modo, Modo::Preguntar | Modo::Auto)
}

/// Con `npm`, lo que se abre es un guion de Node que busca el programa. Encerrado en Windows no llega a encontrarlo.
fn el_de_npm(guion: &Path) -> Option<PathBuf> {
    let paquetes = guion.parent()?.join("node_modules/@openai");
    let dentro = |c: PathBuf| std::fs::read_dir(c).into_iter().flatten().flatten().map(|e| e.path());
    [paquetes.join("codex/node_modules/@openai"), paquetes]
        .into_iter()
        .flat_map(dentro)
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("codex-win32-")))
        .flat_map(|p| dentro(p.join("vendor")))
        .map(|p| p.join("bin/codex.exe"))
        .find(|p| p.is_file())
}

/// Codex la corre en su consola. Solo un 0 del filtro deja pasar; si no se pudo abrir, sale con 2 y un motivo, que es lo
/// único que Codex toma como un no.
pub(crate) fn orden_del_filtro(f: &Filtro) -> String {
    if cfg!(windows) {
        let cita = |t: &str| format!("'{}'", t.replace('\'', "''"));
        let argumentos: Vec<String> = f.argumentos.iter().map(|a| cita(a)).collect();
        // Sin `Out-Null` no se espera a un programa de ventana, como es Malacate instalada.
        return format!(
            "$ErrorActionPreference='Stop'; $LASTEXITCODE=1; try{{ & {} {} | Out-Null }}catch{{}}; if($LASTEXITCODE -eq 0){{exit 0}}; \
             if($LASTEXITCODE -ne 2){{[Console]::Error.WriteLine({})}}; exit 2",
            cita(&f.programa.to_string_lossy()),
            argumentos.join(" "),
            cita(SIN_REVISAR)
        );
    }
    let cita = |t: &str| format!("'{}'", t.replace('\'', r"'\''"));
    let argumentos: Vec<String> = f.argumentos.iter().map(|a| cita(a)).collect();
    format!(
        "{} {}; c=$?; [ $c -eq 0 ] && exit 0; [ $c -eq 2 ] || echo {} >&2; exit 2",
        cita(&f.programa.to_string_lossy()),
        argumentos.join(" "),
        cita(SIN_REVISAR)
    )
}

fn saludo() -> [Value; 2] {
    let cliente = json!({"name": "malacate", "title": "Malacate", "version": env!("CARGO_PKG_VERSION")});
    let params = json!({"clientInfo": cliente, "capabilities": {"experimentalApi": true}});
    [json!({"id": 0, "method": "initialize", "params": params}), json!({"method": "initialized"})]
}

/// Una pregunta sin abrir conversaciones.
fn servidor(carpeta: &Path) -> Arranque<'_> {
    Arranque { argumentos: vec!["app-server".into()], quitar_entorno: QUITAR, ..Arranque::nuevo(PROGRAMA, carpeta) }
}

fn preguntar<T>(metodo: &str, params: Value, leer: fn(&Value) -> T) -> Result<T, ErrorMotor> {
    let carpeta = std::env::temp_dir();
    let arranque = servidor(&carpeta);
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

/// Una de la cuenta que eligió la persona. Codex no la consulta: antes de cada uso pregunta el filtro.
const ELEGIDA: &str = r#"{enabled=true,default_tools_approval_mode="approve"}"#;

/// Todos los conectores de la cuenta son un solo servidor: `codex_apps/notas__buscar`.
fn de_la_cuenta(servidor: &str, herramienta: &str) -> Option<(String, String)> {
    if servidor != "codex_apps" {
        return None;
    }
    let (suyo, herramienta) = herramienta.split_once("__").unwrap_or(("Aplicaciones", herramienta));
    Some((format!("{} · cuenta de ChatGPT", suyo.replace(['_', '/'], " ").trim()), herramienta.to_string()))
}

/// La lista trae también los que se podrían conectar: solo cuentan los que ya lo están.
fn leer_de_cuenta(resultado: &Value) -> (Vec<DeCuenta>, Option<String>) {
    let uno = |a: &Value| {
        Some(DeCuenta {
            id: a["id"].as_str()?.into(),
            nombre: a["name"].as_str()?.into(),
            direccion: String::new(),
            listo: a["isEnabled"] != false,
        })
    };
    let suyas = lista(&resultado["data"]).iter().filter(|a| a["isAccessible"] == true);
    (suyas.filter_map(uno).collect(), texto(&resultado["nextCursor"]))
}

/// Los de la cuenta, y si falta bajar alguno. Los de una carpeta o un repositorio ya están en su `config.toml`.
fn leer_complementos(resultado: &Value) -> (Vec<Complemento>, bool) {
    let todos = lista(&resultado["marketplaces"]).iter().flat_map(|t| lista(&t["plugins"]));
    let suyos: Vec<_> = todos.filter(|p| p["source"]["type"] == "remote" && p["installed"] == true).collect();
    let faltan = suyos.iter().any(|p| p["enabled"] == true && p["localVersion"].is_null());
    let uno = |p: &&Value| Some(Complemento { id: p["id"].as_str()?.into(), encendido: p["enabled"] == true });
    (suyos.iter().filter_map(uno).collect(), faltan)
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
                local: false,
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
pub(crate) fn que_hace(item: &Value) -> Option<String> {
    let t = |campo: &str| item[campo].as_str().unwrap_or_default();
    Some(match item["type"].as_str()? {
        "commandExecution" => format!("comando: {}", sin_consola(t("command")).chars().take(400).collect::<String>()),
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
        "mcpToolCall" => match de_la_cuenta(t("server"), t("tool")) {
            Some((conector, suya)) => format!("herramienta: {conector}: {suya}"),
            None => format!("herramienta: {}/{}", t("server"), t("tool")),
        },
        "webSearch" => format!("búsqueda: {}", t("query")),
        _ => return None,
    })
}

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

const SALTADO: &str = "Codex hizo algo sin pasar por el filtro de Malacate y detuve el turno. Mira la última acción antes \
    de continuar";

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

/// Un cambio de archivos, dicho igual al filtro y al pedir permiso. `borra` lleva también lo que se mueve de ahí.
fn cambio(borra: &[PathBuf], escribe: Vec<PathBuf>) -> Accion {
    let lista = |r: &[PathBuf]| r.iter().map(|r| r.display().to_string()).collect::<Vec<_>>().join(", ");
    match (borra, &escribe[..]) {
        ([], []) => Accion::Desconocida { que: "un cambio que no dice sus archivos".into() },
        ([], _) => Accion::Escribir { rutas: escribe },
        (_, []) => Accion::Desconocida { que: format!("borra {}", lista(borra)) },
        _ => Accion::Desconocida { que: format!("borra {} y escribe {}", lista(borra), lista(&escribe)) },
    }
}

fn de_cambios(cambios: &Value) -> Accion {
    let (mut borra, mut escribe) = (Vec::new(), Vec::new());
    for c in lista(cambios) {
        let Some(ruta) = c["path"].as_str().map(PathBuf::from) else { return cambio(&[], Vec::new()) };
        match c["kind"]["move_path"].as_str() {
            Some(nueva) => {
                borra.push(ruta);
                escribe.push(nueva.into());
            }
            None if c["kind"]["type"] == "delete" => borra.push(ruta),
            None => escribe.push(ruta),
        }
    }
    cambio(&borra, escribe)
}

pub(crate) fn de_parche(parche: &str, carpeta: &Path) -> Accion {
    let (mut borra, mut escribe) = (Vec::new(), Vec::new());
    for linea in parche.lines() {
        let dice = |que: &str| linea.strip_prefix(que).map(|r| carpeta.join(r.trim()));
        if let Some(nueva) = dice("*** Move to: ") {
            borra.extend(escribe.pop());
            escribe.push(nueva);
        } else if let Some(ruta) = dice("*** Delete File: ") {
            borra.push(ruta);
        } else {
            escribe.extend(dice("*** Add File: ").or_else(|| dice("*** Update File: ")));
        }
    }
    cambio(&borra, escribe)
}

/// Pide permiso con la consola por delante: `"C:\…\powershell.exe" -Command 'git push'`. Lo que importa es lo de dentro, y
/// así lo dijo al filtro. Si no se reconoce, queda entero.
fn sin_consola(comando: &str) -> String {
    let (consola, resto) = match comando.strip_prefix('"') {
        Some(resto) => resto.split_once('"').unwrap_or_default(),
        None => comando.split_once(' ').unwrap_or_default(),
    };
    let nombre = consola.rsplit(['/', '\\']).next().unwrap_or_default().to_lowercase();
    let powershell = ["powershell.exe", "powershell", "pwsh.exe", "pwsh"].contains(&nombre.as_str());
    let banderas: &[&str] = match nombre.as_str() {
        _ if powershell => &["-Command ", "-NoProfile -Command "],
        "bash" | "sh" | "zsh" => &["-lc ", "-c "],
        _ => return comando.into(),
    };
    let dentro = banderas.iter().find_map(|b| resto.trim_start().strip_prefix(b)).map(str::trim);
    let Some(dentro) = dentro else { return comando.into() };
    let entero = match dentro.strip_prefix('\'').and_then(|d| d.strip_suffix('\'')) {
        // Una comilla dentro: PowerShell la dobla y Bash la saca.
        Some(d) if powershell => (!d.replace("''", "").contains('\'')).then(|| d.replace("''", "'")),
        Some(d) => (!d.replace(r"'\''", "").contains('\'')).then(|| d.replace(r"'\''", "'")),
        None if dentro.starts_with('"') => entre_dobles(dentro),
        None => (!dentro.contains(['\'', '"', ' '])).then(|| dentro.to_string()),
    };
    entero.unwrap_or_else(|| comando.into())
}

/// Así lo escribe Codex si lleva comillas simples: con una barra antes de `"`, `\`, `$` y la comilla invertida.
fn entre_dobles(dentro: &str) -> Option<String> {
    let mut letras = dentro.strip_prefix('"')?.strip_suffix('"')?.chars();
    let mut entero = String::new();
    while let Some(letra) = letras.next() {
        entero.push(match letra {
            '\\' => letras.next().filter(|l| ['"', '\\', '$', '`'].contains(l))?,
            '"' => return None,
            otra => otra,
        });
    }
    Some(entero)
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
            Accion::Ejecutar { comando: sin_consola(comando), carpeta: p["cwd"].as_str().map(PathBuf::from) }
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
    /// Lo que hace cada cambio de archivos, por hilo e item.
    cambios: HashMap<(String, String), Accion>,
    iniciadas: HashSet<String>,
    /// Lo que ya pasó por el filtro de Malacate.
    filtradas: HashSet<String>,
    /// Lo que se le pasa a la conversación al abrirla.
    config: Map<String, Value>,
    /// El encierro bloqueó algo y Codex todavía no pide permiso.
    bloqueo: bool,
    empujado: bool,
    /// El mensaje que se le mandó a medio turno y todavía no acepta: su número de petición y su id.
    agregando: Option<(u64, String)>,
    peticiones: u64,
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
            filtradas: HashSet::new(),
            config: Map::new(),
            bloqueo: false,
            empujado: false,
            agregando: None,
            peticiones: 100,
            ventanas: Vec::new(),
            total: None,
            suma: [None; 5],
            usos: Usos::default(),
        }
    }

    /// Los que se le pasan. Nadie preguntaría sin el filtro: Codex los usa sin consultar.
    fn de_cuenta(&self) -> impl Iterator<Item = &DeCuenta> {
        self.pedido.de_cuenta.iter().filter(|_| self.pedido.filtro.is_some())
    }

    fn frenado(&self) -> bool {
        self.pedido.modo != Modo::SinFreno
    }

    /// El bloqueo de Malacate, si lo hay, reemplaza al de Codex.
    fn encerrada(&self) -> bool {
        self.nota.is_some()
    }

    /// Cuándo pregunta, a quién y con qué encierro propio: los niveles de Codex con sus mismos nombres.
    fn nivel(&self) -> [&'static str; 3] {
        let encierro = match self.pedido.modo {
            _ if self.encerrada() => "danger-full-access",
            Modo::Plan | Modo::Preguntar => "read-only",
            Modo::Auto => "workspace-write",
            Modo::SinFreno => "danger-full-access",
        };
        match self.pedido.modo {
            Modo::SinFreno => ["never", "user", encierro],
            // Ya está encerrada, y Malacate revisa cada acción.
            Modo::Plan | Modo::Auto if self.encerrada() => ["never", "user", encierro],
            Modo::Preguntar => ["untrusted", "user", encierro],
            Modo::Plan => ["on-request", "user", encierro],
            Modo::Auto => ["on-request", "auto_review", encierro],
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
        if let Some((_, id)) = self.agregando.take_if(|(n, _)| m["id"] == *n) {
            let evento = if m["error"].is_null() { EventoMotor::Agregado(id) } else { EventoMotor::NoAgregado(id) };
            return Paso { eventos: vec![evento], enviar: Vec::new() };
        }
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
            Some(1) => self.apagar_ajenos(&resultado["config"]),
            Some(6) => self.confiar(resultado),
            Some(2) => self.abrir_turno(resultado),
            Some(3) => self.turno_abierto(&resultado["turn"]["id"]),
            _ => Paso::default(),
        }
    }

    /// Los servidores MCP personales pueden tener herramientas que se aprueban solas.
    fn apagar_ajenos(&mut self, config: &Value) -> Paso {
        let propio = self.pedido.ayudantes.as_ref().map(|a| nombre_mcp(&a.nombre));
        if let Some(servidores) = config["mcp_servers"].as_object().filter(|_| self.frenado()) {
            for nombre in servidores.keys().filter(|n| Some(*n) != propio.as_ref()) {
                // La clave con puntos no admite un punto dentro del nombre.
                if nombre.contains('.') {
                    return self.error(format!("No pude desactivar el servidor MCP «{nombre}»; cambia su nombre"));
                }
                self.config.insert(format!("mcp_servers.{nombre}.enabled"), false.into());
            }
        }
        if self.pedido.filtro.is_none() {
            return self.abrir_hilo();
        }
        let params = json!({"cwds": [self.pedido.carpeta]});
        Paso { eventos: Vec::new(), enviar: vec![json!({"id": 6, "method": "hooks/list", "params": params})] }
    }

    /// Codex salta los hooks que nadie aprobó. Se aprueba el de Malacate y, con frenos, se apagan los demás: podrían
    /// actuar solos.
    fn confiar(&mut self, resultado: &Value) -> Paso {
        let mia = self.pedido.filtro.as_ref().map(orden_del_filtro).unwrap_or_default();
        let hooks = lista(&resultado["data"]).iter().flat_map(|d| lista(&d["hooks"]));
        let mut estado = Map::new();
        let mut puesto = false;
        for h in hooks {
            let (Some(clave), Some(huella)) = (h["key"].as_str(), h["currentHash"].as_str()) else { continue };
            if h["command"] == mia.as_str() && h["source"] == "sessionFlags" {
                puesto = true;
                estado.insert(clave.into(), json!({"trusted_hash": huella}));
            } else if self.frenado() {
                estado.insert(clave.into(), json!({"enabled": false}));
            }
        }
        if !puesto {
            return self.error("Codex no aceptó el filtro de Malacate, así que no empezó");
        }
        self.config.insert("hooks.state".into(), estado.into());
        self.abrir_hilo()
    }

    fn abrir_hilo(&mut self) -> Paso {
        let [aprobacion, revisor, encierro] = self.nivel();
        let mut params = json!({
            "cwd": self.pedido.carpeta,
            "approvalPolicy": aprobacion,
            "approvalsReviewer": revisor,
            "sandbox": encierro,
        });
        if let Some(modelo) = &self.pedido.modelo {
            params["model"] = json!(modelo);
        }
        if !self.config.is_empty() {
            params["config"] = std::mem::take(&mut self.config).into();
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
        let [aprobacion, revisor, encierro] = self.nivel();
        if self.frenado() && (hilo["approvalsReviewer"] != revisor || hilo["approvalPolicy"] != aprobacion) {
            return self.error("Codex no aceptó el modo de permisos elegido");
        }
        // Lo pide «read-only» y lo contesta «readOnly».
        let dado = hilo["sandbox"]["type"].as_str().unwrap_or_default().to_lowercase();
        if self.frenado() && dado != encierro.replace('-', "") {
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
            "approvalPolicy": aprobacion,
            "approvalsReviewer": revisor,
        });
        let avisos: Vec<&str> =
            (encierro == "read-only").then_some(AVISO).into_iter().chain(self.nota.as_deref()).collect();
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
                    Some(accion) if p["grantRoot"].is_null() => accion.clone(),
                    _ => Accion::Desconocida {
                        que: format!("un cambio que no dice sus archivos {}", texto_de(&p["grantRoot"])),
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
                self.cambios.insert(clave(&p["item"]["id"]), de_cambios(&p["item"]["changes"]));
            }
            "item/fileChange/patchUpdated" => {
                self.cambios.insert(clave(&p["itemId"]), de_cambios(&p["changes"]));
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
        if let Some(paso) = self.vigilar(metodo, p) {
            return paso;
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

    /// Codex sigue de largo si no pudo abrir el filtro: lo que empieza sin haber pasado por él corta el turno, también en
    /// un subagente. Escribir en una consola abierta no pasa por el filtro nunca.
    fn vigilar(&mut self, metodo: &str, p: &Value) -> Option<Paso> {
        self.pedido.filtro.as_ref()?;
        let (item, run) = (&p["item"], &p["run"]);
        match metodo {
            "hook/completed" if run["eventName"] == "preToolUse" && run["source"] == "sessionFlags" => {
                // Termina con el id de la acción.
                let id = run["id"].as_str().and_then(|id| id.rsplit(':').next()).unwrap_or_default();
                if run["status"] == "completed" {
                    self.filtradas.insert(id.into());
                }
                return None;
            }
            "item/started" | "item/completed"
                if matches!(item["type"].as_str(), Some("commandExecution" | "fileChange"))
                    && !matches!(item["status"].as_str(), Some("failed" | "declined"))
                    && !self.filtradas.contains(item["id"].as_str().unwrap_or_default()) => {}
            "item/commandExecution/terminalInteraction" if p["stdin"].as_str().is_some_and(|s| !s.is_empty()) => {}
            _ => return None,
        }
        let mut paso = self.error(SALTADO);
        // Cerrar la sesión la corta con todo lo que abrió; esto la detiene antes.
        paso.enviar = self.interrumpir();
        Some(paso)
    }

    /// En Plan no se espera que escriba: ahí un bloqueo no deja nada pendiente.
    fn anotar_bloqueo(&mut self) -> Vec<Value> {
        // Con el bloqueo de Malacate no hay a quién pedirle salir.
        self.bloqueo = escribe(self.pedido.modo) && !self.encerrada();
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
                    let suya = de_la_cuenta(t("server"), t("tool"));
                    let (servidor, suya) = suya.unwrap_or((t("server").into(), t("tool").into()));
                    (Cual::nuevo(ClaseDeUso::Conector, &servidor, item["pluginId"].as_str()), suya)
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
        let mut apagadas = Vec::new();
        if self.frenado() {
            // Los conectores y complementos personales podrían aprobar o actuar solos.
            apagadas.push("plugins");
            if self.de_cuenta().next().is_none() {
                apagadas.push("apps");
            }
            // Su búsqueda web no consulta.
            ajustes.push(r#"web_search="disabled""#.into());
            if !self.encerrada() {
                // El que no pide permisos de administrador.
                ajustes.push(r#"windows.sandbox="unelevated""#.into());
            }
        }
        match &self.pedido.filtro {
            Some(f) => {
                // Lo que se escribe en una consola que quedó abierta no pasa por el filtro.
                apagadas.push("unified_exec_tty");
                let orden = toml(&orden_del_filtro(f));
                let gancho = format!(r#"{{type="command",command={orden},timeout={PARA_EL_FILTRO}}}"#);
                ajustes.push(format!(r#"hooks.PreToolUse=[{{matcher=".*",hooks=[{gancho}]}}]"#));
            }
            None => apagadas.push("hooks"),
        }
        let elegidas: Vec<String> = self.de_cuenta().map(|d| format!("{}={ELEGIDA}", toml(&d.id))).collect();
        if !elegidas.is_empty() {
            ajustes.push(format!("apps={{_default={{enabled=false}},{}}}", elegidas.join(",")));
        }
        argumentos.extend(apagadas.into_iter().flat_map(|a| ["--disable".to_string(), a.into()]));
        if let Some(a) = &self.pedido.ayudantes {
            let clave = format!("mcp_servers.{}", nombre_mcp(&a.nombre));
            let lista: Vec<String> = a.argumentos.iter().map(|x| toml(x)).collect();
            match a.web.as_ref().filter(|_| cfg!(windows) && self.encerrada()) {
                // Encerrado en Windows, Codex no puede abrir programas para sus conectores.
                Some(web) => ajustes.extend([
                    format!("{clave}.url={}", toml(&web.url)),
                    format!("{clave}.bearer_token_env_var={}", toml(LLAVE)),
                ]),
                None => ajustes.extend([
                    format!("{clave}.command={}", toml(&a.programa.to_string_lossy())),
                    format!("{clave}.args=[{}]", lista.join(",")),
                ]),
            }
            ajustes.extend([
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

    fn agregar(&mut self, id: &str, texto: &str) -> Vec<Value> {
        // Un turno que acaba en formato, o de un revisor, contesta solo a lo que se le pidió.
        let cabe = self.pedido.formato.is_none() && self.pedido.revisor.is_none();
        let (Some(hilo), Some(turno)) = (&self.hilo, &self.turno) else { return Vec::new() };
        if !cabe || self.interrumpido || self.terminado || self.agregando.is_some() {
            return Vec::new();
        }
        self.peticiones += 1;
        self.agregando = Some((self.peticiones, id.into()));
        let input = json!([{"type": "text", "text": texto}]);
        let params = json!({"threadId": hilo, "expectedTurnId": turno, "input": input});
        vec![json!({"id": self.peticiones, "method": "turn/steer", "params": params})]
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

    fn con_filtro(modo: Modo) -> Pedido {
        let argumentos = vec!["filtro".into(), "/datos/l'lave".into()];
        let filtro = Filtro { programa: "/opt/mi app/malacate".into(), argumentos, llave: "/datos/l'lave".into() };
        Pedido { filtro: Some(filtro), ..pedido(modo) }
    }

    /// Codex acepta todo lo que se le pidió.
    fn acepta(pedido: &Value) -> Value {
        let p = &pedido["params"];
        let encierro = match p["sandbox"].as_str().unwrap() {
            "read-only" => "readOnly",
            "workspace-write" => "workspaceWrite",
            _ => "dangerFullAccess",
        };
        json!({"id": 2, "result": {"thread": {"id": "h1"}, "model": "modelo-x", "approvalPolicy": p["approvalPolicy"],
            "approvalsReviewer": p["approvalsReviewer"], "sandbox": {"type": encierro}}})
    }

    fn hilo_abierto() -> Value {
        acepta(&json!({"params": {"approvalPolicy": "on-request", "approvalsReviewer": "auto_review",
            "sandbox": "workspace-write"}}))
    }

    fn lista_de_hooks(t: &Traductor) -> Value {
        let mia = orden_del_filtro(t.pedido.filtro.as_ref().unwrap());
        json!({"id": 6, "result": {"data": [{"hooks": [
            {"key": "suyo", "command": mia, "source": "user", "currentHash": "h0"},
            {"key": "mio", "command": mia, "source": "sessionFlags", "currentHash": "h1"}]}]}})
    }

    #[test]
    fn con_otro_encierro_el_turno_no_empieza() {
        for encierro in [Value::Null, json!({"type": "dangerFullAccess"})] {
            let mut t = Traductor::nuevo(pedido(Modo::Auto));
            t.abrir();
            t.leer(&json!({"id": 1, "result": {"config": {}}}));
            let mut abierto = hilo_abierto();
            abierto["result"]["sandbox"] = encierro;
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
            let paso = t.leer(&json!({"id": 1, "result": {"config": {}}}));
            let enviar = t.leer(&acepta(&paso.enviar[0])).enviar.remove(0);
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
        let mut paso = t.leer(&json!({"id": 1, "result": {"config": {}}}));
        if t.pedido.filtro.is_some() {
            let hooks = lista_de_hooks(&t);
            paso = t.leer(&hooks);
        }
        t.leer(&acepta(&paso.enviar[0]));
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
    fn rf_133_lee_los_complementos_de_la_cuenta_y_espera_los_que_faltan() {
        // Así contesta Codex 0.180.0: primero cuáles son, y la versión de cada uno cuando acaba de bajarlo.
        let con = |version: Value| {
            json!({"marketplaces": [
                {"name": "openai-curated-remote", "plugins": [
                    {"id": "tablero@openai-curated-remote", "source": {"type": "remote"}, "installed": true, "enabled": true, "localVersion": version},
                    {"id": "viejo@openai-curated-remote", "source": {"type": "remote"}, "installed": true, "enabled": false, "localVersion": null},
                    {"id": "otro@openai-curated-remote", "source": {"type": "remote"}, "installed": false, "enabled": false, "localVersion": null},
                ]},
                {"name": "dev", "plugins": [{"id": "metodo@dev", "source": {"type": "local", "path": "/p"}, "installed": true, "enabled": true, "localVersion": null}]},
            ]})
        };
        let uno = |id: &str, encendido| Complemento { id: format!("{id}@openai-curated-remote"), encendido };
        let suyos = vec![uno("tablero", true), uno("viejo", false)];
        assert_eq!(leer_complementos(&con(Value::Null)), (suyos.clone(), true));
        assert_eq!(leer_complementos(&con(json!("1.0.0"))), (suyos, false));
    }

    #[test]
    fn rf_122_de_la_cuenta_entran_solo_las_elegidas() {
        let notas =
            |id: &str| DeCuenta { id: id.into(), nombre: "Notas".into(), direccion: String::new(), listo: true };
        let con = |filtro| {
            let mut p = con_filtro(Modo::Auto);
            p.de_cuenta = vec![notas("a-1"), notas("b")];
            p.filtro = if filtro { p.filtro } else { None };
            let args = Traductor::nuevo(p).argumentos();
            let apagado = args.windows(2).any(|a| a == ["--disable", "apps"]);
            (apagado, args.into_iter().find(|a| a.starts_with("apps=")))
        };
        assert_eq!(con(false), (true, None), "nadie preguntaría");
        let uno = r#"{enabled=true,default_tools_approval_mode="approve"}"#;
        assert_eq!(con(true), (false, Some(format!(r#"apps={{_default={{enabled=false}},"a-1"={uno},"b"={uno}}}"#))));

        let motor = MotorCodex { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
        let dicho =
            json!({"cwd": "/p", "tool_name": "mcp__codex_apps__mis_notas__buscar", "tool_input": {"texto": "ayer"}});
        let usa = Accion::Conector {
            conector: "mis notas · cuenta de ChatGPT".into(),
            herramienta: "buscar".into(),
            datos: r#"{"texto":"ayer"}"#.into(),
        };
        assert_eq!(motor.del_filtro(&dicho.to_string()), Some(usa));
        let pagina = json!({"data": [{"id": "a", "name": "Notas", "isAccessible": true, "isEnabled": true},
            {"id": "b", "name": "Otra", "isAccessible": false}], "nextCursor": "2"});
        assert_eq!(leer_de_cuenta(&pagina), (vec![notas("a")], Some("2".into())));
    }

    #[test]
    fn rf_95_arranque_en_los_cuatro_modos_con_y_sin_bloqueo() {
        let (nadie, persona, revisor) = (["never", "user"], ["on-request", "user"], ["on-request", "auto_review"]);
        let casos = [
            (Modo::Plan, false, persona, "read-only", "plan"),
            (Modo::Preguntar, false, ["untrusted", "user"], "read-only", "default"),
            (Modo::Auto, false, revisor, "workspace-write", "default"),
            (Modo::SinFreno, false, nadie, "danger-full-access", "default"),
            (Modo::Plan, true, nadie, "danger-full-access", "plan"),
            (Modo::Preguntar, true, ["untrusted", "user"], "danger-full-access", "default"),
            (Modo::Auto, true, nadie, "danger-full-access", "default"),
            (Modo::SinFreno, true, nadie, "danger-full-access", "default"),
        ];
        for (modo, encerrada, [aprobacion, quien], encierro, colaboracion) in casos {
            let mut t = Traductor::nuevo(con_filtro(modo));
            t.nota = encerrada.then(|| "Estás en un bloqueo".into());
            let args = t.argumentos();
            assert_eq!(args[0], "app-server");
            let lleva = |a: &str| args.iter().any(|x| x == a);
            assert!(lleva(r#"projects={"/tmp/proyecto"={trust_level="untrusted"}}"#), "{args:?}");
            let frenado = modo != Modo::SinFreno;
            assert!(!lleva("hooks") && lleva("unified_exec_tty"));
            assert_eq!(lleva("apps") && lleva("plugins") && lleva(r#"web_search="disabled""#), frenado);
            assert_eq!(lleva(r#"windows.sandbox="unelevated""#), frenado && !encerrada);
            assert!(args.iter().any(|a| a.starts_with("hooks.PreToolUse=[{matcher=\".*\"") && a.contains("timeout=")));

            let abrir = t.abrir();
            assert_eq!(abrir[0]["method"], "initialize");
            assert_eq!(abrir[0]["params"]["capabilities"]["experimentalApi"], true);
            assert_eq!(abrir[1], json!({"method": "initialized"}));
            assert_eq!(abrir[2]["method"], "config/read");

            let paso = t.leer(&json!({"id": 1, "result": {"config": {}}}));
            assert_eq!(paso.enviar[0]["method"], "hooks/list");
            let hooks = lista_de_hooks(&t);
            let hilo = t.leer(&hooks).enviar.remove(0);
            assert_eq!(hilo["method"], "thread/start");
            assert_eq!(hilo["params"]["cwd"], "/tmp/proyecto");
            assert_eq!(hilo["params"]["model"], "modelo-x");
            let estado = &hilo["params"]["config"]["hooks.state"];
            assert_eq!(estado["mio"], json!({"trusted_hash": "h1"}));
            assert_eq!(estado["suyo"] == json!({"enabled": false}), frenado);
            // Las de la persona las pone el propio Codex; las de Malacate van en cada turno.
            assert!(hilo["params"].get("developerInstructions").is_none());
            assert_eq!(hilo["params"]["sandbox"], encierro);
            assert_eq!(hilo["params"]["approvalPolicy"], aprobacion);
            assert_eq!(hilo["params"]["approvalsReviewer"], quien);

            let paso = t.leer(&acepta(&hilo));
            assert!(paso.eventos.is_empty(), "{paso:?}");
            let turno = &paso.enviar[0];
            assert_eq!(turno["method"], "turn/start");
            let p = &turno["params"];
            assert_eq!(p["threadId"], "h1");
            assert_eq!(p["input"], json!([{"type": "text", "text": "arregla la suma"}]));
            assert_eq!(p["model"], "modelo-x");
            assert_eq!(p["effort"], "high");
            assert_eq!(p["approvalPolicy"], aprobacion);
            assert_eq!(p["additionalContext"]["malacate"]["value"] == AVISO, encierro == "read-only");
            assert_eq!(p["collaborationMode"]["mode"], colaboracion);
            assert_eq!(p["collaborationMode"]["settings"], json!({"model": "modelo-x", "reasoning_effort": "high"}));
            let abierto = t.leer(&json!({"id": 3, "result": {"turn": {"id": "t1"}}}));
            assert_eq!(abierto.eventos, vec![EventoMotor::Sesion("h1".into())]);
        }
    }

    #[test]
    fn rf_95_sin_el_filtro_no_empieza() {
        let mut t = Traductor::nuevo(con_filtro(Modo::SinFreno));
        t.leer(&json!({"id": 1, "result": {"config": {}}}));
        let ajeno = json!({"key": "k", "command": "otro", "source": "sessionFlags", "currentHash": "h"});
        let paso = t.leer(&json!({"id": 6, "result": {"data": [{"hooks": [ajeno]}]}}));
        assert!(paso.enviar.is_empty() && matches!(&paso.eventos[..], [EventoMotor::Error(_)]));

        let mut libre = pedido(Modo::SinFreno);
        assert!(con_o_sin_filtro(&mut libre).is_err());
        let mut auto = pedido(Modo::Auto);
        assert!(con_o_sin_filtro(&mut auto).is_ok() && auto.modo == Modo::Preguntar);
        let args = Traductor::nuevo(auto).argumentos();
        assert!(args.iter().any(|a| a == "hooks") && !args.iter().any(|a| a.contains("PreToolUse")));
    }

    #[test]
    fn rf_95_lo_que_no_paso_por_el_filtro_corta_el_turno() {
        let accion = |clase: &str, estado: &str| json!({"item": {"type": clase, "id": "c1", "status": estado}});
        let filtrada = |estado: &str, fuente: &str| {
            json!({"run": {"id": "pre-tool-use:1:C:\\<session-flags>\\config.toml:c1", "eventName": "preToolUse",
                "source": fuente, "status": estado}})
        };
        let sigue = |t: &mut Traductor, e: &[EventoMotor]| {
            !e.iter().any(EventoMotor::termina) && !t.terminado && !t.interrumpido
        };
        let mut t = en_turno(con_filtro(Modo::Auto));
        aviso(&mut t, "hook/completed", filtrada("completed", "sessionFlags"));
        for metodo in ["item/started", "item/completed"] {
            let e = aviso(&mut t, metodo, accion("commandExecution", "completed"));
            assert!(sigue(&mut t, &e));
        }
        for clase in ["commandExecution", "fileChange"] {
            // Ni otro hook ni uno que falló valen.
            for antes in [None, Some(filtrada("failed", "sessionFlags")), Some(filtrada("completed", "user"))] {
                let mut t = en_turno(con_filtro(Modo::SinFreno));
                antes.map(|h| aviso(&mut t, "hook/completed", h));
                let e = aviso(&mut t, "item/completed", accion(clase, "declined"));
                assert!(sigue(&mut t, &e));
                let empieza = json!({"method": "item/started", "params": {"threadId": "de-un-subagente",
                    "item": accion(clase, "inProgress")["item"]}});
                let paso = t.leer(&empieza);
                assert_eq!(paso.eventos.last(), Some(&EventoMotor::Error(SALTADO.into())));
                assert_eq!(paso.enviar[0]["method"], "turn/interrupt");
            }
        }
        let mut t = en_turno(con_filtro(Modo::Auto));
        let e = aviso(&mut t, "item/commandExecution/terminalInteraction", json!({"stdin": ""}));
        assert!(sigue(&mut t, &e));
        let e = aviso(&mut t, "item/commandExecution/terminalInteraction", json!({"stdin": "rm x\n"}));
        assert!(!sigue(&mut t, &e));
    }

    #[test]
    fn rf_95_dice_lo_mismo_al_filtro_y_al_pedir_permiso() {
        let motor = MotorCodex { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
        let filtro = |nombre: &str, entrada: Value| {
            motor.del_filtro(&json!({"cwd": "/p", "tool_name": nombre, "tool_input": entrada}).to_string())
        };
        let corre = |comando: &str| Accion::Ejecutar { comando: comando.into(), carpeta: Some("/p".into()) };
        assert_eq!(filtro("Bash", json!({"command": "git push"})), Some(corre("git push")));
        let powershell = r#""C:\WINDOWS\System32\WindowsPowerShell\v1.0\powershell.exe" -Command "#;
        for (pedido, dentro) in [
            (format!("{powershell}'git push'"), "git push"),
            (format!("{powershell}'echo ''a'''"), "echo 'a'"),
            (format!(r#"{powershell}"type 'C:\\a b' \"c\"""#), r#"type 'C:\a b' "c""#),
            ("/bin/bash -lc 'git push'".into(), "git push"),
            (r"bash -lc 'echo '\''a'\'''".into(), "echo 'a'"),
            ("/bin/zsh -lc ls".into(), "ls"),
            ("git push".into(), "git push"),
            // Dos partes: no es una sola orden entre comillas.
            ("bash -c 'a' 'b'".into(), "bash -c 'a' 'b'"),
        ] {
            assert_eq!(accion_de_comando(&json!({"command": pedido, "cwd": "/p"})), corre(dentro));
        }
        let parche = "*** Begin Patch\n*** Add File: a.txt\n+*** Delete File: no.txt\n*** Update File: b.txt\n@@\n-x\n+y\n\
                      *** End Patch";
        let rutas = ["a.txt", "b.txt"].map(|r| Path::new("/p").join(r)).to_vec();
        assert_eq!(filtro("apply_patch", json!({"command": parche})), Some(Accion::Escribir { rutas: rutas.clone() }));
        let cambios =
            json!([{"path": rutas[0], "kind": {"type": "add"}}, {"path": rutas[1], "kind": {"type": "update"}}]);
        assert_eq!(de_cambios(&cambios), Accion::Escribir { rutas });
        let borra =
            "*** Begin Patch\n*** Delete File: a.txt\n*** Update File: b.txt\n*** Move to: c.txt\n*** End Patch";
        let dicho = filtro("apply_patch", json!({"command": borra})).unwrap();
        let r = |n: &str| Path::new("/p").join(n);
        let cambios = json!([{"path": r("a.txt"), "kind": {"type": "delete"}},
            {"path": r("b.txt"), "kind": {"type": "update", "move_path": r("c.txt")}}]);
        assert_eq!(dicho, de_cambios(&cambios));
        assert!(matches!(dicho, Accion::Desconocida { que } if que.starts_with("borra ")));
        assert_eq!(
            filtro("mcp__correo__enviar", json!({})),
            Some(Accion::Herramienta { nombre: "correo/enviar".into() })
        );
        assert_eq!(filtro("update_plan", json!({})), None);
        for raro in ["", "{}", "no es json"] {
            assert!(matches!(motor.del_filtro(raro), Some(Accion::Desconocida { .. })), "{raro}");
        }
        for (nombre, entrada) in [("Bash", json!({})), ("apply_patch", json!({"command": "basura"}))] {
            assert!(matches!(filtro(nombre, entrada), Some(Accion::Desconocida { .. })), "{nombre}");
        }
    }

    #[test]
    fn encuentra_el_programa_que_instalo_npm() {
        let npm = tempfile::tempdir().unwrap();
        let guion = npm.path().join("codex.cmd");
        assert_eq!(el_de_npm(&guion), None);
        for donde in ["", "codex/node_modules/@openai/"] {
            let bin = npm.path().join(format!("node_modules/@openai/{donde}codex-win32-x64/vendor/x86_64/bin"));
            std::fs::create_dir_all(&bin).unwrap();
            std::fs::write(bin.join("codex.exe"), "").unwrap();
            assert_eq!(
                nucleo::ruta_real(el_de_npm(&guion).unwrap()).unwrap(),
                nucleo::ruta_real(bin.join("codex.exe")).unwrap()
            );
        }
    }

    /// Lo que Codex corre de verdad: solo un sí del filtro da 0.
    #[test]
    fn rf_95_si_el_filtro_no_abre_no_procede() {
        let sale = |programa: &str, argumentos: &[&str]| {
            let argumentos = argumentos.iter().map(|a| a.to_string()).collect();
            let orden = orden_del_filtro(&Filtro { programa: programa.into(), argumentos, llave: "x".into() });
            let mut consola = if cfg!(windows) {
                let mut c = std::process::Command::new("powershell.exe");
                c.args(["-NoProfile", "-Command"]);
                c
            } else {
                let mut c = std::process::Command::new("sh");
                c.arg("-c");
                c
            };
            let hecho = consola.arg(orden).stdin(std::process::Stdio::null()).output().unwrap();
            (hecho.status.code(), String::from_utf8_lossy(&hecho.stderr).contains("Malacate no pudo revisar"))
        };
        let (consola, bandera) = if cfg!(windows) { ("cmd.exe", "/c") } else { ("/bin/sh", "-c") };
        assert_eq!(sale(consola, &[bandera, "exit 0"]), (Some(0), false));
        assert_eq!(sale(consola, &[bandera, "exit 2"]), (Some(2), false));
        assert_eq!(sale(consola, &[bandera, "exit 1"]), (Some(2), true));
        assert_eq!(sale("/no/existe/malacate", &["filtro"]), (Some(2), true));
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

            web: None,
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
        abierto["result"]["approvalsReviewer"] = json!("user");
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
    fn pide_una_version_que_avise_de_los_bloqueos() {
        for vieja in ["codex-cli 0.172.0", "codex-cli 0.179.3"] {
            assert!(
                matches!(exigir_version("Codex", vieja, VERSION_MINIMA), Err(ErrorMotor::Falla(d)) if d.contains("codex update")),
                "{vieja}"
            );
        }
        for sirve in ["codex-cli 0.180.0", "codex-cli 0.180.0-alpha.2", "codex-cli 1.0.0", "otra cosa", ""] {
            assert_eq!(exigir_version("Codex", sirve, VERSION_MINIMA), Ok(()), "{sirve}");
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
        let arranque = Arranque { argumentos, ..Arranque::nuevo("sh", carpeta) };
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
                esfuerzos: vec!["low".into(), "high".into()],
                local: false,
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
    #[ignore = "usa la CLI instalada y los conectores de tu cuenta, sin usar ninguno ni enviar mensajes"]
    fn consulta_los_conectores_de_la_cuenta() {
        let motor = MotorCodex { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
        println!("{:#?}\n{:#?}", motor.de_cuenta(), motor.complementos());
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

    #[test]
    fn rf_116_lo_agregado_va_al_turno_en_marcha() {
        for acepta in [true, false] {
            let mut t = Traductor::nuevo(pedido(Modo::Auto));
            t.abrir();
            assert!(t.agregar("7", "antes de abrir").is_empty());
            t.leer(&json!({"id": 1, "result": {"config": {}}}));
            t.leer(&hilo_abierto());
            t.leer(&json!({"id": 3, "result": {"turn": {"id": "t1"}}}));
            let va = t.agregar("7", "que diga la fecha");
            assert_eq!((&va[0]["method"], &va[0]["params"]["expectedTurnId"]), (&json!("turn/steer"), &json!("t1")));
            assert!(t.agregar("8", "otro").is_empty(), "de a uno");
            let respuesta = if acepta {
                json!({"id": va[0]["id"], "result": {"turnId": "t1"}})
            } else {
                json!({"id": va[0]["id"], "error": {"message": "no active turn to steer"}})
            };
            let esperado = if acepta { EventoMotor::Agregado("7".into()) } else { EventoMotor::NoAgregado("7".into()) };
            assert_eq!(t.leer(&respuesta).eventos, [esperado]);
            t.interrumpir();
            assert!(t.agregar("9", "tarde").is_empty());
        }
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
        let suya = std::env::var("CODEX_HOME").expect("usaría tu cuenta");
        let config = std::fs::read_to_string(std::path::Path::new(&suya).join("config.toml")).unwrap();
        assert!(config.contains("127.0.0.1:11434"), "usaría tu cuenta");
        let _turno = de_mentira::TURNO.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        de_mentira::encender();
        let motor = MotorCodex { aislamiento: Arc::new(crate::encerrada::pruebas::Nada) };
        for al_final in [false, true] {
            let carpeta = de_mentira::proyecto();
            de_mentira::recibido();
            let pedido =
                de_mentira::pedido(carpeta.path(), Modo::SinFreno, r#"usa exec_command {"cmd": "sleep 2; echo ya"}"#);
            revisar_agregado(&de_mentira::turno_agregando(&motor, pedido, al_final), al_final);
        }
    }
}
