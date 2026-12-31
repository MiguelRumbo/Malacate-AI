//! Encontrar algo que se dijo, en cualquier hilo. Ver RF-108.

use crate::Interno;
use contratos::hilos::*;
use contratos::motores::Ia;
use std::time::{Duration, Instant};

const HALLAZGOS: usize = 40;
/// Los turnos que se leen cada vez: entre una y otra, la base queda libre para quien esté trabajando.
const TANDA: u32 = 200;
/// Se busca mientras la persona escribe: lo más nuevo primero, y hasta donde alcance.
const LIMITE: Duration = Duration::from_secs(2);
const MINIMO: usize = 2;
const LARGO: usize = 200;
/// Letras a cada lado de lo hallado.
const ALREDEDOR: usize = 60;

/// Lo que se dijo de corrido en un turno. `quien`: `None`, la persona o quien mandó el mensaje.
pub(crate) struct Dicho {
    pub hilo: i64,
    pub proyecto: i64,
    pub turno: i64,
    pub quien: Option<Ia>,
    pub cuando: i64,
    pub texto: String,
}

/// Una letra por letra, para que lo hallado caiga en el mismo lugar del original.
fn plana(letra: char) -> char {
    match letra.to_lowercase().next().unwrap_or(letra) {
        'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        otra if otra.is_whitespace() => ' ',
        otra => otra,
    }
}

fn donde(texto: &[char], que: &[char]) -> Option<usize> {
    texto.windows(que.len()).position(|v| v == que)
}

/// Lo que se busca, ya sin acentos ni mayúsculas.
pub(crate) struct Buscada(Vec<char>);

impl Buscada {
    /// `None`: es muy corto.
    pub fn nueva(que: &str) -> Option<Self> {
        let que = que.split_whitespace().collect::<Vec<_>>().join(" ");
        let frase: Vec<char> = que.chars().take(LARGO).map(plana).collect();
        (frase.len() >= MINIMO).then_some(Self(frase))
    }
}

/// Lo que hay antes, lo hallado y lo que sigue. Con varias palabras, todas tienen que estar.
pub(crate) fn hallar(texto: &str, Buscada(frase): &Buscada) -> Option<(String, String, String)> {
    let original: Vec<char> = texto.chars().collect();
    let plano: Vec<char> = original.iter().copied().map(plana).collect();
    let (en, largo) = match donde(&plano, frase) {
        Some(en) => (en, frase.len()),
        None => {
            let mut lugares = frase.split(|c| *c == ' ').map(|p| donde(&plano, p).map(|en| (en, p.len())));
            let primero = lugares.next()??;
            lugares.all(|l| l.is_some()).then_some(primero)?
        }
    };
    let junto = |v: &[char]| v.iter().map(|c| if c.is_whitespace() { ' ' } else { *c }).collect::<String>();
    let (desde, hasta) = (en.saturating_sub(ALREDEDOR), (en + largo + ALREDEDOR).min(original.len()));
    let antes = format!("{}{}", if desde > 0 { "…" } else { "" }, junto(&original[desde..en]));
    let despues = format!("{}{}", junto(&original[en + largo..hasta]), if hasta < original.len() { "…" } else { "" });
    Some((antes, junto(&original[en..en + largo]), despues))
}

impl Interno {
    pub(crate) fn buscar(&self, que: &str) -> Result<Vec<Encontrado>, ErrorHilos> {
        let mut hallazgos = Vec::new();
        let Some(frase) = Buscada::nueva(que) else { return Ok(hallazgos) };
        let (hasta, mut antes_de) = (Instant::now() + LIMITE, i64::MAX);
        while hallazgos.len() < HALLAZGOS && Instant::now() < hasta {
            let (dichos, ultimo) = self.repo.dichos(antes_de, TANDA)?;
            for d in dichos.into_iter().filter(|d| !self.es_ciego(d.hilo)) {
                if let Some((antes, hallado, despues)) = hallar(&d.texto, &frase) {
                    let Dicho { hilo, proyecto, turno, quien, cuando, .. } = d;
                    hallazgos.push(Encontrado { hilo, proyecto, turno, quien, cuando, antes, hallado, despues });
                }
            }
            let Some(ultimo) = ultimo else { break };
            antes_de = ultimo;
        }
        hallazgos.truncate(HALLAZGOS);
        Ok(hallazgos)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn busca(texto: &str, que: &str) -> Option<(String, String, String)> {
        hallar(texto, &Buscada::nueva(que).unwrap())
    }

    #[test]
    fn rf_108_halla_sin_acentos_ni_mayusculas_y_ensena_lo_escrito() {
        let partes = |a: &str, b: &str, c: &str| Some((a.to_string(), b.to_string(), c.to_string()));
        assert_eq!(busca("Arregla la Función\nde pago", "funcion de"), partes("Arregla la ", "Función de", " pago"));
        assert_eq!(busca("El pago con tarjeta falla", "tarjeta pago"), partes("El pago con ", "tarjeta", " falla"));
        assert_eq!(busca("El pago falla", "tarjeta pago"), None);
        assert_eq!(busca("", "pago"), None);
        let (antes, _, despues) = busca(&format!("{}pago{}", "a".repeat(200), "b".repeat(200)), "pago").unwrap();
        assert_eq!((antes.chars().count(), despues.chars().count()), (61, 61));
    }
}
