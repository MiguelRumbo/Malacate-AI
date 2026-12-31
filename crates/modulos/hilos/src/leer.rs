//! La conversación completa, para la IA que la recibió resumida. Ver el ADR 0059.

use crate::Interno;
use crate::ayudantes::delegando;
use crate::buscar::{Buscada, hallar};
use crate::paquete::intervenciones;
use contratos::contexto::Intervencion;
use contratos::delegacion::{Alcance, ErrorDelegar, Leido, Pedazo};
use contratos::hilos::*;
use contratos::motores::Ia;

/// Bytes por respuesta: más no cabe de una vez en la salida de una herramienta de Claude.
const TOPE: usize = 40 * 1024;
/// De lo que respondió cada acción, en caracteres: el final, donde suele estar el error.
const SALIDA: usize = 2_000;
const HALLAZGOS: usize = 20;

impl Interno {
    /// Qué herramientas de Malacate recibe esa IA en su siguiente turno.
    pub(crate) fn alcance(&self, hilo: &Hilo, ia: Ia) -> Result<Alcance, ErrorHilos> {
        if self.es_ciego(hilo.id) {
            return Ok(Alcance::Nada);
        }
        let ayuda = hilo.padre.is_none() && self.repo.ajustes()?.ayudantes;
        Ok(match (&hilo.copia, ayuda) {
            (None, true) => Alcance::Dirigir,
            (Some(_), true) => Alcance::Delegar,
            // Sin nada que otra haya dicho antes, sería una herramienta de más en cada mensaje.
            _ if self.repo.heredada(hilo.id, ia)? => Alcance::Leer,
            _ => Alcance::Nada,
        })
    }

    pub(crate) fn leer_conversacion(&self, hilo: i64, de: Option<i64>, que: Pedazo) -> Result<Leido, ErrorDelegar> {
        let lector = self.repo.hilo(hilo).map_err(delegando)?;
        if self.es_ciego(hilo) {
            return Err(ErrorDelegar::SinPermiso);
        }
        let cual = match de.filter(|de| *de != hilo) {
            None => hilo,
            Some(otro) => {
                let principal = self.principal(hilo)?;
                let suyo = self.repo.hilo(otro).is_ok_and(|h| h.proyecto == principal.proyecto && self.se_dirige(&h));
                if !suyo {
                    return Err(ErrorDelegar::Invalido("No hay un hilo con ese número".into()));
                }
                otro
            }
        };
        let ia = lector.ia.ok_or(ErrorDelegar::SinPermiso)?;
        let mut turnos = self.repo.turnos(cual).map_err(delegando)?;
        // El que está en marcha es el de quien pregunta.
        if cual == hilo && self.activos().contains_key(&hilo) {
            turnos.pop();
        }
        let limpio = |texto: String| {
            let limpio = self.servicios.contexto.para_ella(lector.proyecto, ia, &texto);
            limpio.map_err(|e| ErrorDelegar::Fallo(format!("{e:?}")))
        };
        let escrito = |turno: i64, con_salidas| {
            let eventos = self.repo.eventos_de(turno).map_err(delegando)?;
            let salidas = if con_salidas { salidas(&eventos) } else { String::new() };
            limpio(format!("{}{salidas}", contado(turno, intervenciones(eventos))))
        };
        match que {
            Pedazo::Turno(turno) => {
                if !turnos.contains(&turno) {
                    return Ok(Leido { texto: String::new(), antes: None });
                }
                Ok(Leido { texto: cortado(escrito(turno, true)?, TOPE * 2), antes: None })
            }
            Pedazo::Buscar(que) => {
                let Some(buscada) = Buscada::nueva(&que) else {
                    return Err(ErrorDelegar::Invalido("Busca al menos dos letras".into()));
                };
                let mut lineas = Vec::new();
                for turno in turnos.into_iter().rev() {
                    let texto = escrito(turno, true)?;
                    if let Some((antes, hallado, despues)) = hallar(&texto, &buscada) {
                        lineas.push(format!("Turno {turno}: {antes}{hallado}{despues}"));
                    }
                    if lineas.len() == HALLAZGOS {
                        break;
                    }
                }
                lineas.reverse();
                Ok(Leido { texto: lineas.join("\n"), antes: None })
            }
            Pedazo::Antes(antes_de) => {
                turnos.retain(|t| antes_de.is_none_or(|antes| *t < antes));
                let (mut partes, mut usado) = (Vec::new(), 0);
                while let Some(turno) = turnos.pop() {
                    let texto = cortado(escrito(turno, false)?, TOPE);
                    usado += texto.len();
                    if usado > TOPE && !partes.is_empty() {
                        turnos.push(turno);
                        break;
                    }
                    partes.push((turno, texto));
                }
                let antes = if turnos.is_empty() { None } else { partes.last().map(|(turno, _)| *turno) };
                let texto = partes.into_iter().rev().map(|(_, t)| t).collect::<Vec<_>>().join("\n\n");
                Ok(Leido { texto, antes })
            }
        }
    }
}

fn contado(turno: i64, dichas: Vec<Intervencion>) -> String {
    let mut texto = format!("Turno {turno}");
    for i in dichas {
        let quien = i.quien.map_or("Persona".into(), |ia| ia.to_string());
        if !i.dijo.trim().is_empty() {
            texto += &format!("\n{quien} dijo: {}", i.dijo.trim());
        }
        if !i.hizo.is_empty() {
            texto += &format!("\n{quien} hizo:");
            i.hizo.iter().for_each(|h| texto += &format!("\n- {h}"));
        }
    }
    texto
}

fn salidas(eventos: &[Evento]) -> String {
    let mut nombres = std::collections::HashMap::new();
    let mut texto = String::new();
    for evento in eventos {
        match &evento.contenido {
            Contenido::AccionInicia { id, que } => _ = nombres.insert(id, que),
            Contenido::AccionTermina { id, salida, .. } if !salida.trim().is_empty() => {
                let sobra = salida.chars().count().saturating_sub(SALIDA);
                let corte = if sobra > 0 { "(solo el final) " } else { "" };
                let fin: String = salida.chars().skip(sobra).collect();
                let que = nombres.get(id).map_or("", |q| q.as_str());
                texto += &format!("\nRespuesta de «{que}»: {corte}{}", fin.trim());
            }
            _ => {}
        }
    }
    texto
}

fn cortado(texto: String, tope: usize) -> String {
    if texto.len() <= tope {
        return texto;
    }
    let fin = texto.floor_char_boundary(tope);
    format!("{}\n(cortado: faltan {} caracteres)", &texto[..fin], texto[fin..].chars().count())
}
