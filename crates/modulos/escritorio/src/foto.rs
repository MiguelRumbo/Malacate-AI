//! Lo que se ve en una parte de la pantalla.

use crate::Marco;
use contratos::delegacion::ImagenDicha;

/// Más grande que esto, la IA la recibe achicada y sus coordenadas ya no coinciden.
const LADO: f64 = 1568.0;
const PUNTOS: f64 = 1_150_000.0;
/// En bytes del PNG: con la otra mitad del mensaje cabe en lo que se le puede contestar a la CLI.
const PESO: usize = 1_300_000;
/// Cuánto debe variar un color para contar como distinto.
const DISTINTO: i32 = 40;

/// Tres bytes por punto, por filas.
#[derive(Clone, PartialEq, Eq)]
pub struct Foto {
    pub ancho: u32,
    pub alto: u32,
    pub rgb: Vec<u8>,
}

impl Foto {
    pub fn lisa(ancho: u32, alto: u32, color: [u8; 3]) -> Self {
        Self { ancho, alto, rgb: color.repeat(ancho as usize * alto as usize) }
    }

    fn fila(&self, y: u32, desde: u32, ancho: u32) -> std::ops::Range<usize> {
        let inicio = (y as usize * self.ancho as usize + desde as usize) * 3;
        inicio..inicio + ancho as usize * 3
    }

    /// `marco` se mide desde la esquina de la foto y se recorta a ella.
    pub fn parte(&self, marco: Marco) -> Foto {
        let entera = Marco { x: 0, y: 0, ancho: self.ancho, alto: self.alto };
        let Some(m) = entera.cruce(&marco) else { return Foto::lisa(0, 0, [0; 3]) };
        let filas = m.y as u32..m.y as u32 + m.alto;
        let rgb = filas.flat_map(|y| self.rgb[self.fila(y, m.x as u32, m.ancho)].iter().copied()).collect();
        Foto { ancho: m.ancho, alto: m.alto, rgb }
    }

    pub fn tapar(&mut self, marco: Marco) {
        let entera = Marco { x: 0, y: 0, ancho: self.ancho, alto: self.alto };
        let Some(m) = entera.cruce(&marco) else { return };
        for y in m.y as u32..m.y as u32 + m.alto {
            let fila = self.fila(y, m.x as u32, m.ancho);
            self.rgb[fila].fill(128);
        }
    }

    /// Una cruz roja, sin tapar el centro.
    pub fn senalar(&mut self, x: i32, y: i32) {
        const ROJO: [u8; 3] = [230, 30, 60];
        for lejos in (6..22).flat_map(|n| [n, -n]) {
            for grueso in 0..2 {
                for (a, b) in [(x + lejos, y + grueso), (x + grueso, y + lejos)] {
                    if (0..self.ancho as i32).contains(&a) && (0..self.alto as i32).contains(&b) {
                        let punto = self.fila(b as u32, a as u32, 1);
                        self.rgb[punto].copy_from_slice(&ROJO);
                    }
                }
            }
        }
    }

    /// Pone `otra` con su esquina en ese punto. Debe caber.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn pegar(&mut self, otra: &Foto, x: u32, y: u32) {
        for fila in 0..otra.alto {
            let destino = self.fila(y + fila, x, otra.ancho);
            self.rgb[destino].copy_from_slice(&otra.rgb[otra.fila(fila, 0, otra.ancho)]);
        }
    }

    /// Qué parte de los puntos cambió, de 0 a 1. Otro tamaño es otra foto.
    pub fn cambio(&self, otra: &Foto) -> f64 {
        if (self.ancho, self.alto) != (otra.ancho, otra.alto) {
            return 1.0;
        }
        let distinto = |(a, b): &(&[u8; 3], &[u8; 3])| {
            a.iter().zip(*b).map(|(a, b)| (i32::from(*a) - i32::from(*b)).abs()).max().unwrap_or(0) > DISTINTO
        };
        let distintos = self.rgb.as_chunks().0.iter().zip(otra.rgb.as_chunks().0).filter(distinto).count();
        distintos as f64 / (self.rgb.len() / 3).max(1) as f64
    }

    /// Cada punto nuevo es el promedio de los que ocupa.
    fn achicada(&self, escala: f64) -> Foto {
        let medida = |largo: u32| ((f64::from(largo) * escala).round() as u32).max(1);
        let (ancho, alto) = (medida(self.ancho), medida(self.alto));
        let tramo = |n: u32, de: u32, a: u32| {
            let inicio = u64::from(n) * u64::from(de) / u64::from(a);
            let fin = (u64::from(n + 1) * u64::from(de)).div_ceil(u64::from(a));
            inicio as usize..fin.max(inicio + 1) as usize
        };
        let columnas: Vec<_> = (0..ancho).map(|x| tramo(x, self.ancho, ancho)).collect();
        let mut rgb = Vec::with_capacity(ancho as usize * alto as usize * 3);
        for y in 0..alto {
            let filas = tramo(y, self.alto, alto);
            for columna in &columnas {
                let mut suma = [0u32; 3];
                for fila in filas.clone() {
                    let base = fila * self.ancho as usize;
                    for punto in self.rgb[(base + columna.start) * 3..(base + columna.end) * 3].as_chunks::<3>().0 {
                        (0..3).for_each(|c| suma[c] += u32::from(punto[c]));
                    }
                }
                let cuantos = (filas.len() * columna.len()) as u32;
                rgb.extend(suma.map(|s| (s / cuantos) as u8));
            }
        }
        Foto { ancho, alto, rgb }
    }

    fn png(&self) -> Result<Vec<u8>, String> {
        let mut salida = Vec::new();
        let mut png = png::Encoder::new(&mut salida, self.ancho, self.alto);
        png.set_color(png::ColorType::Rgb);
        png.set_depth(png::BitDepth::Eight);
        let mut escribe = png.write_header().map_err(|e| e.to_string())?;
        escribe.write_image_data(&self.rgb).map_err(|e| e.to_string())?;
        drop(escribe);
        Ok(salida)
    }

    /// Lista para mandar, con lo que mide y cuánto se achicó.
    pub fn para_ia(&self) -> Result<(ImagenDicha, u32, u32, f64), String> {
        let (ancho, alto) = (f64::from(self.ancho), f64::from(self.alto));
        let mut escala = (LADO / ancho.max(alto)).min((PUNTOS / (ancho * alto)).sqrt()).min(1.0);
        loop {
            let foto = if escala < 1.0 { self.achicada(escala) } else { self.clone() };
            let png = foto.png()?;
            if png.len() <= PESO || escala < 0.1 {
                let imagen = ImagenDicha { tipo: "image/png".into(), datos: base64(&png) };
                return Ok((imagen, foto.ancho, foto.alto, escala));
            }
            escala *= 0.8;
        }
    }

    /// Chica, para la pantalla de Malacate.
    pub fn para_ver(&self, lado: f64) -> Option<Vec<u8>> {
        let escala = (lado / f64::from(self.ancho.max(self.alto).max(1))).min(1.0);
        let foto = if escala < 1.0 { self.achicada(escala) } else { self.clone() };
        foto.png().ok()
    }
}

fn base64(datos: &[u8]) -> String {
    const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut salida = String::with_capacity(datos.len().div_ceil(3) * 4);
    for tres in datos.chunks(3) {
        let junto = (0..3).fold(0u32, |n, i| n << 8 | u32::from(tres.get(i).copied().unwrap_or(0)));
        for i in 0..4 {
            let letra = LETRAS[(junto >> (18 - 6 * i) & 63) as usize];
            salida.push(if i <= tres.len() { letra.into() } else { '=' });
        }
    }
    salida
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn base64_como_todos() {
        for (dato, dice) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg==")] {
            assert_eq!(base64(dato.as_bytes()), dice);
        }
    }

    #[test]
    fn rf_72_una_foto_grande_se_achica_y_dice_cuanto() {
        let mut foto = Foto::lisa(3840, 2160, [10, 20, 30]);
        foto.tapar(Marco { x: 3000, y: -5, ancho: 9000, alto: 105 });
        assert_eq!(foto.rgb[3839 * 3], 128);
        assert_eq!(
            foto.parte(Marco { x: 2999, y: 99, ancho: 2, alto: 2 }).rgb,
            [10, 20, 30, 128, 128, 128, 10, 20, 30, 10, 20, 30]
        );
        let (imagen, ancho, alto, escala) = foto.para_ia().unwrap();
        assert!(ancho * alto <= 1_152_000 && ancho <= 1568, "{ancho}x{alto}");
        assert!((f64::from(ancho) / escala - 3840.0).abs() < 2.0 && imagen.datos.starts_with("iVBOR"));
        let (_, ancho, alto, escala) = Foto::lisa(800, 600, [1; 3]).para_ia().unwrap();
        assert_eq!((ancho, alto, escala), (800, 600, 1.0));
    }

    #[test]
    fn rf_72_cuanto_cambio() {
        let antes = Foto::lisa(10, 10, [50; 3]);
        let mut ahora = antes.clone();
        assert_eq!(antes.cambio(&ahora), 0.0);
        ahora.tapar(Marco { x: 0, y: 0, ancho: 10, alto: 3 });
        assert!((antes.cambio(&ahora) - 0.3).abs() < 1e-9);
        assert_eq!(antes.cambio(&Foto::lisa(9, 10, [50; 3])), 1.0);
    }
}
