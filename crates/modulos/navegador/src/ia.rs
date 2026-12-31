//! Lo que puede hacer una IA en su página, paso a paso. Ver el ADR 0031.

use crate::local;
use contratos::capacidades::Ofrecida;
use contratos::credenciales::{Credenciales, EstadoBanco, Secreto};
use contratos::delegacion::ESPERA_MAXIMA;
use contratos::navegador::{PaginaDeIa, Ventanas};
use contratos::permisos::{Accion, PasoWeb};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// Va en cada página antes que lo suyo.
pub const AVISOS: &str = include_str!("avisos.js");
const PAGINA: &str = include_str!("pagina.js");
const ENTRAR: &str = include_str!("entrar.js");
const CONECTOR: &str = "Navegador de Malacate";
const PREFIJO: &str = "navegador_";
/// Páginas abiertas a la vez en toda la app.
const VENTANAS: usize = 3;
/// Lo que se entrega de una página, en caracteres: tras un paso, y al leerla a propósito.
const CORTO: usize = 5_000;
const ENTERO: usize = 20_000;
const CAMPOS: usize = 20;
const TEXTO: usize = 10_000;
/// Que una página acabe de moverse tras pulsar algo.
const CALMA: Duration = Duration::from_millis(350);
const CARGA: Duration = Duration::from_secs(15);
/// Fuera de este equipo, un enlace así también se pregunta: hay sitios que borran o compran con un enlace.
const DELICADO: [&str; 24] = [
    "elimin", "borra", "delet", "remov", "cancel", "compr", "buy", "pag", "pay", "checkout", "orden", "order",
    "public", "publish", "post", "envi", "send", "confirm", "acept", "accept", "salir", "logout", "signout", "unsub",
];

type R<T> = Result<T, String>;

#[derive(Default)]
struct Hoja {
    /// Hay un turno que la puede usar.
    activa: bool,
    tomada: bool,
    /// Los sitios de internet que la persona dejó abrir. Los de este equipo no están aquí.
    sitios: HashSet<String>,
    ultimo: Option<String>,
    /// A dónde quiso ir la página y no se le dejó.
    detenida: Option<String>,
    /// Las contraseñas que Malacate escribió aquí: se tapan en todo lo que diga la página. Se van con la ventana.
    escritas: Vec<Secreto>,
}

#[derive(Default)]
pub struct DeIa {
    ventanas: OnceLock<Arc<dyn Ventanas>>,
    banco: OnceLock<Arc<dyn Credenciales>>,
    hojas: Mutex<HashMap<i64, Hoja>>,
    cambio: Condvar,
}

/// Una dirección que se puede abrir: su sitio, si es de este equipo y cómo se escribe.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Destino {
    sitio: String,
    propio: bool,
    /// Como lo dice la propia página: `https://ejemplo.com`.
    origen: String,
    direccion: String,
}

/// En internet solo `https` y con nombre: un número o un nombre sin punto suele ser un aparato de la red de casa.
fn destino(texto: &str) -> R<Destino> {
    if let Ok(direccion) = local(texto) {
        let sitio = direccion.split('/').nth(2).unwrap_or_default().to_string();
        let origen = direccion.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
        return Ok(Destino { sitio, propio: true, origen, direccion });
    }
    let mal = || "Solo se abren páginas de este equipo o direcciones https:// de internet.".to_string();
    let texto = texto.trim();
    let resto = texto.get(..8).filter(|e| e.eq_ignore_ascii_case("https://")).map(|_| &texto[8..]).ok_or_else(mal)?;
    if texto.len() > 2000 || !texto.chars().all(|c| c.is_ascii_graphic()) || resto.contains('\\') {
        return Err(mal());
    }
    let corte = resto.find(['/', '?', '#']).unwrap_or(resto.len());
    let (lugar, ruta) = resto.split_at(corte);
    let lugar = lugar.to_ascii_lowercase();
    let nombre = lugar.strip_suffix(":443").unwrap_or(&lugar);
    let partes: Vec<&str> = nombre.split('.').collect();
    let bien =
        |p: &&str| !p.is_empty() && !p.starts_with('-') && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let final_ = partes.last().copied().unwrap_or_default();
    let de_casa = ["local", "localhost", "internal", "lan", "home", "arpa", "onion"].contains(&final_);
    if partes.len() < 2 || !partes.iter().all(bien) || de_casa || !final_.starts_with(|c: char| c.is_ascii_alphabetic())
    {
        return Err(mal());
    }
    let barra = if ruta.starts_with('/') { "" } else { "/" };
    let origen = format!("https://{nombre}");
    Ok(Destino { sitio: nombre.into(), propio: false, direccion: format!("{origen}{barra}{ruta}"), origen })
}

/// Como lo escribe una persona: con o sin `https://`.
pub fn sitio(texto: &str) -> Option<String> {
    let texto = texto.trim();
    destino(texto).or_else(|_| destino(&format!("https://{texto}"))).ok().map(|d| d.sitio)
}

/// Como viaja en una dirección.
fn en_direccion(texto: &str, seguras: &[u8]) -> String {
    let letra = |b: u8| match b {
        b if b.is_ascii_alphanumeric() || seguras.contains(&b) => char::from(b).to_string(),
        b => format!("%{b:02X}"),
    };
    texto.bytes().map(letra).collect()
}

/// Quita del texto cada contraseña, también como queda en una dirección o con los espacios juntos.
fn sin_claves(texto: &str, claves: &[Secreto]) -> String {
    let mut texto = texto.to_string();
    for clave in claves.iter().map(Secreto::leer) {
        let formas = [
            clave.to_string(),
            una_linea(clave),
            en_direccion(clave, b"-_.!~*'()"),
            en_direccion(clave, b"-_.*").replace("%20", "+"),
        ];
        for forma in formas.iter().filter(|f| !f.is_empty()) {
            texto = texto.replace(forma, "[contraseña]");
        }
    }
    texto
}

fn tapar_en(dato: &mut Value, claves: &[Secreto]) {
    match dato {
        Value::String(t) => *t = sin_claves(t, claves),
        Value::Array(l) => l.iter_mut().for_each(|d| tapar_en(d, claves)),
        Value::Object(o) => o.values_mut().for_each(|d| tapar_en(d, claves)),
        _ => {}
    }
}

/// `ejemplo.com` y `www.ejemplo.com` son el mismo sitio.
fn sin_www(sitio: &str) -> &str {
    sitio.strip_prefix("www.").unwrap_or(sitio)
}

fn una_linea(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn numero(datos: &Value, clave: &str) -> R<u64> {
    datos[clave]
        .as_u64()
        .filter(|n| (1..=1000).contains(n))
        .ok_or(format!("Falta «{clave}»: el número entre corchetes"))
}

/// El enlace lleva a otra página del mismo sitio y no suena a que haga algo.
fn es_paseo(elemento: &Value, aqui: &Destino) -> bool {
    let Some(lleva) = elemento["destino"].as_str() else { return false };
    let suena = format!("{} {lleva}", elemento["nombre"].as_str().unwrap_or_default()).to_lowercase();
    destino(lleva).is_ok_and(|d| d.propio == aqui.propio && sin_www(&d.sitio) == sin_www(&aqui.sitio))
        && !DELICADO.iter().any(|p| suena.contains(p))
}

fn nombrar(elemento: &Value) -> String {
    let dato = |clave: &str| una_linea(elemento[clave].as_str().unwrap_or_default());
    let lleva = elemento["destino"].as_str().map(|d| format!(" → {}", una_linea(d))).unwrap_or_default();
    format!("{} «{}»{lleva}", dato("clase"), dato("nombre"))
}

struct Campo {
    numero: u64,
    texto: String,
}

fn campos(datos: &Value) -> R<Vec<Campo>> {
    let lista = datos["campos"].as_array().filter(|l| (1..=CAMPOS).contains(&l.len()));
    let lista = lista.ok_or(format!("Falta «campos»: de 1 a {CAMPOS}, cada uno con «elemento» y «texto»"))?;
    let campo = |c: &Value| {
        let texto = c["texto"].as_str().filter(|t| t.chars().count() <= TEXTO).ok_or("Cada campo lleva su «texto»")?;
        Ok(Campo { numero: numero(c, "elemento")?, texto: texto.into() })
    };
    lista.iter().map(campo).collect()
}

/// El nombre y el momento de una foto.
pub fn captura(datos: &Value) -> R<(String, &'static str)> {
    let nombre = una_linea(datos["nombre"].as_str().unwrap_or_default()).chars().take(80).collect::<String>();
    if nombre.is_empty() {
        return Err("Falta «nombre»: qué se ve".into());
    }
    match datos["momento"].as_str() {
        Some("antes") => Ok((nombre, "antes")),
        Some("despues") => Ok((nombre, "después")),
        _ => Err("«momento» es «antes» o «despues»".into()),
    }
}

impl DeIa {
    /// Con las contraseñas que Malacate escribió a la vista no se toma: en un campo que las muestre quedarían en la imagen.
    pub fn foto(&self, hilo: i64) -> R<Vec<u8>> {
        self.aqui(hilo)?;
        if self.hojas().get(&hilo).is_some_and(|h| !h.escritas.is_empty()) {
            return Err("Aquí se inició sesión con una contraseña guardada: de esta página no se guardan fotos.".into());
        }
        self.ventanas()?.foto(hilo)
    }

    pub fn conectar(&self, ventanas: Arc<dyn Ventanas>) {
        let _ = self.ventanas.set(ventanas);
    }

    pub fn con_banco(&self, banco: Arc<dyn Credenciales>) {
        let _ = self.banco.set(banco);
    }

    fn tapado(&self, hilo: i64, texto: &str) -> String {
        self.hojas().get(&hilo).map_or_else(|| texto.into(), |h| sin_claves(texto, &h.escritas))
    }

    fn hojas(&self) -> MutexGuard<'_, HashMap<i64, Hoja>> {
        self.hojas.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ventanas(&self) -> R<&Arc<dyn Ventanas>> {
        self.ventanas.get().ok_or("Aquí no hay navegador.".into())
    }

    pub fn empezar(&self, hilo: i64) -> Vec<Ofrecida> {
        if self.ventanas.get().is_none() {
            return Vec::new();
        }
        self.hojas().entry(hilo).or_default().activa = true;
        let texto = |que: &str| json!({"type": "string", "description": que});
        let entero = |que: &str| json!({"type": "integer", "minimum": 1, "description": que});
        let objeto = |propiedades: Value, faltan: &[&str]| {
            json!({"type": "object", "properties": propiedades, "required": faltan}).to_string()
        };
        let herramienta = |nombre: &str, detalle: &str, entrada: String| Ofrecida {
            clave: format!("{PREFIJO}{nombre}"),
            conector: CONECTOR.into(),
            herramienta: nombre.into(),
            detalle: detalle.into(),
            entrada,
        };
        let campo = json!({"type": "object", "required": ["elemento", "texto"], "properties": {
            "elemento": entero("El número entre corchetes"), "texto": texto("Lo que debe quedar escrito"),
        }});
        let mut todas = vec![
            herramienta(
                "abrir",
                "Abre una página en una ventana que la persona ve, sin sus sesiones ni sus contraseñas. Las de este \
                 equipo, como http://localhost:3000, se abren sin preguntar; un sitio de internet lo aprueba la \
                 persona. Devuelve el texto de la página con sus elementos numerados entre corchetes.",
                objeto(json!({"direccion": texto("La dirección completa")}), &["direccion"]),
            ),
            herramienta(
                "leer",
                "Lee otra vez la página abierta, completa. Úsala si cambió o si lo que tienes está cortado.",
                objeto(json!({"desde": entero("Desde qué letra, si ya leíste la primera parte")}), &[]),
            ),
            herramienta(
                "pulsar",
                "Pulsa un elemento de la última lectura. Fuera de este equipo la persona aprueba cada vez, salvo los \
                 enlaces del mismo sitio.",
                objeto(json!({"elemento": entero("El número entre corchetes")}), &["elemento"]),
            ),
            herramienta(
                "escribir",
                "Escribe en uno o varios campos de la última lectura, o elige en una lista. Llénalos todos en una \
                 llamada. Nunca contraseñas, códigos ni tarjetas: eso lo escribe la persona, o «entrar» si la tienes.",
                objeto(
                    json!({
                        "campos": {"type": "array", "minItems": 1, "maxItems": CAMPOS, "items": campo},
                        "enviar": {"type": "boolean", "description": "true para pulsar Enter al final"},
                    }),
                    &["campos"],
                ),
            ),
        ];
        todas.push(herramienta(
            "capturar",
            "Guarda una foto de la página abierta para que la persona compare. Si tu trabajo cambia algo que se ve, \
             tómala antes de cambiarlo y otra vez al terminar, en la misma pantalla y con el mismo nombre. No te \
             devuelve la imagen.",
            objeto(
                json!({
                    "nombre": texto("Qué se ve, en pocas palabras: Botón de pago"),
                    "momento": {"type": "string", "enum": ["antes", "despues"]},
                }),
                &["nombre", "momento"],
            ),
        ));
        if self.banco.get().is_some_and(|b| b.estado() != EstadoBanco::SinCrear) {
            todas.push(herramienta(
                "entrar",
                "Inicia sesión en la página abierta con una contraseña que la persona tiene guardada. Ella elige con \
                 cuál y Malacate la escribe y la envía: tú nunca la ves. Si la página pide primero el usuario y luego \
                 la contraseña, úsala una vez en cada paso.",
                objeto(json!({}), &[]),
            ));
        }
        todas
    }

    /// Espera a que la persona devuelva el control. Si el turno termina, ya no toca nada.
    fn esperar_control(&self, hilo: i64) -> R<()> {
        let hasta = Instant::now() + ESPERA_MAXIMA / 2;
        let mut hojas = self.hojas();
        loop {
            match hojas.get(&hilo) {
                Some(h) if h.activa && !h.tomada => return Ok(()),
                Some(h) if h.activa => {}
                _ => return Err("El navegador ya no está disponible. Sigue sin él.".into()),
            }
            let queda = hasta.saturating_duration_since(Instant::now());
            if queda.is_zero() {
                return Err("La persona tiene el control de la página. Dile qué te falta y termina tu turno.".into());
            }
            hojas = self.cambio.wait_timeout(hojas, queda).unwrap_or_else(PoisonError::into_inner).0;
        }
    }

    fn correr(&self, hilo: i64, que: &str, datos: &Value) -> R<Value> {
        // Los datos van al final: lo que traigan no puede cambiar el resto del guion.
        let guion = PAGINA.replacen("QUE", que, 1);
        let (antes, despues) = guion.rsplit_once("DATOS").ok_or("Guion roto")?;
        self.contesta(hilo, &format!("{antes}{datos}{despues}"))
    }

    fn contesta(&self, hilo: i64, guion: &str) -> R<Value> {
        let dice = self.ventanas()?.correr(hilo, guion)?;
        let leer = |t: &str| serde_json::from_str::<Value>(t).ok();
        // Según el sistema, el texto llega tal cual o entre comillas.
        let dato = match leer(&dice) {
            Some(Value::String(dentro)) => leer(&dentro),
            otro => otro,
        };
        let mut dato = dato.filter(Value::is_object).ok_or("La página no contestó.")?;
        // Todo lo que sale de la página pasa por aquí.
        if let Some(hoja) = self.hojas().get(&hilo) {
            tapar_en(&mut dato, &hoja.escritas);
        }
        match dato["fallo"].as_str() {
            Some(fallo) => Err(format!("La página falló: {}", una_linea(fallo))),
            None if dato["cambio"] == true => {
                Err("La página cambió desde que la leíste. Léela otra vez antes de seguir.".into())
            }
            None => Ok(dato),
        }
    }

    /// La página de ahora, si es una donde la IA puede estar.
    fn aqui(&self, hilo: i64) -> R<Destino> {
        let direccion = self.ventanas()?.donde(hilo).ok_or("No hay ninguna página abierta. Abre una primero.")?;
        let mut aqui = destino(&direccion).map_err(|_| "No hay ninguna página abierta. Abre una primero.")?;
        if !self.abierto(hilo, &aqui) {
            return Err("Esa página no se abrió con permiso. Pide abrirla.".into());
        }
        // Se guarda y se le dice a la IA.
        aqui.direccion = self.tapado(hilo, &aqui.direccion);
        Ok(aqui)
    }

    fn abierto(&self, hilo: i64, d: &Destino) -> bool {
        d.propio || self.hojas().get(&hilo).is_some_and(|h| h.sitios.contains(sin_www(&d.sitio)))
    }

    /// Con el control, la persona va a donde quiera; la IA no puede seguirla sin pedirlo.
    pub fn deja_ir(&self, hilo: i64, direccion: &str) -> bool {
        if ["about:blank", "about:srcdoc"].contains(&direccion) {
            return true;
        }
        let d = destino(direccion);
        if d.as_ref().is_ok_and(|d| self.abierto(hilo, d)) {
            return true;
        }
        let mut hojas = self.hojas();
        let Some(hoja) = hojas.get_mut(&hilo) else { return false };
        hoja.detenida = Some(direccion.chars().filter(|c| c.is_ascii_graphic()).take(300).collect());
        hoja.tomada && d.is_ok()
    }

    fn elementos(&self, hilo: i64, numeros: &[u64]) -> R<Vec<Value>> {
        let dice = self.correr(hilo, "describir", &json!({"numeros": numeros}))?;
        let suyos = dice["elementos"].as_array().filter(|l| l.len() == numeros.len() && !l.contains(&Value::Null));
        suyos.cloned().ok_or("Ese número no está en la página. Léela otra vez.".into())
    }

    pub fn preparar(&self, hilo: i64, clave: &str, datos: &str) -> R<Accion> {
        self.esperar_control(hilo)?;
        self.accion(hilo, clave, &serde_json::from_str(datos).unwrap_or_default())
    }

    fn accion(&self, hilo: i64, clave: &str, datos: &Value) -> R<Accion> {
        let hacia = |paso, d: Destino, que| Accion::Navegar { paso, sitio: d.sitio, propio: d.propio, que };
        match clave.strip_prefix(PREFIJO).unwrap_or_default() {
            "abrir" => {
                let d = destino(datos["direccion"].as_str().unwrap_or_default())?;
                let que = d.direccion.clone();
                Ok(hacia(PasoWeb::Abrir, d, que))
            }
            "capturar" => {
                captura(datos)?;
                let aqui = self.aqui(hilo)?;
                let que = aqui.direccion.clone();
                Ok(hacia(PasoWeb::Ver, aqui, que))
            }
            "leer" => {
                let aqui = self.aqui(hilo)?;
                let que = aqui.direccion.clone();
                Ok(hacia(PasoWeb::Ver, aqui, que))
            }
            "pulsar" => {
                let aqui = self.aqui(hilo)?;
                let elemento = self.elementos(hilo, &[numero(datos, "elemento")?])?.remove(0);
                let paso = if es_paseo(&elemento, &aqui) { PasoWeb::Ver } else { PasoWeb::Pulsar };
                Ok(hacia(paso, aqui, nombrar(&elemento)))
            }
            "escribir" => {
                let aqui = self.aqui(hilo)?;
                let campos = campos(datos)?;
                let numeros: Vec<u64> = campos.iter().map(|c| c.numero).collect();
                let elementos = self.elementos(hilo, &numeros)?;
                if elementos.iter().any(|e| e["secreto"] == true) {
                    return Err(
                        "Ahí va una contraseña, un código o una tarjeta. Eso lo escribe la persona: pídele que \
                                tome el control de la página."
                            .into(),
                    );
                }
                let mut que: Vec<String> =
                    elementos.iter().zip(&campos).map(|(e, c)| format!("{}: {}", nombrar(e), c.texto)).collect();
                if datos["enviar"] == true {
                    que.push("Y lo envía".into());
                }
                Ok(hacia(PasoWeb::Escribir, aqui, que.join("\n")))
            }
            "entrar" => {
                let aqui = self.aqui(hilo)?;
                if self.banco.get().is_none_or(|b| b.es_de_dinero(&aqui.sitio)) {
                    return Err("En sitios de dinero entra la persona: pídele que tome el control de la página.".into());
                }
                let visto = self.entrada(hilo, &aqui, json!({"hacer": "buscar"}))?;
                let usuario = visto["usuario"].as_str().map(|n| format!("Usuario, en «{}»", una_linea(n)));
                let clave = (visto["clave"] == true).then(|| "Contraseña".to_string());
                let que: Vec<String> = usuario.into_iter().chain(clave).collect();
                Ok(hacia(PasoWeb::Entrar, aqui, que.join("\n")))
            }
            _ => Err("No existe esa herramienta".into()),
        }
    }

    /// El origen lo comprueba la propia página antes de tocar nada: pudo irse a otra entre una cosa y otra.
    fn entrada(&self, hilo: i64, aqui: &Destino, mut datos: Value) -> R<Value> {
        datos["origen"] = aqui.origen.clone().into();
        let (antes, despues) = ENTRAR.split_once("DATOS").ok_or("Guion roto")?;
        // El guion y los datos llevan la contraseña: se borran al acabar, haya salido bien o no.
        let guion = Secreto::nuevo(format!("{antes}{datos}{despues}"));
        if let Value::String(clave) = datos["clave"].take() {
            drop(Secreto::nuevo(clave));
        }
        let dice = self.contesta(hilo, guion.leer())?;
        dice["por"].as_str().map_or(Ok(dice.clone()), |por| Err(una_linea(por)))
    }

    fn entrar(&self, hilo: i64, sitio: &str) -> R<()> {
        let aqui = self.aqui(hilo)?;
        let visto = self.entrada(hilo, &aqui, json!({"hacer": "buscar"}))?;
        let entrada = self.banco.get().and_then(|b| b.tomar(hilo, sitio));
        let entrada = entrada.ok_or("La persona no eligió con qué entrar. Pregúntale antes de volver a intentarlo.")?;
        self.anotar(hilo, format!("Malacate entró a {sitio}"));
        let mut datos = json!({"hacer": "entrar", "visto": visto, "usuario": entrada.usuario});
        // La que no hace falta en este paso no se le da a la página.
        if visto["clave"] == true {
            datos["clave"] = entrada.clave.leer().into();
            // Antes de escribirla: desde ese momento la página ya la puede repetir.
            self.hojas().entry(hilo).or_default().escritas.push(entrada.clave);
        }
        self.entrada(hilo, &aqui, datos)?;
        self.calma(hilo);
        // Si la página ya es otra, no hay nada que vaciar.
        let _ = self.correr(hilo, "vaciar", &Value::Null);
        Ok(())
    }

    pub fn usar(&self, hilo: i64, clave: &str, datos: &str, permitida: &Accion) -> R<String> {
        // La persona pudo tomar el control mientras decidía, y la página pudo cambiar.
        self.esperar_control(hilo)?;
        let datos: Value = serde_json::from_str(datos).unwrap_or_default();
        if self.accion(hilo, clave, &datos)? != *permitida {
            return Err("La página cambió mientras se decidía. No se hizo nada: léela otra vez.".into());
        }
        let Accion::Navegar { sitio, propio, que, .. } = permitida else { return Err("No es del navegador".into()) };
        let cual = clave.strip_prefix(PREFIJO).unwrap_or_default();
        match cual {
            "leer" => {
                let desde = datos["desde"].as_u64().unwrap_or(1).max(1) as usize - 1;
                return self.leer(hilo, desde, ENTERO);
            }
            "capturar" => {
                let (nombre, momento) = captura(&datos)?;
                self.anotar(hilo, format!("Tomó una foto: {nombre}"));
                return Ok(format!("Guardada la de {momento}: «{nombre}»."));
            }
            "abrir" => {
                self.lugar(hilo)?;
                if !propio {
                    self.hojas().entry(hilo).or_default().sitios.insert(sin_www(sitio).into());
                }
                self.anotar(hilo, format!("Abrió {que}"));
                self.ventanas()?.ir(hilo, que)?;
                self.rotular(hilo);
            }
            "pulsar" => {
                let n = numero(&datos, "elemento")?;
                let esperado = self.elementos(hilo, &[n])?.remove(0);
                self.anotar(hilo, format!("Pulsó {que}"));
                self.correr(hilo, "pulsar", &json!({"numero": n, "esperado": esperado}))?;
            }
            "entrar" => {
                self.entrar(hilo, sitio)?;
                let leido = self.leer(hilo, 0, CORTO)?;
                return Ok(format!("Malacate escribió lo que eligió la persona y lo envió. Mira si entró.\n\n{leido}"));
            }
            _ => {
                let campos = campos(&datos)?;
                let numeros: Vec<u64> = campos.iter().map(|c| c.numero).collect();
                let elementos = self.elementos(hilo, &numeros)?;
                let llenos: Vec<Value> = (campos.iter().zip(&elementos))
                    .map(|(c, e)| json!({"numero": c.numero, "texto": c.texto, "esperado": e}))
                    .collect();
                self.anotar(
                    hilo,
                    format!("Escribió en {}", elementos.iter().map(nombrar).collect::<Vec<_>>().join(", ")),
                );
                self.correr(hilo, "escribir", &json!({"campos": llenos, "enviar": datos["enviar"] == true}))?;
            }
        }
        self.calma(hilo);
        self.leer(hilo, 0, CORTO)
    }

    /// Una página más, si caben.
    fn lugar(&self, hilo: i64) -> R<()> {
        let ventanas = self.ventanas()?;
        let hilos: Vec<i64> = self.hojas().keys().copied().filter(|h| *h != hilo).collect();
        if hilos.into_iter().filter(|h| ventanas.donde(*h).is_some()).count() >= VENTANAS {
            return Err(format!("Ya hay {VENTANAS} páginas abiertas en otros hilos. La persona tiene que cerrar una."));
        }
        Ok(())
    }

    /// Hasta que la página termine de cargar lo que se acaba de pedir.
    fn calma(&self, hilo: i64) {
        let hasta = Instant::now() + CARGA;
        loop {
            thread::sleep(CALMA);
            let lista = self.correr(hilo, "estado", &Value::Null).is_ok_and(|e| e["lista"] == true);
            if lista || Instant::now() > hasta {
                return;
            }
        }
    }

    fn leer(&self, hilo: i64, desde: usize, tope: usize) -> R<String> {
        self.aqui(hilo)?;
        let dice = self.correr(hilo, "leer", &Value::Null)?;
        let texto = dice["texto"].as_str().unwrap_or_default();
        let todo = texto.chars().count();
        let parte: String = texto.chars().skip(desde).take(tope).collect();
        let hasta = desde + parte.chars().count();
        let mut salida = format!(
            "Página: {}\nTítulo: {}\n",
            una_linea(dice["direccion"].as_str().unwrap_or_default()),
            una_linea(dice["titulo"].as_str().unwrap_or_default())
        );
        for aviso in dice["avisos"].as_array().into_iter().flatten().filter_map(Value::as_str).take(20) {
            salida.push_str(&format!("{}\n", una_linea(aviso)));
        }
        let detenida = self.hojas().get_mut(&hilo).and_then(|h| h.detenida.take());
        if let Some(lugar) = detenida {
            salida.push_str(&format!(
                "Quiso ir a {lugar} y no se le dejó. Si hace falta, usa «abrir» con esa dirección.\n"
            ));
        }
        salida.push('\n');
        salida.push_str(if parte.trim().is_empty() { "(No hay texto a la vista)" } else { &parte });
        if hasta < todo {
            salida
                .push_str(&format!("\n(Sigue: van {hasta} de {todo} letras. Usa «leer» con «desde»: {}.)", hasta + 1));
        }
        // La dirección a la que quiso ir no pasó por la página.
        Ok(self.tapado(hilo, &salida))
    }

    fn anotar(&self, hilo: i64, que: String) {
        if let Some(hoja) = self.hojas().get_mut(&hilo) {
            hoja.ultimo = Some(que.chars().take(300).collect());
        }
    }

    fn rotular(&self, hilo: i64) {
        let tomada = self.hojas().get(&hilo).map(|h| (h.tomada, h.activa));
        let (Some(como), Ok(ventanas)) = (tomada, self.ventanas()) else { return };
        ventanas.rotular(
            hilo,
            match como {
                (true, _) => "Tú tienes el control",
                (_, true) => "La IA maneja esta página",
                _ => "La IA ya terminó aquí",
            },
        );
    }

    pub fn terminar(&self, hilo: i64) {
        let habia = self.hojas().get_mut(&hilo).is_some_and(|h| std::mem::take(&mut h.activa));
        self.cambio.notify_all();
        if habia && self.ventanas().is_ok_and(|v| v.donde(hilo).is_some()) {
            self.rotular(hilo);
        }
    }

    pub fn pagina(&self, hilo: i64) -> Option<PaginaDeIa> {
        let direccion = self.tapado(hilo, &self.ventanas.get()?.donde(hilo)?);
        let hojas = self.hojas();
        let hoja = hojas.get(&hilo)?;
        Some(PaginaDeIa { direccion, tomada: hoja.tomada, ultimo: hoja.ultimo.clone() })
    }

    pub fn tomar(&self, hilo: i64, tomada: bool) {
        if let Some(hoja) = self.hojas().get_mut(&hilo) {
            hoja.tomada = tomada;
        }
        self.cambio.notify_all();
        self.rotular(hilo);
    }

    /// Con la ventana se van sus sesiones y los sitios que se dejaron abrir.
    pub fn cerrar(&self, hilo: i64) {
        if let Some(hoja) = self.hojas().get_mut(&hilo) {
            (hoja.sitios, hoja.ultimo, hoja.tomada, hoja.detenida, hoja.escritas) = Default::default();
        }
        self.cambio.notify_all();
        if let Ok(ventanas) = self.ventanas() {
            ventanas.cerrar(hilo);
        }
    }
}

#[cfg(test)]
mod pruebas;
