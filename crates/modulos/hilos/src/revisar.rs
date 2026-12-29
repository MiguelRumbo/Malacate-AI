//! Lo que cambió un hilo, como lo lee la IA del chat principal. Ver el ADR 0051.

use crate::Interno;
use crate::ayudantes::delegando;
use contratos::delegacion::{ErrorDelegar, Muestra, Revisado, Revision};
use contratos::git::{Cambio, ClaseCambio, ClaseLinea, Detalle, Linea};
use contratos::hilos::{ErrorHilos, Periodo};
use nucleo::{es_credencial, tapar};
use std::path::Path;
use std::time::{Duration, Instant};

/// De todos los archivos juntos, en caracteres. Claude no recibe entera una respuesta de más de 25 000 tokens.
const MUESTRA: usize = 40_000;
const NOMBRADOS: usize = 200;
/// Codex corta una herramienta a los 60 segundos.
const LIMITE: Duration = Duration::from_secs(20);

fn con_claves(cambio: &Cambio) -> bool {
    [Some(&cambio.ruta), cambio.antes.as_ref()].into_iter().flatten().map(Path::new).any(|ruta| {
        ruta.components().any(|c| es_credencial(&c.as_os_str().to_string_lossy()))
            || ruta.ends_with(".docker/config.json")
    })
}

/// Uno nuevo va tal cual. En los demás la marca va aparte: pegada, un `+` del archivo parecía parte del formato.
fn en_texto(tramos: &[Vec<Linea>], nuevo: bool) -> String {
    if nuevo {
        return tramos.iter().flatten().map(|l| l.texto.as_str()).collect::<Vec<_>>().join("\n");
    }
    let mut texto = String::new();
    for tramo in tramos {
        let numero = tramo.first().and_then(|l| l.ahora.or(l.antes)).unwrap_or(0);
        texto += &format!("@@ línea {numero}\n");
        for linea in tramo {
            texto += match linea.clase {
                ClaseLinea::Igual => " | ",
                ClaseLinea::Mas => "+| ",
                ClaseLinea::Menos => "-| ",
            };
            texto += &linea.texto;
            texto.push('\n');
        }
    }
    texto.truncate(texto.trim_end_matches('\n').len());
    texto
}

impl Interno {
    pub(crate) fn ver_cambios(
        &self,
        principal: i64,
        cual: i64,
        archivo: Option<&str>,
    ) -> Result<Revision, ErrorDelegar> {
        let proyecto = self.principal(principal)?.proyecto;
        let hilo = self.repo.hilo(cual).ok().filter(|h| h.proyecto == proyecto && self.se_dirige(h));
        let hilo = hilo.ok_or_else(|| ErrorDelegar::Invalido("No hay un hilo con ese número".into()))?;
        let leer = |periodo| {
            self.cambios(cual, periodo).map_err(|e| match e {
                ErrorHilos::SinPunto => ErrorDelegar::Invalido("No se sabe de dónde nació ese hilo".into()),
                otro => delegando(otro),
            })
        };
        let hechos = leer(Periodo::TodoElHilo)?;
        let sueltos = leer(Periodo::SinGuardar)?.archivos;
        let (total, elegidos) = match archivo {
            None => (hechos.total, hechos.archivos),
            Some(pedido) => {
                let igual = |c: &Cambio| c.ruta == pedido || c.ruta == pedido.replace('\\', "/");
                let uno = hechos.archivos.into_iter().find(igual);
                (1, vec![uno.ok_or_else(|| ErrorDelegar::Invalido("Ese hilo no cambió ese archivo".into()))?])
            }
        };
        let hasta = Instant::now() + LIMITE;
        let mut queda = MUESTRA;
        let archivos = elegidos.into_iter().take(NOMBRADOS).map(|mut cambio| {
            let muestra = if con_claves(&cambio) {
                Muestra::Omitido("puede llevar claves; pídele a la persona que lo mire".into())
            } else if queda == 0 || Instant::now() > hasta {
                Muestra::NoCupo
            } else {
                self.muestra(cual, &cambio, &mut queda)
            };
            let sin_guardar = sueltos.iter().any(|s| s.ruta == cambio.ruta);
            cambio.ruta = tapar(&cambio.ruta);
            cambio.antes = cambio.antes.as_deref().map(tapar);
            Revisado { cambio, sin_guardar, muestra }
        });
        Ok(Revision { hilo, total, archivos: archivos.collect() })
    }

    fn muestra(&self, hilo: i64, cambio: &Cambio, queda: &mut usize) -> Muestra {
        let omitido = |por: &str| Muestra::Omitido(por.into());
        let tramos = match self.detalle(hilo, Periodo::TodoElHilo, &cambio.ruta, cambio.antes.as_deref()) {
            Ok(Detalle::Texto(tramos)) => tramos,
            Ok(Detalle::Binario) => return omitido("no es texto"),
            Ok(Detalle::MuyGrande { .. }) => return omitido("es demasiado grande"),
            Ok(Detalle::Enlace(_)) => return omitido("es un enlace a otro archivo"),
            Err(_) => return omitido("no se pudo leer"),
        };
        // Se tapa antes de cortar: medio secreto ya no se reconoce.
        let texto = tapar(&en_texto(&tramos, cambio.clase == ClaseCambio::Nuevo));
        let largo = texto.chars().count();
        if largo <= *queda {
            *queda -= largo;
            Muestra::Texto { texto, cortado: false }
        } else if *queda < MUESTRA {
            Muestra::NoCupo
        } else {
            *queda = 0;
            Muestra::Texto { texto: texto.chars().take(MUESTRA).collect(), cortado: true }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_103_un_signo_del_archivo_no_parece_una_marca() {
        let linea = |clase, texto: &str| Linea { clase, antes: Some(3), ahora: None, texto: texto.into() };
        let tramos = [vec![linea(ClaseLinea::Igual, "a"), linea(ClaseLinea::Menos, "b"), linea(ClaseLinea::Mas, "+c")]];
        assert_eq!(en_texto(&tramos, false), "@@ línea 3\n | a\n-| b\n+| +c");
        assert_eq!(en_texto(&[vec![linea(ClaseLinea::Mas, "+c"), linea(ClaseLinea::Mas, "")]], true), "+c\n");
    }
}
