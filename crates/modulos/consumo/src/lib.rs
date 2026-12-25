//! Cuánto se usó y cuánto tardó cada turno.

mod anterior;
mod informe;
mod precios;
mod repositorio;
mod usos;

pub use anterior::Registros;
use contratos::consumo::{Anterior, Consumos, ErrorConsumo, Filtro, Hallazgo, Informe, InformeDeUsos, Medicion, Por};
use contratos::motores::{Consumo, Ia};
use nucleo::{Base, ErrorBase};
use std::collections::BTreeSet;
use std::path::PathBuf;

pub struct ModuloConsumo {
    base: Base,
    registros: Registros,
}

impl ModuloConsumo {
    pub fn abrir(base: Base) -> Result<Self, ErrorConsumo> {
        Self::con_registros(base, Registros::default())
    }

    /// Sabiendo dónde anota cada CLI, para sumar lo anterior a Malacate.
    pub fn con_registros(base: Base, registros: Registros) -> Result<Self, ErrorConsumo> {
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self { base, registros })
    }

    fn hallar(&self, proyecto: i64, leido: &anterior::Leido) -> Result<Hallazgo, ErrorConsumo> {
        let mut anteriores: Vec<Anterior> = Vec::new();
        // Los registros de Antigravity no dicen de qué proyecto son.
        for ia in [Ia::Claude, Ia::Codex] {
            let suyos: Vec<_> = leido.turnos.iter().filter(|t| t.ia == ia).collect();
            let cuando = || suyos.iter().map(|t| t.inicio);
            let (Some(desde), Some(hasta)) = (cuando().min(), cuando().max()) else { continue };
            let cifras = |c: &Consumo| [c.entrada_nueva, c.cache_leida, c.cache_escrita, c.salida];
            anteriores.push(Anterior {
                ia,
                sesiones: cuenta(suyos.iter().map(|t| &t.sesion).collect::<BTreeSet<_>>().len()),
                turnos: cuenta(suyos.len()),
                desde,
                hasta,
                tokens: suyos.iter().flat_map(|t| &t.tokens).flat_map(cifras).flatten().fold(0, u64::saturating_add),
            });
        }
        let sumados = repositorio::anteriores(&self.base, proyecto).map_err(de_base)?;
        Ok(Hallazgo { anteriores, saltados: leido.saltados, sumados })
    }

    fn turnos(&self, filtro: Filtro, con_usos: bool) -> Result<Vec<repositorio::Turno>, ErrorConsumo> {
        repositorio::turnos(&self.base, filtro, con_usos).map_err(de_base)
    }
}

impl Consumos for ModuloConsumo {
    fn anotar(&self, medicion: &Medicion) -> Result<(), ErrorConsumo> {
        repositorio::guardar(&self.base, &en_rango(medicion)).map_err(de_base)
    }

    fn mediciones(&self, proyecto: i64) -> Result<Vec<Medicion>, ErrorConsumo> {
        // Lo anterior a Malacate no: no se sabe cómo acabó ni cuánto tardó.
        let filtro = Filtro { proyecto: Some(proyecto), ..Filtro::default() };
        Ok(self.turnos(filtro, true)?.into_iter().filter(|t| !t.anterior).map(|t| t.medicion).collect())
    }

    fn informe(&self, filtro: Filtro, por: Por) -> Result<Informe, ErrorConsumo> {
        Ok(informe::informe(&self.turnos(filtro, false)?, por))
    }

    fn usos(&self, filtro: Filtro) -> Result<InformeDeUsos, ErrorConsumo> {
        Ok(usos::informe(&self.turnos(filtro, true)?))
    }

    fn exportar(&self, filtro: Filtro) -> Result<String, ErrorConsumo> {
        Ok(informe::csv(&self.turnos(filtro, false)?))
    }

    fn pausar(&self, proyecto: i64, pausa: bool) -> Result<(), ErrorConsumo> {
        repositorio::pausar(&self.base, proyecto, pausa).map_err(de_base)
    }

    fn en_pausa(&self, proyecto: i64) -> Result<bool, ErrorConsumo> {
        repositorio::en_pausa(&self.base, proyecto).map_err(de_base)
    }

    fn buscar_anterior(&self, proyecto: i64, carpetas: &[PathBuf], antes_de: i64) -> Result<Hallazgo, ErrorConsumo> {
        self.hallar(proyecto, &anterior::leer(&self.registros, carpetas, antes_de))
    }

    fn sumar_anterior(&self, proyecto: i64, carpetas: &[PathBuf], antes_de: i64) -> Result<Hallazgo, ErrorConsumo> {
        if self.en_pausa(proyecto)? {
            return Err(ErrorConsumo("El consumo de este proyecto está en pausa.".into()));
        }
        let leido = anterior::leer(&self.registros, carpetas, antes_de);
        repositorio::guardar_anteriores(&self.base, proyecto, &leido.turnos).map_err(de_base)?;
        self.hallar(proyecto, &leido)
    }

    fn quitar_anterior(&self, proyecto: i64) -> Result<(), ErrorConsumo> {
        repositorio::guardar_anteriores(&self.base, proyecto, &[]).map_err(de_base)
    }

    fn borrar(&self, proyecto: Option<i64>) -> Result<(), ErrorConsumo> {
        repositorio::borrar(&self.base, proyecto).map_err(de_base)
    }
}

fn cuenta(n: usize) -> u32 {
    n.try_into().unwrap_or(u32::MAX)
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
