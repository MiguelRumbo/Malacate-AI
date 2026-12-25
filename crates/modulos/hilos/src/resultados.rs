//! Qué archivos aparecieron mientras trabajaba cada IA. Se comparan los del repositorio antes y después del turno.

use crate::Interno;
use crate::repositorio::sin_carpeta;
use contratos::git::Inventario;
use contratos::hilos::*;
use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

/// Más que esto en un turno es una descarga o una copia, no resultados.
const POR_TURNO: usize = 100;
const MOSTRADOS: usize = 200;

/// `None` si no se puede saber: sin repositorio, o la IA cambió de rama y todo parecería nuevo.
pub fn creados(antes: Option<&Inventario>, despues: Option<&Inventario>) -> Option<Vec<String>> {
    let (antes, despues) = (antes?, despues?);
    if antes.rama != despues.rama {
        return None;
    }
    let nuevos: Vec<String> = despues.archivos.difference(&antes.archivos).take(POR_TURNO).cloned().collect();
    (!nuevos.is_empty()).then_some(nuevos)
}

impl Interno {
    pub(crate) fn inventario(&self, carpeta: &Path) -> Option<Inventario> {
        self.servicios.git.inventario(carpeta).ok()?
    }

    /// Lo que apareció en un turno que nadie cerró. Puede incluir lo que la persona creó antes de volver a abrir la app.
    pub(crate) fn creados_sin_anotar(&self, hilo: i64, turno: i64) -> Option<Vec<String>> {
        let antes = self.repo.antes(turno).ok()??;
        let hilo = self.repo.hilo(hilo).ok()?;
        let carpeta = self.carpeta(&hilo, &self.proyecto(hilo.proyecto).ok()?).ok()?;
        creados(Some(&antes), self.inventario(&carpeta).as_ref())
    }

    pub(crate) fn resultados(&self, proyecto: i64) -> Result<Vec<Resultado>, ErrorHilos> {
        let de_proyecto = self.proyecto(proyecto)?.carpeta;
        let hilos = self.repo.todos(proyecto)?;
        let mut vistos = HashSet::new();
        let mut salida = Vec::new();
        for r in self.repo.creados(proyecto)? {
            let Some(suyo) = hilos.iter().find(|h| h.id == r.hilo && !self.es_ciego(h.id)) else { continue };
            let carpeta = suyo.copia.as_ref().unwrap_or(&de_proyecto);
            let dentro = Path::new(&r.ruta).components().all(|c| matches!(c, Component::Normal(_)));
            let sigue = || carpeta.join(&r.ruta).symlink_metadata().is_ok();
            if dentro && vistos.insert((r.hilo, r.ruta.clone())) && sigue() {
                salida.push(r);
            }
            if salida.len() == MOSTRADOS {
                break;
            }
        }
        Ok(salida)
    }

    pub(crate) fn entorno(&self, hilo: i64) -> Result<Entorno, ErrorHilos> {
        let hilo = self.repo.hilo(hilo)?;
        let en_papelera =
            Some(self.en_papelera(hilo.id)).filter(|p| hilo.situacion == Situacion::EnPapelera && p.exists());
        let proyecto = self.proyecto(hilo.proyecto)?;
        let instalar = self.por_instalar(&hilo);
        let copia = en_papelera.or(hilo.copia);
        let repositorio = copia.as_ref().and_then(|c| self.repo_de(&proyecto, c)).filter(|r| *r != proyecto.carpeta);
        let repositorio = repositorio.map(PathBuf::from);
        let carpeta = copia.unwrap_or(proyecto.carpeta);
        let git = self.servicios.git.estado(&carpeta).ok().flatten();
        Ok(Entorno { repositorio, carpeta, git: git.map(|g| GitDelHilo { rama: g.rama, cambios: g.total }), instalar })
    }

    /// Una copia nace sin lo que Git ignora. Si el hilo cambió qué se instala no se ofrece: correría con los
    /// permisos de la persona algo que escribió una IA.
    fn por_instalar(&self, hilo: &Hilo) -> Option<String> {
        let copia = hilo.copia.as_ref().filter(|_| !sin_carpeta(hilo.situacion))?;
        if !copia.join("package-lock.json").is_file() || copia.join("node_modules").exists() {
            return None;
        }
        let desde = self.repo.desde(hilo.id).ok()??;
        let cambiados = self.servicios.git.cambiados(copia, &desde).ok()?;
        let decide =
            |r: &String| ["package.json", "package-lock.json", ".npmrc"].contains(&r.rsplit('/').next().unwrap());
        (!cambiados.iter().any(decide)).then(|| "npm ci --ignore-scripts".into())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn con(rama: &str, archivos: &[&str]) -> Inventario {
        Inventario { rama: Some(rama.into()), archivos: archivos.iter().map(|a| a.to_string()).collect() }
    }

    #[test]
    fn rf_64_solo_lo_que_aparecio() {
        let (antes, despues) = (con("main", &["a", "b"]), con("main", &["a", "c"]));
        assert_eq!(creados(Some(&antes), Some(&despues)), Some(vec!["c".into()]));
        assert_eq!(creados(Some(&antes), Some(&antes)), None);
        assert_eq!(creados(None, Some(&despues)), None);
        assert_eq!(creados(Some(&antes), Some(&con("otra", &["c"]))), None);
    }
}
