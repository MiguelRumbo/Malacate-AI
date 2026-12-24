//! Cuánto se usó y cuánto tardó cada turno.

mod repositorio;

use contratos::consumo::{Consumos, ErrorConsumo, Medicion};
use nucleo::{Base, ErrorBase};

pub struct ModuloConsumo {
    base: Base,
}

impl ModuloConsumo {
    pub fn abrir(base: Base) -> Result<Self, ErrorConsumo> {
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self { base })
    }
}

impl Consumos for ModuloConsumo {
    fn anotar(&self, medicion: &Medicion) -> Result<(), ErrorConsumo> {
        repositorio::guardar(&self.base, &en_rango(medicion)).map_err(de_base)
    }

    fn mediciones(&self, proyecto: i64) -> Result<Vec<Medicion>, ErrorConsumo> {
        repositorio::del_proyecto(&self.base, proyecto).map_err(de_base)
    }
}

/// Si cambiaron el reloj a media medición, se ajusta en vez de perder el turno.
fn en_rango(medicion: &Medicion) -> Medicion {
    let fin = medicion.fin.max(medicion.inicio);
    let duracion = fin.saturating_sub(medicion.inicio);
    Medicion {
        fin,
        primer_texto: medicion.primer_texto.map(|t| t.clamp(0, duracion)),
        espera_permiso: medicion.espera_permiso.clamp(0, duracion),
        espera_cuota: medicion.espera_cuota.max(0),
        ..medicion.clone()
    }
}

fn de_base(error: ErrorBase) -> ErrorConsumo {
    ErrorConsumo(error.to_string())
}
