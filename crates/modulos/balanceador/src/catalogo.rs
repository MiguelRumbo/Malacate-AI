//! Lo publicado: qué nota sacó cada modelo, en qué prueba y con qué esfuerzo. Lo arma `catalogo/armar.mjs`.

use crate::nombre::{self, Nombre};
use contratos::balanceador::{ErrorBalanceador, Publicada};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// El que viaja con la app: sin red se usa este.
const DE_FABRICA: &str = include_str!("../../../../catalogo/catalogo.json");
const VERSION: u32 = 1;
const MODELOS: usize = 2_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalogo {
    version: u32,
    pub fecha: String,
    pub pruebas: Vec<DePrueba>,
    pub curva: BTreeMap<String, Puntos>,
    pub curva_costo: BTreeMap<String, f64>,
    pub de_general_a_codigo: f64,
    pub modelos: Vec<Medido>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DePrueba {
    #[serde(flatten)]
    pub publicada: Publicada,
    /// Cuánto se aparta de la prueba general, en promedio.
    pub parecido: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Puntos {
    pub puntos: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Medido {
    pub nombre: String,
    pub familia: String,
    pub version: Vec<u32>,
    pub notas: Vec<Nota>,
    pub costos: Vec<Costo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Nota {
    pub prueba: String,
    pub esfuerzo: Option<String>,
    pub nota: f64,
    pub duda: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Costo {
    pub esfuerzo: Option<String>,
    pub dolares: f64,
}

impl Catalogo {
    pub fn de_fabrica() -> Self {
        Self::leer(DE_FABRICA).expect("catalogo.json")
    }

    /// Lo que llega de la red solo puede cambiar el orden de lo que ya se podía usar; aun así, se revisa.
    pub fn leer(texto: &str) -> Result<Self, ErrorBalanceador> {
        let malo = |que: &str| ErrorBalanceador::CatalogoInvalido(que.into());
        let c: Self = serde_json::from_str(texto).map_err(|e| ErrorBalanceador::CatalogoInvalido(e.to_string()))?;
        if c.version != VERSION {
            return Err(malo("es de otra versión de Malacate"));
        }
        let fecha = c.fecha.len() == 10 && c.fecha.bytes().all(|b| b.is_ascii_digit() || b == b'-');
        if !fecha || c.pruebas.is_empty() || !(8..=MODELOS).contains(&c.modelos.len()) {
            return Err(malo("le faltan datos"));
        }
        let entre = |x: f64, abajo: f64, arriba: f64| x.is_finite() && x >= abajo && x <= arriba;
        let curva = nombre::ESFUERZOS.iter().all(|e| {
            c.curva.get(*e).is_some_and(|p| entre(p.puntos, -600.0, 100.0))
                && c.curva_costo.get(*e).is_some_and(|p| entre(*p, 0.001, 10.0))
        });
        let modelos = c.modelos.iter().all(|m| {
            !m.familia.is_empty()
                && m.notas.iter().all(|n| entre(n.nota, 1.0, 4_000.0) && entre(n.duda, 0.0, 500.0))
                && m.costos.iter().all(|x| entre(x.dolares, 0.000_01, 1_000.0))
        });
        let pruebas =
            c.pruebas.iter().all(|p| p.publicada.fuente.starts_with("https://") && entre(p.parecido, 0.0, 500.0));
        if curva && modelos && pruebas && entre(c.de_general_a_codigo, -300.0, 300.0) {
            Ok(c)
        } else {
            Err(malo("trae valores imposibles"))
        }
    }

    /// El modelo, y si es el mismo o el más cercano de su familia.
    pub fn buscar(&self, buscado: &Nombre, de_claude: bool) -> Option<(&Medido, bool)> {
        if buscado.familia.is_empty() {
            return None;
        }
        // Claude Code dice solo «opus»: es el más nuevo.
        let corto = de_claude && !buscado.familia.contains('-') && buscado.familia != "claude";
        let familia = if corto { format!("claude-{}", buscado.familia) } else { buscado.familia.clone() };
        let suyos = || self.modelos.iter().filter(|m| m.familia == familia);
        if buscado.version.is_empty() {
            return suyos().max_by(|a, b| a.version.cmp(&b.version)).map(|m| (m, true));
        }
        if let Some(mismo) = suyos().find(|m| m.version == buscado.version) {
            return Some((mismo, true));
        }
        let antes = suyos().filter(|m| m.version < buscado.version).max_by(|a, b| a.version.cmp(&b.version));
        antes.or_else(|| suyos().min_by(|a, b| a.version.cmp(&b.version))).map(|m| (m, false))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_128_el_que_viaja_con_la_app_sirve() {
        let c = Catalogo::de_fabrica();
        assert!(c.modelos.len() >= 30);
        let nombre =
            |texto, claude| c.buscar(&nombre::leer(texto), claude).map(|(m, mismo)| (m.nombre.as_str(), mismo));
        assert_eq!(nombre("opus", true), Some(("Claude Opus 5.6", true)));
        assert_eq!(nombre("opus", false), None);
        assert_eq!(nombre("claude-opus-5-9", true), Some(("Claude Opus 5.6", false)));
        assert_eq!(nombre("gpt-6.3-astra", false), Some(("GPT-6.3 Astra", true)));
        assert_eq!(nombre("modelo-de-nadie-9", false), None);
    }

    #[test]
    fn rf_128_un_catalogo_raro_no_entra() {
        let bueno: serde_json::Value = serde_json::from_str(DE_FABRICA).unwrap();
        let con = |cambio: &dyn Fn(&mut serde_json::Value)| {
            let mut c = bueno.clone();
            cambio(&mut c);
            Catalogo::leer(&c.to_string())
        };
        assert!(con(&|_| {}).is_ok());
        assert!(con(&|c| c["version"] = 2.into()).is_err());
        assert!(con(&|c| c["modelos"] = serde_json::json!([])).is_err());
        assert!(con(&|c| c["modelos"][0]["notas"][0]["nota"] = 9e9.into()).is_err());
        assert!(con(&|c| c["pruebas"][0]["fuente"] = "file:///etc/passwd".into()).is_err());
        assert!(con(&|c| c["curva"]["low"]["puntos"] = serde_json::Value::Null).is_err());
        assert!(Catalogo::leer("<html>").is_err());
    }
}
