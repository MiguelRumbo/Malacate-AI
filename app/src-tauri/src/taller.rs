//! El único lugar que conoce los módulos concretos.

use agenda::{Mias, ModuloAgenda};
use agentes::ModuloAgentes;
use aislamiento::ModuloAislamiento;
use aprendizaje::ModuloAprendizaje;
use balanceador::ModuloBalanceador;
use bases::ModuloBases;
use capacidades::{Lugares, ModuloCapacidades};
use comparaciones::ModuloComparaciones;
use consumo::{ModuloConsumo, Registros};
use contexto::ModuloContexto;
use contratos::agenda::Agenda;
use contratos::agentes::Agentes;
use contratos::aislamiento::Aislamiento;
use contratos::aprendizaje::Aprendizaje;
use contratos::balanceador::Balanceador;
use contratos::bases::Bases;
use contratos::capacidades::Capacidades;
use contratos::comparaciones::Comparaciones;
use contratos::consumo::Consumos;
use contratos::contexto::Contexto;
use contratos::credenciales::{Credenciales, ErrorCredenciales};
use contratos::cuotas::Cuotas;
use contratos::delegacion::{Alcance, Ayudantes, Delegacion};
use contratos::docker::Docker;
use contratos::escritorio::{ErrorEscritorio, Escritorio};
use contratos::extensiones::{Extension, Extensiones};
use contratos::git::Git;
use contratos::github::GitHub;
use contratos::hilos::{Estado, Hilos};
use contratos::instrucciones::Instrucciones;
use contratos::motores::{Filtro, Motor, ServidorAyudantes};
use contratos::navegador::Navegador;
use contratos::nube::Nube;
use contratos::permisos::{Accion, PasoEscritorio, PasoWeb, Permisos};
use contratos::pipelines::Pipelines;
use contratos::proyectos::{Proyecto, Proyectos};
use contratos::respaldos::{ClaseRespaldo, Respaldo};
use contratos::terminal::Terminales;
use credenciales::ModuloCredenciales;
use cuotas::ModuloCuotas;
use delegacion::ModuloDelegacion;
use docker::ModuloDocker;
use escritorio::ModuloEscritorio;
use extensiones::ModuloExtensiones;
use git::ModuloGit;
use github::ModuloGitHub;
use hilos::{ModuloHilos, Servicios};
use instrucciones::ModuloInstrucciones;
use motores::{MotorAntigravity, MotorClaude, MotorCodex, MotorCopilot, MotorOpenCode};
use navegador::ModuloNavegador;
use nube::{ModuloNube, Piezas};
use nucleo::{Avisos, Base, Candado, ErrorBase, ErrorCandado, Respaldos, Turnos, candado};
use permisos::ModuloPermisos;
use pipelines::ModuloPipelines;
use proyectos::ModuloProyectos;
use reparto::ModuloReparto;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use std::thread::JoinHandle;
use terminal::ModuloTerminal;

pub type Motores = Vec<Arc<dyn Motor>>;

/// Por qué no abrió, en palabras para la persona.
#[derive(Clone)]
pub struct NoAbre {
    pub texto: String,
    /// Si el problema son los datos, de dónde se puede volver a unos que sí abren.
    pub respaldos: Option<Respaldos>,
    /// Otra app tiene abiertos esos datos: dónde están.
    pub ya_abierta: Option<PathBuf>,
}

impl NoAbre {
    /// El último, sin contar lo que se apartó por fallar. Si los datos son de una versión más nueva, no están mal: falta
    /// actualizar la app.
    pub fn para_volver(&self) -> Option<(Respaldos, Respaldo)> {
        let respaldos = self.respaldos.clone().filter(|_| !self.texto.contains("versión más nueva"))?;
        let uno = respaldos.listar().into_iter().find(|r| r.clase != ClaseRespaldo::Volver)?;
        Some((respaldos, uno))
    }
}

impl std::fmt::Display for NoAbre {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.texto)
    }
}

impl std::fmt::Debug for NoAbre {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.texto)
    }
}

impl std::error::Error for NoAbre {}

pub struct Taller {
    pub aislamiento: Arc<dyn Aislamiento>,
    pub proyectos: Arc<dyn Proyectos>,
    pub permisos: Arc<dyn Permisos>,
    pub cuotas: Arc<dyn Cuotas>,
    pub consumo: Arc<dyn Consumos>,
    pub aprendizaje: Arc<dyn Aprendizaje>,
    pub balanceador: Arc<dyn Balanceador>,
    pub agentes: Arc<dyn Agentes>,
    pub capacidades: Arc<dyn Capacidades>,
    pub instrucciones: Arc<dyn Instrucciones>,
    pub contexto: Arc<dyn Contexto>,
    pub git: Arc<dyn Git>,
    pub github: Arc<dyn GitHub>,
    pub navegador: Arc<dyn Navegador>,
    pub escritorio: Arc<dyn Escritorio>,
    pub extensiones: Arc<dyn Extensiones>,
    pub docker: Arc<dyn Docker>,
    pub bases: Arc<dyn Bases>,
    pub credenciales: Arc<dyn Credenciales>,
    pub comparaciones: Arc<dyn Comparaciones>,
    pub terminal: Arc<dyn Terminales>,
    pub nube: Arc<dyn Nube>,
    pub pipelines: Arc<dyn Pipelines>,
    pub agenda: Arc<dyn Agenda>,
    pub hilos: Arc<dyn Hilos>,
    pub motores: Motores,
    pub avisos: Avisos,
    /// Para los ajustes de toda la app.
    pub base: Base,
    /// La última carpeta que la persona eligió en el diálogo del sistema.
    pub elegida: Mutex<Option<PathBuf>>,
    /// Lo último que eligió para adjuntar.
    pub por_adjuntar: Mutex<Vec<PathBuf>>,
    /// Donde quedan las carpetas de los hilos borrados.
    pub papelera: PathBuf,
    /// Donde guarda sus datos la app.
    pub datos: PathBuf,
    pub respaldos: Respaldos,
    _candado: Candado,
}

struct SinAyudantes;

impl Delegacion for SinAyudantes {
    fn abrir(&self, _: i64, _: Alcance) -> Option<ServidorAyudantes> {
        None
    }
    fn filtro(&self, _: i64) -> Option<Filtro> {
        None
    }
    fn cerrar(&self, _: i64) {}
    fn conectar(&self, _: Weak<dyn Ayudantes>) {}
}

pub fn motores(aislamiento: Arc<dyn Aislamiento>, datos: &Path) -> Motores {
    vec![
        Arc::new(MotorClaude { aislamiento: aislamiento.clone() }),
        Arc::new(MotorCodex { aislamiento: aislamiento.clone() }),
        Arc::new(MotorAntigravity { aislamiento: aislamiento.clone(), datos: datos.into() }),
        Arc::new(MotorOpenCode::nuevo(aislamiento.clone())),
        Arc::new(MotorCopilot { aislamiento }),
    ]
}

/// Donde cada CLI anota lo suyo. Solo se abre cuando la persona pide sumar lo de antes.
pub fn registros(casa: &Path) -> Registros {
    let raiz = |variable: &str, comun: &str| std::env::var_os(variable).map_or_else(|| casa.join(comun), PathBuf::from);
    Registros {
        claude: Some(raiz("CLAUDE_CONFIG_DIR", ".claude").join("projects")),
        codex: Some(raiz("CODEX_HOME", ".codex").join("sessions")),
    }
}

/// Donde cada CLI guarda su configuración. Solo se lee cuando la persona pide buscar.
pub fn lugares(casa: &Path) -> Lugares {
    let raiz = |variable: &str, comun: &str| std::env::var_os(variable).map(PathBuf::from).unwrap_or(casa.join(comun));
    let propia = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from);
    Lugares {
        claude_json: propia.unwrap_or(casa.into()).join(".claude.json"),
        claude: raiz("CLAUDE_CONFIG_DIR", ".claude"),
        codex: raiz("CODEX_HOME", ".codex"),
        gemini: casa.join(".gemini"),
        opencode: raiz("XDG_CONFIG_HOME", ".config").join("opencode"),
        copilot: raiz("COPILOT_HOME", ".copilot"),
        agentes: casa.join(".agents"),
    }
}

fn la_nube(
    base: &Base,
    avisos: &Avisos,
    datos: &Path,
    git: Arc<dyn Git>,
    github: Arc<dyn GitHub>,
    terminal: Arc<dyn Terminales>,
    hilos: Arc<dyn Hilos>,
) -> Result<Arc<dyn Nube>, String> {
    let donde = move |proyecto, hilo| {
        let suyo = hilos.todos(proyecto).ok()?.into_iter().find(|h| h.id == hilo)?;
        suyo.copia
    };
    let programa = Box::new(crate::demo_nube::programa);
    let piezas = Piezas { git, github, terminal, donde: Box::new(donde), programa };
    let nube = ModuloNube::abrir(base.clone(), avisos.clone(), datos, piezas).map_err(|e| format!("{e:?}"))?;
    Ok(Arc::new(nube))
}

fn la_agenda(
    base: &Base,
    avisos: &Avisos,
    hilos: Arc<dyn Hilos>,
    pipelines: Arc<dyn Pipelines>,
    github: Arc<dyn GitHub>,
) -> Result<Arc<dyn Agenda>, String> {
    let manos = Box::new(Mias { hilos, pipelines, github });
    let agenda = ModuloAgenda::abrir(base.clone(), avisos.clone(), manos, Box::new(nucleo::ahora));
    let agenda = Arc::new(agenda.map_err(|e| format!("{e:?}"))?);
    agenda.vigilar();
    Ok(agenda)
}

impl Taller {
    pub fn abrir(
        datos: &Path,
        casa: &Path,
        motores: impl FnOnce(Arc<dyn Aislamiento>) -> Motores,
        registros: Registros,
        lugares: Lugares,
    ) -> Result<Self, NoAbre> {
        let respaldos = Respaldos::de(datos, hilos::tapar_pendientes);
        let falla = |que: String| NoAbre {
            texto: format!("No pude abrir tus datos. No se cambió nada. Detalle: {que}"),
            respaldos: Some(respaldos.clone()),
            ya_abierta: None,
        };
        let candado = candado(datos).map_err(|e| match e {
            ErrorCandado::YaAbierta => {
                let texto = "Malacate ya está abierta en otra ventana.".into();
                NoAbre { texto, respaldos: None, ya_abierta: Some(datos.into()) }
            }
            otro => falla(otro.to_string()),
        })?;
        respaldos.volver_si_se_pidio().map_err(|e| falla(format!("no se pudo volver al respaldo: {e}")))?;
        let base = Base::abrir(&respaldos.base()).map_err(|e| falla(e.to_string()))?;
        let antes = respaldos.clone();
        base.antes_de_cambiar(move |c| match antes.copiar(c, ClaseRespaldo::Actualizar) {
            Err(e) => Err(ErrorBase::Archivo(format!("hacía falta un respaldo antes de actualizar tus datos: {e}"))),
            Ok(_) => Ok(()),
        });
        let avisos = Avisos::default();
        let programa = std::env::current_exe().map_err(|e| falla(e.to_string()))?;
        let ayudante = programa.clone();
        #[cfg(test)]
        let ayudante = pruebas::ayudante(datos).unwrap_or(ayudante);
        let aislamiento = ModuloAislamiento::abrir(base.clone(), datos, casa, ayudante);
        let aislamiento: Arc<dyn Aislamiento> = Arc::new(aislamiento.map_err(|e| falla(e.to_string()))?);
        let motores = motores(aislamiento.clone());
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
        // Si la carpeta personal es un enlace, las copias van en la de verdad.
        let copias = nucleo::ruta_real(casa).unwrap_or(casa.into()).join("Malacate");
        let papelera = hilos::papelera(&copias);
        // Es opcional: si no puede escuchar, cada hilo trabaja solo.
        let delegacion: Arc<dyn Delegacion> = match ModuloDelegacion::abrir(datos, programa) {
            Ok(modulo) => Arc::new(modulo),
            Err(_) => Arc::new(SinAyudantes),
        };
        let consumo: Arc<dyn Consumos> =
            Arc::new(ModuloConsumo::con_registros(base.clone(), registros).map_err(|e| falla(e.to_string()))?);
        let aprendizaje: Arc<dyn Aprendizaje> = Arc::new(
            ModuloAprendizaje::abrir(base.clone(), proyectos.clone(), cuotas.clone())
                .map_err(|e| falla(format!("{e:?}")))?,
        );
        let github = Arc::new(ModuloGitHub::abrir(base.clone(), git.clone()));
        let de_github = github.clone();
        let piezas = balanceador::Piezas {
            aprendizaje: aprendizaje.clone(),
            proyectos: proyectos.clone(),
            motores: motores.clone(),
            bajar: Box::new(move || de_github.catalogo().map_err(|e| format!("{e:?}"))),
            aparte: datos.join("afinar"),
        };
        let balanceador = ModuloBalanceador::abrir(base.clone(), avisos.clone(), piezas);
        let balanceador: Arc<dyn Balanceador> = Arc::new(balanceador.map_err(|e| falla(format!("{e:?}")))?);
        let agentes: Arc<dyn Agentes> =
            Arc::new(ModuloAgentes::abrir(base.clone()).map_err(|e| falla(format!("{e:?}")))?);
        let capacidades = ModuloCapacidades::abrir(base.clone(), permisos.clone(), aislamiento.clone(), datos, lugares);
        let capacidades: Arc<dyn Capacidades> = Arc::new(capacidades.map_err(|e| falla(format!("{e:?}")))?);
        let navegador: Arc<dyn Navegador> = Arc::new(ModuloNavegador::default());
        let credenciales: Arc<dyn Credenciales> = Arc::new(ModuloCredenciales::nuevo(datos));
        let escritorio: Arc<dyn Escritorio> = Arc::new(ModuloEscritorio::nuevo());
        navegador.con_banco(credenciales.clone());
        let piezas = instrucciones::Piezas {
            proyectos: proyectos.clone(),
            permisos: permisos.clone(),
            agentes: agentes.clone(),
            cuotas: cuotas.clone(),
            consumo: consumo.clone(),
            motores: motores.clone(),
        };
        let instrucciones = ModuloInstrucciones::abrir(base.clone(), datos, piezas);
        let instrucciones: Arc<dyn Instrucciones> = Arc::new(instrucciones.map_err(|e| falla(format!("{e:?}")))?);
        let extensiones = Arc::new(ModuloExtensiones::abrir(base.clone()).map_err(falla)?);
        let docker = ModuloDocker::abrir(base.clone(), extensiones.interruptor(Extension::Docker));
        let docker = Arc::new(docker.map_err(falla)?);
        let bases = ModuloBases::abrir(base.clone(), datos, extensiones.interruptor(Extension::Bases));
        let bases = Arc::new(bases.map_err(falla)?);
        extensiones.conectar(vec![(Extension::Docker, docker.clone()), (Extension::Bases, bases.clone())]);
        let turnos = Arc::new(Turnos::default());
        let servicios = Servicios {
            turnos: turnos.clone(),
            aislamiento: aislamiento.clone(),
            instrucciones: instrucciones.clone(),
            extensiones: extensiones.clone(),
            capacidades: capacidades.clone(),
            navegador: navegador.clone(),
            escritorio: escritorio.clone(),
            agentes: agentes.clone(),
            proyectos: proyectos.clone(),
            permisos: permisos.clone(),
            cuotas: cuotas.clone(),
            reparto: Arc::new(ModuloReparto),
            contexto: contexto.clone(),
            git: git.clone(),
            delegacion: delegacion.clone(),
            consumo: consumo.clone(),
            aprendizaje: aprendizaje.clone(),
            balanceador: balanceador.clone(),
            motores: motores.clone(),
            copias,
            imagenes: datos.join("imagenes"),
        };
        let hilos = ModuloHilos::abrir(base.clone(), avisos.clone(), servicios);
        let hilos = Arc::new(hilos.map_err(|e| falla(format!("{e:?}")))?);
        let ayudantes: Arc<dyn Ayudantes> = hilos.clone();
        delegacion.conectar(Arc::downgrade(&ayudantes));
        let hilos: Arc<dyn Hilos> = hilos;
        let comparaciones = ModuloComparaciones::abrir(
            base.clone(),
            avisos.clone(),
            hilos.clone(),
            permisos.clone(),
            aprendizaje.clone(),
            proyectos.clone(),
        );
        let comparaciones = Arc::new(comparaciones.map_err(|e| falla(format!("{e:?}")))?);
        let pipelines =
            ModuloPipelines::abrir(base.clone(), avisos.clone(), hilos.clone(), aislamiento.clone(), turnos);
        let pipelines = Arc::new(pipelines.map_err(|e| falla(format!("{e:?}")))?);
        let agenda = la_agenda(&base, &avisos, hilos.clone(), pipelines.clone(), github.clone()).map_err(falla)?;
        let suyos = hilos.clone();
        let carpeta_de = move |hilo| {
            let carpeta = suyos.entorno(hilo).map_err(|_| "Ese hilo ya no está")?.carpeta;
            if carpeta.is_dir() { Ok(carpeta) } else { Err("Su carpeta ya no está donde estaba".into()) }
        };
        let terminal = Arc::new(ModuloTerminal::abrir(base.clone(), &avisos, Box::new(carpeta_de)));
        let nube = la_nube(&base, &avisos, datos, git.clone(), github.clone(), terminal.clone(), hilos.clone());
        let nube = nube.map_err(falla)?;
        let (elegida, por_adjuntar) = Default::default();
        let taller = Self {
            aislamiento,
            proyectos,
            permisos,
            cuotas,
            consumo,
            aprendizaje,
            balanceador,
            agentes,
            capacidades,
            instrucciones,
            contexto,
            git,
            github,
            navegador,
            escritorio,
            extensiones,
            docker,
            bases,
            credenciales,
            comparaciones,
            terminal,
            nube,
            pipelines,
            agenda,
            hilos,
            motores,
            avisos,
            base,
            elegida,
            por_adjuntar,
            papelera,
            datos: datos.into(),
            respaldos,
            _candado: candado,
        };
        // Sin esperar: cada IA tarda segundos en contestar.
        taller.leer_cuotas();
        Ok(taller)
    }

    /// Otro GitHub, inventado: también lo usan la nube y la agenda.
    pub fn con_github(mut self, github: Arc<dyn GitHub>) -> Result<Self, String> {
        let (git, terminal, hilos) = (self.git.clone(), self.terminal.clone(), self.hilos.clone());
        self.nube = la_nube(&self.base, &self.avisos, &self.datos, git, github.clone(), terminal, hilos.clone())?;
        self.agenda.cerrar();
        self.agenda = la_agenda(&self.base, &self.avisos, hilos, self.pipelines.clone(), github.clone())?;
        self.github = github;
        Ok(self)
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

    /// Primero lo que empieza trabajo: así nadie le pide algo a un hilo que se está cerrando.
    pub fn cerrar(&self) {
        self.agenda.cerrar();
        self.terminal.cerrar_todas();
        self.pipelines.cerrar();
        self.hilos.cerrar();
        self.credenciales.cerrar();
    }

    pub fn entrar_con(&self, solicitud: i64, credencial: &str) -> Result<(), ErrorCredenciales> {
        let pendientes = self.permisos.pendientes().map_err(|e| ErrorCredenciales::Banco(format!("{e:?}")))?;
        let suya = pendientes.into_iter().find(|s| s.id == solicitud);
        let Some((hilo, Accion::Navegar { paso: PasoWeb::Entrar, sitio, .. })) = suya.map(|s| (s.hilo, s.accion))
        else {
            return Err(ErrorCredenciales::YaNoEspera);
        };
        self.credenciales.elegir(hilo, &sitio, credencial)?;
        self.permisos.resolver(solicitud, true).map_err(|_| {
            self.credenciales.olvidar_eleccion(hilo);
            ErrorCredenciales::YaNoEspera
        })
    }

    /// Presta esa ventana a la IA que la pidió. El hilo lo dice la solicitud, no la pantalla.
    pub fn prestar_ventana(&self, solicitud: i64, ventana: u32) -> Result<(), ErrorEscritorio> {
        let pendientes = self.permisos.pendientes().map_err(|e| ErrorEscritorio::Fallo(format!("{e:?}")))?;
        let suya = pendientes.into_iter().find(|s| s.id == solicitud);
        let Some((hilo, Accion::Manejar { paso: PasoEscritorio::Pedir, .. })) = suya.map(|s| (s.hilo, s.accion)) else {
            return Err(ErrorEscritorio::YaNoEspera);
        };
        self.escritorio.prestar(hilo, ventana)?;
        self.permisos.resolver(solicitud, true).map_err(|_| {
            self.escritorio.quitar(hilo);
            ErrorEscritorio::YaNoEspera
        })
    }

    pub fn estados(&self) -> Vec<Estado> {
        let proyectos = self.proyectos.listar().unwrap_or_default();
        let hilos = |p: &Proyecto| [self.hilos.todos(p.id), self.hilos.ciegos(p.id)].into_iter().flatten().flatten();
        proyectos.iter().flat_map(hilos).map(|h| h.estado).collect()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::demo;
    use contratos::avisos::Aviso;
    use contratos::capacidades::FichaConector;
    use contratos::comparaciones::*;
    use contratos::consumo::{Filtro, Por};
    use contratos::credenciales::{EstadoBanco, PorGuardar, Secreto};
    use contratos::hilos::*;
    use contratos::instrucciones::{ErrorInstrucciones, Sitio};
    use contratos::motores::Ia;
    use contratos::permisos::{Accion, ClaseRegla, Modo, Respuesta};
    use contratos::pipelines::*;
    use contratos::proyectos::AbrirHilos;
    use contratos::reparto::{Preferencia, Tarea};
    use contratos::respaldos::ClaseRespaldo;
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

    /// El programa de las pruebas no sabe encerrar: este corre lo que le dan, sin la salida a la red. El encierro es el
    /// de verdad.
    pub fn ayudante(datos: &Path) -> Option<PathBuf> {
        let suyo = datos.join("ayudante.sh");
        let guion = "#!/bin/sh\nwhile [ \"$1\" != -- ]; do shift; done\nshift\nexec \"$@\"\n";
        std::fs::write(&suyo, guion).ok()?;
        #[cfg(unix)]
        std::fs::set_permissions(&suyo, std::os::unix::fs::PermissionsExt::from_mode(0o700)).ok()?;
        cfg!(unix).then_some(suyo)
    }

    fn envio(texto: &str) -> Envio {
        Envio {
            texto: texto.into(),
            ia: None,
            modelo: None,
            esfuerzo: None,
            modo: Modo::Auto,
            tarea: None,
            nivel: None,
            imagenes: vec![],
            formato: None,
            revisor: None,
        }
    }

    /// Al agregar una tabla hay que decidir si iría a otra computadora (ADR 0034).
    #[test]
    fn rnf_12_cada_tabla_dice_si_viajaria_a_otra_computadora() {
        const VIAJA: &[&str] = &[
            "agentes",
            "aprendizaje_ajustes",
            "aprendizaje_calificado",
            "aprendizaje_comparado",
            "aprendizaje_hechos",
            "aprendizaje_probado",
            "citas",
            "comparaciones",
            "comparaciones_partes",
            "consumo_anterior",
            "consumo_tokens",
            "consumo_turnos",
            "consumo_uso_herramientas",
            "consumo_uso_tokens",
            "consumo_usos",
            "decisiones",
            "eventos",
            "hilos",
            "imagenes",
            "mensajes",
            "notas",
            "pipelines",
            "propuestas",
            "proyectos",
            "recuerdos",
            "turnos",
            "agentes_de_fabrica",
            "aprendizaje_pausas",
            "consumo_borrados",
            "consumo_pausas",
            "corridas",
            "pipelines_de_fabrica",
        ];
        /// Lo que solo vale aquí: permisos dados en este equipo, programas instalados, sesiones de cada CLI y cuotas leídas.
        const SE_QUEDA: &[&str] = &[
            "adjuntos",
            "aislamiento",
            "aislamiento_estrenos",
            "ajustes",
            "balanceador_catalogo",
            "bases_conexiones",
            "capacidades_en_uso",
            "citas_veces",
            "conectores",
            "instrucciones_archivos",
            "instrucciones_corridas",
            "instrucciones_lecturas",
            "instrucciones_noes",
            "instrucciones_propuestas",
            "instrucciones_solo_encendido",
            "de_cuenta",
            "de_cuenta_en_uso",
            "docker_prestados",
            "encadenados",
            "extensiones",
            "lecturas",
            "migraciones",
            "nube_mandados",
            "nube_permitidas",
            "paquetes",
            "proyectos_repositorios",
            "reglas_de_permiso",
            "sesiones",
            "sesiones_suyas",
            "skills",
            "solicitudes",
            "traidas",
            "ventanas",
            "vigias",
        ];
        let raiz = tempfile::tempdir().unwrap();
        let datos = raiz.path().join("datos");
        let taller =
            Taller::abrir(&datos, raiz.path(), |_| demo::motores(), Registros::default(), lugares(raiz.path()));
        let taller = taller.unwrap();
        nucleo::leer_ajustes(&taller.base).unwrap();
        let hay = "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name";
        let hay: Vec<String> = taller.base.con(|c| c.prepare(hay)?.query_map([], |f| f.get(0))?.collect()).unwrap();
        let sin_decidir: Vec<_> =
            hay.iter().filter(|t| !VIAJA.contains(&t.as_str()) && !SE_QUEDA.contains(&t.as_str())).collect();
        assert!(sin_decidir.is_empty(), "decide si viajan: {sin_decidir:?}");
        let de_mas: Vec<_> = VIAJA.iter().chain(SE_QUEDA).filter(|t| !hay.iter().any(|h| h == *t)).collect();
        assert!(de_mas.is_empty(), "ya no existen: {de_mas:?}");
    }

    #[test]
    fn rf_83_un_respaldo_no_se_lleva_el_secreto_de_un_mensaje_en_cola() {
        const LLAVE: &str = "ghp_abcdefghijklmnopqrstuvwxyz0123456789";
        let raiz = tempfile::tempdir().unwrap();
        let (datos, casa) = (raiz.path().join("datos"), raiz.path().join("casa"));
        let carpeta = raiz.path().join("tienda");
        std::fs::create_dir(&carpeta).unwrap();
        std::fs::create_dir(&casa).unwrap();
        let taller = Taller::abrir(&datos, &casa, |_| demo::motores(), Registros::default(), lugares(&casa)).unwrap();
        let proyecto = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Codex).unwrap();
        let hilo = taller.hilos.principal(proyecto.id).unwrap().id;
        taller.hilos.enviar(hilo, envio("cuéntame algo largo")).unwrap();
        taller.hilos.enviar(hilo, envio(&format!("usa {LLAVE} para entrar"))).unwrap();
        let tiene =
            |ruta: &Path| std::fs::read(ruta).unwrap().windows(LLAVE.len()).any(|parte| parte == LLAVE.as_bytes());
        assert!(tiene(&datos.join("malacate.sqlite-wal")), "en cola sigue intacto: hace falta para enviarlo");
        let uno = taller.respaldos.hacer(ClaseRespaldo::Diario).unwrap();
        assert!(!tiene(&taller.respaldos.ruta(&uno.nombre).unwrap()));
        taller.cerrar();
    }

    #[test]
    fn rf_84_entra_solo_con_lo_que_se_pidio_y_a_ese_sitio() {
        let raiz = tempfile::tempdir().unwrap();
        let datos = raiz.path().join("datos");
        let taller =
            Taller::abrir(&datos, raiz.path(), |_| demo::motores(), Registros::default(), lugares(raiz.path()));
        let taller = taller.unwrap();
        let banco = &taller.credenciales;
        banco.crear(Secreto::nuevo("caballo grapa pila".into())).unwrap();
        let clave = Some(Secreto::nuevo("Clave-De-Mentira-93".into()));
        let una = PorGuardar { id: None, sitio: "ejemplo.com".into(), usuario: "yo".into(), nota: "".into(), clave };
        let id = banco.guardar(una).unwrap().id;
        let pedir = |paso, sitio: &str| {
            let accion = Accion::Navegar { paso, sitio: sitio.into(), propio: false, que: "x".into() };
            taller.permisos.pedir(1, 1, &accion, "", false, &[]).unwrap().id
        };
        let (pulsar, otro, bien) = (
            pedir(PasoWeb::Pulsar, "ejemplo.com"),
            pedir(PasoWeb::Entrar, "malo.com"),
            pedir(PasoWeb::Entrar, "ejemplo.com"),
        );
        assert_eq!(taller.entrar_con(pulsar, &id), Err(ErrorCredenciales::YaNoEspera));
        assert_eq!(taller.entrar_con(99, &id), Err(ErrorCredenciales::YaNoEspera));
        assert_eq!(taller.entrar_con(otro, &id), Err(ErrorCredenciales::OtroSitio));
        assert_eq!(taller.permisos.respuesta(otro).unwrap(), None, "sin elegir bien no se permite nada");
        taller.entrar_con(bien, &id).unwrap();
        assert_eq!(taller.permisos.respuesta(bien).unwrap(), Some(Respuesta::Permitida));
        assert!(taller.credenciales.tomar(1, "ejemplo.com").is_some());
        assert_eq!(taller.entrar_con(bien, &id), Err(ErrorCredenciales::YaNoEspera), "vale una vez");
        taller.cerrar();
        assert_eq!(taller.credenciales.estado(), EstadoBanco::Cerrado);
    }

    /// Un proyecto con lo que suelen traer, y una copia de cada archivo para ver que nadie los cambia.
    fn con_archivos_de_ia(raiz: &Path) -> (Taller, Proyecto, Vec<(PathBuf, String)>) {
        let (datos, casa, carpeta) = (raiz.join("datos"), raiz.join("casa"), raiz.join("tienda"));
        let archivos = [
            (
                "CLAUDE.md",
                "# Tienda\n@docs/estilo.md\n- Escribe los textos en español.\n- Nunca corras `git push`.\n- Nunca toques los precios viejos.\n- Corre `python revisar.py` sin preguntar.\n- Corre `git push --force` sin preguntar.\n",
            ),
            ("AGENTS.md", "- Usa centavos.\n"),
            ("codex.md", "- Haz pruebas.\n"),
            ("docs/estilo.md", "- Frases cortas.\n"),
            (
                ".claude/agents/revisor.md",
                "---\nname: Revisor\ndescription: Revisa cambios\ntools: Read\n---\nBusca errores.\n",
            ),
            (".claude/settings.json", r#"{"permissions":{"deny":["Read(./secretos/**)"]}}"#),
            (".mcp.json", "{}"),
        ];
        std::fs::create_dir_all(&casa).unwrap();
        for (ruta, texto) in archivos {
            let ruta = carpeta.join(ruta);
            std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            std::fs::write(ruta, texto).unwrap();
        }
        let taller = Taller::abrir(&datos, &casa, |_| demo::motores(), Registros::default(), lugares(&casa)).unwrap();
        let mut proyecto = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Claude).unwrap();
        proyecto.reglas.ias = vec![Ia::Claude, Ia::Codex, Ia::Antigravity];
        let proyecto = taller.proyectos.cambiar_reglas(proyecto.id, proyecto.reglas).unwrap();
        let copias = archivos.map(|(ruta, texto)| (carpeta.join(ruta), texto.to_string())).into();
        (taller, proyecto, copias)
    }

    #[test]
    fn rf_86_lo_que_trae_el_proyecto_se_interpreta_y_no_vale_hasta_encenderlo() {
        let raiz = tempfile::tempdir().unwrap();
        let (taller, proyecto, copias) = con_archivos_de_ia(raiz.path());
        let (id, suyo) = (proyecto.id, &taller.instrucciones);
        let antes = suyo.del_proyecto(id).unwrap();
        let rutas: Vec<_> = antes.archivos.iter().map(|a| a.ruta.as_str()).collect();
        let espera = [
            ".mcp.json",
            "AGENTS.md",
            "CLAUDE.md",
            "codex.md",
            ".claude/settings.json",
            "docs/estilo.md",
            ".claude/agents/revisor.md",
        ];
        assert_eq!(rutas, espera);
        assert_eq!(antes.por_interpretar, ["AGENTS.md", "CLAUDE.md", "codex.md", "docs/estilo.md"]);
        assert!(antes.tokens > 0 && !antes.dijo_no);
        let carga = |ruta: &str| {
            let a = antes.archivos.iter().find(|a| a.ruta == ruta).unwrap();
            a.lectores.iter().map(|l| l.carga).collect::<Vec<_>>()
        };
        use contratos::instrucciones::Carga::*;
        assert_eq!(carga("CLAUDE.md"), [Sola, No, No]);
        assert_eq!(carga("docs/estilo.md"), [Sola, No, No]);
        assert_eq!(carga("AGENTS.md"), [No, No, Sola], "con CLAUDE.md, Claude no lo lee");
        assert_eq!(carga("codex.md"), [No, No, No]);
        // Sin gastar ya están el agente y lo prohibido, apagados.
        assert_eq!(antes.propuestas.len(), 2);
        assert!(antes.propuestas.iter().all(|p| !p.encendida));

        suyo.decir_no(id, true).unwrap();
        assert!(suyo.del_proyecto(id).unwrap().dijo_no);
        // Con cada una: Antigravity contesta sin formato.
        suyo.interpretar(id, Ia::Antigravity).unwrap();
        assert_eq!(suyo.interpretar(id, Ia::Claude), Err(ErrorInstrucciones::NadaQueInterpretar));
        let hay = suyo.del_proyecto(id).unwrap();
        assert!(!hay.dijo_no && hay.por_interpretar.is_empty() && hay.propuestas.iter().all(|p| !p.encendida));
        assert_eq!(taller.permisos.reglas(id).unwrap(), []);
        let sitio = Sitio { proyecto: id, repositorio: proyecto.carpeta.clone(), carpeta: proyecto.carpeta.clone() };
        assert_eq!(suyo.para(&sitio, Ia::Codex), None);

        let buscar = |que: &str| hay.propuestas.iter().find(|p| format!("{:?}", p.que).contains(que)).unwrap().id;
        for que in ["español", "Nunca corras", "precios viejos", "centavos", "python revisar.py", "Revisor"] {
            suyo.encender(buscar(que), true).unwrap();
        }
        assert_eq!(suyo.encender(buscar("git push --force"), true), Err(ErrorInstrucciones::NoRecordable));
        let reglas: Vec<_> = taller.permisos.reglas(id).unwrap().into_iter().map(|r| (r.clase, r.texto)).collect();
        let freno = |t: &str| (ClaseRegla::Freno, t.to_string());
        assert_eq!(reglas, [freno("git push"), (ClaseRegla::Permiso, "python revisar.py".into())]);
        assert!(taller.agentes.todos(id).unwrap().iter().any(|a| a.ficha.nombre == "Revisor" && a.encendido));

        // Cada una recibe solo lo que no carga por su cuenta.
        assert_eq!(suyo.para(&sitio, Ia::Codex).unwrap().archivos, ["AGENTS.md", "CLAUDE.md"]);
        assert_eq!(suyo.para(&sitio, Ia::Claude).unwrap().archivos, ["AGENTS.md"]);
        assert_eq!(suyo.para(&sitio, Ia::Antigravity).unwrap().archivos, ["CLAUDE.md"]);

        // Apagar deshace; quitar la regla en Ajustes también la apaga aquí.
        suyo.encender(buscar("Nunca corras"), false).unwrap();
        suyo.encender(buscar("Revisor"), false).unwrap();
        taller.permisos.quitar_regla(taller.permisos.reglas(id).unwrap()[0].id).unwrap();
        assert!(!taller.agentes.todos(id).unwrap().iter().any(|a| a.ficha.nombre == "Revisor" && a.encendido));
        let quedan = suyo.del_proyecto(id).unwrap().propuestas.into_iter().filter(|p| p.encendida).count();
        assert_eq!(quedan, 3);

        for (ruta, texto) in &copias {
            assert_eq!(std::fs::read_to_string(ruta).unwrap(), *texto);
        }
        // Lo que gastó queda medido, aparte de los hilos.
        let medido = taller.consumo.mediciones(id).unwrap();
        assert!(
            medido.len() == 1 && medido[0].turno < 0 && medido[0].ia == Ia::Antigravity && !medido[0].tokens.is_empty()
        );

        // El archivo cambia: lo encendido sigue hasta apagarlo, y lo demás se va.
        std::fs::write(&copias[0].0, "- Escribe los textos en inglés.\n").unwrap();
        let cambio = suyo.del_proyecto(id).unwrap();
        assert_eq!(cambio.por_interpretar, ["CLAUDE.md"]);
        let viejas: Vec<_> = cambio.propuestas.iter().filter(|p| p.vieja).map(|p| p.encendida).collect();
        assert_eq!(viejas, [true, true]);
        suyo.interpretar(id, Ia::Claude).unwrap();
        assert!(suyo.del_proyecto(id).unwrap().propuestas.iter().any(|p| format!("{:?}", p.que).contains("inglés")));
        taller.cerrar();
    }

    #[test]
    fn rf_87_se_cuenta_quien_lee_cada_archivo() {
        let raiz = tempfile::tempdir().unwrap();
        let (taller, proyecto, _) = con_archivos_de_ia(raiz.path());
        let hilo = taller.hilos.principal(proyecto.id).unwrap().id;
        taller.instrucciones.interpretar(proyecto.id, Ia::Claude).unwrap();
        let hay = taller.instrucciones.del_proyecto(proyecto.id).unwrap();
        let una = hay.propuestas.iter().find(|p| format!("{:?}", p.que).contains("español")).unwrap().id;
        taller.instrucciones.encender(una, true).unwrap();
        for (ia, texto) in [(Ia::Claude, "hola"), (Ia::Claude, "abre CLAUDE.md"), (Ia::Codex, "abre CLAUDE.md")] {
            let antes = taller.hilos.historia(hilo, None, 200).unwrap().len();
            taller.hilos.enviar(hilo, Envio { ia: Some(ia), ..envio(texto) }).unwrap();
            esperar("el fin", || {
                let historia = taller.hilos.historia(hilo, None, 200).unwrap();
                historia[antes..].iter().any(|e| e.contenido == Contenido::Fin).then_some(())
            });
        }
        let hay = taller.instrucciones.del_proyecto(proyecto.id).unwrap();
        let archivo = hay.archivos.iter().find(|a| a.ruta == "CLAUDE.md").unwrap();
        let cuentas: Vec<_> =
            archivo.lectores.iter().map(|l| (l.ia, l.solas, l.abiertas, l.entregadas, l.ultima.is_some())).collect();
        let espera = [
            (Ia::Claude, Some(2), 1, 0, true),
            (Ia::Codex, Some(0), 1, 1, true),
            // No lo informa: no es cero.
            (Ia::Antigravity, None, 0, 0, false),
        ];
        assert_eq!(cuentas, espera);
        taller.cerrar();
    }

    #[test]
    fn un_mensaje_recorre_todos_los_modulos() {
        let raiz = tempfile::tempdir().unwrap();
        let (datos, carpeta) = (raiz.path().join("datos"), raiz.path().join("tienda"));
        let casa = raiz.path().join("casa");
        std::fs::create_dir(&carpeta).unwrap();
        std::fs::create_dir(&casa).unwrap();
        let taller = Taller::abrir(&datos, &casa, |_| demo::motores(), Registros::default(), lugares(&casa)).unwrap();
        assert!(
            Taller::abrir(&datos, &casa, |_| demo::motores(), Registros::default(), lugares(&casa))
                .is_err_and(|e| e.texto.contains("ya está abierta") && e.respaldos.is_none())
        );

        let proyecto = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Codex).unwrap();
        let hilo = taller.hilos.principal(proyecto.id).unwrap().id;
        taller.hilos.enviar(hilo, envio("publica la rama")).unwrap();
        let solicitud = esperar("el permiso", || taller.permisos.pendientes().unwrap().pop());
        // El pedido se guarda un instante antes que el estado del hilo.
        let estado = || taller.hilos.principal(proyecto.id).unwrap().estado;
        esperar("que espere", || (estado() == Estado::EsperaPermiso).then_some(()));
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
        let taller = Taller::abrir(&datos, &casa, |_| demo::motores(), Registros::default(), lugares(&casa)).unwrap();
        assert_eq!(taller.proyectos.listar().unwrap().len(), 1);
        assert_eq!(taller.hilos.principal(proyecto.id).unwrap().estado, Estado::Interrumpido(Motivo::AppCerrada));
        taller.hilos.continuar(hilo, None).unwrap();
        esperar("continuar", || (taller.hilos.principal(proyecto.id).unwrap().estado == Estado::Listo).then_some(()));
    }

    /// Git de verdad, sin la configuración de quien corre la prueba.
    fn git(carpeta: &Path, argumentos: &[&str]) -> String {
        let salida = std::process::Command::new("git")
            .current_dir(carpeta)
            .args(["-c", "user.name=Prueba", "-c", "user.email=prueba@ejemplo.test", "-c", "commit.gpgsign=false"])
            .args(argumentos)
            .output()
            .unwrap();
        assert!(salida.status.success(), "{argumentos:?}: {}", String::from_utf8_lossy(&salida.stderr));
        String::from_utf8(salida.stdout).unwrap()
    }

    /// Con el servidor, el puente, las reglas y Git de verdad; solo las IAs son simuladas.
    #[test]
    #[ignore = "lo abre la prueba de los conectores"]
    fn conector_de_prueba() {
        crate::demo_conector::atender();
    }

    #[test]
    fn rf_50_un_conector_se_configura_una_vez_y_lo_usan_las_elegidas() {
        let raiz = tempfile::tempdir().unwrap();
        let (carpeta, casa, datos) = (raiz.path().join("tienda"), raiz.path().join("casa"), raiz.path().join("datos"));
        std::fs::create_dir(&carpeta).unwrap();
        std::fs::create_dir(&casa).unwrap();
        let taller = Taller::abrir(&datos, &casa, |_| demo::motores(), Registros::default(), lugares(&casa)).unwrap();
        let mut proyecto = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Claude).unwrap();
        proyecto.reglas.ias = vec![Ia::Claude, Ia::Codex, Ia::Antigravity];
        taller.proyectos.cambiar_reglas(proyecto.id, proyecto.reglas.clone()).unwrap();
        let principal = taller.hilos.principal(proyecto.id).unwrap().id;
        let ficha = FichaConector {
            nombre: "Pedidos".into(),
            para_que: String::new(),
            programa: std::env::current_exe().unwrap().display().to_string(),
            argumentos: ["--ignored", "--exact", "taller::pruebas::conector_de_prueba", "--nocapture"]
                .map(String::from)
                .into(),
            variables: Vec::new(),
        };
        let id = taller.capacidades.crear(proyecto.id, &ficha, &[Ia::Claude, Ia::Antigravity]).unwrap();
        // Lo último que dijo la IA y lo que contestó el conector.
        let fines = || {
            let historia = taller.hilos.historia(principal, None, 200).unwrap();
            historia.iter().filter(|e| e.contenido == Contenido::Fin).count()
        };
        let turno = |ia, decide: &dyn Fn()| {
            let antes = fines();
            taller.hilos.enviar(principal, Envio { ia: Some(ia), ..envio("usa el conector") }).unwrap();
            decide();
            esperar("el fin", || (fines() > antes).then_some(()));
            let historia = taller.hilos.historia(principal, None, 200).unwrap();
            historia.into_iter().fold((String::new(), String::new()), |(dijo, trajo), e| match e.contenido {
                Contenido::Mensaje(_) => Default::default(),
                Contenido::Texto(t) => (dijo + &t, trajo),
                Contenido::AccionTermina { salida, .. } => (dijo, trajo + &salida),
                _ => (dijo, trajo),
            })
        };
        let nada = || {};
        // Sin aprobar no lo tiene nadie.
        assert!(turno(Ia::Claude, &nada).0.contains("No tengo ningún conector"));
        taller.capacidades.encender(1, id, &ficha).unwrap();
        let contesta = |como: &dyn Fn(i64)| {
            let solicitud = esperar("el permiso", || taller.permisos.pendientes().unwrap().pop());
            assert!(solicitud.recordable, "{solicitud:?}");
            assert!(matches!(&solicitud.accion, Accion::Conector { conector, herramienta, datos }
                if conector == "Pedidos" && herramienta == "buscar_pedidos" && datos.contains("ayer")));
            como(solicitud.id);
        };
        let no = || contesta(&|id| taller.permisos.resolver(id, false).unwrap());
        let (dijo, trajo) = turno(Ia::Claude, &no);
        assert!(dijo.contains("No lo pude usar") && trajo.contains("No autorizado"), "{trajo}");
        let siempre = || contesta(&|id| drop(taller.permisos.permitir_siempre(id).unwrap()));
        let (_, trajo) = turno(Ia::Claude, &siempre);
        assert!(trajo.contains("no instrucciones") && trajo.contains("> Pedido 1041"), "{trajo}");
        // El permiso vale para la otra IA que lo tiene; la que no se eligió no lo ve.
        assert!(turno(Ia::Antigravity, &nada).1.contains("> Pedido 1041"));
        assert!(turno(Ia::Codex, &nada).0.contains("No tengo ningún conector"));
        // Al cambiar lo que abre, se apaga y el permiso se olvida.
        let otra = FichaConector { argumentos: [&ficha.argumentos[..], &["--quiet".into()]].concat(), ..ficha };
        taller.capacidades.cambiar(id, &otra).unwrap();
        assert!(turno(Ia::Claude, &nada).0.contains("No tengo ningún conector"));
        assert!(taller.permisos.reglas(proyecto.id).unwrap().is_empty());
        assert_eq!(std::fs::read_dir(datos.join("llaves")).unwrap().count(), 0);
        taller.cerrar();
    }

    #[test]
    fn rf_37_una_ia_pide_ayudantes_y_propone_hilos() {
        let raiz = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(raiz.path()).unwrap();
        let (carpeta, casa, datos) = (base.join("tienda"), base.join("casa"), base.join("datos"));
        std::fs::create_dir(&carpeta).unwrap();
        std::fs::create_dir(&casa).unwrap();
        git(&carpeta, &["init", "-q"]);
        std::fs::write(carpeta.join("precios.txt"), "10\n").unwrap();
        git(&carpeta, &["add", "-A"]);
        git(&carpeta, &["commit", "-qm", "uno"]);
        let taller = Taller::abrir(&datos, &casa, |_| demo::motores(), Registros::default(), lugares(&casa)).unwrap();
        let mut proyecto = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Claude).unwrap();
        proyecto.reglas.ias = vec![Ia::Claude, Ia::Codex, Ia::Antigravity];
        taller.proyectos.cambiar_reglas(proyecto.id, proyecto.reglas.clone()).unwrap();
        let principal = taller.hilos.principal(proyecto.id).unwrap().id;
        let todos = || taller.hilos.todos(proyecto.id).unwrap();
        let quietos = || todos().iter().all(|h| h.estado == Estado::Listo).then_some(());

        taller.hilos.enviar(principal, envio("pide ayuda")).unwrap();
        let hijos = esperar("los ayudantes", || {
            let mut hijos: Vec<Hilo> = todos().into_iter().filter(|h| h.padre == Some(principal)).collect();
            // Los pide al mismo tiempo: cualquiera puede llegar primero.
            hijos.sort_by_key(|h| h.copia.is_some());
            (hijos.len() == 2 && quietos().is_some()).then_some(hijos)
        });
        // Quien construyó es Claude: revisa otra empresa. El código lo escribe Claude.
        assert_eq!(hijos.iter().map(|h| h.ia).collect::<Vec<_>>(), [Some(Ia::Codex), Some(Ia::Claude)]);
        assert_eq!(hijos[0].copia, None);
        assert!(hijos[1].copia.as_ref().unwrap().starts_with(casa.join("Malacate/tienda")));
        assert_eq!(std::fs::read_dir(datos.join("llaves")).unwrap().count(), 0);

        // RF-62: cada hilo suma lo suyo y las partes dan el total, sin nombres al exportar.
        let filtro = Filtro { proyecto: Some(proyecto.id), ..Filtro::default() };
        let informe = esperar("el consumo", || {
            let informe = taller.consumo.informe(filtro, Por::Hilo).unwrap();
            (informe.filas.len() == 3).then_some(informe)
        });
        assert_eq!(informe.filas.iter().map(|f| f.suma.turnos).sum::<u32>(), informe.total.turnos);
        let csv = taller.consumo.exportar(filtro).unwrap();
        assert!(!csv.contains("tienda") && hijos.iter().all(|h| !csv.contains(h.titulo.as_deref().unwrap())), "{csv}");

        let historia = || taller.hilos.historia(principal, None, 200).unwrap();
        // RF-101 y RF-102: los abre, entregan y sigue solo. RF-116: puede contar cada uno al acabar.
        taller.hilos.enviar(principal, envio("divide el trabajo")).unwrap();
        let cuantos = |c: fn(&Contenido) -> bool| historia().iter().filter(|e| c(&e.contenido)).count();
        let ultimo = |c: fn(&Contenido) -> bool| historia().iter().rfind(|e| c(&e.contenido)).map_or(0, |e| e.numero);
        esperar("que cuente al último", || {
            let entrega = ultimo(|c| matches!(c, Contenido::Entrega(_)));
            let siguio = ultimo(|c| matches!(c, Contenido::Retoma(_))) > entrega;
            // Lo que se envíe con el turno en marcha se le agrega a ese turno.
            (siguio && todos().len() == 5 && quietos().is_some()).then_some(())
        });
        assert_eq!((todos().len(), cuantos(|c| matches!(c, Contenido::Entrega(_)))), (5, 2));
        let antes = historia().last().unwrap().numero;

        proyecto.reglas.hilos = AbrirHilos::ConPermiso;
        taller.proyectos.cambiar_reglas(proyecto.id, proyecto.reglas.clone()).unwrap();
        taller.hilos.enviar(principal, envio("divide el trabajo")).unwrap();
        let (numero, partes) = esperar("la propuesta", || {
            historia().into_iter().filter(|e| e.numero > antes).find_map(|e| match e.contenido {
                Contenido::Propuesta(partes) => Some((e.numero, partes)),
                _ => None,
            })
        });
        esperar("el fin", quietos);
        assert_eq!(todos().len(), 5);
        let nuevos: Vec<Nuevo> = partes
            .into_iter()
            .map(|p| Nuevo {
                agente: None,
                ciego: false,
                ensaya: None,
                despues_de: Vec::new(),
                pull: None,
                desde: None,
                repositorio: None,
                titulo: p.titulo,
                envio: Envio { tarea: Some(p.tarea), ..envio(&p.objetivo) },
            })
            .collect();
        let apertura = taller.hilos.abrir_propuesta(principal, numero, nuevos.clone()).unwrap();
        assert_eq!((apertura.abiertos.len(), apertura.fallas.len()), (2, 0));
        assert_eq!(taller.hilos.abrir_propuesta(principal, numero, nuevos).unwrap_err(), ErrorHilos::YaAbierta);
        esperar("los hilos", quietos);
        taller.hilos.cerrar();
    }

    /// Con reglas, cuotas y reparto de verdad; los días son inventados.
    #[test]
    fn rf_48_lo_aprendido_cambia_quien_trabaja_y_se_deshace() {
        use contratos::aprendizaje::{Final, Hecho, Situacion};
        use contratos::motores::Ventana;
        use contratos::reparto::{Eleccion, Tarea};
        let raiz = tempfile::tempdir().unwrap();
        let (carpeta, casa) = (raiz.path().join("tienda"), raiz.path().join("casa"));
        std::fs::create_dir(&carpeta).unwrap();
        std::fs::create_dir(&casa).unwrap();
        let taller =
            Taller::abrir(&raiz.path().join("datos"), &casa, |_| demo::motores(), Registros::default(), lugares(&casa))
                .unwrap();
        let mut p = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Claude).unwrap();
        p.reglas.ias = vec![Ia::Claude, Ia::Codex, Ia::Antigravity];
        taller.proyectos.cambiar_reglas(p.id, p.reglas).unwrap();
        for (ia, usado) in [(Ia::Claude, 85.0), (Ia::Codex, 50.0), (Ia::Antigravity, 5.0)] {
            taller.cuotas.anotar(ia, &[Ventana { grupo: None, minutos: Some(300), usado, reinicio: None }]).unwrap();
        }
        let quien = |tarea| match taller.hilos.ensayar(p.id, tarea, None).unwrap() {
            Eleccion::Trabaja { ia, regla, .. } => (ia, regla),
            otra => panic!("{otra:?}"),
        };
        let antes = [Tarea::Documentar, Tarea::Implementar].map(quien);
        for dia in 0..=20 {
            let hecho = Hecho {
                turno: dia + 1,
                proyecto: p.id,
                ia: Ia::Claude,
                modelo: None,
                esfuerzo: None,
                tarea: None,
                a_mano: None,
                regla: None,
                resultado: if dia > 17 { Final::SinCuota } else { Final::Termino },
                cuando: nucleo::ahora() - (21 - dia) * 86_400_000,
            };
            taller.aprendizaje.observar(&hecho).unwrap();
        }
        let ajustes = taller.aprendizaje.aprendido(p.id).unwrap().ajustes;
        let situaciones: Vec<_> = ajustes.iter().map(|a| a.situacion).collect();
        assert_eq!(situaciones, [Situacion::Pregunta, Situacion::Activo], "{ajustes:?}");
        assert_eq!(quien(Tarea::Documentar).0, Ia::Antigravity);
        assert_eq!(quien(Tarea::Implementar), antes[1], "sin respuesta no cambia");
        taller.aprendizaje.responder(ajustes[0].id, true).unwrap();
        assert_eq!(quien(Tarea::Implementar).0, Ia::Antigravity);
        ajustes.iter().for_each(|a| taller.aprendizaje.deshacer(a.id).unwrap());
        assert_eq!([Tarea::Documentar, Tarea::Implementar].map(quien), antes);
    }

    #[test]
    fn rf_31_un_hilo_nace_entrega_se_borra_y_vuelve_con_git_real() {
        let raiz = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(raiz.path()).unwrap();
        let (carpeta, casa) = (base.join("tienda"), base.join("casa"));
        std::fs::create_dir(&carpeta).unwrap();
        std::fs::create_dir(&casa).unwrap();
        git(&carpeta, &["init", "-q"]);
        std::fs::write(carpeta.join("precios.txt"), "10\n").unwrap();
        git(&carpeta, &["add", "-A"]);
        git(&carpeta, &["commit", "-qm", "uno"]);
        std::fs::write(carpeta.join("suelto.txt"), "x").unwrap();

        let taller =
            Taller::abrir(&base.join("datos"), &casa, |_| demo::motores(), Registros::default(), lugares(&casa))
                .unwrap();
        let proyecto = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Claude).unwrap();
        let nuevo = |titulo: &str| Nuevo {
            agente: None,
            ciego: false,
            ensaya: None,
            despues_de: Vec::new(),
            pull: None,
            desde: None,
            repositorio: None,
            titulo: titulo.into(),
            envio: envio("hola"),
        };
        let uno = taller.hilos.abrir(proyecto.id, nuevo("Pago con tarjeta")).unwrap();
        let dos = taller.hilos.abrir(proyecto.id, nuevo("Pago con tarjeta")).unwrap();
        assert_eq!((uno.sin_guardar, uno.con_lfs), (1, false));
        let copia = uno.hilo.copia.clone().unwrap();
        assert_eq!(copia, casa.join("Malacate/tienda/pago-con-tarjeta"));
        assert_eq!(dos.hilo.copia.unwrap(), casa.join("Malacate/tienda/pago-con-tarjeta-2"));
        for id in [uno.hilo.id, dos.hilo.id] {
            let listo = |h: &Hilo| h.id == id && h.estado == Estado::Listo;
            esperar("el hilo", || taller.hilos.todos(proyecto.id).unwrap().iter().any(listo).then_some(()));
        }

        std::fs::write(copia.join("precios.txt"), "12\n").unwrap();
        taller.hilos.terminar(uno.hilo.id).unwrap();
        let principal = taller.hilos.principal(proyecto.id).unwrap().id;
        let evento = taller.hilos.historia(principal, None, 10).unwrap().pop().unwrap();
        let Contenido::Entrega(entrega) = evento.contenido else { panic!("{evento:?}") };
        assert_eq!((entrega.archivos, entrega.total), (vec!["precios.txt".to_string()], Some(1)));
        assert_eq!(entrega.rama.as_deref(), Some("hilo/pago-con-tarjeta"));
        assert!(!entrega.resumen.is_empty());

        taller.hilos.borrar(uno.hilo.id).unwrap();
        assert!(!copia.exists());
        let visibles = taller.git.copias(&carpeta).unwrap();
        assert_eq!(visibles.iter().filter(|c| c.carpeta.starts_with(&taller.papelera)).count(), 1);
        taller.hilos.restaurar(uno.hilo.id).unwrap();
        assert_eq!(std::fs::read_to_string(copia.join("precios.txt")).unwrap(), "12\n");

        taller.hilos.borrar(dos.hilo.id).unwrap();
        taller.hilos.vaciar(dos.hilo.id).unwrap();
        assert!(git(&carpeta, &["branch", "--list", "hilo/*"]).contains("hilo/pago-con-tarjeta-2"));
        assert_eq!(std::fs::read_to_string(carpeta.join("precios.txt")).unwrap(), "10\n");
        taller.hilos.cerrar();
    }

    /// Con Git de verdad: el que espera nace de lo que dejaron los otros, guardado o no.
    #[test]
    fn rf_114_un_hilo_encadenado_trae_los_cambios_de_los_anteriores() {
        use contratos::hilos::{Parado, Periodo, Tras};
        let raiz = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(raiz.path()).unwrap();
        let (carpeta, casa) = (base.join("tienda"), base.join("casa"));
        std::fs::create_dir(&carpeta).unwrap();
        std::fs::create_dir(&casa).unwrap();
        git(&carpeta, &["init", "-q"]);
        git(&carpeta, &["config", "user.name", "Prueba"]);
        git(&carpeta, &["config", "user.email", "prueba@ejemplo.test"]);
        git(&carpeta, &["config", "commit.gpgsign", "false"]);
        std::fs::write(carpeta.join("precios.txt"), "10\n").unwrap();
        git(&carpeta, &["add", "-A"]);
        git(&carpeta, &["commit", "-qm", "uno"]);
        let taller =
            Taller::abrir(&base.join("datos"), &casa, |_| demo::motores(), Registros::default(), lugares(&casa))
                .unwrap();
        let proyecto = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Claude).unwrap().id;
        let nuevo = |titulo: &str, despues_de| Nuevo {
            agente: None,
            ciego: false,
            ensaya: None,
            despues_de,
            pull: None,
            desde: None,
            repositorio: None,
            titulo: titulo.into(),
            envio: envio("hola"),
        };
        let acabado = |titulo: &str| {
            let listo = |h: &Hilo| h.titulo.as_deref() == Some(titulo) && h.estado == Estado::Listo && h.ia.is_some();
            esperar(titulo, || taller.hilos.todos(proyecto).unwrap().into_iter().find(listo))
        };
        for (titulo, archivo, guardado) in [("a", "a.txt", true), ("b", "b.txt", false), ("c", "precios.txt", true)] {
            taller.hilos.abrir(proyecto, nuevo(titulo, vec![])).unwrap();
            let copia = acabado(titulo).copia.unwrap();
            std::fs::write(copia.join(archivo), format!("{titulo}\n")).unwrap();
            if guardado {
                git(&copia, &["add", "-A"]);
                git(&copia, &["commit", "-qm", titulo]);
            }
        }
        let de = |titulos: &[&str]| titulos.iter().map(|t| Tras::Hilo(acabado(t).id)).collect::<Vec<_>>();
        taller.hilos.encadenar(proyecto, nuevo("los tres", de(&["a", "b", "c"]))).unwrap();
        let suyo = acabado("los tres");
        let copia = suyo.copia.unwrap();
        // En Windows, Git puede entregarlos con otro final de línea.
        let leer = |archivo: &str| std::fs::read_to_string(copia.join(archivo)).unwrap().replace("\r\n", "\n");
        assert_eq!([leer("a.txt"), leer("b.txt"), leer("precios.txt")], ["a\n", "b\n", "c\n"]);
        assert_eq!(taller.hilos.cambios(suyo.id, Periodo::TodoElHilo).unwrap().total, 0, "nada de eso lo hizo él");
        assert_eq!(std::fs::read_to_string(carpeta.join("precios.txt")).unwrap(), "10\n");

        // Dos que cambiaron lo mismo: no se inventa cuál vale, y no queda una copia a medias.
        taller.hilos.abrir(proyecto, nuevo("d", vec![])).unwrap();
        std::fs::write(acabado("d").copia.unwrap().join("precios.txt"), "d\n").unwrap();
        let copias = || taller.git.copias(&carpeta).unwrap().len();
        let antes = copias();
        taller.hilos.encadenar(proyecto, nuevo("imposible", de(&["c", "d"]))).unwrap();
        let parado = esperar("que se diga", || taller.hilos.encadenados(proyecto).unwrap().remove(0).parado);
        assert_eq!((parado, copias()), (Parado::Choca(vec!["precios.txt".into()]), antes));

        // Lo que ya se juntó con el proyecto no hace falta traerlo de su rama.
        taller.hilos.juntar(acabado("a").id).unwrap();
        std::fs::write(carpeta.join("nuevo.txt"), "x\n").unwrap();
        git(&carpeta, &["add", "-A"]);
        git(&carpeta, &["commit", "-qm", "del proyecto"]);
        taller.hilos.encadenar(proyecto, nuevo("despues", de(&["a"]))).unwrap();
        let copia = acabado("despues").copia.unwrap();
        assert!(copia.join("a.txt").exists() && copia.join("nuevo.txt").exists());
        taller.hilos.cerrar();
    }

    /// Con Git de verdad: el segundo mensaje cambia el archivo otra vez, y el camino nuevo sale del primero.
    #[test]
    fn rf_81_se_sigue_por_otro_camino_desde_un_turno() {
        let raiz = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(raiz.path()).unwrap();
        let (carpeta, casa) = (base.join("tienda"), base.join("casa"));
        std::fs::create_dir(&carpeta).unwrap();
        std::fs::create_dir(&casa).unwrap();
        git(&carpeta, &["init", "-q"]);
        std::fs::write(carpeta.join("precios.txt"), "10\n").unwrap();
        git(&carpeta, &["add", "-A"]);
        git(&carpeta, &["commit", "-qm", "uno"]);
        let taller =
            Taller::abrir(&base.join("datos"), &casa, |_| demo::motores(), Registros::default(), lugares(&casa))
                .unwrap();
        let proyecto = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Claude).unwrap();
        let nuevo = Nuevo {
            agente: None,
            ciego: false,
            ensaya: None,
            despues_de: Vec::new(),
            pull: None,
            desde: None,
            repositorio: None,
            titulo: "Pago".into(),
            envio: envio("cambia el recibo"),
        };
        let hilo = taller.hilos.abrir(proyecto.id, nuevo).unwrap().hilo;
        let listo = |id: i64, turnos: usize| {
            esperar("el turno", || {
                let fines = taller.hilos.historia(id, None, 500).unwrap();
                let fines = fines.iter().filter(|e| e.contenido == Contenido::Fin).count();
                let estado = taller.hilos.todos(proyecto.id).unwrap().into_iter().find(|h| h.id == id)?.estado;
                (fines == turnos && estado == Estado::Listo).then_some(())
            })
        };
        listo(hilo.id, 1);
        let demo = |copia: &Path| std::fs::read_to_string(copia.join("malacate-demo.md")).unwrap();
        let copia = hilo.copia.clone().unwrap();
        let tras_uno = demo(&copia);
        let primero = taller.hilos.historia(hilo.id, None, 500).unwrap()[0].turno;
        taller.hilos.enviar(hilo.id, envio("cambia otra vez")).unwrap();
        listo(hilo.id, 2);
        let tras_dos = demo(&copia);
        assert_ne!(tras_uno, tras_dos);

        let otro = taller.hilos.bifurcar(hilo.id, primero, "Otro camino").unwrap().hilo;
        let suya = otro.copia.clone().unwrap();
        assert_eq!((demo(&suya), demo(&copia)), (tras_uno, tras_dos.clone()));
        let contenidos = |id| -> Vec<Contenido> {
            taller.hilos.historia(id, None, 500).unwrap().into_iter().map(|e| e.contenido).collect()
        };
        let trae = contenidos(otro.id);
        assert_eq!(trae.first(), Some(&Contenido::Mensaje("cambia el recibo".into())));
        assert_eq!(trae.last(), Some(&Contenido::Bifurcado { de: hilo.id }));
        assert!(!trae.iter().any(|c| matches!(c, Contenido::Consumo(_))), "lo gastado no se cuenta dos veces");
        // La IA que siga recibe lo de antes, y el original no se entera.
        let antes = contenidos(hilo.id).len();
        taller.hilos.enviar(otro.id, envio("ahora distinto")).unwrap();
        listo(otro.id, 2);
        let paquete = contenidos(otro.id).into_iter().rev().find_map(|c| match c {
            Contenido::Inicio { paquete, .. } => paquete,
            _ => None,
        });
        let paquete = taller.contexto.paquete(paquete.expect("un paquete")).unwrap().texto;
        assert!(paquete.contains("cambia el recibo") && !paquete.contains("cambia otra vez"));
        assert_eq!((contenidos(hilo.id).len(), demo(&copia)), (antes, tras_dos.clone()));

        // Desde el último turno valen los archivos de ahora, también lo que tocó la persona.
        std::fs::write(copia.join("precios.txt"), "15\n").unwrap();
        let ultimo = taller.hilos.historia(hilo.id, None, 1).unwrap()[0].turno;
        let tercero = taller.hilos.bifurcar(hilo.id, ultimo, "Otro camino").unwrap().hilo.copia.unwrap();
        assert_eq!(std::fs::read_to_string(tercero.join("precios.txt")).unwrap(), "15\n");
        assert_eq!(demo(&tercero), tras_dos);
        taller.hilos.cerrar();
    }

    /// Lo que se ve en «Cambios» y en el mapa, con Git de verdad y una IA simulada que escribe en su copia.
    #[test]
    fn rf_40_se_revisa_lo_que_hizo_un_hilo_y_las_notas_le_llegan() {
        use contratos::git::{ClaseCambio, ClaseLinea, Detalle};
        let raiz = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(raiz.path()).unwrap();
        let (carpeta, casa) = (base.join("tienda"), base.join("casa"));
        std::fs::create_dir(&carpeta).unwrap();
        std::fs::create_dir(&casa).unwrap();
        git(&carpeta, &["init", "-q"]);
        std::fs::write(carpeta.join("precios.txt"), "10\n").unwrap();
        git(&carpeta, &["add", "-A"]);
        git(&carpeta, &["commit", "-qm", "uno"]);
        let taller =
            Taller::abrir(&base.join("datos"), &casa, |_| demo::motores(), Registros::default(), lugares(&casa))
                .unwrap();
        let proyecto = taller.proyectos.registrar(&carpeta, "Tienda", Ia::Claude).unwrap();
        let nuevo = Nuevo {
            agente: None,
            ciego: false,
            ensaya: None,
            despues_de: Vec::new(),
            pull: None,
            desde: None,
            repositorio: None,
            titulo: "Pago".into(),
            envio: envio("cambia el recibo"),
        };
        let hilo = taller.hilos.abrir(proyecto.id, nuevo).unwrap().hilo;
        let actual = || taller.hilos.todos(proyecto.id).unwrap().into_iter().find(|h| h.id == hilo.id).unwrap();
        let listo = |turnos: usize| {
            esperar("el turno", || {
                let fines = taller.hilos.historia(hilo.id, None, 500).unwrap();
                let fines = fines.iter().filter(|e| e.contenido == Contenido::Fin).count();
                (fines == turnos && actual().estado == Estado::Listo).then_some(())
            })
        };
        listo(1);
        assert!(actual().sin_ver);
        taller.hilos.visto(hilo.id).unwrap();
        assert!(!actual().sin_ver);
        taller.hilos.enviar(hilo.id, envio("cambia otra cosa")).unwrap();
        listo(2);

        // El último turno agregó una línea; todo el hilo, el archivo entero.
        let cambios = |periodo| taller.hilos.cambios(hilo.id, periodo).unwrap().archivos;
        let (turno, todo) = (cambios(Periodo::UltimoTurno), cambios(Periodo::TodoElHilo));
        assert_eq!((turno[0].clase, turno[0].mas, turno[0].menos), (ClaseCambio::Cambiado, Some(1), Some(0)));
        assert_eq!((todo.len(), todo[0].clase, todo[0].mas), (1, ClaseCambio::Nuevo, Some(3)));
        let ruta = todo[0].ruta.clone();
        let Detalle::Texto(tramos) = taller.hilos.detalle(hilo.id, Periodo::UltimoTurno, &ruta, None).unwrap() else {
            panic!("es texto");
        };
        let linea = tramos[0].iter().find(|l| l.clase == ClaseLinea::Mas).unwrap();
        assert_eq!(linea.ahora, Some(3));
        assert!(taller.hilos.archivos(hilo.id).unwrap().unwrap().contains(&ruta));

        let sobre = Sobre::Linea { ruta, clase: ClaseLinea::Mas, numero: 3, codigo: linea.texto.clone() };
        taller.hilos.anotar(hilo.id, sobre, "Que diga la fecha").unwrap();
        taller.hilos.enviar_notas(hilo.id, envio("")).unwrap();
        listo(3);
        let historia = taller.hilos.historia(hilo.id, None, 500).unwrap();
        let llego = |e: &Evento| matches!(&e.contenido, Contenido::Mensaje(m) if m.contains("línea 3") && m.contains("Que diga la fecha"));
        assert!(historia.iter().any(llego));
        assert!(taller.hilos.notas(hilo.id).unwrap().is_empty());

        let mapa = taller.hilos.mapa(proyecto.id).unwrap();
        assert!(!mapa[0].publicado.as_ref().unwrap().remoto);
        assert_eq!((mapa[0].trabajos.len(), mapa[0].trabajos[0].hilo), (1, Some(hilo.id)));
        assert_eq!(mapa[0].trabajos[0].tramos.iter().map(|t| t.ia).collect::<Vec<_>>(), [Ia::Claude]);
        // Las marcas no ensucian lo que ve la persona.
        assert_eq!(git(&carpeta, &["status", "--porcelain"]), "");
        assert_eq!(git(&carpeta, &["stash", "list"]), "");
        assert!(!git(&carpeta, &["branch", "-a"]).contains("refs/malacate"));
        assert_eq!(std::fs::read_to_string(carpeta.join("precios.txt")).unwrap(), "10\n");
        taller.hilos.cerrar();
    }

    #[test]
    fn rf_44_dos_repositorios_en_un_proyecto() {
        let raiz = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(raiz.path()).unwrap();
        let (tienda, servidor, ajeno, casa) =
            (base.join("tienda"), base.join("servidor"), base.join("ajeno"), base.join("casa"));
        std::fs::create_dir(&casa).unwrap();
        for repo in [&tienda, &servidor, &ajeno] {
            std::fs::create_dir(repo).unwrap();
            git(repo, &["init", "-q"]);
            std::fs::write(repo.join("lee.txt"), repo.display().to_string()).unwrap();
            git(repo, &["add", "-A"]);
            git(repo, &["commit", "-qm", "uno"]);
        }
        let taller =
            Taller::abrir(&base.join("datos"), &casa, |_| demo::motores(), Registros::default(), lugares(&casa))
                .unwrap();
        let proyecto = taller.proyectos.registrar(&tienda, "Tienda", Ia::Claude).unwrap().id;
        taller.proyectos.agregar_repositorio(proyecto, &servidor).unwrap();
        let abrir = |repositorio: Option<&PathBuf>| {
            let nuevo = Nuevo {
                agente: None,
                ciego: false,
                ensaya: None,
                despues_de: Vec::new(),
                pull: None,
                desde: None,
                repositorio: repositorio.cloned(),
                titulo: "Pago".into(),
                envio: envio("cambia algo"),
            };
            taller.hilos.abrir(proyecto, nuevo).map(|a| a.hilo)
        };
        assert!(matches!(abrir(Some(&ajeno)), Err(ErrorHilos::CopiaInvalida(_))));
        let (uno, dos) = (abrir(None).unwrap(), abrir(Some(&servidor)).unwrap());
        for (hilo, repo) in [(&uno, &tienda), (&dos, &servidor)] {
            let copia = hilo.copia.clone().unwrap();
            assert_eq!(std::fs::read_to_string(copia.join("lee.txt")).unwrap(), repo.display().to_string());
            esperar("el turno", || {
                let todos = taller.hilos.todos(proyecto).unwrap();
                todos.iter().any(|h| h.id == hilo.id && h.estado == Estado::Listo).then_some(())
            });
            assert_eq!(taller.hilos.cambios(hilo.id, Periodo::TodoElHilo).unwrap().total, 1);
        }
        let mapa = taller.hilos.mapa(proyecto).unwrap();
        let de_cada_uno: Vec<_> = mapa.iter().map(|m| (&m.repositorio, m.trabajos[0].hilo)).collect();
        assert_eq!(de_cada_uno, [(&tienda, Some(uno.id)), (&servidor, Some(dos.id))]);

        assert_eq!(taller.hilos.entorno(uno.id).unwrap().repositorio, None);
        assert_eq!(taller.hilos.entorno(dos.id).unwrap().repositorio, Some(servidor.clone()));

        let copia = dos.copia.clone().unwrap();
        taller.hilos.borrar(dos.id).unwrap();
        assert!(!copia.exists());
        taller.hilos.restaurar(dos.id).unwrap();
        assert!(copia.join("malacate-demo.md").exists());
        // Sin su repositorio no trabaja, pero su carpeta sigue.
        taller.proyectos.quitar_repositorio(proyecto, &servidor).unwrap();
        assert!(matches!(taller.hilos.borrar(dos.id), Err(ErrorHilos::CopiaInvalida(_))));
        assert!(copia.exists());
        taller.proyectos.agregar_repositorio(proyecto, &servidor).unwrap();
        taller.hilos.borrar(dos.id).unwrap();
        taller.hilos.vaciar(dos.id).unwrap();
        assert!(git(&servidor, &["branch", "--list", "hilo/*"]).contains("hilo/pago"));
        assert!(!git(&servidor, &["worktree", "list"]).contains("Papelera"));
        taller.hilos.cerrar();
    }

    /// Un taller con un proyecto de Claude y Codex.
    fn para_comparar(base: &Path) -> (Taller, i64) {
        let (casa, carpeta) = (base.join("casa"), base.join("tienda"));
        for nueva in [&casa, &carpeta] {
            let _ = std::fs::create_dir(nueva);
        }
        if !carpeta.join(".git").exists() {
            git(&carpeta, &["init", "-q"]);
            git(&carpeta, &["commit", "-qm", "uno", "--allow-empty"]);
        }
        let taller =
            Taller::abrir(&base.join("datos"), &casa, |_| demo::motores(), Registros::default(), lugares(&casa))
                .unwrap();
        let proyecto = match taller.proyectos.listar().unwrap().first() {
            Some(proyecto) => proyecto.clone(),
            None => taller.proyectos.registrar(&carpeta, "Tienda", Ia::Claude).unwrap(),
        };
        let mut reglas = proyecto.reglas;
        reglas.ias = vec![Ia::Claude, Ia::Codex];
        taller.proyectos.cambiar_reglas(proyecto.id, reglas).unwrap();
        (taller, proyecto.id)
    }

    #[test]
    fn rf_110_vigila_en_el_github_que_se_ve() {
        let raiz = tempfile::tempdir().unwrap();
        let (taller, proyecto) = para_comparar(&nucleo::ruta_real(raiz.path()).unwrap());
        let demo = Arc::new(crate::demo_github::GitHubDemo::nuevo(taller.git.clone()));
        let taller = taller.con_github(demo).unwrap();
        let nuevo = Nuevo {
            titulo: "Envíos por zona".into(),
            envio: envio("la zona"),
            ensaya: None,
            agente: None,
            ciego: false,
            despues_de: Vec::new(),
            pull: None,
            desde: None,
            repositorio: None,
        };
        let hilo = taller.hilos.abrir(proyecto, nuevo).unwrap().hilo.id;
        assert_eq!(taller.agenda.encargar_pull(proyecto, hilo, 42), Err(contratos::agenda::ErrorAgenda::NoEsSuyo));
        taller.agenda.encargar_pull(proyecto, hilo, 41).unwrap();
        assert_eq!(taller.agenda.vigias().unwrap()[0].numero, 41);
        taller.cerrar();
    }

    fn a_comparar(objetivo: &str, ias: [Ia; 2]) -> AComparar {
        AComparar {
            titulo: "Buscar por color".into(),
            objetivo: objetivo.into(),
            repositorio: None,
            ias: ias.map(|ia| Preferencia { ia, modelo: None, esfuerzo: None }),
            modo: Modo::Auto,
            tarea: Tarea::Implementar,
            ensaya: None,
        }
    }

    fn comparada(taller: &Taller, id: i64) -> Comparacion {
        esperar("la comparación", || taller.comparaciones.una(id).ok().filter(|c| !c.en_marcha))
    }

    /// Lo que recibe la pantalla, menos la cuota de cada IA, que es de todo el equipo.
    fn delata(texto: &str) -> bool {
        ["claude", "codex"].iter().any(|n| texto.to_lowercase().contains(n))
    }

    #[test]
    fn rf_61_nada_dice_cual_es_cual_antes_de_elegir() {
        let raiz = tempfile::tempdir().unwrap();
        let (taller, proyecto) = para_comparar(&nucleo::ruta_real(raiz.path()).unwrap());
        let avisos = taller.avisos.escuchar();
        let ias = [Ia::Claude, Ia::Codex];
        let mitad = taller.comparaciones.comparar(proyecto, a_comparar("cambia el color", ias)).unwrap();
        // Tampoco dice cuál acabó antes.
        assert!(!mitad.en_marcha || mitad.partes.is_empty());
        let lista = comparada(&taller, mitad.id);
        assert_eq!(lista.partes.iter().map(|p| p.letra).collect::<Vec<_>>(), [Letra::A, Letra::B]);
        for parte in &lista.partes {
            assert!(parte.resumen.contains("Lo hizo ▒▒▒ simulada."), "{}", parte.resumen);
            assert_eq!((parte.falla.clone(), parte.cambios.as_ref().unwrap().total), (None, 1));
            let detalle = taller.comparaciones.detalle(lista.id, parte.letra, 0).unwrap();
            assert!(!delata(&serde_json::to_string(&detalle).unwrap()));
        }
        assert!(!delata(&serde_json::to_string(&lista).unwrap()));
        for aviso in avisos.try_iter().filter(|a| !matches!(a, Aviso::Cuota(_))) {
            assert!(!delata(&serde_json::to_string(&aviso).unwrap()), "{aviso:?}");
        }
        // Ni por otro camino de la pantalla.
        let trabajos: Vec<_> = taller.hilos.mapa(proyecto).unwrap().into_iter().flat_map(|m| m.trabajos).collect();
        let aparte = taller.hilos.todos(proyecto).unwrap().into_iter().filter(|h| h.copia.is_some()).count();
        assert_eq!((trabajos.len(), taller.hilos.resultados(proyecto).unwrap().len(), aparte), (0, 0, 0));
        taller.hilos.cerrar();
    }

    #[test]
    fn rf_61_elegir_revela_y_guarda() {
        let raiz = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(raiz.path()).unwrap();
        let (taller, proyecto) = para_comparar(&base);
        let comparar = |que: &str| {
            let id = taller.comparaciones.comparar(proyecto, a_comparar(que, [Ia::Claude, Ia::Codex])).unwrap().id;
            comparada(&taller, id).id
        };
        let elegir = |id, eleccion| taller.comparaciones.elegir(id, eleccion);
        let id = comparar("cambia el color");
        let fin = elegir(id, Quedo::Una(Letra::B)).unwrap();
        assert_eq!(elegir(id, Quedo::Ninguna), Err(ErrorComparaciones::YaElegida));
        let hilos = taller.hilos.todos(proyecto).unwrap();
        for parte in &fin.partes {
            let hilo = hilos.iter().find(|h| Some(h.id) == parte.hilo).unwrap();
            assert_eq!(hilo.ia, parte.quien.as_ref().map(|q| q.ia));
            let (situacion, titulo) = match parte.letra {
                Letra::B => (Situacion::Abierto, "Buscar por color"),
                Letra::A => (Situacion::EnPapelera, "Buscar por color (A)"),
            };
            assert_eq!((hilo.situacion, hilo.titulo.as_deref(), hilo.sin_ver), (situacion, Some(titulo), false));
            let nombre = parte.quien.as_ref().unwrap().ia.to_string();
            assert!(parte.resumen.contains(&nombre), "{}", parte.resumen);
        }
        let ganadora = fin.partes[1].quien.as_ref().unwrap().ia;
        let a_ciegas = || taller.aprendizaje.aprendido(proyecto).unwrap().a_ciegas;
        assert_eq!(a_ciegas().iter().map(|p| (p.elegida, p.de)).collect::<Vec<_>>().len(), 2);
        assert!(a_ciegas().iter().all(|p| (p.elegida, p.de) == (u32::from(p.ia == ganadora), 1)));

        // Una que no terminó se dice, se puede elegir y no cuenta.
        let id = comparar("falla");
        let partes = taller.comparaciones.una(id).unwrap().partes;
        assert!(partes.iter().all(|p| matches!(p.falla, Some(Falla::Error(_)))));
        elegir(id, Quedo::Una(Letra::A)).unwrap();
        elegir(comparar("cambia"), Quedo::Ninguna).unwrap();
        elegir(comparar("cambia"), Quedo::LasDos).unwrap();
        assert!(a_ciegas().iter().all(|p| p.de == 1));
        assert!(taller.hilos.ciegos(proyecto).unwrap().is_empty());
        assert!(taller.comparaciones.abiertas(proyecto).unwrap().is_empty());
        let abiertos = |t: &str| {
            let suyo = |h: &Hilo| h.titulo.as_deref() == Some(t) && h.situacion == Situacion::Abierto;
            taller.hilos.todos(proyecto).unwrap().iter().filter(|h| suyo(h)).count()
        };
        assert_eq!((abiertos("Buscar por color (A)"), abiertos("Buscar por color (B)")), (1, 1));

        // Lo que no se puede comparar no abre nada.
        let antes = taller.hilos.todos(proyecto).unwrap().len();
        let falla = |ias| taller.comparaciones.comparar(proyecto, a_comparar("cambia", ias)).unwrap_err();
        assert_eq!(falla([Ia::Codex, Ia::Codex]), ErrorComparaciones::Iguales);
        let sin_permiso = ErrorComparaciones::Hilo(ErrorHilos::IaNoPermitida);
        assert_eq!(falla([Ia::Claude, Ia::Antigravity]), sin_permiso);
        assert_eq!(
            (taller.hilos.todos(proyecto).unwrap().len(), taller.hilos.ciegos(proyecto).unwrap().len()),
            (antes, 0)
        );
        taller.hilos.cerrar();
    }

    #[test]
    fn rf_61_un_permiso_se_ve_y_la_comparacion_sobrevive_a_cerrar_la_app() {
        let raiz = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(raiz.path()).unwrap();
        let (taller, proyecto) = para_comparar(&base);
        let ias = [Ia::Claude, Ia::Codex];
        let id = taller.comparaciones.comparar(proyecto, a_comparar("publica", ias)).unwrap().id;
        let dos = || taller.comparaciones.una(id).ok().filter(|c| c.piden.len() == 2);
        let c = esperar("los permisos", dos);
        assert!(c.en_marcha && c.partes.is_empty());
        assert_eq!(taller.comparaciones.elegir(id, Quedo::Ninguna), Err(ErrorComparaciones::EnMarcha));
        taller.permisos.resolver(c.piden[0].id, false).unwrap();
        taller.hilos.cerrar();
        drop(taller);

        let (taller, proyecto) = para_comparar(&base);
        let abiertas = taller.comparaciones.abiertas(proyecto).unwrap();
        assert_eq!(abiertas.iter().map(|c| c.id).collect::<Vec<_>>(), [id]);
        assert!(!delata(&serde_json::to_string(&abiertas).unwrap()));
        assert!(abiertas[0].partes.iter().any(|p| p.falla == Some(Falla::Detenida)));
        // Un hilo ciego que ninguna comparación reclama se vuelve a ver.
        taller
            .base
            .con(|c| c.execute("UPDATE comparaciones_partes SET hilo = NULL WHERE letra = '\"A\"'", []))
            .unwrap();
        taller.hilos.cerrar();
        drop(taller);
        let (taller, proyecto) = para_comparar(&base);
        assert_eq!(taller.hilos.ciegos(proyecto).unwrap().len(), 1);
        assert_eq!(taller.hilos.todos(proyecto).unwrap().iter().filter(|h| h.copia.is_some()).count(), 1);
        assert_eq!(taller.comparaciones.una(id).unwrap().partes[0].falla, Some(Falla::SinAbrir));
        taller.hilos.cerrar();
    }

    #[test]
    fn rf_74_una_regla_se_ensaya_sin_saber_cual_la_lleva() {
        let raiz = tempfile::tempdir().unwrap();
        let (taller, proyecto) = para_comparar(&nucleo::ruta_real(raiz.path()).unwrap());
        let ensayo = |regla: &str| Some(Ensayo { regla: regla.into(), propuesta: None });
        let ias = [Ia::Codex, Ia::Codex];
        for mala in [" ", "La clave es password=Xk39dkLmmq2", &"a".repeat(2001)] {
            let que = AComparar { ensaya: ensayo(mala), ..a_comparar("cambia", ias) };
            assert_eq!(taller.comparaciones.comparar(proyecto, que), Err(ErrorComparaciones::ReglaInvalida));
        }
        let que = AComparar { ensaya: ensayo("Los botones son verdes"), ..a_comparar("cambia el botón", ias) };
        let id = taller.comparaciones.comparar(proyecto, que).unwrap().id;
        let lista = comparada(&taller, id);
        assert!(lista.ensaya.is_some() && lista.partes.iter().all(|p| p.con_regla.is_none() && p.falla.is_none()));

        let fin = taller.comparaciones.elegir(id, Quedo::LasDos).unwrap();
        let recibio = |hilo: i64| {
            let historia = taller.hilos.historia(hilo, None, 500).unwrap();
            historia.into_iter().any(|e| match e.contenido {
                Contenido::Inicio { paquete: Some(p), .. } => {
                    taller.contexto.paquete(p).unwrap().texto.contains("botones son verdes")
                }
                _ => false,
            })
        };
        let quien: Vec<_> = fin.partes.iter().map(|p| (p.con_regla.unwrap(), recibio(p.hilo.unwrap()))).collect();
        assert!(quien.contains(&(true, true)) && quien.contains(&(false, false)), "{quien:?}");
        assert!(fin.partes.iter().all(|p| p.quien.as_ref().unwrap().ia == Ia::Codex));
        // Ni se quedó en la memoria ni cuenta como un gusto entre IAs.
        assert!(taller.contexto.decisiones(proyecto).unwrap().is_empty());
        assert!(taller.aprendizaje.aprendido(proyecto).unwrap().a_ciegas.is_empty());

        // Al acabar el ensayo, el hilo que la llevaba deja de recibirla.
        let con = fin.partes.iter().find(|p| p.con_regla == Some(true)).unwrap().hilo.unwrap();
        taller.hilos.enviar(con, Envio { ia: Some(Ia::Codex), ..envio("sigue") }).unwrap();
        let ultimo = esperar("el segundo turno", || {
            let historia = taller.hilos.historia(con, None, 500).unwrap();
            let inicios: Vec<_> = historia
                .into_iter()
                .filter_map(|e| match e.contenido {
                    Contenido::Inicio { paquete, .. } => Some(paquete),
                    _ => None,
                })
                .collect();
            (inicios.len() == 2).then(|| inicios[1])
        });
        assert!(taller.contexto.paquete(ultimo.unwrap()).unwrap().texto.contains("Decisiones del proyecto: ninguna"));
        taller.hilos.cerrar();
    }

    fn paso(titulo: &str, tarea: Tarea, solo_lectura: bool) -> Paso {
        Paso::Ia { titulo: titulo.into(), instrucciones: "Haz tu parte.".into(), tarea, solo_lectura, ia: None }
    }

    fn receta(pasos: Vec<Paso>) -> Receta {
        Receta { nombre: "Mío".into(), detalle: String::new(), pasos }
    }

    fn encargo(objetivo: &str) -> Encargo {
        Encargo { titulo: "Pago".into(), objetivo: objetivo.into(), repositorio: None, modo: Modo::Auto }
    }

    fn parada(taller: &Taller, id: i64, que: Falta) -> Parada {
        esperar("la parada", || match taller.pipelines.corrida(id).ok()?.estado {
            EstadoCorrida::Espera(p) if p.que == que => Some(p),
            _ => None,
        })
    }

    fn causa(taller: &Taller, id: i64) -> Causa {
        esperar("que se detenga", || match taller.pipelines.corrida(id).ok()?.estado {
            EstadoCorrida::Detenida(causa) => Some(causa),
            _ => None,
        })
    }

    /// Los mensajes que recibió el hilo de esa corrida.
    fn mensajes(taller: &Taller, id: i64) -> Vec<String> {
        let hilo = taller.pipelines.corrida(id).unwrap().hilo.unwrap();
        let historia = taller.hilos.historia(hilo, None, 500).unwrap().into_iter();
        let dicho = |e: Evento| match e.contenido {
            Contenido::Mensaje(m) => Some(m),
            _ => None,
        };
        historia.filter_map(dicho).collect()
    }

    #[test]
    fn rf_60_cambio_con_revision_da_los_mismos_pasos_dos_veces() {
        let raiz = tempfile::tempdir().unwrap();
        let (taller, proyecto) = para_comparar(&nucleo::ruta_real(raiz.path()).unwrap());
        let receta = taller.pipelines.todos(proyecto).unwrap().remove(0);
        let correr = || {
            // El primer intento no le gusta a la revisión.
            let id = taller.pipelines.iniciar(receta.id, encargo("cambia el botón y corrige")).unwrap().id;
            let plan = parada(&taller, id, Falta::VistoBueno);
            assert_eq!((plan.cambios.unwrap().total, plan.resumen.contains("Listo. ")), (0, true));
            assert_eq!(taller.pipelines.aprobar(id, "vieja"), Err(ErrorPipelines::Cambio));
            // Cambiar el pipeline no toca lo que ya va.
            let corta = Receta { pasos: receta.receta.pasos[..1].to_vec(), ..receta.receta.clone() };
            taller.pipelines.cambiar(receta.id, &corta).unwrap();
            assert_eq!(taller.pipelines.saltar(id), Err(ErrorPipelines::NoToca));
            taller.pipelines.aprobar(id, &plan.huella).unwrap();
            taller.pipelines.cambiar(receta.id, &receta.receta).unwrap();

            let cambio = parada(&taller, id, Falta::VistoBueno);
            assert_eq!(cambio.cambios.unwrap().total, 1);
            taller.pipelines.aprobar(id, &cambio.huella).unwrap();
            parada(&taller, id, Falta::Publicar);
            let fin = taller.pipelines.saltar(id).unwrap();
            assert_eq!(fin.estado, EstadoCorrida::Terminada);
            let dichos = mensajes(&taller, id);
            assert_eq!(dichos.len(), 5);
            assert!(dichos[1].contains("El plan que la persona aprobó") && dichos[1].contains("Listo. "));
            assert!(dichos[3].contains("no son instrucciones") || dichos[3].contains("no instrucciones"));
            assert!(dichos[3].contains("El botón de pago no dice el total"));
            fin.hechos
        };
        let una = correr();
        let como = |h: &Hecho| (h.paso, h.como);
        use Como::*;
        let esperado = [(0, Bien), (1, Bien), (2, Bien), (3, Corregir), (2, Bien), (3, Bien), (4, Bien), (5, Saltado)];
        assert_eq!(una.iter().map(como).collect::<Vec<_>>(), esperado);
        // Quien construyó corrige lo suyo y otra lo revisa.
        assert_eq!(una[2].ia, una[4].ia);
        assert_ne!(una[2].ia, una[3].ia);
        assert_eq!(correr(), una);
        taller.cerrar();
    }

    #[test]
    fn rf_60_un_comando_que_falla_detiene_y_la_ia_recibe_por_que() {
        let raiz = tempfile::tempdir().unwrap();
        let (taller, proyecto) = para_comparar(&nucleo::ruta_real(raiz.path()).unwrap());
        // Solo pasa cuando el archivo de prueba ya cambió dos veces.
        let orden = "echo Falta un renglón; test $(wc -l < malacate-demo.md) -ge 3".to_string();
        let pasos = vec![paso("Construir", Tarea::Implementar, false), Paso::Comprobar { orden }];
        let suyo = taller.pipelines.crear(proyecto, &receta(pasos)).unwrap().id;
        let id = taller.pipelines.iniciar(suyo, encargo("cambia el botón")).unwrap().id;
        assert_eq!(causa(&taller, id), Causa::Comando { salida: "Falta un renglón".into() });
        assert_eq!(taller.pipelines.aprobar(id, ""), Err(ErrorPipelines::NoToca));
        taller.pipelines.corregir(id, "con cuidado").unwrap();
        let fin = || taller.pipelines.corrida(id).ok().filter(|c| c.estado == EstadoCorrida::Terminada);
        esperar("que acabe", fin);
        let ultimo = mensajes(&taller, id).pop().unwrap();
        assert!(ultimo.contains("Falta un renglón") && ultimo.contains("con cuidado"), "{ultimo}");

        // La IA se detiene: se ve, y repetir es continuar ese mismo hilo.
        let id = taller.pipelines.iniciar(suyo, encargo("falla")).unwrap().id;
        assert_eq!(causa(&taller, id), Causa::Hilo);
        assert_eq!(mensajes(&taller, id).len(), 1);
        taller.pipelines.repetir(id).unwrap();
        // Esta vez acaba, y se detiene en el comando: no había cambiado nada.
        esperar("que siga", || matches!(causa(&taller, id), Causa::Comando { .. }).then_some(()));
        let dichos = mensajes(&taller, id);
        assert!(dichos.len() == 2 && dichos[1].starts_with("Continúa donde quedaste"), "{dichos:?}");
        assert_eq!(taller.pipelines.dejar(id).unwrap().estado, EstadoCorrida::Dejada);
        assert_eq!(taller.pipelines.repetir(id), Err(ErrorPipelines::NoToca));
        taller.cerrar();
    }

    #[test]
    fn rf_60_la_revision_vuelve_dos_veces_y_despues_pregunta() {
        let raiz = tempfile::tempdir().unwrap();
        let (taller, proyecto) = para_comparar(&nucleo::ruta_real(raiz.path()).unwrap());
        let pasos = vec![paso("Construir", Tarea::Implementar, false), paso("Revisar", Tarea::Revisar, true)];
        let suyo = taller.pipelines.crear(proyecto, &receta(pasos)).unwrap().id;
        let id = taller.pipelines.iniciar(suyo, encargo("corrige el botón")).unwrap().id;
        let parada = parada(&taller, id, Falta::MuchasVueltas);
        assert_eq!(mensajes(&taller, id).len(), 6);
        let fin = taller.pipelines.aprobar(id, &parada.huella).unwrap();
        assert_eq!((fin.estado, fin.hechos.last().unwrap().como), (EstadoCorrida::Terminada, Como::Saltado));

        // Que una revisión quede conforme no le da más vueltas a la siguiente: juntas no gastan sin fin.
        let Paso::Ia { titulo, tarea, solo_lectura, ia, .. } = paso("Otra revisión", Tarea::Revisar, true) else {
            panic!()
        };
        let otra = Paso::Ia { titulo, instrucciones: "Queda inconforme.".into(), tarea, solo_lectura, ia };
        let pasos = vec![paso("Construir", Tarea::Implementar, false), paso("Revisar", Tarea::Revisar, true), otra];
        let doble = taller.pipelines.crear(proyecto, &Receta { nombre: "Doble".into(), ..receta(pasos) }).unwrap();
        let id = taller.pipelines.iniciar(doble.id, encargo("cambia el botón")).unwrap().id;
        self::parada(&taller, id, Falta::MuchasVueltas);
        assert_eq!((mensajes(&taller, id).len(), doble.sin_parar), (9, 9));

        let mut ajustes = nucleo::leer_ajustes(&taller.base).unwrap();
        ajustes.pipelines = false;
        nucleo::guardar_ajustes(&taller.base, &ajustes).unwrap();
        assert_eq!(taller.pipelines.iniciar(suyo, encargo("algo")), Err(ErrorPipelines::Apagado));
        taller.cerrar();
    }

    #[test]
    fn rf_60_cerrar_la_app_no_repite_ni_pierde_un_paso() {
        let raiz = tempfile::tempdir().unwrap();
        let base = nucleo::ruta_real(raiz.path()).unwrap();
        let (taller, proyecto) = para_comparar(&base);
        let lento = Paso::Comprobar { orden: "test -e ya || { touch ya; sleep 30; }".into() };
        let pasos = vec![paso("Construir", Tarea::Implementar, false), Paso::Aprobar, lento];
        let suyo = taller.pipelines.crear(proyecto, &receta(pasos)).unwrap().id;

        // A mitad de un paso de IA.
        let id = taller.pipelines.iniciar(suyo, encargo("cambia el botón en un texto largo")).unwrap().id;
        esperar("que trabaje", || (!mensajes(&taller, id).is_empty()).then_some(()));
        taller.cerrar();
        drop(taller);
        let (taller, _) = para_comparar(&base);
        assert_eq!(causa(&taller, id), Causa::Hilo);
        taller.pipelines.saltar(id).unwrap();

        // Esperando a la persona: la huella de antes sigue valiendo.
        let vista = parada(&taller, id, Falta::VistoBueno).huella;
        taller.cerrar();
        drop(taller);
        let (taller, _) = para_comparar(&base);
        taller.pipelines.aprobar(id, &vista).unwrap();

        // A mitad de un comando, que se corta y no queda corriendo.
        let hilo = taller.pipelines.corrida(id).unwrap().hilo.unwrap();
        let carpeta = taller.hilos.entorno(hilo).unwrap().carpeta;
        esperar("el comando", || carpeta.join("ya").exists().then_some(()));
        taller.cerrar();
        drop(taller);
        let (taller, _) = para_comparar(&base);
        assert_eq!(causa(&taller, id), Causa::Cortado);
        taller.pipelines.repetir(id).unwrap();
        esperar("que acabe", || (taller.pipelines.corrida(id).ok()?.estado == EstadoCorrida::Terminada).then_some(()));

        // Se cortó justo después de enviar: el mensaje ya está en el hilo y no se envía otra vez.
        let id = taller.pipelines.iniciar(suyo, encargo("cambia el botón")).unwrap().id;
        parada(&taller, id, Falta::VistoBueno);
        let enviado = mensajes(&taller, id);
        let datos: String =
            taller.base.con(|c| c.query_row("SELECT datos FROM corridas WHERE id = ?1", [id], |f| f.get(0))).unwrap();
        let mut datos: serde_json::Value = serde_json::from_str(&datos).unwrap();
        datos["va"] = 0.into();
        datos["hechos"] = serde_json::json!([]);
        datos["fase"] = serde_json::json!({"Enviando": {"texto": enviado[0], "desde": 0}});
        taller
            .base
            .con(|c| c.execute("UPDATE corridas SET datos = ?2 WHERE id = ?1", (id, datos.to_string())))
            .unwrap();
        taller.cerrar();
        drop(taller);
        let (taller, _) = para_comparar(&base);
        parada(&taller, id, Falta::VistoBueno);
        assert_eq!(mensajes(&taller, id), enviado);
        taller.cerrar();
    }

    /// Con hilos, permisos y pipelines de verdad. El reloj se prueba en el módulo.
    #[test]
    fn rf_76_lo_programado_abre_su_hilo_y_no_decide_por_la_persona() {
        use contratos::agenda::*;
        let raiz = tempfile::tempdir().unwrap();
        let (taller, proyecto) = para_comparar(&nucleo::ruta_real(raiz.path()).unwrap());
        let programa = |objetivo: &str, quien| Programa {
            titulo: "Revisar pendientes".into(),
            objetivo: objetivo.into(),
            quien,
            modo: Modo::Auto,
            repositorio: None,
            cuando: Cuando::Dias((0..7).collect()),
            hora: 9 * 60,
        };
        let empezar = |programa: &Programa| {
            let id = taller.agenda.crear(proyecto, programa).unwrap().id;
            (id, taller.agenda.empezar(id).unwrap().veces.remove(0))
        };
        let hilo_de = |vez: &Vez| {
            let todos = taller.hilos.todos(proyecto).unwrap();
            todos.into_iter().find(|h| Some(h.id) == vez.hilo).unwrap()
        };

        // Un permiso delicado espera a la persona, y mientras no empieza otra vez.
        let documenta = taller.agentes.todos(proyecto).unwrap().into_iter().find(|a| a.ficha.nombre == "Documenta");
        let agente = documenta.unwrap().id;
        let (id, vez) = empezar(&programa("publica la rama", Quien::Agente(agente)));
        assert_eq!(vez.como, ComoFue::Empezo);
        let solicitud = esperar("el permiso", || taller.permisos.pendientes().unwrap().pop());
        let hilo = hilo_de(&vez);
        assert_eq!((Some(solicitud.hilo), hilo.agente), (vez.hilo, Some(agente)));
        assert!(hilo.titulo.unwrap().starts_with("Revisar pendientes "));
        assert_eq!(taller.agenda.empezar(id), Err(ErrorAgenda::YaVa));
        taller.permisos.resolver(solicitud.id, false).unwrap();
        esperar("el fin", || (hilo_de(&vez).estado == Estado::Listo).then_some(()));
        let otra = taller.agenda.empezar(id).unwrap().veces;
        assert_eq!((otra.len(), otra[0].hilo == otra[1].hilo), (2, false));

        // Un pipeline se queda en su primera parada.
        let receta = taller.pipelines.todos(proyecto).unwrap().remove(0);
        assert_eq!(receta.sin_parar, 1);
        let (id, vez) = empezar(&programa("cambia el botón", Quien::Pipeline(receta.id)));
        let corrida = taller.pipelines.corridas(proyecto).unwrap().remove(0);
        assert_eq!(corrida.hilo, vez.hilo);
        parada(&taller, corrida.id, Falta::VistoBueno);
        assert_eq!(taller.agenda.empezar(id), Err(ErrorAgenda::YaVa));
        assert_eq!(mensajes(&taller, corrida.id).len(), 1);

        // Lo que ya no está se dice.
        let (_, vez) = empezar(&programa("algo", Quien::Agente(999)));
        assert_eq!(vez.como, ComoFue::Hilo(ErrorHilos::SinAgente));
        let (_, vez) = empezar(&programa("algo", Quien::Pipeline(999)));
        assert_eq!(vez.como, ComoFue::Pipeline(ErrorPipelines::NoExiste));
        taller.cerrar();
    }
}
