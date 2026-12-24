use crate::repositorio;
use contratos::avisos::Aviso;
use contratos::permisos::{Accion, ErrorPermisos, Modo, Permisos, Respuesta, Solicitud, Veredicto};
use nucleo::{Avisos, Base, ahora};
use std::path::Path;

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
    fn evaluar(&self, modo: Modo, accion: &Accion, carpeta: &Path) -> Veredicto {
        crate::evaluar(modo, accion, carpeta)
    }

    fn pedir(&self, hilo: i64, accion: &Accion, motivo: &str) -> Result<Solicitud, ErrorPermisos> {
        let creada = ahora();
        let id = repositorio::crear(&self.base, hilo, accion, motivo, creada)?;
        let solicitud = Solicitud { id, hilo, accion: accion.clone(), motivo: motivo.into(), creada };
        self.avisos.publicar(Aviso::Permiso(solicitud.clone()));
        Ok(solicitud)
    }

    fn respuesta(&self, id: i64) -> Result<Option<Respuesta>, ErrorPermisos> {
        repositorio::respuesta(&self.base, id)
    }

    fn resolver(&self, id: i64, permitir: bool) -> Result<(), ErrorPermisos> {
        let respuesta = if permitir { Respuesta::Permitida } else { Respuesta::Negada };
        repositorio::resolver(&self.base, id, respuesta, ahora())?;
        self.avisos.publicar(Aviso::PermisoResuelto { id, respuesta });
        Ok(())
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
}
