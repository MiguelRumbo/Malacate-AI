//! Cuánto se usó y cuánto tardó cada turno.

mod informe;
mod precios;
mod repositorio;

use contratos::consumo::{Consumos, ErrorConsumo, Filtro, Informe, Medicion, Por};
use nucleo::{Base, ErrorBase};

pub struct ModuloConsumo {
    base: Base,
}

impl ModuloConsumo {
    pub fn abrir(base: Base) -> Result<Self, ErrorConsumo> {
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self { base })
    }

    fn turnos(&self, filtro: Filtro) -> Result<Vec<repositorio::Turno>, ErrorConsumo> {
        repositorio::turnos(&self.base, filtro).map_err(de_base)
    }
}

impl Consumos for ModuloConsumo {
    fn anotar(&self, medicion: &Medicion) -> Result<(), ErrorConsumo> {
        repositorio::guardar(&self.base, &en_rango(medicion)).map_err(de_base)
    }

    fn mediciones(&self, proyecto: i64) -> Result<Vec<Medicion>, ErrorConsumo> {
        let filtro = Filtro { proyecto: Some(proyecto), ..Filtro::default() };
        Ok(self.turnos(filtro)?.into_iter().map(|t| t.medicion).collect())
    }

    fn informe(&self, filtro: Filtro, por: Por) -> Result<Informe, ErrorConsumo> {
        Ok(informe::informe(&self.turnos(filtro)?, por))
    }

    fn exportar(&self, filtro: Filtro) -> Result<String, ErrorConsumo> {
        Ok(informe::csv(&self.turnos(filtro)?))
    }

    fn pausar(&self, proyecto: i64, pausa: bool) -> Result<(), ErrorConsumo> {
        repositorio::pausar(&self.base, proyecto, pausa).map_err(de_base)
    }

    fn en_pausa(&self, proyecto: i64) -> Result<bool, ErrorConsumo> {
        repositorio::en_pausa(&self.base, proyecto).map_err(de_base)
    }

    fn borrar(&self, proyecto: Option<i64>) -> Result<(), ErrorConsumo> {
        repositorio::borrar(&self.base, proyecto).map_err(de_base)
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
