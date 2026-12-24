//! El único lugar que conoce los módulos concretos.

use consumo::ModuloConsumo;
use contexto::ModuloContexto;
use contratos::contexto::Contexto;
use contratos::cuotas::Cuotas;
use contratos::git::Git;
use contratos::hilos::{Estado, Hilos};
use contratos::motores::Motor;
use contratos::permisos::Permisos;
use contratos::proyectos::Proyectos;
use cuotas::ModuloCuotas;
use git::ModuloGit;
use hilos::{ModuloHilos, Servicios};
use motores::{MotorAntigravity, MotorClaude, MotorCodex};
use nucleo::{Avisos, Base, Candado, ErrorCandado, candado};
use permisos::ModuloPermisos;
use proyectos::ModuloProyectos;
use reparto::ModuloReparto;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

pub type Motores = Vec<Arc<dyn Motor>>;

pub struct Taller {
    pub proyectos: Arc<dyn Proyectos>,
    pub permisos: Arc<dyn Permisos>,
    pub cuotas: Arc<dyn Cuotas>,
    pub contexto: Arc<dyn Contexto>,
    pub git: Arc<dyn Git>,
    pub hilos: Arc<dyn Hilos>,
    pub motores: Motores,
    pub avisos: Avisos,
    /// Para los ajustes de toda la app.
    pub base: Base,
    /// La última carpeta que la persona eligió en el diálogo del sistema.
    pub elegida: Mutex<Option<PathBuf>>,
    /// Lo último que eligió para adjuntar.
    pub por_adjuntar: Mutex<Vec<PathBuf>>,
    _candado: Candado,
}

pub fn motores(datos: &Path) -> Motores {
    let antigravity = MotorAntigravity { datos: datos.join("antigravity") };
    vec![Arc::new(MotorClaude), Arc::new(MotorCodex), Arc::new(antigravity)]
}

impl Taller {
    pub fn abrir(datos: &Path, casa: &Path, motores: Motores) -> Result<Self, String> {
        let falla = |que: String| format!("No pude abrir tus datos. No se cambió nada. Detalle: {que}");
        let candado = candado(datos).map_err(|e| match e {
            ErrorCandado::YaAbierta => "Malacate ya está abierta en otra ventana.".to_string(),
            otro => falla(otro.to_string()),
        })?;
        let base = Base::abrir(&datos.join("malacate.sqlite")).map_err(|e| falla(e.to_string()))?;
        let avisos = Avisos::default();
        let proyectos: Arc<dyn Proyectos> =
            Arc::new(ModuloProyectos::abrir(base.clone(), avisos.clone(), casa).map_err(|e| falla(format!("{e:?}")))?);
        let permisos: Arc<dyn Permisos> =
            Arc::new(ModuloPermisos::abrir(base.clone(), avisos.clone()).map_err(|e| falla(format!("{e:?}")))?);
        let cuotas = ModuloCuotas::abrir(base.clone(), avisos.clone(), motores.clone());
        let cuotas: Arc<dyn Cuotas> = Arc::new(cuotas.map_err(|e| falla(format!("{e:?}")))?);
        let contexto: Arc<dyn Contexto> = Arc::new(
            ModuloContexto::abrir(base.clone(), &datos.join("adjuntos"), casa).map_err(|e| falla(format!("{e:?}")))?,
        );
        let git: Arc<dyn Git> = Arc::new(ModuloGit);
        let servicios = Servicios {
            proyectos: proyectos.clone(),
            permisos: permisos.clone(),
            cuotas: cuotas.clone(),
            reparto: Arc::new(ModuloReparto),
            contexto: contexto.clone(),
            git: git.clone(),
            consumo: Arc::new(ModuloConsumo::abrir(base.clone()).map_err(|e| falla(e.to_string()))?),
            motores: motores.clone(),
        };
        let hilos = ModuloHilos::abrir(base.clone(), avisos.clone(), servicios);
        let hilos: Arc<dyn Hilos> = Arc::new(hilos.map_err(|e| falla(format!("{e:?}")))?);
        let (elegida, por_adjuntar) = Default::default();
        let taller = Self {
            proyectos,
            permisos,
            cuotas,
            contexto,
            git,
            hilos,
            motores,
            avisos,
            base,
            elegida,
            por_adjuntar,
            _candado: candado,
        };
        // Sin esperar: cada IA tarda segundos en contestar.
        taller.leer_cuotas();
        Ok(taller)
    }

    pub fn leer_cuotas(&self) -> Vec<JoinHandle<()>> {
        let leer = |motor: &Arc<dyn Motor>| {
            let (cuotas, ia) = (self.cuotas.clone(), motor.ia());
            std::thread::spawn(move || {
                let _ = cuotas.actualizar(ia);
            })
        };
        self.motores.iter().map(leer).collect()
    }

    pub fn estados(&self) -> Vec<Estado> {
        let proyectos = self.proyectos.listar().unwrap_or_default();
        proyectos.iter().filter_map(|p| self.hilos.todos(p.id).ok()).flatten().map(|h| h.estado).collect()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::demo;
    use contratos::hilos::*;
    use contratos::motores::Ia;
    use contratos::permisos::{Modo, Respuesta};
    use std::time::{Duration, Instant};

    fn esperar<T>(que: &str, mut listo: impl FnMut() -> Option<T>) -> T {
        let hasta = Instant::now() + Duration::from_secs(20);
        loop {
            if let Some(valor) = listo() {
                return valor;
            }
            assert!(Instant::now() < hasta, "no ocurrió: {que}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn envio(texto: &str) -> Envio {
        Envio { texto: texto.into(), ia: None, modelo: None, esfuerzo: None, modo: Modo::Auto }
    }

    #[test]
    fn un_mensaje_recorre_todos_los_modulos() {
        let raiz = tempfile::tempdir().unwrap();
        let (datos, carpeta) = (raiz.path().join("datos"), raiz.path().join("tienda"));
        let casa = raiz.path().join("casa");
        std::fs::create_dir(&carpeta).unwrap();
        std::fs::create_dir(&casa).unwrap();
        let taller = Taller::abrir(&datos, &casa, demo::motores()).unwrap();
        assert!(Taller::abrir(&datos, &casa, demo::motores()).is_err_and(|e| e.contains("ya está abierta")));

        let proyecto = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Codex).unwrap();
        let hilo = taller.hilos.principal(proyecto.id).unwrap().id;
        taller.hilos.enviar(hilo, envio("publica la rama")).unwrap();
        let solicitud = esperar("el permiso", || taller.permisos.pendientes().unwrap().pop());
        assert_eq!(taller.hilos.principal(proyecto.id).unwrap().estado, Estado::EsperaPermiso);
        taller.permisos.resolver(solicitud.id, false).unwrap();
        esperar("el fin", || (taller.hilos.principal(proyecto.id).unwrap().estado == Estado::Listo).then_some(()));

        let historia = taller.hilos.historia(hilo, None, 200).unwrap();
        let tiene = |c: &dyn Fn(&Contenido) -> bool| historia.iter().any(|e| c(&e.contenido));
        assert!(tiene(&|c| *c == Contenido::Mensaje("publica la rama".into())));
        assert!(tiene(&|c| matches!(c, Contenido::PermisoResuelto { respuesta: Respuesta::Negada, .. })));
        assert!(tiene(&|c| matches!(c, Contenido::Texto(t) if t.contains("no hice nada"))));

        // Cerrar a la mitad y volver a abrir.
        taller.hilos.enviar(hilo, envio("cuéntame algo largo")).unwrap();
        esperar("el turno", || {
            (taller.hilos.principal(proyecto.id).unwrap().estado == Estado::Trabajando).then_some(())
        });
        taller.hilos.cerrar();
        drop(taller);
        let taller = Taller::abrir(&datos, &casa, demo::motores()).unwrap();
        assert_eq!(taller.proyectos.listar().unwrap().len(), 1);
        assert_eq!(taller.hilos.principal(proyecto.id).unwrap().estado, Estado::Interrumpido(Motivo::AppCerrada));
        taller.hilos.continuar(hilo, None).unwrap();
        esperar("continuar", || (taller.hilos.principal(proyecto.id).unwrap().estado == Estado::Listo).then_some(()));
    }
}
