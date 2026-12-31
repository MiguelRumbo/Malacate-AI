//! Volver los archivos a como estaban antes de un turno, y arrepentirse. Ver el ADR 0053.

use crate::Interno;
use crate::cambios::de_git;
use crate::repositorio::sin_carpeta;
use contratos::git::Cambios;
use contratos::hilos::*;
use contratos::permisos::Modo;
use std::path::PathBuf;

/// Va antes del siguiente mensaje: la sesión de la IA recuerda haberlo hecho.
pub(crate) const DESHECHO: &str = "Aviso de Malacate: antes de este mensaje, la persona deshizo los cambios de \
     archivos de lo último que se trabajó aquí. Los archivos están como antes de eso: no des por hecho ese trabajo ni lo \
     repitas sin que te lo pidan. Los commits que hubiera siguen en el historial.";

/// Un turno, cómo estaban los archivos antes de él y, si se deshizo, cómo estaban al deshacerlo.
pub(crate) struct Hecho {
    pub turno: i64,
    pub punto: Option<String>,
    pub deshecho: Option<String>,
}

impl Interno {
    /// La carpeta de un hilo en el que nadie trabaja. Con el candado puesto, ningún turno empieza.
    fn en_calma(&self, activos: &crate::Activos, hilo: i64) -> Result<PathBuf, ErrorHilos> {
        let datos = self.repo.hilo(hilo)?;
        if datos.padre.is_some() {
            return Err(ErrorHilos::EsAyudante);
        }
        if self.es_ciego(hilo) {
            return Err(ErrorHilos::NoExiste);
        }
        if sin_carpeta(datos.situacion) {
            return Err(ErrorHilos::EnPapelera);
        }
        self.reparar(activos, hilo)?;
        if self.ocupado(activos, &datos)? {
            return Err(ErrorHilos::Ocupado);
        }
        self.sin_ayudantes_trabajando(activos, hilo)?;
        self.carpeta_de(&datos)
    }

    /// El último turno que dejó cambios sin deshacer, con lo que cambió desde antes de él.
    pub(crate) fn deshacible(&self, hilo: i64) -> Result<Deshacible, ErrorHilos> {
        let hechos = self.repo.hechos(hilo)?;
        let rehacer = hechos.first().filter(|h| h.deshecho.is_some()).map(|h| h.turno);
        let nada = Deshacible { deshacer: None, cambios: Cambios::default(), rehacer };
        let carpeta = self.carpeta_de(&self.repo.hilo(hilo)?)?;
        for h in hechos.into_iter().filter(|h| h.deshecho.is_none()) {
            let Some(punto) = h.punto else {
                let eventos = self.repo.eventos_de(h.turno)?;
                if eventos.iter().any(|e| matches!(e.contenido, Contenido::Inicio { modo: Modo::Plan, .. })) {
                    continue;
                }
                // De este no se sabe cómo estaba: deshacer uno anterior se lo llevaría también, sin decirlo.
                return Ok(nada);
            };
            let cambios = self.servicios.git.cambios(&carpeta, Some(&punto)).map_err(de_git)?;
            if cambios.total > 0 {
                return Ok(Deshacible { deshacer: Some(h.turno), cambios, ..nada });
            }
        }
        Ok(nada)
    }

    /// `turno` es el que vio la persona. Devuelve los archivos que no se pudieron regresar.
    pub(crate) fn deshacer(&self, hilo: i64, turno: i64) -> Result<Vec<String>, ErrorHilos> {
        let activos = self.activos();
        let carpeta = self.en_calma(&activos, hilo)?;
        let ve = self.deshacible(hilo)?;
        if ve.deshacer != Some(turno) {
            return Err(ErrorHilos::SinPunto);
        }
        let punto = self.repo.hechos(hilo)?.into_iter().find(|h| h.turno == turno).and_then(|h| h.punto);
        let punto = punto.ok_or(ErrorHilos::SinPunto)?;
        let git = &self.servicios.git;
        let ahora = git.marcar(&carpeta).map_err(de_git)?.ok_or(ErrorHilos::SinPunto)?;
        // Se anota antes: si la app muere a medias, «Rehacer» sabe a dónde volver.
        self.repo.anotar_deshecho(hilo, turno, &ahora)?;
        let quedan = git.regresar(&carpeta, &ahora, &punto).map_err(|e| {
            let _ = self.repo.olvidar_deshecho(hilo, &ahora);
            let _ = git.soltar_marcas(&carpeta, std::slice::from_ref(&ahora));
            de_git(e)
        })?;
        let archivos = ve.cambios.total.saturating_sub(quedan.len() as u32);
        self.guardar(hilo, self.ultimo_de(hilo, turno)?, &[Contenido::Deshecho { archivos }], None)?;
        self.calificar(hilo, false);
        Ok(quedan)
    }

    pub(crate) fn rehacer(&self, hilo: i64, turno: i64) -> Result<Vec<String>, ErrorHilos> {
        let activos = self.activos();
        let carpeta = self.en_calma(&activos, hilo)?;
        let ultimo = self.repo.hechos(hilo)?.into_iter().next().filter(|h| h.turno == turno);
        let marca = ultimo.and_then(|h| h.deshecho).ok_or(ErrorHilos::SinPunto)?;
        let git = &self.servicios.git;
        let ahora = git.marcar(&carpeta).map_err(de_git)?.ok_or(ErrorHilos::SinPunto)?;
        let quedan = git.regresar(&carpeta, &ahora, &marca).map_err(de_git);
        let _ = git.soltar_marcas(&carpeta, &[ahora]);
        let quedan = quedan?;
        let regresan = self.repo.hechos(hilo)?.into_iter().filter(|h| h.deshecho.as_ref() == Some(&marca));
        let regresan: Vec<i64> = regresan.map(|h| h.turno).collect();
        self.repo.olvidar_deshecho(hilo, &marca)?;
        let _ = git.soltar_marcas(&carpeta, &[marca]);
        self.guardar(hilo, turno, &[Contenido::Rehecho], None)?;
        for turno in regresan {
            let _ = self.servicios.aprendizaje.olvidar_calificacion(turno);
        }
        self.calificar(hilo, false);
        Ok(quedan)
    }

    fn ultimo_de(&self, hilo: i64, si_no: i64) -> Result<i64, ErrorHilos> {
        Ok(self.repo.ultimo_turno(hilo)?.map_or(si_no, |(turno, ..)| turno))
    }
}
