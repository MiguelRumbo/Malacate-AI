//! Traer lo que la persona conversó con cada IA fuera de Malacate. Cada conversación entra solo al proyecto de su carpeta.
//! Ver el ADR 0064.

use crate::Interno;
use crate::repositorio::{Contado, Vino};
use crate::vida::{corto, titulo};
use contratos::avisos::Aviso;
use contratos::git::Git;
use contratos::hilos::*;
use contratos::motores::{Dicha, ErrorMotor, Ia, Intercambio, Previa};
use contratos::permisos::Modo;
use contratos::proyectos::Proyecto;
use nucleo::{a_la_vez, ruta_real};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// De una conversación larguísima entra lo último.
const INTERCAMBIOS: usize = 1_000;
/// De cada mensaje, al asomarse.
const ASOMO: usize = 600;

/// Qué proyecto manda en cada carpeta.
struct Mapa<'a> {
    git: &'a dyn Git,
    proyectos: Vec<Proyecto>,
    /// Casi todas las conversaciones son de las mismas carpetas.
    vistas: RefCell<HashMap<PathBuf, Option<i64>>>,
}

impl Mapa<'_> {
    /// El de la carpeta más honda que la contiene, porque un proyecto puede estar dentro de otro. También vale una copia
    /// de trabajo que la persona hizo por su cuenta.
    fn de(&self, carpeta: &Path) -> Option<i64> {
        if let Some(visto) = self.vistas.borrow().get(carpeta) {
            return *visto;
        }
        // La que ya no existe se compara como se escribió.
        let real = ruta_real(carpeta).unwrap_or_else(|_| carpeta.into());
        let de = real.ancestors().find_map(|lugar| {
            let suyo = |p: &&Proyecto| p.repositorios().any(|r| r == lugar || self.git.reconoce(r, lugar));
            self.proyectos.iter().find(suyo).map(|p| p.id)
        });
        self.vistas.borrow_mut().insert(carpeta.into(), de);
        de
    }

    /// `None`: es de otro proyecto y aquí no entra.
    fn para(&self, proyecto: i64, previa: &Previa) -> Option<Duenio> {
        let tocados: BTreeSet<i64> = previa.carpetas.iter().filter_map(|c| self.de(c)).collect();
        if tocados.is_empty() {
            return Some(Duenio::Nadie);
        }
        if !tocados.contains(&proyecto) {
            return None;
        }
        let otros =
            tocados.iter().filter(|p| **p != proyecto).filter_map(|p| self.proyectos.iter().find(|q| q.id == *p));
        let otros: Vec<String> = otros.map(|p| p.nombre.clone()).collect();
        Some(if otros.is_empty() { Duenio::Este } else { Duenio::Varios(otros) })
    }
}

impl Interno {
    fn de_quien_es(&self) -> Result<Mapa<'_>, ErrorHilos> {
        let proyectos = self.servicios.proyectos.listar().map_err(|e| ErrorHilos::Base(format!("{e:?}")))?;
        Ok(Mapa { git: &*self.servicios.git, proyectos, vistas: RefCell::default() })
    }

    pub(crate) fn de_fuera(&self, proyecto: i64) -> Result<Fuera, ErrorHilos> {
        self.proyecto(proyecto)?;
        let mapa = self.de_quien_es()?;
        let mut fuera = Fuera::default();
        let leidas = a_la_vez(&self.servicios.motores, |m| (m.ia(), m.previas()));
        for (ia, leida) in leidas {
            let previas = match leida {
                Ok(Some(previas)) => previas,
                Ok(None) => {
                    fuera.sin_leer.push((ia, None));
                    continue;
                }
                Err(ErrorMotor::NoInstalado(_)) => continue,
                Err(e) => {
                    fuera.sin_leer.push((ia, Some(por_que(e))));
                    continue;
                }
            };
            let suyas = self.repo.sesiones_suyas(ia)?;
            let traidas = self.repo.traidas(ia)?;
            for previa in previas.into_iter().filter(|p| !suyas.contains(&p.id)) {
                let ya = traidas.get(&previa.id).copied();
                let de = mapa.para(proyecto, &previa).filter(|_| ya.is_none_or(|en| en == proyecto));
                let Some(de) = de else {
                    fuera.ajenas += 1;
                    continue;
                };
                fuera.conversaciones.push(DeFuera {
                    ia,
                    id: previa.id,
                    titulo: previa.titulo,
                    carpeta: previa.carpetas.into_iter().next().unwrap_or_default(),
                    movida: previa.movida,
                    de,
                    traida: ya.is_some(),
                });
            }
        }
        fuera.conversaciones.sort_by_key(|c| std::cmp::Reverse(c.movida));
        Ok(fuera)
    }

    /// Lo que se leyó la primera vez pudo cambiar, o la lista venir de otra pantalla: se vuelve a ver de quién es.
    fn una_de_fuera(
        &self,
        mapa: &Mapa<'_>,
        proyecto: i64,
        cual: &Cual,
    ) -> Result<(Previa, Vec<Intercambio>), ErrorHilos> {
        let motor = self.servicios.motores.iter().find(|m| m.ia() == cual.ia).ok_or(ErrorHilos::NoExiste)?;
        if self.repo.sesiones_suyas(cual.ia)?.contains(&cual.id) {
            return Err(ErrorHilos::NoExiste);
        }
        let (previa, dichas) = motor.previa(&cual.id).map_err(|e| ErrorHilos::NoSeLee(por_que(e)))?;
        mapa.para(proyecto, &previa).ok_or(ErrorHilos::DeOtroProyecto)?;
        if dichas.is_empty() {
            return Err(ErrorHilos::NoSeLee("No tiene mensajes".into()));
        }
        Ok((previa, dichas))
    }

    pub(crate) fn asomarse(&self, proyecto: i64, cual: &Cual) -> Result<Asomo, ErrorHilos> {
        self.proyecto(proyecto)?;
        let (_, dichas) = self.una_de_fuera(&self.de_quien_es()?, proyecto, cual)?;
        let corto = |t: &str| nucleo::tapar(&t.chars().take(ASOMO).collect::<String>());
        let dijo = |i: &Intercambio| {
            i.partes.iter().rev().find_map(|p| match p {
                Dicha::Texto(t) => Some(t.clone()),
                Dicha::Accion(_) => None,
            })
        };
        Ok(Asomo {
            mensajes: u32::try_from(dichas.len()).unwrap_or(u32::MAX),
            primero: corto(&dichas[0].persona),
            ultimo: corto(&dichas.iter().rev().find_map(dijo).unwrap_or_default()),
        })
    }

    pub(crate) fn traer(&self, proyecto: i64, cuales: &[Cual]) -> Result<Traidas, ErrorHilos> {
        let datos = self.proyecto(proyecto)?;
        // Una a la vez: dos ventanas no la traen dos veces.
        let _mudanza = self.mudanza();
        let mapa = self.de_quien_es()?;
        let mut traidas = Traidas::default();
        for cual in cuales {
            match self.traer_una(&datos, &mapa, cual) {
                Ok(hilo) => {
                    self.anunciar(Aviso::Hilo(hilo.clone()));
                    traidas.hilos.push(hilo);
                }
                Err(error) => traidas.fallas.push((cual.clone(), error)),
            }
        }
        Ok(traidas)
    }

    fn traer_una(&self, proyecto: &Proyecto, mapa: &Mapa<'_>, cual: &Cual) -> Result<Hilo, ErrorHilos> {
        if self.repo.traidas(cual.ia)?.contains_key(&cual.id) {
            return Err(ErrorHilos::YaAbierta);
        }
        let (previa, mut dichas) = self.una_de_fuera(mapa, proyecto.id, cual)?;
        let sobran = dichas.len().saturating_sub(INTERCAMBIOS);
        dichas.drain(..sobran);
        let titulo = titulo(&previa.titulo);
        // Donde nacerá su copia cuando la persona le escriba: hasta entonces no ocupa disco.
        let lugar = self.servicios.copias.join(corto(&proyecto.nombre, "proyecto"));
        let copia = lugar.join(format!("traida-{}-{}", corto(&previa.id, "x"), nucleo::ahora()));
        let desde = previa.carpetas.first().cloned().unwrap_or_default();
        let nota = Contenido::Traida {
            ia: cual.ia,
            carpeta: desde.to_string_lossy().into_owned(),
            recortados: u32::try_from(sobran).unwrap_or(u32::MAX),
        };
        let de = Vino { cual: cual.clone(), titulo, carpeta: desde.to_string_lossy().into_owned(), nota };
        let turnos: Vec<Contado> = dichas.into_iter().map(|d| contado(cual.ia, d)).collect();
        self.repo.traer(proyecto.id, &copia.to_string_lossy(), &de, &turnos)
    }

    /// La persona le escribió: nace su copia. Si no se puede, sigue como estaba.
    pub(crate) fn darle_carpeta(&self, hilo: i64) -> Result<(), ErrorHilos> {
        let _mudanza = self.mudanza();
        let datos = self.repo.hilo(hilo)?;
        if datos.situacion != Situacion::Traido {
            return Ok(());
        }
        let proyecto = self.proyecto(datos.proyecto)?;
        let vino = self.repo.de_donde_vino(hilo)?.map(PathBuf::from);
        // Si trabajó en otro de los repositorios del proyecto, sigue en ese.
        let suyo = vino.and_then(|v| proyecto.repositorios().find(|r| v.starts_with(r)));
        let carpeta = suyo.unwrap_or(&proyecto.carpeta);
        let lugar = self.servicios.copias.join(corto(&proyecto.nombre, "proyecto"));
        let nombre = corto(datos.titulo.as_deref().unwrap_or_default(), "hilo");
        let creada = self.servicios.git.crear(carpeta, &lugar, &nombre, None).map_err(|e| ErrorHilos::Git(e.0))?;
        self.repo.con_carpeta(hilo, &creada.carpeta.to_string_lossy(), &creada.desde)?;
        self.anunciar(Aviso::Hilo(self.repo.hilo(hilo)?));
        Ok(())
    }

    /// Solo se quita de Malacate: la de su aplicación queda igual, y se puede volver a traer.
    pub(crate) fn quitar_traida(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.repo.olvidar_traida(hilo)?;
        self.situar(hilo, Situacion::Vaciado).map(drop)
    }
}

fn por_que(error: ErrorMotor) -> String {
    match error {
        ErrorMotor::NoDisponible(que) => que,
        otro => otro.to_string(),
    }
}

fn contado(ia: Ia, dicha: Intercambio) -> Contado {
    let persona = dicha.persona;
    let mut contenidos = vec![Contenido::Mensaje(persona.clone())];
    contenidos.push(Contenido::Inicio {
        tarea: None,
        nivel: None,
        ia,
        modelo: dicha.modelo,
        esfuerzo: None,
        modo: Modo::Preguntar,
        paquete: None,
        regla: None,
    });
    for (n, parte) in dicha.partes.into_iter().enumerate() {
        match parte {
            Dicha::Texto(texto) => contenidos.push(Contenido::Texto(texto)),
            Dicha::Accion(que) => {
                let id = format!("traida-{n}");
                contenidos.push(Contenido::AccionInicia { id: id.clone(), que });
                contenidos.push(Contenido::AccionTermina { id, bien: true, salida: String::new() });
            }
        }
    }
    contenidos.push(Contenido::Fin);
    Contado { cuando: dicha.cuando, persona, contenidos }
}
