//! Sumas, agrupaciones y el CSV. Todo sale de la misma línea: un turno y un modelo.

use crate::precios::{Valor, valorar};
use crate::repositorio::{Turno, etiqueta};
use contratos::consumo::{Fila, Informe, Por, Suma};
use contratos::motores::Consumo;
use std::collections::BTreeMap;

struct Linea<'a> {
    modelo: Option<&'a str>,
    consumo: Option<&'a Consumo>,
    valor: Valor,
}

/// Un turno sin tokens también tiene su línea, con el modelo que se pidió.
fn lineas(turno: &Turno) -> Vec<Linea<'_>> {
    match turno.medicion.tokens.as_slice() {
        [] => vec![linea(turno, None)],
        tokens => tokens.iter().map(|c| linea(turno, Some(c))).collect(),
    }
}

fn linea<'a>(turno: &'a Turno, consumo: Option<&'a Consumo>) -> Linea<'a> {
    let m = &turno.medicion;
    let modelo = consumo.and_then(|c| c.modelo.as_deref()).or(m.modelo.as_deref());
    let valor = consumo.map(|c| valorar(m.ia, modelo, turno.dia(), c)).unwrap_or_default();
    Linea { modelo, consumo, valor }
}

/// Vacío no es cero: lo que nadie informó sigue sin dato.
pub fn sumar_tokens(van: [&mut Option<u64>; 4], c: &Consumo) {
    for (van, mas) in van.into_iter().zip([c.entrada_nueva, c.cache_leida, c.cache_escrita, c.salida]) {
        *van = mas.map(|n| n.saturating_add(van.unwrap_or(0))).or(*van);
    }
}

#[derive(Default)]
struct Grupo {
    suma: Suma,
    ratos: Vec<(i64, i64)>,
}

impl Grupo {
    fn sumar(&mut self, turno: &Turno, lineas: &[&Linea]) {
        let m = &turno.medicion;
        let informo = |c: &Consumo| [c.entrada_nueva, c.cache_leida, c.cache_escrita, c.salida] != [None; 4];
        let s = &mut self.suma;
        s.turnos = s.turnos.saturating_add(1);
        s.anteriores = s.anteriores.saturating_add(u32::from(turno.anterior));
        s.sin_tokens = s.sin_tokens.saturating_add(u32::from(!m.tokens.iter().any(informo)));
        s.sin_precio = s.sin_precio.saturating_add(u32::from(lineas.iter().any(|l| l.valor.sin_precio)));
        s.trabajo = s.trabajo.saturating_add(m.trabajo());
        s.espera_permiso = s.espera_permiso.saturating_add(m.espera_permiso);
        s.espera_cuota = s.espera_cuota.saturating_add(m.espera_cuota);
        for linea in lineas {
            if let Some(c) = linea.consumo {
                sumar_tokens([&mut s.entrada_nueva, &mut s.cache_leida, &mut s.cache_escrita, &mut s.salida], c);
            }
            s.equivalente = s.equivalente.saturating_add(linea.valor.equivalente);
            s.ahorro_cache = s.ahorro_cache.saturating_add(linea.valor.ahorro_cache);
            s.estimado |= linea.valor.estimado;
        }
        self.ratos.push((m.inicio, m.fin));
    }

    fn cerrar(mut self) -> Suma {
        self.ratos.sort_unstable();
        let mut hasta = i64::MIN;
        for (inicio, fin) in self.ratos {
            if fin > hasta {
                self.suma.reloj = self.suma.reloj.saturating_add(fin.saturating_sub(inicio.max(hasta)));
                hasta = fin;
            }
        }
        self.suma
    }
}

fn clave(turno: &Turno, modelo: Option<&str>, por: Por) -> Option<String> {
    let m = &turno.medicion;
    match por {
        Por::Ia => etiqueta(serde_json::to_value(m.ia)).ok(),
        Por::Modelo => modelo.map(String::from),
        Por::Esfuerzo => m.esfuerzo.clone(),
        Por::Tarea => m.tarea.and_then(|t| etiqueta(serde_json::to_value(t)).ok()),
        Por::Proyecto => Some(m.proyecto.to_string()),
        Por::Hilo => (!turno.anterior).then(|| m.hilo.to_string()),
        Por::Dia => Some(turno.dia().into()),
        Por::Hora => Some(turno.hora().into()),
    }
}

pub fn informe(turnos: &[Turno], por: Por) -> Informe {
    let mut total = Grupo::default();
    let mut grupos: BTreeMap<Option<String>, Grupo> = BTreeMap::new();
    let mut precios: Option<&str> = None;
    for turno in turnos {
        let lineas = lineas(turno);
        total.sumar(turno, &lineas.iter().collect::<Vec<_>>());
        let mut suyas: BTreeMap<Option<String>, Vec<&Linea>> = BTreeMap::new();
        for linea in &lineas {
            suyas.entry(clave(turno, linea.modelo, por)).or_default().push(linea);
            precios = precios.into_iter().chain(linea.valor.consultado).min();
        }
        for (clave, lineas) in suyas {
            grupos.entry(clave).or_default().sumar(turno, &lineas);
        }
    }
    let mut filas: Vec<Fila> = grupos.into_iter().map(|(clave, g)| Fila { clave, suma: g.cerrar() }).collect();
    // El día y la hora ya salen en orden de tiempo; lo demás, de más tokens a menos.
    if !matches!(por, Por::Dia | Por::Hora) {
        let tokens = |s: &Suma| {
            [s.entrada_nueva, s.cache_leida, s.cache_escrita, s.salida]
                .into_iter()
                .flatten()
                .fold(0, u64::saturating_add)
        };
        filas.sort_by_key(|f| std::cmp::Reverse(tokens(&f.suma)));
    }
    Informe { total: total.cerrar(), filas, precios: precios.map(String::from) }
}

const CABECERA: &str = "Proyecto,Hilo,Turno,Inicio,Fin,IA,Modelo,Esfuerzo,Modo,Tarea,Entrada nueva,Caché leída,\
    Caché escrita,Salida,Razonamiento,Equivalente por API (USD; no es lo pagado),Efecto de la caché (USD),Precio,\
    Estimado,Primera palabra (ms),Trabajo (ms),Espera de permiso (ms),Espera de cuota (ms),Antes de Malacate";

/// Vacío no es cero. Los tiempos van solo en la primera línea de cada turno, para que sumar la columna no los repita.
pub fn csv(turnos: &[Turno]) -> String {
    // La marca inicial es para que las hojas de cálculo lean bien los acentos.
    let mut salida = format!("\u{feff}{CABECERA}\r\n");
    for turno in turnos {
        let m = &turno.medicion;
        for (i, linea) in lineas(turno).iter().enumerate() {
            let cifra = |f: fn(&Consumo) -> Option<u64>| numero(linea.consumo.and_then(f));
            let v = &linea.valor;
            let dinero = |micro| v.consultado.map(|_| dolares(micro)).unwrap_or_default();
            let precio = match (v.consultado, v.sin_precio) {
                (Some(_), false) => "completo",
                (Some(_), true) => "en parte",
                (None, true) => "sin precio",
                (None, false) => "",
            };
            let primera = |valor| if i == 0 && !turno.anterior { valor } else { String::new() };
            // De lo anterior a Malacate no se sabe: queda vacío.
            let suyo = |v: &dyn ToString| if turno.anterior { String::new() } else { v.to_string() };
            let campos = [
                m.proyecto.to_string(),
                suyo(&m.hilo),
                suyo(&m.turno),
                turno.inicio.clone(),
                turno.fin.clone(),
                celda(&etiqueta(serde_json::to_value(m.ia)).unwrap_or_default()),
                celda(linea.modelo.unwrap_or_default()),
                celda(m.esfuerzo.as_deref().unwrap_or_default()),
                suyo(&etiqueta(serde_json::to_value(m.modo)).unwrap_or_default()),
                celda(&clave(turno, None, Por::Tarea).unwrap_or_default()),
                cifra(|c| c.entrada_nueva),
                cifra(|c| c.cache_leida),
                cifra(|c| c.cache_escrita),
                cifra(|c| c.salida),
                cifra(|c| c.razonamiento),
                dinero(v.equivalente),
                dinero(v.ahorro_cache),
                precio.into(),
                v.consultado.map(|_| if v.estimado { "sí" } else { "no" }).unwrap_or_default().into(),
                primera(numero(m.primer_texto)),
                primera(m.trabajo().to_string()),
                primera(m.espera_permiso.to_string()),
                primera(m.espera_cuota.to_string()),
                if turno.anterior { "sí" } else { "no" }.into(),
            ];
            salida.push_str(&campos.join(","));
            salida.push_str("\r\n");
        }
    }
    salida
}

fn numero<T: ToString>(valor: Option<T>) -> String {
    valor.map(|v| v.to_string()).unwrap_or_default()
}

fn dolares(micro: i64) -> String {
    let signo = if micro < 0 { "-" } else { "" };
    let n = micro.unsigned_abs();
    format!("{signo}{}.{:06}", n / 1_000_000, n % 1_000_000)
}

/// Un texto que una hoja de cálculo tomaría por fórmula sale como texto.
fn celda(texto: &str) -> String {
    let formula = texto.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let texto = if formula { format!("'{texto}") } else { texto.into() };
    if texto.contains([',', ';', '\t', '"', '\n', '\r']) {
        format!("\"{}\"", texto.replace('"', "\"\""))
    } else {
        texto
    }
}
