//! Lo que las CLIs anotaron antes de Malacate (RF-65). Solo existen los campos de aquí: `serde` salta lo demás sin
//! guardarlo, así que el texto de las conversaciones nunca llega a la memoria del programa.

use contratos::motores::{Consumo, Ia};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

const ARCHIVOS: usize = 20_000;
/// Una línea con una imagen pegada puede pesar mucho; una más larga se salta.
const LINEA: u64 = 64 * 1024 * 1024;
const HONDO: usize = 8;

/// Dónde anota cada CLI. `None`: no se busca.
#[derive(Debug, Clone, Default)]
pub struct Registros {
    pub claude: Option<PathBuf>,
    pub codex: Option<PathBuf>,
}

/// Un turno, con sus tokens por modelo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Viejo {
    pub ia: Ia,
    /// El mismo registro da siempre la misma.
    pub clave: String,
    pub sesion: String,
    pub inicio: i64,
    pub esfuerzo: Option<String>,
    pub tokens: Vec<Consumo>,
}

#[derive(Default)]
pub struct Leido {
    pub turnos: Vec<Viejo>,
    /// Archivos o líneas que no se entendieron.
    pub saltados: u32,
}

/// Los de esas carpetas y las de adentro, empezados antes de ese momento.
pub fn leer(registros: &Registros, carpetas: &[PathBuf], antes_de: i64) -> Leido {
    let mut leido = Leido::default();
    if let Some(raiz) = &registros.claude {
        claude(raiz, carpetas, antes_de, &mut leido);
    }
    if let Some(raiz) = &registros.codex {
        codex(raiz, carpetas, antes_de, &mut leido);
    }
    leido
}

/// Sin seguir enlaces (L-0004) y en orden, para que repetirlo dé lo mismo.
fn archivos(raiz: &Path, hondo: usize, van: &mut Vec<PathBuf>) {
    let Ok(entradas) = fs::read_dir(raiz) else { return };
    let mut entradas: Vec<_> = entradas.flatten().collect();
    entradas.sort_by_key(std::fs::DirEntry::file_name);
    for entrada in entradas {
        let Ok(tipo) = entrada.file_type() else { continue };
        let ruta = entrada.path();
        if tipo.is_dir() && hondo > 0 {
            archivos(&ruta, hondo - 1, van);
        } else if tipo.is_file() && ruta.extension().is_some_and(|e| e == "jsonl") && van.len() < ARCHIVOS {
            van.push(ruta);
        }
    }
}

/// Llama a `usar` con cada línea hasta que diga `false`. Devuelve cuántas se saltaron por largas.
fn lineas(archivo: &Path, mut usar: impl FnMut(&[u8]) -> bool) -> Option<u32> {
    let mut lector = BufReader::new(File::open(archivo).ok()?);
    let (mut linea, mut largas) = (Vec::new(), 0);
    loop {
        linea.clear();
        if lector.by_ref().take(LINEA).read_until(b'\n', &mut linea).ok()? == 0 {
            return Some(largas);
        }
        if linea.last() != Some(&b'\n') && linea.len() as u64 == LINEA {
            largas += 1;
            // Lo que falta de esa línea.
            while linea.last() != Some(&b'\n') {
                linea.clear();
                if lector.by_ref().take(LINEA).read_until(b'\n', &mut linea).ok()? == 0 {
                    return Some(largas);
                }
            }
            continue;
        }
        if !usar(&linea) {
            return Some(largas);
        }
    }
}

/// «2026-12-24T09:05:07.123Z» a milisegundos Unix.
fn cuando(t: &str) -> Option<i64> {
    let n = |desde: usize, hasta: usize| t.get(desde..hasta)?.parse::<i64>().ok();
    let (a, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (a, m) = if m <= 2 { (a - 1, m + 9) } else { (a, m - 3) };
    let dias = 365 * a + a / 4 - a / 100 + a / 400 + (m * 153 + 2) / 5 + d - 719_469;
    Some(((dias * 24 + n(11, 13)?) * 60 + n(14, 16)?) * 60_000 + n(17, 19)? * 1000)
}

fn trae(linea: &[u8], alguna: &[&str]) -> bool {
    alguna.iter().any(|a| linea.windows(a.len()).any(|v| v == a.as_bytes()))
}

/// Cada modelo una vez, sumando lo suyo.
fn sumar(tokens: &mut Vec<Consumo>, nuevo: Consumo) {
    let Some(ya) = tokens.iter_mut().find(|t| t.modelo == nuevo.modelo) else {
        tokens.push(nuevo);
        return;
    };
    for (van, mas) in [
        (&mut ya.entrada_nueva, nuevo.entrada_nueva),
        (&mut ya.cache_leida, nuevo.cache_leida),
        (&mut ya.cache_escrita, nuevo.cache_escrita),
        (&mut ya.salida, nuevo.salida),
        (&mut ya.razonamiento, nuevo.razonamiento),
    ] {
        *van = mas.map(|n| n.saturating_add(van.unwrap_or(0))).or(*van);
    }
}

#[derive(Deserialize)]
struct LineaClaude {
    #[serde(rename = "type", default)]
    tipo: String,
    timestamp: Option<String>,
    cwd: Option<PathBuf>,
    #[serde(rename = "sessionId")]
    sesion: Option<String>,
    #[serde(rename = "requestId")]
    pedido: Option<String>,
    #[serde(rename = "isMeta", default)]
    interno: bool,
    #[serde(rename = "isSidechain", default)]
    ayudante: bool,
    /// Solo si está: su contenido se descarta.
    #[serde(rename = "toolUseResult")]
    resultado: Option<serde::de::IgnoredAny>,
    effort: Option<String>,
    message: Option<MensajeClaude>,
}

#[derive(Deserialize)]
struct MensajeClaude {
    id: Option<String>,
    model: Option<String>,
    usage: Option<UsoClaude>,
}

#[derive(Deserialize)]
struct UsoClaude {
    input_tokens: Option<u64>,
    cache_read_input_tokens: Option<u64>,
    cache_creation_input_tokens: Option<u64>,
    output_tokens: Option<u64>,
}

/// Claude nombra cada carpeta por la ruta del proyecto, con guiones en lugar de lo que no sea letra o número.
fn carpeta_de_claude(proyecto: &Path) -> String {
    proyecto.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).take(150).collect()
}

fn claude(raiz: &Path, proyecto: &[PathBuf], antes_de: i64, leido: &mut Leido) {
    let suyas: Vec<String> = proyecto.iter().map(|p| carpeta_de_claude(p)).collect();
    let Ok(carpetas) = fs::read_dir(raiz) else { return };
    let mut rutas = Vec::new();
    for carpeta in carpetas.flatten() {
        // Otro proyecto ni se abre.
        let nombre = carpeta.file_name().to_string_lossy().into_owned();
        if carpeta.file_type().is_ok_and(|t| t.is_dir()) && suyas.iter().any(|s| nombre.starts_with(s)) {
            archivos(&carpeta.path(), HONDO, &mut rutas);
        }
    }
    rutas.sort();
    // Una respuesta sale en varias líneas, y a veces en dos archivos: vale la última cifra y cuenta una vez.
    let mut vistas: HashMap<String, (usize, Consumo)> = HashMap::new();
    let mut turnos: Vec<Viejo> = Vec::new();
    for ruta in rutas {
        let archivo = ruta.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let (mut dentro, mut numero, mut abierto) = (false, 0, None::<usize>);
        let largas = lineas(&ruta, |linea| {
            if !trae(linea, &["\"assistant\"", "\"user\""]) {
                return true;
            }
            let Ok(l) = serde_json::from_slice::<LineaClaude>(linea) else {
                leido.saltados += u32::from(!linea.trim_ascii().is_empty());
                return true;
            };
            if let Some(cwd) = &l.cwd {
                dentro = proyecto.iter().any(|p| cwd.starts_with(p));
            }
            if l.tipo == "user" && l.resultado.is_none() && !l.interno && !l.ayudante {
                numero += 1;
                abierto = None;
            }
            let (Some(m), Some(inicio)) = (l.message, l.timestamp.as_deref().and_then(cuando)) else { return true };
            let (Some(uso), true) = (m.usage, l.tipo == "assistant" && dentro && inicio < antes_de) else {
                return true;
            };
            // `<synthetic>`: lo escribió la CLI, no un modelo.
            if m.model.as_deref().is_none_or(|m| m.starts_with('<')) {
                return true;
            }
            let consumo = Consumo {
                modelo: m.model,
                entrada_nueva: uso.input_tokens,
                cache_leida: uso.cache_read_input_tokens,
                cache_escrita: uso.cache_creation_input_tokens,
                salida: uso.output_tokens,
                razonamiento: None,
            };
            let cual = *abierto.get_or_insert_with(|| {
                turnos.push(Viejo {
                    ia: Ia::Claude,
                    clave: format!("{archivo} {numero}"),
                    sesion: l.sesion.clone().unwrap_or_else(|| archivo.clone()),
                    inicio,
                    esfuerzo: l.effort.clone(),
                    tokens: vec![],
                });
                turnos.len() - 1
            });
            let id = m.id.or(l.pedido).unwrap_or_else(|| format!("{archivo} {numero} {inicio}"));
            vistas
                .entry(id)
                .and_modify(|(de, c)| {
                    if *de == cual {
                        *c = consumo.clone()
                    }
                })
                .or_insert((cual, consumo));
            true
        });
        leido.saltados += largas.unwrap_or(1);
    }
    let mut orden: Vec<_> = vistas.into_iter().collect();
    orden.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, (cual, consumo)) in orden {
        sumar(&mut turnos[cual].tokens, consumo);
    }
    leido.turnos.extend(turnos.into_iter().filter(|t| !t.tokens.is_empty()));
}

#[derive(Deserialize)]
struct LineaCodex {
    #[serde(rename = "type", default)]
    tipo: String,
    timestamp: Option<String>,
    payload: Option<CargaCodex>,
}

#[derive(Deserialize)]
struct CargaCodex {
    #[serde(rename = "type", default)]
    tipo: String,
    id: Option<String>,
    cwd: Option<PathBuf>,
    /// Bifurcada: puede repetir lo que ya contó otra.
    forked_from_id: Option<serde::de::IgnoredAny>,
    model: Option<String>,
    effort: Option<String>,
    response_id: Option<String>,
    usage: Option<UsoCodex>,
    info: Option<InfoCodex>,
}

#[derive(Deserialize)]
struct InfoCodex {
    total_token_usage: Option<UsoCodex>,
}

#[derive(Deserialize, Clone, Copy, Default, PartialEq)]
struct UsoCodex {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    cached_input_tokens: u64,
    #[serde(default)]
    cache_write_input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    reasoning_output_tokens: u64,
}

impl UsoCodex {
    /// Los totales son acumulados. Si bajaron, la cuenta volvió a empezar.
    fn desde(self, antes: Self) -> Self {
        if self.input_tokens < antes.input_tokens || self.output_tokens < antes.output_tokens {
            return self;
        }
        Self {
            input_tokens: self.input_tokens - antes.input_tokens,
            cached_input_tokens: self.cached_input_tokens.saturating_sub(antes.cached_input_tokens),
            cache_write_input_tokens: self.cache_write_input_tokens.saturating_sub(antes.cache_write_input_tokens),
            output_tokens: self.output_tokens - antes.output_tokens,
            reasoning_output_tokens: self.reasoning_output_tokens.saturating_sub(antes.reasoning_output_tokens),
        }
    }

    /// La entrada de Codex ya incluye la caché.
    fn consumo(self, modelo: Option<String>) -> Consumo {
        let cache = self.cached_input_tokens.saturating_add(self.cache_write_input_tokens);
        Consumo {
            modelo,
            entrada_nueva: Some(self.input_tokens.saturating_sub(cache)),
            cache_leida: Some(self.cached_input_tokens),
            cache_escrita: Some(self.cache_write_input_tokens),
            salida: Some(self.output_tokens),
            razonamiento: Some(self.reasoning_output_tokens),
        }
    }
}

struct TurnoCodex {
    viejo: Viejo,
    por_total: Vec<Consumo>,
    por_respuesta: Vec<Consumo>,
}

fn codex(raiz: &Path, proyecto: &[PathBuf], antes_de: i64, leido: &mut Leido) {
    let mut rutas = Vec::new();
    archivos(raiz, HONDO, &mut rutas);
    let mut respuestas = std::collections::HashSet::new();
    for ruta in rutas {
        let archivo = ruta.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let (mut sesion, mut bifurcada, mut dentro) = (None, false, false);
        let (mut antes, mut modelo, mut esfuerzo) = (UsoCodex::default(), None, None);
        let mut turnos: BTreeMap<u32, TurnoCodex> = BTreeMap::new();
        let mut numero = 0;
        let largas = lineas(&ruta, |linea| {
            if !trae(linea, &["\"session_meta\"", "\"turn_context\"", "\"token_count\"", "\"token_usage_record\""]) {
                return true;
            }
            let Ok(l) = serde_json::from_slice::<LineaCodex>(linea) else {
                leido.saltados += u32::from(!linea.trim_ascii().is_empty());
                return true;
            };
            let Some(carga) = l.payload else { return true };
            if let Some(cwd) = &carga.cwd {
                dentro = proyecto.iter().any(|p| cwd.starts_with(p));
            }
            let cual = if carga.tipo.is_empty() { l.tipo.as_str() } else { carga.tipo.as_str() };
            if l.tipo == "session_meta" {
                (sesion, bifurcada) = (carga.id, carga.forked_from_id.is_some());
                // De otro proyecto no se lee ni una línea más.
                return dentro;
            }
            if l.tipo == "turn_context" {
                numero += 1;
                (modelo, esfuerzo) = (carga.model.or(modelo.take()), carga.effort);
                return true;
            }
            let total = carga.info.and_then(|i| i.total_token_usage).filter(|_| cual == "token_count");
            let respuesta = carga.usage.filter(|_| cual == "token_usage_record");
            let parte = total.map(|t| t.desde(std::mem::replace(&mut antes, t)));
            let Some(inicio) = l.timestamp.as_deref().and_then(cuando).filter(|i| dentro && *i < antes_de) else {
                return true;
            };
            if parte.is_none_or(|p| p == UsoCodex::default()) && respuesta.is_none() {
                return true;
            }
            let turno = turnos.entry(numero).or_insert_with(|| TurnoCodex {
                viejo: Viejo {
                    ia: Ia::Codex,
                    clave: format!("{archivo} {numero}"),
                    sesion: sesion.clone().unwrap_or_else(|| archivo.clone()),
                    inicio,
                    esfuerzo: esfuerzo.clone(),
                    tokens: vec![],
                },
                por_total: vec![],
                por_respuesta: vec![],
            });
            if let Some(parte) = parte {
                sumar(&mut turno.por_total, parte.consumo(modelo.clone()));
            }
            if let Some(uso) = respuesta
                && carga.response_id.is_none_or(|id| respuestas.insert(id))
            {
                sumar(&mut turno.por_respuesta, uso.consumo(carga.model.or(modelo.clone())));
            }
            true
        });
        leido.saltados += largas.unwrap_or(1);
        // Los registros por respuesta son exactos y no se repiten; los acumulados, solo si no hay otros.
        let exacto = turnos.values().any(|t| !t.por_respuesta.is_empty());
        if bifurcada && !exacto && !turnos.is_empty() {
            leido.saltados += 1;
            continue;
        }
        leido.turnos.extend(turnos.into_values().filter_map(|t| {
            let tokens = if exacto { t.por_respuesta } else { t.por_total };
            (!tokens.is_empty()).then_some(Viejo { tokens, ..t.viejo })
        }));
    }
}
