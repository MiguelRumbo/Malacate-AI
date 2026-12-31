//! Abre la CLI dentro de lo que la persona eligió para el proyecto, y revisa lo que dejó al terminar.

use crate::proceso::Arranque;
use crate::sesion::{SesionCli, Traductor};
use contratos::aislamiento::{Aislamiento, Encerrado, Guardia, PorAbrir, Quien};
use contratos::motores::{Decision, ErrorMotor, EventoMotor, Ia, Pedido, Sesion};
use contratos::permisos::Modo;
use std::collections::VecDeque;
use std::time::Duration;

pub fn por_abrir(ia: Ia, programa: &str, pedido: &Pedido) -> PorAbrir {
    PorAbrir {
        proyecto: pedido.proyecto,
        quien: Quien::Ia(ia),
        programa: programa.into(),
        argumentos: Vec::new(),
        carpeta: pedido.carpeta.clone(),
        escribe: pedido.modo != Modo::Plan,
        lecturas: pedido.lecturas.clone(),
        ayudantes: pedido.ayudantes.clone(),
        filtro: pedido.filtro.clone(),
        sesion_previa: pedido.sesion_previa.clone(),
        entorno: Vec::new(),
        servicios: Vec::new(),
        pasajeras: Vec::new(),
    }
}

/// `avisar`: la última palabra sobre cómo abrirla, ya sabiendo si queda encerrada. Si el bloqueo falla, no se abre nada.
pub fn abrir<T: Traductor + 'static>(
    aislamiento: &dyn Aislamiento,
    que: PorAbrir,
    quitar_entorno: &[&str],
    traductor: T,
    avisar: impl FnOnce(Option<&mut Encerrado>, T) -> T,
) -> Result<Box<dyn Sesion>, ErrorMotor> {
    let (programa, carpeta, suyo) = (que.programa.clone(), que.carpeta.clone(), que.entorno.clone());
    let encerrado = aislamiento.encerrar(que).map_err(|e| ErrorMotor::Falla(e.to_string()))?;
    let Some(mut encerrado) = encerrado else {
        let traductor = avisar(None, traductor);
        let argumentos = traductor.argumentos();
        let abierta = Arranque::nuevo(&programa, &carpeta);
        let arranque = Arranque { argumentos, quitar_entorno, agregar_entorno: &suyo, ..abierta };
        return Ok(Box::new(SesionCli::abrir_con(&arranque, traductor)?));
    };
    let traductor = avisar(Some(&mut encerrado), traductor);
    let programa = encerrado.programa.to_string_lossy();
    let arranque = Arranque {
        argumentos: std::mem::take(&mut encerrado.argumentos),
        quitar_entorno,
        entorno: Some(&encerrado.entorno),
        ..Arranque::nuevo(&programa, &carpeta)
    };
    let sesion = Box::new(SesionCli::abrir_con(&arranque, traductor)?);
    Ok(Box::new(SesionEncerrada::nueva(sesion, encerrado.guardia)))
}

/// Al terminar el turno dice qué archivos delicados aparecieron: el encierro no impide crear uno nuevo.
struct SesionEncerrada {
    // En este orden se cierran: primero la CLI y después lo que usaba.
    sesion: Box<dyn Sesion>,
    guardia: Box<dyn Guardia>,
    pendientes: VecDeque<EventoMotor>,
}

impl SesionEncerrada {
    fn nueva(sesion: Box<dyn Sesion>, guardia: Box<dyn Guardia>) -> Self {
        Self { sesion, guardia, pendientes: VecDeque::new() }
    }
}

impl Sesion for SesionEncerrada {
    fn siguiente(&mut self, espera: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
        if let Some(evento) = self.pendientes.pop_front() {
            return Ok(Some(evento));
        }
        let evento = self.sesion.siguiente(espera)?;
        if !evento.as_ref().is_some_and(EventoMotor::termina) {
            return Ok(evento);
        }
        // Pedir otro evento la cierra: abierta, todavía podría escribir después de la revisión.
        let _ = self.sesion.siguiente(Duration::ZERO);
        if let Some(salida) = self.guardia.al_terminar() {
            let id = "malacate-encierro".to_string();
            self.pendientes.push_back(EventoMotor::AccionTermina { id: id.clone(), bien: false, salida });
            self.pendientes.extend(evento);
            return Ok(Some(EventoMotor::AccionInicia { id, que: "Revisión de archivos delicados".into() }));
        }
        Ok(evento)
    }
    fn responder(&mut self, permiso: &str, decision: Decision) -> Result<(), ErrorMotor> {
        self.sesion.responder(permiso, decision)
    }
    fn interrumpir(&mut self) -> Result<(), ErrorMotor> {
        self.sesion.interrumpir()
    }
    fn agregar(&mut self, id: &str, texto: &str) -> Result<bool, ErrorMotor> {
        self.sesion.agregar(id, texto)
    }
}

#[cfg(test)]
pub mod pruebas {
    use super::*;
    use contratos::aislamiento::{Comprobado, ErrorAislamiento, Proteccion, Restricciones};
    use std::path::{Path, PathBuf};

    /// Para probar una CLI sin encerrarla.
    pub struct Nada;

    impl Aislamiento for Nada {
        fn puede(&self, _: Ia, _: Option<i64>) -> Result<(), String> {
            Ok(())
        }
        fn leer(&self, _: i64) -> Result<Proteccion, ErrorAislamiento> {
            Err(ErrorAislamiento::Fallo("no hay".into()))
        }
        fn cambiar(&self, _: i64, _: Restricciones) -> Result<Proteccion, ErrorAislamiento> {
            Err(ErrorAislamiento::Fallo("no hay".into()))
        }
        fn encerrar(&self, _: PorAbrir) -> Result<Option<Encerrado>, ErrorAislamiento> {
            Ok(None)
        }
        fn comprobar(&self, _: i64) -> Result<Vec<Comprobado>, ErrorAislamiento> {
            Ok(Vec::new())
        }
        fn contenedor_de_aws(&self, _: &Path, _: &str) -> Result<Vec<String>, ErrorAislamiento> {
            Ok(Vec::new())
        }
        fn tapados(&self, _: i64, _: &Path) -> Result<Vec<PathBuf>, ErrorAislamiento> {
            Ok(Vec::new())
        }
    }
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn revisa_cuando_la_cli_ya_cerro() {
        struct Tardia(Arc<AtomicBool>, bool);
        impl Sesion for Tardia {
            fn siguiente(&mut self, _: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
                if std::mem::replace(&mut self.1, true) {
                    self.0.store(true, Ordering::SeqCst);
                    return Err(ErrorMotor::SesionCerrada);
                }
                Ok(Some(EventoMotor::Fin))
            }
            fn responder(&mut self, _: &str, _: Decision) -> Result<(), ErrorMotor> {
                Ok(())
            }
            fn interrumpir(&mut self) -> Result<(), ErrorMotor> {
                Ok(())
            }
        }
        struct Mira(Arc<AtomicBool>);
        impl Guardia for Mira {
            fn al_terminar(&mut self) -> Option<String> {
                self.0.load(Ordering::SeqCst).then(|| "apareció .envrc".into())
            }
        }
        let cerro = Arc::new(AtomicBool::new(false));
        let mut sesion = SesionEncerrada::nueva(Box::new(Tardia(cerro.clone(), false)), Box::new(Mira(cerro)));
        let mut eventos = Vec::new();
        while !eventos.last().is_some_and(EventoMotor::termina) {
            eventos.extend(sesion.siguiente(Duration::ZERO).unwrap());
        }
        assert!(
            matches!(&eventos[..], [_, EventoMotor::AccionTermina { salida, .. }, EventoMotor::Fin] if salida.contains(".envrc")),
            "{eventos:?}"
        );
    }
}
