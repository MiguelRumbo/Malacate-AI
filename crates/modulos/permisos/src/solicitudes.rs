use crate::{reglas, repositorio};
use contratos::avisos::Aviso;
use contratos::permisos::{Accion, ErrorPermisos, Lugar, Modo, Permisos, Regla, Respuesta, Solicitud, Veredicto};
use nucleo::{Avisos, Base, ahora};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

/// Letras de cada respuesta.
const CONTESTACION: usize = 4_000;

pub struct ModuloPermisos {
    base: Base,
    avisos: Avisos,
    /// Por hilo, los programas que permitió la persona. No se guardan: valen hasta cerrar la app.
    programas: Mutex<HashMap<i64, Vec<String>>>,
}

impl ModuloPermisos {
    /// Vence lo pendiente: tras un cierre ya no hay turno que espere esa respuesta.
    pub fn abrir(base: Base, avisos: Avisos) -> Result<Self, ErrorPermisos> {
        repositorio::migrar(&base)?;
        let modulo = Self { base, avisos, programas: Mutex::default() };
        modulo.vencer(None)?;
        Ok(modulo)
    }
}

impl Permisos for ModuloPermisos {
    fn filtrar(&self, accion: &Accion, lugar: &Lugar) -> Option<String> {
        let motivo = crate::filtrar(accion, lugar);
        let suyo = match self.reglas(lugar.proyecto) {
            Ok(reglas) => reglas::freno_de(accion, lugar, &reglas),
            // Pudo haber un freno que no se alcanzó a leer.
            Err(_) => Some("No pude leer tus reglas de este proyecto".into()),
        };
        let juntos: Vec<String> = motivo.into_iter().chain(suyo).collect();
        (!juntos.is_empty()).then(|| juntos.join("; "))
    }

    fn evaluar(&self, modo: Modo, accion: &Accion, lugar: &Lugar) -> Veredicto {
        let permitidos = self.programas.lock().unwrap_or_else(PoisonError::into_inner);
        let suyos = permitidos.get(&lugar.hilo).cloned().unwrap_or_default();
        drop(permitidos);
        let veredicto = crate::evaluar_con(modo, accion, lugar, &suyos);
        match self.reglas(lugar.proyecto) {
            Ok(reglas) => reglas::aplicar(modo, accion, lugar, &reglas, veredicto),
            // Pudo haber un freno que no se alcanzó a leer.
            Err(_) if veredicto == Veredicto::Permitir => {
                let motivo = "No pude leer tus reglas de este proyecto".into();
                Veredicto::Preguntar { motivo, recordable: false, programas: Vec::new() }
            }
            Err(_) => veredicto,
        }
    }

    fn pedir(
        &self,
        hilo: i64,
        proyecto: i64,
        accion: &Accion,
        motivo: &str,
        recordable: bool,
        programas: &[String],
    ) -> Result<Solicitud, ErrorPermisos> {
        let (accion, motivo) = (accion.clone(), motivo.into());
        let mut solicitud =
            Solicitud { id: 0, hilo, accion, motivo, creada: ahora(), recordable, programas: programas.into() };
        solicitud.id = repositorio::crear(&self.base, proyecto, &solicitud)?;
        self.avisos.publicar(Aviso::Permiso(solicitud.clone()));
        Ok(solicitud)
    }

    fn respuesta(&self, id: i64) -> Result<Option<Respuesta>, ErrorPermisos> {
        repositorio::respuesta(&self.base, id)
    }

    fn resolver(&self, id: i64, permitir: bool) -> Result<(), ErrorPermisos> {
        if permitir && matches!(repositorio::accion(&self.base, id)?, Some(Accion::Preguntar { .. })) {
            return Err(ErrorPermisos::FaltaContestar);
        }
        let respuesta = if permitir { Respuesta::Permitida } else { Respuesta::Negada };
        repositorio::resolver(&self.base, id, respuesta, ahora())?;
        self.avisos.publicar(Aviso::PermisoResuelto { id, respuesta });
        Ok(())
    }

    fn contestar(&self, id: i64, respuestas: &[Vec<String>]) -> Result<(), ErrorPermisos> {
        let Some(Accion::Preguntar { preguntas }) = repositorio::accion(&self.base, id)? else {
            return Err(ErrorPermisos::NoExiste);
        };
        let completa = |r: &Vec<String>| !r.is_empty() && r.iter().all(|t| !t.trim().is_empty());
        if respuestas.len() != preguntas.len() || !respuestas.iter().all(completa) {
            return Err(ErrorPermisos::FaltaContestar);
        }
        if respuestas.iter().flatten().any(|t| t.chars().count() > CONTESTACION) {
            return Err(ErrorPermisos::MuyLargo);
        }
        repositorio::contestar_pregunta(&self.base, id, respuestas, ahora())?;
        self.avisos.publicar(Aviso::PermisoResuelto { id, respuesta: Respuesta::Permitida });
        Ok(())
    }

    fn contestado(&self, id: i64) -> Result<Vec<Vec<String>>, ErrorPermisos> {
        repositorio::contestado(&self.base, id)
    }

    fn permitir_siempre(&self, id: i64) -> Result<Regla, ErrorPermisos> {
        let regla = repositorio::permitir_siempre(&self.base, id, ahora())?;
        self.avisos.publicar(Aviso::PermisoResuelto { id, respuesta: Respuesta::Permitida });
        Ok(regla)
    }

    fn permitir_programas(&self, id: i64) -> Result<(), ErrorPermisos> {
        let (hilo, programas) = repositorio::programas(&self.base, id)?;
        if programas.is_empty() {
            return Err(ErrorPermisos::NoRecordable);
        }
        // Primero la respuesta: una tardía no deja nada permitido.
        self.resolver(id, true)?;
        self.programas.lock().unwrap_or_else(PoisonError::into_inner).entry(hilo).or_default().extend(programas);
        Ok(())
    }

    fn reglas(&self, proyecto: i64) -> Result<Vec<Regla>, ErrorPermisos> {
        repositorio::reglas(&self.base, proyecto)
    }

    fn agregar_freno(&self, proyecto: i64, texto: &str) -> Result<Regla, ErrorPermisos> {
        let texto = reglas::freno_valido(texto)?;
        repositorio::agregar_freno(&self.base, proyecto, &texto, ahora())?.ok_or(ErrorPermisos::YaEsta)
    }

    fn permitir_comando(&self, proyecto: i64, carpeta: &Path, comando: &str) -> Result<Regla, ErrorPermisos> {
        if comando.trim().is_empty() {
            return Err(ErrorPermisos::TextoVacio);
        }
        let accion = Accion::Ejecutar { comando: comando.into(), carpeta: None };
        let lugar = Lugar { proyecto, carpeta: carpeta.into(), ..Lugar::default() };
        match self.evaluar(Modo::Auto, &accion, &lugar) {
            Veredicto::Permitir => Err(ErrorPermisos::YaEsta),
            Veredicto::Preguntar { recordable: true, .. } => {
                repositorio::permitir_comando(&self.base, proyecto, comando, ahora())
            }
            _ => Err(ErrorPermisos::NoRecordable),
        }
    }

    fn quitar_regla(&self, id: i64) -> Result<(), ErrorPermisos> {
        if repositorio::quitar_regla(&self.base, id)? { Ok(()) } else { Err(ErrorPermisos::NoExiste) }
    }

    fn pendientes(&self) -> Result<Vec<Solicitud>, ErrorPermisos> {
        repositorio::pendientes(&self.base)
    }

    fn vencer(&self, hilo: Option<i64>) -> Result<(), ErrorPermisos> {
        for id in repositorio::vencer(&self.base, hilo, ahora())? {
            self.avisos.publicar(Aviso::PermisoResuelto { id, respuesta: Respuesta::Vencida });
        }
        Ok(())
    }

    fn vencer_una(&self, id: i64) -> Result<(), ErrorPermisos> {
        match repositorio::resolver(&self.base, id, Respuesta::Vencida, ahora()) {
            Ok(()) => self.avisos.publicar(Aviso::PermisoResuelto { id, respuesta: Respuesta::Vencida }),
            Err(ErrorPermisos::YaResuelta | ErrorPermisos::Vencida) => {}
            Err(error) => return Err(error),
        }
        Ok(())
    }

    fn olvidar(&self, conector: &str, herramientas: Option<&[String]>) -> Result<(), ErrorPermisos> {
        repositorio::olvidar(&self.base, conector, herramientas)
    }
}
