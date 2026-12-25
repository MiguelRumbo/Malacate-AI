//! El desglose por skill, plugin, conector y subagente. Sale de lo que se anotó en cada turno: aquí nada se reparte ni se
//! estima.

use crate::informe::sumar_tokens;
use crate::precios::valorar;
use crate::repositorio::Turno;
use contratos::consumo::{FilaDeUso, InformeDeUsos, ParteDeUso, SumaDeUso};
use contratos::motores::{ClaseDeUso, Ia, UsoAnotado};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// Un turno puede traer la misma cosa en varias filas, una por subagente: cuenta una vez como turno.
#[derive(Default)]
struct Grupo {
    suma: SumaDeUso,
    turnos: BTreeSet<i64>,
    sin_tokens: BTreeSet<i64>,
    sin_salida: BTreeSet<i64>,
    sin_precio: BTreeSet<i64>,
}

impl Grupo {
    fn sumar(&mut self, turno: &Turno, uso: &UsoAnotado) -> Option<&'static str> {
        let m = &turno.medicion;
        let s = &mut self.suma;
        s.veces = s.veces.saturating_add(uso.veces);
        s.fallas = s.fallas.saturating_add(uso.fallas);
        self.turnos.insert(m.turno);
        let tokens = uso.tokens.as_deref().unwrap_or_default();
        if tokens.is_empty() {
            self.sin_tokens.insert(m.turno);
        }
        let mut precios = None;
        for c in tokens {
            sumar_tokens([&mut s.entrada_nueva, &mut s.cache_leida, &mut s.cache_escrita, &mut s.salida], c);
            if c.salida.is_none() {
                self.sin_salida.insert(m.turno);
            }
            let valor = valorar(m.ia, c.modelo.as_deref().or(m.modelo.as_deref()), turno.dia(), c);
            if valor.sin_precio {
                self.sin_precio.insert(m.turno);
            }
            s.equivalente = s.equivalente.saturating_add(valor.equivalente);
            s.estimado |= valor.estimado;
            precios = precios.into_iter().chain(valor.consultado).min();
        }
        precios
    }

    fn cerrar(self) -> SumaDeUso {
        let cuantos = |turnos: &BTreeSet<i64>| u32::try_from(turnos.len()).unwrap_or(u32::MAX);
        SumaDeUso {
            turnos: cuantos(&self.turnos),
            sin_tokens: cuantos(&self.sin_tokens),
            sin_salida: cuantos(&self.sin_salida),
            sin_precio: cuantos(&self.sin_precio),
            ..self.suma
        }
    }
}

/// De más tokens a menos; los que no se saben, al final y por veces.
fn orden(s: &SumaDeUso) -> impl Ord + use<> {
    let tokens = [s.entrada_nueva, s.cache_leida, s.cache_escrita, s.salida].into_iter().flatten();
    Reverse((tokens.fold(0, u64::saturating_add), s.veces))
}

type Quien = (i64, i64, Ia, Option<String>);

#[derive(Default)]
struct Cosa {
    grupo: Grupo,
    partes: Vec<(Quien, Grupo)>,
    herramientas: BTreeMap<String, u32>,
}

pub fn informe(turnos: &[Turno]) -> InformeDeUsos {
    let cuantos = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let turnos: Vec<&Turno> = turnos.iter().filter(|t| !t.anterior).collect();
    let mut cosas: BTreeMap<(ClaseDeUso, String, Option<String>), Cosa> = BTreeMap::new();
    let mut precios: Option<&str> = None;
    for turno in &turnos {
        let m = &turno.medicion;
        for uso in m.usos.iter().flatten() {
            let cosa = cosas.entry((uso.clase, uso.nombre.clone(), uso.plugin.clone())).or_default();
            precios = precios.into_iter().chain(cosa.grupo.sumar(turno, uso)).min();
            let quien = (m.proyecto, m.hilo, m.ia, uso.subagente.clone());
            let lugar = cosa.partes.iter().position(|(q, _)| *q == quien).unwrap_or_else(|| {
                cosa.partes.push((quien, Grupo::default()));
                cosa.partes.len() - 1
            });
            cosa.partes[lugar].1.sumar(turno, uso);
            for (herramienta, veces) in &uso.herramientas {
                let van = cosa.herramientas.entry(herramienta.clone()).or_default();
                *van = van.saturating_add(*veces);
            }
        }
    }
    let mut filas: Vec<FilaDeUso> = cosas
        .into_iter()
        .map(|((clase, nombre, plugin), cosa)| {
            let parte = |((proyecto, hilo, ia, subagente), g): (Quien, Grupo)| ParteDeUso {
                proyecto,
                hilo,
                ia,
                subagente,
                suma: g.cerrar(),
            };
            let mut partes: Vec<ParteDeUso> = cosa.partes.into_iter().map(parte).collect();
            partes.sort_by_key(|p| orden(&p.suma));
            let mut herramientas: Vec<(String, u32)> = cosa.herramientas.into_iter().collect();
            herramientas.sort_by_key(|(_, veces)| Reverse(*veces));
            FilaDeUso { clase, nombre, plugin, suma: cosa.grupo.cerrar(), partes, herramientas }
        })
        .collect();
    filas.sort_by_key(|f| (f.clase, orden(&f.suma)));
    InformeDeUsos {
        turnos: cuantos(turnos.len()),
        sin_anotar: cuantos(turnos.iter().filter(|t| t.medicion.usos.is_none()).count()),
        filas,
        precios: precios.map(String::from),
    }
}
