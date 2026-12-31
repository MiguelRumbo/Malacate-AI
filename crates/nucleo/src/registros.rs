//! Leer lo que otros programas anotan línea por línea.

use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

/// Una línea con una imagen pegada puede pesar mucho; una más larga se salta.
const LINEA: u64 = 64 * 1024 * 1024;

/// Llama a `usar` con cada línea hasta que diga `false`. Devuelve cuántas se saltaron por largas.
pub fn por_lineas(archivo: &Path, mut usar: impl FnMut(&[u8]) -> bool) -> Option<u32> {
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
pub fn cuando_fue(t: &str) -> Option<i64> {
    let n = |desde: usize, hasta: usize| t.get(desde..hasta)?.parse::<i64>().ok();
    let (a, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (a, m) = if m <= 2 { (a - 1, m + 9) } else { (a, m - 3) };
    let dias = 365 * a + a / 4 - a / 100 + a / 400 + (m * 153 + 2) / 5 + d - 719_469;
    Some(((dias * 24 + n(11, 13)?) * 60 + n(14, 16)?) * 60_000 + n(17, 19)? * 1000)
}
