//! Cuenta hechos y propone reglas de reparto.

mod repositorio;
mod umbrales;

use contratos::aprendizaje::*;
use contratos::cuotas::Cuotas;
use contratos::motores::Ia;
use contratos::proyectos::{ErrorProyectos, Proyectos, Reglas};
use contratos::reparto::{Origen, Preferencia, Regla, Tarea};
use nucleo::{Base, ErrorBase, ahora};
use repositorio::{Estado, Fila};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use umbrales::CODIGO;

const HACEN_FALTA: u32 = 30;

pub struct ModuloAprendizaje {
    base: Base,
    proyectos: Arc<dyn Proyectos>,
    cuotas: Arc<dyn Cuotas>,
    /// Una operación a la vez: entre leer y escribir nadie más decide. No es el candado de la base.
    turno: Mutex<()>,
}

impl ModuloAprendizaje {
    pub fn abrir(base: Base, proyectos: Arc<dyn Proyectos>, cuotas: Arc<dyn Cuotas>) -> Result<Self, ErrorAprendizaje> {
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self { base, proyectos, cuotas, turno: Mutex::new(()) })
    }

    fn esperar(&self) -> MutexGuard<'_, ()> {
        // Lo que protege está en disco: un pánico anterior no lo deja a medias.
        self.turno.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn reglas(&self, proyecto: i64) -> Result<Reglas, ErrorAprendizaje> {
        Ok(self.proyectos.obtener(proyecto).map_err(de_proyectos)?.reglas)
    }

    fn cambiar(&self, proyecto: i64, mut cambio: impl FnMut(&mut Vec<Regla>)) -> Result<(), ErrorAprendizaje> {
        self.proyectos.cambiar_reparto(proyecto, &mut cambio).map_err(de_proyectos)
    }

    fn quitar_regla(&self, fila: &Fila) -> Result<(), ErrorAprendizaje> {
        let Some(id) = fila.regla else { return Ok(()) };
        self.cambiar(fila.proyecto, |reparto| reparto.retain(|r| r.id != id || r.origen != Origen::Aprendida))
    }

    fn encender(&self, proyecto: i64, ids: &[i64], encendida: bool) -> Result<(), ErrorAprendizaje> {
        self.cambiar(proyecto, |reparto| {
            let suyas = reparto.iter_mut().filter(|r| r.origen == Origen::Aprendida && ids.contains(&r.id));
            suyas.for_each(|r| r.encendida = encendida);
        })
    }

    fn guardar(&self, fila: &mut Fila) -> Result<(), ErrorAprendizaje> {
        repositorio::guardar(&self.base, fila).map_err(de_base)
    }

    fn filas(&self, proyecto: i64) -> Result<Vec<Fila>, ErrorAprendizaje> {
        repositorio::ajustes(&self.base, proyecto).map_err(de_base)
    }

    fn mas_nuevo(&self, proyecto: i64) -> Result<i64, ErrorAprendizaje> {
        let hechos = repositorio::hechos(&self.base, proyecto).map_err(de_base)?;
        Ok(hechos.last().map_or(i64::MIN, |h| h.cuando))
    }

    fn cambia_estado(&self, mut fila: Fila, estado: Estado, cuando: i64) -> Result<(), ErrorAprendizaje> {
        fila.estado = estado;
        fila.desde = cuando;
        fila.visto = self.mas_nuevo(fila.proyecto)?;
        self.guardar(&mut fila)
    }

    /// Primero queda el ajuste y después la regla: nunca hay una regla aprendida que no se pueda deshacer.
    /// Si la regla no se guarda, el ajuste vuelve a como estaba.
    fn aplicar(&self, mut fila: Fila, antes: Option<Estado>) -> Result<(), ErrorAprendizaje> {
        let proyecto = fila.proyecto;
        let reglas = self.reglas(proyecto)?;
        let pausa = repositorio::en_pausa(&self.base, proyecto).map_err(de_base)?;
        let Some(mut regla) = regla_de(&fila.que, &reglas) else {
            self.quitar_regla(&fila)?;
            return repositorio::quitar(&self.base, fila.id).map_err(de_base);
        };
        let puesta = reglas
            .reparto
            .iter()
            .any(|r| Some(r.id) == fila.regla && r.origen == Origen::Aprendida && r.texto == regla.texto);
        if !puesta {
            regla.id = reglas.reparto.iter().map(|r| r.id).max().unwrap_or(0) + 1;
            regla.encendida = !pausa;
            fila.regla = Some(regla.id);
            fila.estado = Estado::Aplicando;
            self.guardar(&mut fila)?;
            // Arriba: entre reglas igual de específicas gana la primera.
            if let Err(error) = self.cambiar(proyecto, |reparto| reparto.insert(0, regla.clone())) {
                match antes {
                    Some(estado) => {
                        (fila.estado, fila.regla) = (estado, None);
                        self.guardar(&mut fila)?;
                    }
                    None => repositorio::quitar(&self.base, fila.id).map_err(de_base)?,
                }
                return Err(error);
            }
        }
        fila.estado = Estado::Activo;
        self.guardar(&mut fila)
    }

    /// Pone de acuerdo lo guardado con las reglas del proyecto: termina lo que un corte dejó a medias y da por
    /// deshecho lo que la persona quitó, apagó o hizo suyo.
    fn conciliar(&self, proyecto: i64) -> Result<(), ErrorAprendizaje> {
        let pausa = repositorio::en_pausa(&self.base, proyecto).map_err(de_base)?;
        for fila in self.filas(proyecto)? {
            match fila.estado {
                Estado::Aplicando => self.aplicar(fila, None)?,
                Estado::Activo | Estado::Apagado => {
                    let Some(id) = fila.regla else { continue };
                    let reglas = self.reglas(proyecto)?;
                    let suya = reglas.reparto.iter().find(|r| r.id == id && r.origen == Origen::Aprendida);
                    let activo = fila.estado == Estado::Activo;
                    match suya {
                        Some(r) if activo && r.encendida && pausa => self.encender(proyecto, &[id], false)?,
                        Some(r) if r.encendida == (activo && !pausa) => {}
                        _ => {
                            // La apagó o la encendió la persona: es suya. Aprendida y sin ajuste no se podría deshacer.
                            self.cambiar(proyecto, |reparto| {
                                reparto.iter_mut().filter(|r| r.id == id).for_each(|r| r.origen = Origen::Persona);
                            })?;
                            self.cambia_estado(fila, Estado::Deshecho, ahora())?;
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Tres fallos seguidos con su regla la apagan.
    fn vigilar(&self, proyecto: i64, hechos: &[Hecho], cuando: i64) -> Result<(), ErrorAprendizaje> {
        for fila in self.filas(proyecto)?.into_iter().filter(|f| f.estado == Estado::Activo) {
            let Some(id) = fila.regla else { continue };
            let Some(regla) = self.reglas(proyecto)?.reparto.into_iter().find(|r| r.id == id) else { continue };
            let fallos = hechos
                .iter()
                .rev()
                .filter(|h| h.cuando > fila.visto && h.regla.as_ref() == Some(&regla.texto))
                .filter(|h| matches!(h.resultado, Final::Termino | Final::Fallo))
                .take(3)
                .filter(|h| h.resultado == Final::Fallo)
                .count();
            if fallos == 3 {
                self.encender(proyecto, &[id], false)?;
                self.cambia_estado(fila, Estado::Apagado, cuando)?;
            }
        }
        Ok(())
    }

    fn evaluar(&self, proyecto: i64, cuando: i64) -> Result<(), ErrorAprendizaje> {
        let hechos = repositorio::hechos(&self.base, proyecto).map_err(de_base)?;
        self.vigilar(proyecto, &hechos, cuando)?;
        let cuotas = self.cuotas.todas().map_err(|e| ErrorAprendizaje::Fallo(format!("{e:?}")))?;
        let filas = self.filas(proyecto)?;
        // Lo deshecho o rechazado solo se vuelve a aprender con hechos posteriores.
        let desde_el_corte = |que: &Que| {
            let corte = filas
                .iter()
                .filter(|f| matches!(f.estado, Estado::Deshecho | Estado::Rechazado) && familia(&f.que) == familia(que))
                .map(|f| f.visto)
                .max()
                .unwrap_or(i64::MIN);
            &hechos[hechos.partition_point(|h| h.cuando <= corte)..]
        };
        let hay = |que: &Que| {
            filas
                .iter()
                .find(|f| !matches!(f.estado, Estado::Deshecho | Estado::Rechazado) && familia(&f.que) == familia(que))
        };
        let nueva = |que: Que, casos: u32, estado: Estado| {
            let visto = hechos.last().map_or(i64::MIN, |h| h.cuando);
            Fila { id: 0, proyecto, que, estado, casos, desde: cuando, regla: None, visto }
        };

        // La familia no depende de la IA: cualquiera sirve para preguntar por ella.
        let documentar = Que::Documenta { ia: Ia::Claude };
        if hay(&documentar).is_none() {
            let reglas = self.reglas(proyecto)?;
            if let Some((que, casos)) = umbrales::documenta(desde_el_corte(&documentar), &reglas, &cuotas, cuando) {
                self.aplicar(nueva(que, casos, Estado::Aplicando), None)?;
            }
        }

        let reglas = self.reglas(proyecto)?;
        let preferir = Que::Prefiere(Preferencia { ia: Ia::Claude, modelo: None, esfuerzo: None });
        let anterior = hay(&preferir);
        if let Some((que, casos)) = umbrales::prefiere(desde_el_corte(&preferir), &reglas) {
            if anterior.is_none_or(|f| f.que != que) {
                let mut fila = nueva(que, casos, Estado::Activo);
                fila.id = anterior.map_or(0, |f| f.id);
                self.guardar(&mut fila)?;
            }
        } else if let Some(fila @ Fila { que: Que::Prefiere(puesta), .. }) = anterior
            && umbrales::ya_no_prefiere(desde_el_corte(&preferir), puesta)
        {
            self.cambia_estado(fila.clone(), Estado::Deshecho, cuando)?;
        }

        let rechazadas: Vec<Que> =
            filas.iter().filter(|f| f.estado == Estado::Rechazado).map(|f| f.que.clone()).collect();
        for cansada in reglas.ias.clone() {
            let esta = Que::Programa { ia: cansada, cansada };
            if hay(&esta).is_some() {
                continue;
            }
            let posterior = desde_el_corte(&esta);
            let pregunta = umbrales::programa(posterior, &reglas, &cuotas, cuando, cansada, &rechazadas);
            if let Some((que, casos)) = pregunta {
                self.guardar(&mut nueva(que, casos, Estado::Pregunta))?;
            }
        }
        Ok(())
    }

    /// Toma el turno, concilia y devuelve el ajuste como quedó.
    fn abierto(&self, id: i64) -> Result<(MutexGuard<'_, ()>, Fila), ErrorAprendizaje> {
        let turno = self.esperar();
        let buscar = || repositorio::ajuste(&self.base, id).map_err(de_base)?.ok_or(ErrorAprendizaje::NoExiste);
        self.conciliar(buscar()?.proyecto)?;
        Ok((turno, buscar()?))
    }

    fn por_saber(&self, proyecto: i64, ias: &[Ia]) -> Result<Vec<Conteo>, ErrorAprendizaje> {
        let hechos = repositorio::hechos(&self.base, proyecto).map_err(de_base)?;
        let conteo = |ia: &Ia| {
            let modelo = hechos.iter().rev().filter(|h| h.ia == *ia).find_map(|h| h.modelo.clone());
            let casos = hechos.iter().filter(|h| {
                h.ia == *ia
                    && h.modelo == modelo
                    && h.resultado == Final::Termino
                    && h.tarea.is_some_and(|t| CODIGO.contains(&t))
            });
            Conteo { ia: *ia, casos: casos.count() as u32, modelo }
        };
        Ok(ias.iter().map(conteo).collect())
    }
}

impl Aprendizaje for ModuloAprendizaje {
    fn observar(&self, hecho: &Hecho) -> Result<(), ErrorAprendizaje> {
        let _turno = self.esperar();
        if repositorio::en_pausa(&self.base, hecho.proyecto).map_err(de_base)? {
            return Ok(());
        }
        repositorio::guardar_hecho(&self.base, hecho).map_err(de_base)?;
        self.conciliar(hecho.proyecto)?;
        self.evaluar(hecho.proyecto, hecho.cuando)
    }

    fn comparar(&self, comparado: &Comparado) -> Result<(), ErrorAprendizaje> {
        let _turno = self.esperar();
        if repositorio::en_pausa(&self.base, comparado.proyecto).map_err(de_base)? {
            return Ok(());
        }
        repositorio::guardar_comparado(&self.base, comparado).map_err(de_base)
    }

    fn calificar(&self, calificado: &Calificado) -> Result<(), ErrorAprendizaje> {
        let _turno = self.esperar();
        if repositorio::en_pausa(&self.base, calificado.proyecto).map_err(de_base)? {
            return Ok(());
        }
        repositorio::guardar_calificado(&self.base, calificado).map_err(de_base)
    }

    fn olvidar_calificacion(&self, turno: i64) -> Result<(), ErrorAprendizaje> {
        repositorio::quitar_calificado(&self.base, turno).map_err(de_base)
    }

    fn anotar_prueba(&self, probado: &Probado) -> Result<(), ErrorAprendizaje> {
        repositorio::guardar_probado(&self.base, probado).map_err(de_base)
    }

    fn borrar_pruebas(&self) -> Result<(), ErrorAprendizaje> {
        repositorio::quitar_probados(&self.base).map_err(de_base)
    }

    fn rendido(&self) -> Result<Vec<Rendido>, ErrorAprendizaje> {
        repositorio::rendido(&self.base).map_err(de_base)
    }

    fn aprendido(&self, proyecto: i64) -> Result<Aprendido, ErrorAprendizaje> {
        let _turno = self.esperar();
        let ias = self.reglas(proyecto)?.ias;
        self.conciliar(proyecto)?;
        let mut ajustes: Vec<Ajuste> = self
            .filas(proyecto)?
            .into_iter()
            // Con regla se sigue viendo aunque su IA salga del proyecto, para poder deshacerla.
            .filter(|f| {
                let con_regla = !matches!(f.que, Que::Prefiere(_)) && f.estado != Estado::Pregunta;
                con_regla || nombradas(&f.que).iter().all(|ia| ias.contains(ia))
            })
            .filter_map(|f| {
                let situacion = match f.estado {
                    Estado::Pregunta => Situacion::Pregunta,
                    Estado::Activo => Situacion::Activo,
                    Estado::Apagado => Situacion::Apagado,
                    Estado::Aplicando | Estado::Deshecho | Estado::Rechazado => return None,
                };
                Some(Ajuste { id: f.id, que: f.que, situacion, casos: f.casos, desde: f.desde })
            })
            .collect();
        let grupo = |s: Situacion| match s {
            Situacion::Pregunta => 0,
            Situacion::Activo => 1,
            Situacion::Apagado => 2,
        };
        ajustes.sort_by_key(|a| (grupo(a.situacion), -a.desde, -a.id));
        let pausa = repositorio::en_pausa(&self.base, proyecto).map_err(de_base)?;
        let por_saber = self.por_saber(proyecto, &ias)?;
        let comparados = repositorio::comparados(&self.base, proyecto).map_err(de_base)?;
        let preferida = |ia: &Ia| {
            let elegida = comparados.iter().filter(|(elegida, _)| elegida == ia).count() as u32;
            let otra = comparados.iter().filter(|(_, otra)| otra == ia).count() as u32;
            Preferida { ia: *ia, elegida, de: elegida + otra }
        };
        let a_ciegas = Ia::TODAS.iter().map(preferida).filter(|p| p.de > 0).collect();
        Ok(Aprendido { pausa, ajustes, por_saber, hacen_falta: HACEN_FALTA, a_ciegas })
    }

    fn responder(&self, ajuste: i64, si: bool) -> Result<(), ErrorAprendizaje> {
        let (_turno, fila) = self.abierto(ajuste)?;
        if fila.estado != Estado::Pregunta {
            return Err(ErrorAprendizaje::YaResuelto);
        }
        if !si {
            return self.cambia_estado(fila, Estado::Rechazado, ahora());
        }
        let ias = self.reglas(fila.proyecto)?.ias;
        if !nombradas(&fila.que).iter().all(|ia| ias.contains(ia)) {
            return Err(ErrorAprendizaje::Fallo("Esa IA ya no está en el proyecto.".into()));
        }
        let visto = self.mas_nuevo(fila.proyecto)?;
        self.aplicar(Fila { desde: ahora(), visto, ..fila }, Some(Estado::Pregunta))
    }

    fn deshacer(&self, ajuste: i64) -> Result<(), ErrorAprendizaje> {
        let (_turno, fila) = self.abierto(ajuste)?;
        if matches!(fila.estado, Estado::Deshecho | Estado::Rechazado) {
            return Err(ErrorAprendizaje::YaResuelto);
        }
        self.quitar_regla(&fila)?;
        self.cambia_estado(fila, Estado::Deshecho, ahora())
    }

    fn pausar(&self, proyecto: i64, pausa: bool) -> Result<(), ErrorAprendizaje> {
        let _turno = self.esperar();
        self.reglas(proyecto)?;
        // Antes de tocar nada: lo que la persona ya apagó no se vuelve a encender.
        self.conciliar(proyecto)?;
        let filas = self.filas(proyecto)?;
        let activas: Vec<i64> = filas.iter().filter(|f| f.estado == Estado::Activo).filter_map(|f| f.regla).collect();
        if pausa {
            repositorio::pausar(&self.base, proyecto, true).map_err(de_base)?;
            self.encender(proyecto, &activas, false)
        } else if repositorio::en_pausa(&self.base, proyecto).map_err(de_base)? {
            self.encender(proyecto, &activas, true)?;
            repositorio::pausar(&self.base, proyecto, false).map_err(de_base)
        } else {
            Ok(())
        }
    }

    fn borrar(&self, proyecto: i64) -> Result<(), ErrorAprendizaje> {
        let _turno = self.esperar();
        // Las reglas aprendidas solo las pone este módulo. Primero ellas: si algo falla, queda cómo repetir.
        match self.cambiar(proyecto, |reparto| reparto.retain(|r| r.origen != Origen::Aprendida)) {
            Ok(()) | Err(ErrorAprendizaje::NoExiste) => repositorio::borrar(&self.base, proyecto).map_err(de_base),
            Err(error) => Err(error),
        }
    }
}

/// Lo que se deshace o se rechaza junto.
fn familia(que: &Que) -> (u8, Option<Ia>) {
    match que {
        Que::Documenta { .. } => (0, None),
        Que::Prefiere(_) => (1, None),
        Que::Programa { cansada, .. } => (2, Some(*cansada)),
    }
}

fn nombradas(que: &Que) -> Vec<Ia> {
    match que {
        Que::Documenta { ia } => vec![*ia],
        Que::Prefiere(preferencia) => vec![preferencia.ia],
        Que::Programa { ia, cansada } => vec![*ia, *cansada],
    }
}

/// `None`: no lleva regla, o alguna de sus IAs ya no está en el proyecto.
fn regla_de(que: &Que, reglas: &Reglas) -> Option<Regla> {
    if !nombradas(que).iter().all(|ia| reglas.ias.contains(ia)) {
        return None;
    }
    // El modelo y el esfuerzo que ya se le pedían a cada IA para programar se conservan.
    let de_siempre = |ia: Ia| {
        let programan = reglas.reparto.iter().filter(|r| r.encendida && r.tareas.contains(&Tarea::Implementar));
        let suya = programan.flat_map(|r| &r.usa).find(|p| p.ia == ia).cloned();
        suya.unwrap_or(Preferencia { ia, modelo: None, esfuerzo: None })
    };
    let (texto, tareas, usa) = match *que {
        Que::Documenta { ia } => (
            format!("{ia} escribe la documentación"),
            vec![Tarea::Documentar],
            vec![Preferencia { ia, modelo: None, esfuerzo: None }],
        ),
        Que::Programa { ia, cansada } => (
            format!("El código empieza con {ia}; después, {cansada}"),
            CODIGO.to_vec(),
            vec![de_siempre(ia), de_siempre(cansada)],
        ),
        Que::Prefiere(_) => return None,
    };
    Some(Regla { id: 0, texto, encendida: true, tareas, usa, otra_empresa: false, origen: Origen::Aprendida })
}

fn de_base(error: ErrorBase) -> ErrorAprendizaje {
    ErrorAprendizaje::Fallo(error.to_string())
}

fn de_proyectos(error: ErrorProyectos) -> ErrorAprendizaje {
    match error {
        ErrorProyectos::NoExiste => ErrorAprendizaje::NoExiste,
        ErrorProyectos::ReglaInvalida(motivo) | ErrorProyectos::Base(motivo) => ErrorAprendizaje::Fallo(motivo),
        otro => ErrorAprendizaje::Fallo(format!("{otro:?}")),
    }
}

#[cfg(test)]
mod pruebas;
