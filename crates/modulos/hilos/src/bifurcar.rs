//! Seguir una conversación por otro camino, desde uno de sus turnos.

use crate::Interno;
use crate::cambios::de_git;
use crate::vida::{corto, de_motivo, titulo};
use contratos::avisos::Aviso;
use contratos::hilos::*;
use contratos::permisos::Modo;

impl Interno {
    /// Otra copia con los archivos como quedaron tras ese turno, y la conversación hasta ahí. El original no cambia.
    pub(crate) fn bifurcar(&self, hilo: i64, turno: i64, nombre: &str) -> Result<Abierto, ErrorHilos> {
        let nombre = titulo(nombre);
        if nombre.is_empty() {
            return Err(ErrorHilos::TextoVacio);
        }
        let de = self.repo.hilo(hilo)?;
        if de.padre.is_some() {
            return Err(ErrorHilos::EsAyudante);
        }
        if self.es_ciego(hilo) || !self.repo.turnos(hilo)?.contains(&turno) {
            return Err(ErrorHilos::NoExiste);
        }
        if matches!(de.situacion, Situacion::EnPapelera | Situacion::Vaciado) {
            return Err(ErrorHilos::EnPapelera);
        }
        let proyecto = self.proyecto(de.proyecto)?;
        let carpeta = self.carpeta(&de, &proyecto).map_err(de_motivo)?;
        let git = &self.servicios.git;
        let guardado = self.punto_tras(hilo, turno)?;
        let (marca, mia) = match guardado {
            Some(marca) => (marca, false),
            // Nada cambió desde entonces: son los archivos de ahora, y nadie debe estar tocándolos.
            None if self.activos().contains_key(&hilo) => return Err(ErrorHilos::Ocupado),
            None => (git.marcar(&carpeta).map_err(de_git)?.ok_or(ErrorHilos::SinPunto)?, true),
        };
        let lugar = self.servicios.copias.join(corto(&proyecto.nombre, "proyecto"));
        let creada = git.crear(&carpeta, &lugar, &corto(&nombre, "hilo"), None).and_then(|creada| {
            git.poner(&creada.carpeta, &marca)?;
            Ok(creada)
        });
        if mia {
            let _ = git.soltar_marcas(&carpeta, std::slice::from_ref(&marca));
        }
        let creada = creada.map_err(de_git)?;
        let nuevo = self.repo.abrir_hilo(de.proyecto, &creada.carpeta.to_string_lossy())?.id;
        // Los cambios se siguen contando desde donde nació el original.
        let desde = self.repo.desde(hilo)?.unwrap_or(creada.desde);
        self.repo.nombrar(nuevo, &nombre, &desde)?;
        if let Some(agente) = de.agente {
            self.repo.poner_agente(nuevo, agente)?;
        }
        if self.se_prepara(&de)? {
            self.repo.por_preparar(nuevo)?;
        }
        self.repo.copiar_historia(hilo, turno, nuevo)?;
        let nuevo = self.repo.hilo(nuevo)?;
        self.anunciar(Aviso::Hilo(nuevo.clone()));
        Ok(Abierto { hilo: nuevo, sin_guardar: 0, con_lfs: creada.con_lfs })
    }

    /// Cómo estaban los archivos antes del siguiente turno que los tocó. `None`: ninguno los tocó.
    fn punto_tras(&self, hilo: i64, turno: i64) -> Result<Option<String>, ErrorHilos> {
        // Lo deshicieron después: así estaban al deshacerlo.
        if let Some(marca) = self.repo.hechos(hilo)?.into_iter().find(|h| h.turno == turno).and_then(|h| h.deshecho) {
            return Ok(Some(marca));
        }
        for (siguiente, punto) in self.repo.puntos_tras(hilo, turno)? {
            if punto.is_some() {
                return Ok(punto);
            }
            let eventos = self.repo.eventos_de(siguiente)?;
            let solo_miro = eventos.iter().any(|e| matches!(e.contenido, Contenido::Inicio { modo: Modo::Plan, .. }));
            if !solo_miro {
                return Err(ErrorHilos::SinPunto);
            }
        }
        Ok(None)
    }
}
