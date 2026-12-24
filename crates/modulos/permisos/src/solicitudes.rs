use crate::{reglas, repositorio};
use contratos::avisos::Aviso;
use contratos::permisos::{Accion, ErrorPermisos, Lugar, Modo, Permisos, Regla, Respuesta, Solicitud, Veredicto};
use nucleo::{Avisos, Base, ahora};

/// Letras de cada respuesta.
const CONTESTACION: usize = 4_000;

pub struct ModuloPermisos {
    base: Base,
    avisos: Avisos,
}

impl ModuloPermisos {
    /// Vence lo pendiente: tras un cierre ya no hay turno que espere esa respuesta.
    pub fn abrir(base: Base, avisos: Avisos) -> Result<Self, ErrorPermisos> {
        repositorio::migrar(&base)?;
        let modulo = Self { base, avisos };
        modulo.vencer(None)?;
        Ok(modulo)
    }
}

impl Permisos for ModuloPermisos {
    fn evaluar(&self, modo: Modo, accion: &Accion, lugar: &Lugar) -> Veredicto {
        let veredicto = crate::evaluar_en(modo, accion, lugar);
        match self.reglas(lugar.proyecto) {
            Ok(reglas) => reglas::aplicar(modo, accion, lugar, &reglas, veredicto),
            // Pudo haber un freno que no se alcanzó a leer.
            Err(_) if modo != Modo::SinFreno && veredicto == Veredicto::Permitir => {
                Veredicto::Preguntar { motivo: "No pude leer tus reglas de este proyecto".into(), recordable: false }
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
    ) -> Result<Solicitud, ErrorPermisos> {
        let (accion, motivo) = (accion.clone(), motivo.into());
        let mut solicitud = Solicitud { id: 0, hilo, accion, motivo, creada: ahora(), recordable };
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

    fn reglas(&self, proyecto: i64) -> Result<Vec<Regla>, ErrorPermisos> {
        repositorio::reglas(&self.base, proyecto)
    }

    fn agregar_freno(&self, proyecto: i64, texto: &str) -> Result<Regla, ErrorPermisos> {
        let texto = reglas::freno_valido(texto)?;
        repositorio::agregar_freno(&self.base, proyecto, &texto, ahora())?.ok_or(ErrorPermisos::YaEsta)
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
