//! Lo que una IA necesita saber para empezar o continuar.

mod adjuntos;
mod paquete;
mod repositorio;

use contratos::contexto::*;
use contratos::motores::Ia;
use nucleo::{Base, ErrorBase, carpeta_de_trabajo, tapar};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Caracteres.
/// Una IA que propone sin parar no llena la pantalla.
const POR_RESPONDER: usize = 20;
const LARGO_DECISION: usize = 2000;

/// Bytes de texto que viajan en cada hilo nuevo, entre todo lo fijado.
const TOPE_FIJADO: usize = 64 * 1024;

pub struct ModuloContexto {
    base: Base,
    /// Aquí se copian los archivos adjuntos.
    raiz: PathBuf,
    casa: PathBuf,
}

/// Lo que una IA sabe del proyecto por el último paquete que recibió.
#[derive(Default, PartialEq, Serialize, Deserialize)]
struct Sabe {
    decisiones: Vec<String>,
    /// Id, nombre y si iba fijado.
    adjuntos: Vec<(i64, String, bool)>,
}

impl Sabe {
    /// Sin adjuntos se escribe como en el corte 1B: así las sesiones de antes no reciben un paquete de más.
    fn escrito(&self) -> Result<String, serde_json::Error> {
        if self.adjuntos.is_empty() { serde_json::to_string(&self.decisiones) } else { serde_json::to_string(self) }
    }

    fn leer(texto: &str) -> Self {
        serde_json::from_str(texto).unwrap_or_default()
    }
}

impl ModuloContexto {
    /// `raiz` es donde se copian los adjuntos y `casa`, la carpeta personal: ni ella ni una que la contenga se vincula.
    pub fn abrir(base: Base, raiz: &Path, casa: &Path) -> Result<Self, ErrorContexto> {
        repositorio::migrar(&base).map_err(de_base)?;
        let casa = nucleo::ruta_real(casa).map_err(|e| ErrorContexto::Base(e.to_string()))?;
        Ok(Self { base, raiz: raiz.into(), casa })
    }

    /// Los que esa IA recibe y siguen en su lugar.
    fn para(&self, proyecto: i64, ia: Option<Ia>) -> Result<Vec<Adjunto>, ErrorContexto> {
        let mut todos = self.adjuntos(proyecto)?;
        todos.retain(|a| !a.falta && ia.is_none_or(|ia| !a.apagadas.contains(&ia)));
        Ok(todos)
    }

    fn agregar(
        &self,
        proyecto: i64,
        nombre: String,
        origen: Origen,
        apagadas: &[Ia],
    ) -> Result<Adjunto, ErrorContexto> {
        let apagadas = apagadas.to_vec();
        let nuevo =
            Adjunto { id: 0, proyecto, nombre, origen, fijado: false, apagadas, tokens: None, creado: 0, falta: false };
        repositorio::insertar_adjunto(&self.base, &nuevo).map_err(de_base)
    }
}

/// Una ruta contiene su nombre.
fn los_largos_primero(mut nombres: Vec<String>) -> Vec<String> {
    nombres.sort_by_key(|n| std::cmp::Reverse(n.len()));
    nombres
}

impl Contexto for ModuloContexto {
    fn armar(&self, material: &Material) -> Result<Paquete, ErrorContexto> {
        let mut decisiones = self.decisiones(material.proyecto)?;
        decisiones.extend(material.ensaya.clone().map(|texto| Decision {
            id: 0,
            proyecto: material.proyecto,
            texto,
            propuso: None,
            hilo: None,
            guardada: None,
            prueba: None,
        }));
        let mut suyos = Vec::new();
        let mut ajenos = Vec::new();
        let sabia = Sabe::leer(material.sabia.as_deref().unwrap_or("[]"));
        for a in self.adjuntos(material.proyecto)? {
            let ruta = adjuntos::ruta(&self.raiz, &a);
            if material.ia.is_some_and(|ia| a.apagadas.contains(&ia)) {
                ajenos.extend(ruta.map(|r| r.display().to_string()));
                ajenos.push(a.nombre);
            } else if !a.falta {
                let ya = sabia.adjuntos.iter().any(|(id, _, fijado)| *id == a.id && *fijado);
                let texto = if a.fijado && !ya { adjuntos::contenido(&self.raiz, &a) } else { None };
                suyos.push(paquete::DeAdjunto { ruta, texto, ya: a.fijado && ya, adjunto: a });
            }
        }
        let ajenos = los_largos_primero(ajenos);
        let tenia = !sabia.adjuntos.is_empty();
        let paquete = paquete::armar(material, &decisiones, &suyos, tenia, &ajenos);
        repositorio::guardar_paquete(&self.base, material.proyecto, paquete).map_err(de_base)
    }

    fn para_ella(&self, proyecto: i64, ia: Ia, texto: &str) -> Result<String, ErrorContexto> {
        let apagados = self.adjuntos(proyecto)?.into_iter().filter(|a| a.apagadas.contains(&ia));
        let ajenos =
            apagados.flat_map(|a| [adjuntos::ruta(&self.raiz, &a).map(|r| r.display().to_string()), Some(a.nombre)]);
        Ok(paquete::limpio(texto, &los_largos_primero(ajenos.flatten().collect())))
    }

    fn paquete(&self, id: i64) -> Result<Paquete, ErrorContexto> {
        repositorio::paquete(&self.base, id).map_err(de_base)?.ok_or(ErrorContexto::NoExiste)
    }

    fn decisiones(&self, proyecto: i64) -> Result<Vec<Decision>, ErrorContexto> {
        repositorio::decisiones(&self.base, proyecto).map_err(de_base)
    }

    fn guardar_decision(&self, proyecto: i64, texto: &str) -> Result<Decision, ErrorContexto> {
        repositorio::insertar_decision(&self.base, proyecto, &revisar(texto)?, None).map_err(de_base)
    }

    fn guardar_leccion(
        &self,
        proyecto: i64,
        texto: &str,
        prueba: &Prueba,
        propuesta: Option<i64>,
    ) -> Result<Decision, ErrorContexto> {
        let texto = revisar(texto)?;
        let visto = revisar(&prueba.visto).map_err(|e| match e {
            ErrorContexto::TextoVacio => ErrorContexto::SinPrueba,
            otro => otro,
        })?;
        let prueba = Prueba { visto, ..*prueba };
        let Some(propuesta) = propuesta else {
            return repositorio::insertar_decision(&self.base, proyecto, &texto, Some(&prueba)).map_err(de_base);
        };
        // Solo la de ese proyecto.
        if !self.recuerdos(proyecto)?.iter().any(|r| r.id == propuesta) {
            return Err(ErrorContexto::NoExiste);
        }
        let guardada = repositorio::responder(&self.base, propuesta, Some(&texto), Some(&prueba)).map_err(de_base)?;
        guardada.flatten().ok_or(ErrorContexto::NoExiste)
    }

    fn cambiar_decision(&self, id: i64, texto: &str) -> Result<Decision, ErrorContexto> {
        repositorio::cambiar_decision(&self.base, id, &revisar(texto)?).map_err(de_base)?.ok_or(ErrorContexto::NoExiste)
    }

    fn quitar_decision(&self, id: i64) -> Result<(), ErrorContexto> {
        match repositorio::quitar_decision(&self.base, id).map_err(de_base)? {
            true => Ok(()),
            false => Err(ErrorContexto::NoExiste),
        }
    }

    fn proponer_recuerdo(&self, proyecto: i64, hilo: i64, ia: Ia, texto: &str) -> Result<(), ErrorContexto> {
        let texto = texto.trim();
        let limpio = revisar(texto)?;
        // Tapado no diría nada, y la IA debe saber que ahí no van.
        if limpio != texto {
            return Err(ErrorContexto::Secretos(Vec::new()));
        }
        if self.recuerdos(proyecto)?.len() >= POR_RESPONDER {
            return Err(ErrorContexto::NoCabe);
        }
        let guardada = self.decisiones(proyecto)?.iter().any(|d| d.texto == limpio);
        if guardada || !repositorio::proponer(&self.base, proyecto, hilo, ia, &limpio).map_err(de_base)? {
            return Err(ErrorContexto::YaEsta);
        }
        Ok(())
    }

    fn recuerdos(&self, proyecto: i64) -> Result<Vec<Recuerdo>, ErrorContexto> {
        repositorio::recuerdos(&self.base, proyecto).map_err(de_base)
    }

    fn responder_recuerdo(&self, id: i64, guardar: Option<&str>) -> Result<Option<Decision>, ErrorContexto> {
        let texto = guardar.map(revisar).transpose()?;
        repositorio::responder(&self.base, id, texto.as_deref(), None).map_err(de_base)?.ok_or(ErrorContexto::NoExiste)
    }

    fn adjuntos(&self, proyecto: i64) -> Result<Vec<Adjunto>, ErrorContexto> {
        let mut todos = repositorio::adjuntos(&self.base, proyecto).map_err(de_base)?;
        for a in &mut todos {
            a.falta = !matches!(a.origen, Origen::Enlace { .. }) && adjuntos::ruta(&self.raiz, a).is_none();
        }
        Ok(todos)
    }

    fn revisar(&self, ruta: &Path) -> Candidato {
        adjuntos::revisar(ruta, &self.casa)
    }

    fn adjuntar(&self, proyecto: i64, ruta: &Path, cubrir: bool, apagadas: &[Ia]) -> Result<Adjunto, ErrorContexto> {
        if ruta.is_dir() {
            let real = carpeta_de_trabajo(ruta, &self.casa).map_err(ErrorContexto::NoSePuede)?;
            let nombre = real.file_name().unwrap_or_default().to_string_lossy().into_owned();
            return self.agregar(proyecto, nombre, Origen::Carpeta { ruta: real }, apagadas);
        }
        let mut archivo = adjuntos::archivo(ruta)?;
        let secretos = archivo.secretos();
        if !secretos.is_empty() {
            if !cubrir {
                return Err(ErrorContexto::Secretos(secretos));
            }
            archivo.datos = archivo.texto().map(tapar).unwrap_or_default().into_bytes();
        }
        let tokens = archivo.texto().map(|t| adjuntos::tokens(t.len()));
        let nuevo = Adjunto {
            id: 0,
            proyecto,
            nombre: archivo.nombre.clone(),
            origen: Origen::Archivo,
            fijado: false,
            apagadas: apagadas.to_vec(),
            tokens,
            creado: 0,
            falta: false,
        };
        let nuevo = repositorio::insertar_adjunto(&self.base, &nuevo).map_err(de_base)?;
        if let Err(error) = adjuntos::copiar(&self.raiz, &nuevo, &archivo.datos) {
            let _ = self.quitar_adjunto(nuevo.id);
            return Err(error);
        }
        Ok(nuevo)
    }

    fn adjuntar_enlace(&self, proyecto: i64, url: &str, apagadas: &[Ia]) -> Result<Adjunto, ErrorContexto> {
        let url = adjuntos::enlace(url)?;
        self.agregar(proyecto, url.clone(), Origen::Enlace { url }, apagadas)
    }

    fn cambiar_adjunto(&self, id: i64, fijado: bool, apagadas: &[Ia]) -> Result<Adjunto, ErrorContexto> {
        let antes = repositorio::adjunto(&self.base, id).map_err(de_base)?.ok_or(ErrorContexto::NoExiste)?;
        if fijado && !antes.fijado {
            let pesa = |a: &Adjunto| adjuntos::contenido(&self.raiz, a).map(|t| t.len());
            let nuevo = pesa(&antes)
                .ok_or_else(|| ErrorContexto::NoSePuede("Solo se puede fijar un archivo de texto.".into()))?;
            let otros = self.adjuntos(antes.proyecto)?;
            let otros: usize = otros.iter().filter(|a| a.fijado).filter_map(pesa).sum();
            if otros + nuevo > TOPE_FIJADO {
                return Err(ErrorContexto::NoCabe);
            }
        }
        repositorio::cambiar_adjunto(&self.base, id, fijado, apagadas).map_err(de_base)?.ok_or(ErrorContexto::NoExiste)
    }

    fn quitar_adjunto(&self, id: i64) -> Result<(), ErrorContexto> {
        let a = repositorio::adjunto(&self.base, id).map_err(de_base)?.ok_or(ErrorContexto::NoExiste)?;
        if a.origen == Origen::Archivo {
            match std::fs::remove_dir_all(adjuntos::carpeta(&self.raiz, &a)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(ErrorContexto::NoSePuede(format!("No pude borrar la copia: {e}.")));
                }
                _ => {}
            }
        }
        repositorio::quitar_adjunto(&self.base, id).map_err(de_base)
    }

    fn lecturas(&self, proyecto: i64, ia: Ia) -> Result<Vec<PathBuf>, ErrorContexto> {
        let suyos = self.para(proyecto, Some(ia))?;
        let mut carpetas: Vec<PathBuf> = suyos
            .iter()
            .filter_map(|a| {
                let ruta = adjuntos::ruta(&self.raiz, a)?;
                if a.origen == Origen::Archivo { ruta.parent().map(Path::to_path_buf) } else { Some(ruta) }
            })
            .collect();
        carpetas.sort();
        carpetas.dedup();
        Ok(carpetas)
    }

    fn conoce(&self, proyecto: i64, ia: Ia, ensaya: Option<&str>) -> Result<String, ErrorContexto> {
        let suyas = self.decisiones(proyecto)?.into_iter().map(|d| d.texto);
        let decisiones = suyas.chain(ensaya.map(String::from)).collect();
        let adjuntos = self.para(proyecto, Some(ia))?.into_iter().map(|a| (a.id, a.nombre, a.fijado)).collect();
        Sabe { decisiones, adjuntos }.escrito().map_err(|e| ErrorContexto::Base(e.to_string()))
    }
}

/// El texto tal como se puede guardar.
fn revisar(texto: &str) -> Result<String, ErrorContexto> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(ErrorContexto::TextoVacio);
    }
    if texto.chars().count() > LARGO_DECISION {
        return Err(ErrorContexto::MuyLargo);
    }
    Ok(tapar(texto))
}

fn de_base(error: ErrorBase) -> ErrorContexto {
    ErrorContexto::Base(error.to_string())
}
