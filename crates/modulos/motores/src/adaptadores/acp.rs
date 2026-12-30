//! Agent Client Protocol (JSON-RPC por líneas), que hablan Antigravity, OpenCode y Copilot. Lo que cambia entre ellas va en
//! su `Dialecto`.
//! Formato: <https://agentclientprotocol.com/protocol/v1/>

use super::usos::{Cual, PRINCIPAL, Usos, de_malacate, skill_de};
use super::{es_limite, imagenes, leidos_por, texto_de};
use crate::proceso::AVISO;
use crate::sesion::{Paso, Traductor as Formato};
use contratos::motores::*;
use contratos::permisos::{Accion, Modo};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Cuántas veces seguidas puede fallar el servicio de la IA antes de cortar el turno.
const INTENTOS: u32 = 3;
/// Con este nombre se recuerda cómo llamó la CLI a la herramienta al anunciarla: el título cambia después.
pub(crate) const HERRAMIENTA: &str = "malacate_herramienta";

/// Con este, que ya se le contó a la persona.
const DICHA: &str = "malacate_dicha";

/// Una carpeta para lo que se le da a la CLI en un turno. Se borra con ella.
pub(crate) struct Pasajera(pub PathBuf);

impl Pasajera {
    pub fn nueva() -> Result<Self, ErrorMotor> {
        static VEZ: AtomicU64 = AtomicU64::new(0);
        let vez = VEZ.fetch_add(1, Ordering::Relaxed);
        let hora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos();
        let carpeta = std::env::temp_dir().join(format!("malacate-{}-{vez}-{hora}", std::process::id()));
        // `create`, no `create_dir_all`: si ya existe la puso otro.
        #[cfg_attr(not(unix), expect(unused_mut))]
        let mut como = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut como, 0o700);
        como.create(&carpeta).map_err(|e| ErrorMotor::Falla(format!("No pude preparar el turno: {e}")))?;
        nucleo::ruta_real(&carpeta).map(Self).map_err(|e| ErrorMotor::Falla(format!("No pude preparar el turno: {e}")))
    }

    pub fn poner(&self, nombre: &str, dice: &str) -> Result<PathBuf, ErrorMotor> {
        let ruta = self.0.join(nombre);
        std::fs::write(&ruta, dice).map_err(|e| ErrorMotor::Falla(format!("No pude preparar el turno: {e}")))?;
        Ok(ruta)
    }
}

impl Drop for Pasajera {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Lo propio de una CLI.
pub(crate) struct Dialecto {
    pub nombre: &'static str,
    pub argumentos: fn(&Pedido) -> Vec<String>,
    /// Con qué nombre fija cada modo.
    pub modo: fn(Modo) -> &'static str,
    /// Cualquier duda da `Desconocida`: el título lo puede escribir la IA y nunca se usa como comando.
    pub traducir: fn(&Value, &Pedido) -> Accion,
    /// `servidor/herramienta`, si es de un servidor MCP.
    pub conector: fn(&Value, &Pedido) -> Option<String>,
    /// La skill que carga, si la CLI tiene una herramienta para eso.
    pub skill: fn(&Value) -> Option<String>,
    /// Sin el modelo.
    pub consumo: fn(&Value) -> Consumo,
    /// Si ese texto no es de la IA: la CLI cuenta así que algo falló.
    pub es_fallo: fn(&Value) -> bool,
    /// Lo que dice una línea de su salida de errores. `None`: no hace falta leerla.
    pub aviso: Option<fn(&str) -> Option<Aviso>>,
    /// Qué hace una acción, en una línea. `None`: basta con el título que le puso la CLI.
    pub describir: Option<fn(&Value, &Pedido) -> String>,
    /// Un modo que tiene que ofrecer: es la prueba de que lo que puso Malacate está puesto.
    pub exige: Option<&'static str>,
}

/// Lo que la CLI, o lo que Malacate le puso, cuenta aparte.
pub(crate) enum Aviso {
    /// Falló el servicio de la IA y lo va a reintentar.
    Fallo(String),
    /// Lo que gastó una respuesta, por su id.
    Gasto(String, Consumo),
}

fn con_su_causa(detalle: String) -> EventoMotor {
    if es_limite(&detalle) { EventoMotor::Limite { reinicio: None, detalle } } else { EventoMotor::Error(detalle) }
}

pub(crate) fn textos<'a>(entrada: &'a Value, claves: &[&str]) -> Vec<&'a str> {
    let mut hallados: Vec<&str> =
        claves.iter().filter_map(|c| entrada[*c].as_str()).filter(|t| !t.is_empty()).collect();
    hallados.dedup();
    hallados
}

pub(crate) fn rutas_de(llamada: &Value) -> Vec<PathBuf> {
    let mut rutas: Vec<PathBuf> = Vec::new();
    let lista = |campo: &str| llamada[campo].as_array().into_iter().flatten().filter_map(|x| x["path"].as_str());
    let claves = [
        "path",
        "file_path",
        "filePath",
        "filepath",
        "fileName",
        "AbsolutePath",
        "TargetFile",
        "DirectoryPath",
        "SearchPath",
    ];
    for ruta in lista("locations").chain(lista("content")).chain(textos(&llamada["rawInput"], &claves)) {
        if !rutas.iter().any(|r| r.as_os_str() == ruta) {
            rutas.push(ruta.into());
        }
    }
    rutas
}

/// Cuánto se espera el anuncio de una acción que ya pidió permiso.
const SIN_ANUNCIO: Duration = Duration::from_millis(500);

/// En qué va la conversación; cada paso espera la respuesta del anterior.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
enum Estado {
    Iniciando,
    Abriendo,
    Modo,
    Modelo,
    Esfuerzo,
    Turno,
    Fin,
}

const SIN_VER: &str = "\n\n(La persona mandó imágenes con este mensaje y tú no puedes verlas. Si hacen falta, díselo y pide que te \
    las describa.)";

pub(crate) struct Traductor {
    dialecto: &'static Dialecto,
    pedido: Pedido,
    estado: Estado,
    /// Id de la petición nuestra que falta responder.
    esperando: u64,
    sesion: String,
    opciones: Value,
    modos: Value,
    modo_actual: Option<String>,
    modelo_actual: Option<String>,
    llamadas: HashMap<String, Map<String, Value>>,
    /// Id que ve la app, id JSON-RPC y opciones ofrecidas.
    permisos: Vec<(String, Value, Value)>,
    /// Pedidos antes de que la CLI anunciara la acción: aún no se sabe qué hace.
    adelantados: Vec<Value>,
    consumo: Option<Consumo>,
    /// Lo de cada respuesta, si la CLI lo cuenta una por una.
    gastos: Vec<(String, Consumo)>,
    /// La última en que la IA dijo algo.
    ultima: String,
    interrumpido: bool,
    falta_sesion: bool,
    ve_imagenes: bool,
    usos: Usos,
    /// Un fallo que la CLI contó como si lo dijera la IA.
    dicho: Option<String>,
    /// Fallos seguidos que la CLI reintenta sin avisar.
    fallos: u32,
    /// Además de los del dialecto.
    pub argumentos: Vec<String>,
    /// Lo que se borra al terminar.
    pub suyo: Option<Pasajera>,
}

fn sumar(suma: &mut Consumo, otro: &Consumo) {
    let mas = |a: &mut Option<u64>, b: Option<u64>| *a = a.map_or(b, |a| Some(a + b.unwrap_or(0)));
    mas(&mut suma.entrada_nueva, otro.entrada_nueva);
    mas(&mut suma.cache_leida, otro.cache_leida);
    mas(&mut suma.cache_escrita, otro.cache_escrita);
    mas(&mut suma.salida, otro.salida);
    mas(&mut suma.razonamiento, otro.razonamiento);
}

fn pedir(id: u64, metodo: &str, parametros: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": metodo, "params": parametros})
}

fn contestar(id: &Value, resultado: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": resultado})
}

fn cancelado(id: &Value) -> Value {
    contestar(id, json!({"outcome": {"outcome": "cancelled"}}))
}

impl Traductor {
    pub fn nuevo(dialecto: &'static Dialecto, pedido: Pedido) -> Self {
        Self {
            dialecto,
            pedido,
            estado: Estado::Iniciando,
            esperando: 1,
            sesion: String::new(),
            opciones: Value::Null,
            modos: Value::Null,
            modo_actual: None,
            modelo_actual: None,
            llamadas: HashMap::new(),
            permisos: Vec::new(),
            adelantados: Vec::new(),
            consumo: None,
            interrumpido: false,
            falta_sesion: false,
            ve_imagenes: false,
            usos: Usos::default(),
            dicho: None,
            fallos: 0,
            gastos: Vec::new(),
            ultima: String::new(),
            argumentos: Vec::new(),
            suyo: None,
        }
    }

    fn modo_pedido(&self) -> &'static str {
        (self.dialecto.modo)(self.pedido.modo)
    }

    fn opcion(&self, categoria: &str) -> Option<&Value> {
        self.opciones.as_array()?.iter().find(|o| o["category"] == categoria || o["id"] == categoria)
    }

    fn ofrece_modo(&self, modo: &str) -> bool {
        let en = |lista: &Value, campo: &str| lista.as_array().is_some_and(|m| m.iter().any(|m| m[campo] == modo));
        en(&self.modos["availableModes"], "id") || self.opcion("mode").is_some_and(|o| en(&o["options"], "value"))
    }

    fn cambiar(&self, categoria: &str, valor: &str) -> Result<Value, String> {
        let ofrece = |o: &&Value| {
            o["options"].as_array().into_iter().flatten().any(|v| {
                v["value"] == valor || v["options"].as_array().into_iter().flatten().any(|g| g["value"] == valor)
            })
        };
        let opcion = self
            .opcion(categoria)
            .filter(ofrece)
            .ok_or_else(|| format!("{} no ofrece «{valor}» ({categoria})", self.dialecto.nombre))?;
        Ok(pedir(
            self.esperando,
            "session/set_config_option",
            json!({"sessionId": self.sesion, "configId": opcion["id"], "value": valor}),
        ))
    }

    /// El siguiente mensaje hacia el turno. Nada se envía sin el modo, modelo y esfuerzo pedidos.
    fn avanzar(&mut self) -> Result<Value, String> {
        if self.interrumpido {
            return Err("Interrumpido".into());
        }
        self.esperando += 1;
        if let Some(exige) = self.dialecto.exige
            && !self.ofrece_modo(exige)
        {
            return Err(format!("{} no cargó el filtro de Malacate, y sin él no se abre", self.dialecto.nombre));
        }
        let modo = self.modo_pedido();
        if self.modo_actual.as_deref() != Some(modo) {
            let sin_modo = || format!("No pude fijar el modo de permisos en {}", self.dialecto.nombre);
            if self.estado >= Estado::Modo {
                return Err(sin_modo());
            }
            self.estado = Estado::Modo;
            if self.opcion("mode").is_some() {
                return self.cambiar("mode", modo);
            }
            if !self.ofrece_modo(modo) {
                return Err(sin_modo());
            }
            return Ok(pedir(self.esperando, "session/set_mode", json!({"sessionId": self.sesion, "modeId": modo})));
        }
        if self.estado < Estado::Modelo
            && let Some(modelo) = self.pedido.modelo.clone()
        {
            self.estado = Estado::Modelo;
            return self.cambiar("model", &modelo);
        }
        if self.estado < Estado::Esfuerzo
            && let Some(esfuerzo) = self.pedido.esfuerzo.clone()
        {
            self.estado = Estado::Esfuerzo;
            return self.cambiar("thought_level", &esfuerzo);
        }
        self.estado = Estado::Turno;
        let mut mensaje = self.pedido.mensaje.clone();
        let mut entrada = Vec::new();
        if self.ve_imagenes {
            let bloque = |(tipo, datos)| json!({"type": "image", "mimeType": tipo, "data": datos});
            entrada.extend(imagenes(&self.pedido.imagenes).into_iter().map(bloque));
        } else if !self.pedido.imagenes.is_empty() {
            mensaje.push_str(SIN_VER);
        }
        entrada.push(json!({"type": "text", "text": mensaje}));
        Ok(pedir(self.esperando, "session/prompt", json!({"sessionId": self.sesion, "prompt": entrada})))
    }

    fn abrir_sesion(&mut self, inicio: &Value) -> Result<Value, String> {
        if inicio["protocolVersion"] != 1 {
            return Err(format!("Esta versión de {} habla otro protocolo", self.dialecto.nombre));
        }
        let servidores: Vec<Value> = self
            .pedido
            .ayudantes
            .iter()
            .map(|a| json!({"name": a.nombre, "command": a.programa, "args": a.argumentos, "env": []}))
            .collect();
        let mut parametros = json!({"cwd": self.pedido.carpeta, "mcpServers": servidores});
        let puede = &inicio["agentCapabilities"];
        self.ve_imagenes = puede["promptCapabilities"]["image"] == true;
        let metodo = match &self.pedido.sesion_previa {
            None => "session/new",
            Some(previa) => {
                parametros["sessionId"] = json!(previa);
                // Retomar no repite el historial; cargar sí.
                if !puede["sessionCapabilities"]["resume"].is_null() {
                    "session/resume"
                } else if puede["loadSession"] == true {
                    "session/load"
                } else {
                    return Err(format!("Esta versión de {} no puede retomar conversaciones", self.dialecto.nombre));
                }
            }
        };
        self.estado = Estado::Abriendo;
        self.esperando += 1;
        Ok(pedir(self.esperando, metodo, parametros))
    }

    fn leer_opciones(&mut self, resultado: &Value) {
        if resultado["configOptions"].is_array() {
            self.opciones = resultado["configOptions"].clone();
            if let Some(modo) = self.opcion("mode").and_then(|o| o["currentValue"].as_str()) {
                self.modo_actual = Some(modo.to_string());
            }
        }
    }

    fn respuesta(&mut self, mensaje: &Value) -> Paso {
        if mensaje["id"].as_u64() != Some(self.esperando) || self.estado == Estado::Fin {
            return Paso::default();
        }
        if !mensaje["error"].is_null() {
            return self.fallo(&mensaje["error"]);
        }
        let resultado = &mensaje["result"];
        let siguiente = match self.estado {
            Estado::Iniciando => self.abrir_sesion(resultado),
            Estado::Turno => {
                self.anotar_consumo(&resultado["usage"]);
                let evento = match resultado["stopReason"].as_str() {
                    Some("end_turn") if self.dicho.is_some() => con_su_causa(self.dicho.take().unwrap_or_default()),
                    Some("end_turn") => EventoMotor::Fin,
                    Some("cancelled") => EventoMotor::Error("Interrumpido".into()),
                    motivo => {
                        let motivo = motivo.unwrap_or("sin motivo");
                        EventoMotor::Error(format!("{} detuvo el turno: {motivo}", self.dialecto.nombre))
                    }
                };
                return Paso { eventos: self.terminar(evento), enviar: Vec::new() };
            }
            Estado::Abriendo => {
                let id = resultado["sessionId"].as_str().or(self.pedido.sesion_previa.as_deref());
                match id.map(str::to_string) {
                    Some(id) => {
                        self.sesion = id;
                        self.modos = resultado["modes"].clone();
                        self.modo_actual = self.modos["currentModeId"].as_str().map(str::to_string);
                        self.leer_opciones(resultado);
                        self.modelo_actual = resultado["models"]["currentModelId"]
                            .as_str()
                            .or_else(|| self.opcion("model").and_then(|o| o["currentValue"].as_str()))
                            .map(str::to_string);
                        self.avanzar()
                    }
                    None => Err(format!("{} no abrió la conversación", self.dialecto.nombre)),
                }
            }
            _ => {
                // `set_mode` responde vacío: que no haya error es la confirmación.
                if self.estado == Estado::Modo
                    && !resultado["configOptions"].is_array()
                    && self.opcion("mode").is_none()
                {
                    self.modo_actual = Some(self.modo_pedido().to_string());
                }
                self.leer_opciones(resultado);
                self.avanzar()
            }
        };
        match siguiente {
            Ok(envio) => {
                // Solo ahora sale el mensaje; antes se abre la conversación y se fijan el modo y el modelo.
                let mut eventos = Vec::new();
                if self.estado == Estado::Turno {
                    eventos.push(EventoMotor::Sesion(self.sesion.clone()));
                    if !self.ve_imagenes && !self.pedido.imagenes.is_empty() {
                        eventos.push(EventoMotor::ImagenesSinVer);
                    }
                }
                Paso { eventos, enviar: vec![envio] }
            }
            Err(detalle) => Paso { eventos: self.terminar(EventoMotor::Error(detalle)), enviar: Vec::new() },
        }
    }

    fn fallo(&mut self, error: &Value) -> Paso {
        let mut detalle = texto_de(&error["message"]);
        if !error["data"].is_null() {
            detalle = format!("{detalle}: {}", texto_de(&error["data"]));
        }
        let evento = if es_limite(&detalle) {
            con_su_causa(detalle)
        } else if error["code"] == -32000 {
            // Código de ACP para «falta autenticarse».
            self.falta_sesion = true;
            EventoMotor::Error(detalle)
        } else {
            EventoMotor::Error(detalle)
        };
        Paso { eventos: self.terminar(evento), enviar: Vec::new() }
    }

    fn terminar(&mut self, evento: EventoMotor) -> Vec<EventoMotor> {
        self.estado = Estado::Fin;
        self.permisos.clear();
        self.adelantados.clear();
        let mut eventos = self.al_cerrar();
        eventos.push(evento);
        eventos
    }

    fn anotar_consumo(&mut self, uso: &Value) {
        let modelo = self.pedido.modelo.clone().or_else(|| self.modelo_actual.clone());
        let consumo = Consumo { modelo, ..(self.dialecto.consumo)(uso) };
        if consumo.entrada_nueva.is_some() || consumo.salida.is_some() {
            self.consumo = Some(consumo);
        }
    }

    /// Lo que la CLI escribió aparte mientras reintenta. Si es un límite no se espera a que se canse.
    fn aviso(&mut self, linea: &str) -> Paso {
        let dicho = self.dialecto.aviso.and_then(|leer| leer(linea)).filter(|_| self.estado == Estado::Turno);
        let detalle = match dicho {
            Some(Aviso::Fallo(detalle)) => detalle,
            Some(Aviso::Gasto(id, gasto)) => {
                self.gastos.retain(|(otra, _)| *otra != id);
                self.gastos.push((id, gasto));
                return Paso::default();
            }
            None => return Paso::default(),
        };
        self.fallos += 1;
        if !es_limite(&detalle) && self.fallos < INTENTOS {
            return Paso::default();
        }
        let enviar = Formato::interrumpir(self);
        Paso { eventos: self.terminar(con_su_causa(detalle)), enviar }
    }

    fn novedad(&mut self, parametros: &Value) -> Paso {
        // Antes del turno solo llega el historial repetido; otra sesión es de un subagente.
        let ajena = parametros["sessionId"].as_str().is_some_and(|s| s != self.sesion);
        if self.estado != Estado::Turno || ajena {
            return Paso::default();
        }
        let dato = &parametros["update"];
        self.fallos = 0;
        let mut eventos = Vec::new();
        let mut enviar = Vec::new();
        match dato["sessionUpdate"].as_str() {
            Some("agent_message_chunk") => {
                self.ultima = texto_de(&dato["messageId"]);
                let texto = dato["content"]["text"].as_str().filter(|t| !t.is_empty());
                self.dicho = texto.filter(|_| (self.dialecto.es_fallo)(dato)).map(String::from);
                if self.dicho.is_none() {
                    eventos.extend(texto.map(|t| EventoMotor::Texto(t.into())));
                }
            }
            Some("tool_call" | "tool_call_update") => {
                eventos = self.accion(dato);
                eventos.extend(self.soltar(|suyo, m| !suyo.sin_anunciar(m)));
            }
            Some("usage_update") => {
                self.anotar_consumo(&dato["_meta"]["antigravity"]["turnUsage"]);
                if let Some(usados) = dato["used"].as_u64() {
                    let ventana = dato["size"].as_u64().filter(|v| *v > 0);
                    eventos.push(EventoMotor::Contexto { usados, ventana });
                }
            }
            Some(cambio @ ("current_mode_update" | "config_option_update")) => {
                let mut opciones = dato["configOptions"].as_array().into_iter().flatten();
                let de_modo = opciones.find(|o| o["id"] == "mode" || o["category"] == "mode");
                let modo = match de_modo {
                    Some(opcion) => opcion["currentValue"].as_str().unwrap_or_default(),
                    None if cambio == "config_option_update" => return Paso::default(),
                    None => dato["currentModeId"].as_str().unwrap_or_default(),
                };
                if modo != self.modo_pedido() && modo != (self.dialecto.modo)(Modo::Plan) {
                    let detalle = format!("{} cambió solo de modo de permisos; detuve el turno", self.dialecto.nombre);
                    enviar = Formato::interrumpir(self);
                    eventos = self.terminar(EventoMotor::Error(detalle));
                }
            }
            _ => {}
        }
        Paso { eventos, enviar }
    }

    /// Junta lo nuevo de una llamada con lo ya sabido de ella.
    fn recordar(&mut self, llamada: &Value) -> Option<(String, Map<String, Value>)> {
        let id = llamada["toolCallId"].as_str()?.to_string();
        let sabido = self.llamadas.entry(id.clone()).or_default();
        for (campo, valor) in llamada.as_object()? {
            match (sabido.get_mut(campo), valor) {
                (_, Value::Null) => {}
                // Al pedir permiso puede repetir solo una parte de lo que ya dijo.
                (Some(Value::Object(antes)), Value::Object(nuevos)) if self.dialecto.describir.is_some() => {
                    antes.extend(nuevos.iter().map(|(c, v)| (c.clone(), v.clone())));
                }
                (Some(_), Value::Array(lista)) if self.dialecto.describir.is_some() && lista.is_empty() => {}
                _ => {
                    sabido.insert(campo.clone(), valor.clone());
                }
            }
        }
        if llamada["sessionUpdate"] == "tool_call" {
            let nombre = llamada["title"].clone();
            sabido.entry(HERRAMIENTA).or_insert(nombre);
        }
        Some((id, sabido.clone()))
    }

    /// De un conector dice el servidor y la herramienta; una skill se reconoce porque lee su `SKILL.md`. Los tokens solo
    /// los da por turno.
    fn anotar_uso(&mut self, id: &str, llamada: &Value) {
        if let Some(nombre) = (self.dialecto.skill)(llamada) {
            self.usos.usa(PRINCIPAL, id, Cual::nuevo(ClaseDeUso::Skill, &nombre, None), None);
        } else if let Some(nombre) = (self.dialecto.conector)(llamada, &self.pedido) {
            let (servidor, suya) = nombre.split_once('/').unwrap_or((&nombre, ""));
            let (cual, suya) = if self.pedido.ayudantes.as_ref().is_some_and(|a| a.nombre == servidor) {
                de_malacate(suya, &self.pedido.ofrecidas)
            } else {
                (Cual::nuevo(ClaseDeUso::Conector, servidor, None), suya.to_string())
            };
            self.usos.usa(PRINCIPAL, id, cual, Some(&suya));
        } else if llamada["kind"] == "read" {
            let rutas = rutas_de(llamada).into_iter().map(|r| self.pedido.carpeta.join(r));
            if let Some(cual) = rutas.filter_map(|r| skill_de(&r, &self.pedido.skills, true)).next() {
                self.usos.lee_skill(PRINCIPAL, id, cual);
            }
        }
    }

    fn accion(&mut self, dato: &Value) -> Vec<EventoMotor> {
        let termino = |v: Option<&Value>| v.is_some_and(|v| v == "completed" || v == "failed");
        let Some(id) = dato["toolCallId"].as_str() else { return Vec::new() };
        let antes = self.llamadas.get(id);
        if termino(antes.and_then(|l| l.get("status"))) {
            return Vec::new();
        }
        let dicha = antes.is_some_and(|l| l.contains_key(DICHA));
        let Some((id, llamada)) = self.recordar(dato) else { return Vec::new() };
        self.anotar_uso(&id, &Value::Object(llamada.clone()));
        let mut eventos = Vec::new();
        // La que se describe por sus datos los trae después de anunciarse.
        if !dicha && (self.dialecto.describir.is_none() || llamada.get("status").is_none_or(|s| s != "pending")) {
            let titulo = || llamada.get("title").or_else(|| llamada.get("kind")).and_then(Value::as_str);
            let que = match self.dialecto.describir {
                Some(describir) => describir(&Value::Object(llamada.clone()), &self.pedido),
                None => titulo().unwrap_or("acción").to_string(),
            };
            eventos.push(EventoMotor::AccionInicia { id: id.clone(), que });
            if let Some(sabido) = self.llamadas.get_mut(&id) {
                sabido.insert(DICHA.into(), true.into());
            }
        }
        if termino(llamada.get("status")) {
            let contenido: Vec<&str> = llamada
                .get("content")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|c| c["content"]["text"].as_str())
                .collect();
            let salida = if contenido.is_empty() {
                llamada.get("rawOutput").map(texto_de).unwrap_or_default()
            } else {
                contenido.join("\n")
            };
            let bien = llamada["status"] == "completed";
            self.usos.termina(&id, bien);
            eventos.push(EventoMotor::AccionTermina { id, bien, salida });
            let rutas = match (self.dialecto.traducir)(&Value::Object(llamada), &self.pedido) {
                Accion::Leer { rutas } => rutas,
                Accion::Ejecutar { comando, .. } => leidos_por(&comando),
                _ => Vec::new(),
            };
            eventos.extend((bien && !rutas.is_empty()).then_some(EventoMotor::Leyo { rutas, sola: false }));
        }
        eventos
    }

    fn peticion(&mut self, mensaje: &Value) -> Paso {
        let id = &mensaje["id"];
        if mensaje["method"] != "session/request_permission" {
            let error = json!({"code": -32601, "message": "Malacate no ofrece este método"});
            return Paso { eventos: Vec::new(), enviar: vec![json!({"jsonrpc": "2.0", "id": id, "error": error})] };
        }
        if self.estado != Estado::Turno || self.interrumpido {
            return Paso { eventos: Vec::new(), enviar: vec![cancelado(id)] };
        }
        if self.sin_anunciar(mensaje) {
            self.adelantados.push(mensaje.clone());
            return Paso::default();
        }
        Paso { eventos: vec![self.pedir_permiso(mensaje)], enviar: Vec::new() }
    }

    fn sin_anunciar(&self, mensaje: &Value) -> bool {
        let parametros = &mensaje["params"];
        let suya = parametros["sessionId"].as_str().is_none_or(|s| s == self.sesion);
        let id = parametros["toolCall"]["toolCallId"].as_str();
        let dicha = id.and_then(|id| self.llamadas.get(id)).is_some_and(|l| l.contains_key(DICHA));
        self.dialecto.describir.is_some() && suya && id.is_some() && !dicha
    }

    fn soltar(&mut self, ya: impl Fn(&Self, &Value) -> bool) -> Vec<EventoMotor> {
        let (listos, faltan): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.adelantados).into_iter().partition(|m| ya(self, m));
        self.adelantados = faltan;
        listos.iter().map(|m| self.pedir_permiso(m)).collect()
    }

    fn pedir_permiso(&mut self, mensaje: &Value) -> EventoMotor {
        let id = &mensaje["id"];
        let parametros = &mensaje["params"];
        let llamada = &parametros["toolCall"];
        // Un id repetido por un subagente, o de una acción ya terminada, no hereda lo que se sabía.
        let ajena = parametros["sessionId"].as_str().is_some_and(|s| s != self.sesion);
        let previa = llamada["toolCallId"].as_str().and_then(|id| self.llamadas.get(id)).and_then(|l| l.get("status"));
        let vencida = previa.is_some_and(|s| s == "completed" || s == "failed");
        let recordada = if ajena || vencida { None } else { self.recordar(llamada) };
        let llamada = recordada.map(|(_, l)| Value::Object(l)).unwrap_or_else(|| llamada.clone());
        let clave = id.to_string();
        self.permisos.push((clave.clone(), id.clone(), parametros["options"].clone()));
        EventoMotor::Permiso(SolicitudPermiso { id: clave, accion: (self.dialecto.traducir)(&llamada, &self.pedido) })
    }
}

impl Formato for Traductor {
    fn falta_sesion(&self) -> bool {
        self.falta_sesion
    }
    fn argumentos(&self) -> Vec<String> {
        let mut todos = (self.dialecto.argumentos)(&self.pedido);
        todos.extend(self.argumentos.iter().cloned());
        todos
    }

    fn quiere_avisos(&self) -> bool {
        self.dialecto.aviso.is_some()
    }

    fn abrir(&mut self) -> Vec<Value> {
        // Sin capacidades de archivos ni terminal: la CLI usa las suyas y pide permiso.
        vec![pedir(self.esperando, "initialize", json!({"protocolVersion": 1, "clientCapabilities": {}}))]
    }

    fn leer(&mut self, mensaje: &Value) -> Paso {
        if let Some(linea) = mensaje[AVISO].as_str() {
            return self.aviso(linea);
        }
        match mensaje["method"].as_str() {
            Some("session/update") if mensaje["id"].is_null() => self.novedad(&mensaje["params"]),
            Some(_) if !mensaje["id"].is_null() => self.peticion(mensaje),
            Some(_) => Paso::default(),
            None => self.respuesta(mensaje),
        }
    }

    fn responder(&mut self, permiso: &str, decision: &Decision) -> Vec<Value> {
        let Some(posicion) = self.permisos.iter().position(|(clave, ..)| clave == permiso) else {
            return Vec::new();
        };
        let (_, id, opciones) = self.permisos.remove(posicion);
        let tipo = if *decision == Decision::Permitir { "allow_once" } else { "reject_once" };
        let mut validas = opciones.as_array().into_iter().flatten().filter(|o| o["kind"] == tipo);
        // Varias de «permitir una vez» son respuestas a una pregunta, no un sí.
        match (validas.next(), validas.next()) {
            (Some(opcion), None) => {
                vec![contestar(&id, json!({"outcome": {"outcome": "selected", "optionId": opcion["optionId"]}}))]
            }
            _ => vec![cancelado(&id)],
        }
    }

    fn interrumpir(&mut self) -> Vec<Value> {
        if self.estado == Estado::Fin {
            return Vec::new();
        }
        self.interrumpido = true;
        if self.estado != Estado::Turno {
            return Vec::new();
        }
        let mut mensajes: Vec<Value> = self.permisos.drain(..).map(|(_, id, _)| cancelado(&id)).collect();
        mensajes.extend(self.adelantados.drain(..).map(|m| cancelado(&m["id"])));
        mensajes.push(json!({"jsonrpc": "2.0", "method": "session/cancel", "params": {"sessionId": self.sesion}}));
        mensajes
    }

    /// Si el anuncio no llega se pregunta igual, aunque no se sepa qué es.
    fn en_silencio(&mut self, callada: Duration) -> Vec<EventoMotor> {
        self.soltar(|_, _| callada >= SIN_ANUNCIO)
    }

    fn al_cerrar(&mut self) -> Vec<EventoMotor> {
        let mut gastos = std::mem::take(&mut self.gastos);
        // El de la última puede no haber llegado: es el que viene al terminar.
        if let Some(consumo) = self.consumo.take()
            && !gastos.iter().any(|(id, _)| *id == self.ultima)
        {
            gastos.push((String::new(), consumo));
        }
        let mut juntos: Vec<Consumo> = Vec::new();
        for (_, gasto) in gastos {
            match juntos.iter_mut().find(|c| c.modelo == gasto.modelo) {
                Some(suma) => sumar(suma, &gasto),
                None => juntos.push(gasto),
            }
        }
        juntos.into_iter().map(EventoMotor::Consumo).chain(self.usos.sacar()).collect()
    }
}
