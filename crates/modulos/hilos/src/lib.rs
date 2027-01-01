//! Guarda la conversación y dirige cada turno.

mod ayudantes;
mod bifurcar;
mod buscar;
mod calificar;
mod cambios;
mod conectores;
mod deshacer;
mod dirigir;
mod encadenar;
mod espacio;
mod fallos;
mod imagenes;
mod leer;
mod lugares;
mod manual;
mod medir;
mod paquete;
mod preparar_copia;
mod recorrido;
mod repositorio;
mod resultados;
mod revisar;
mod traer;
mod turno;
mod vida;

use conectores::Ventanilla;
use contratos::agentes::Agentes;
use contratos::aislamiento::Aislamiento;
use contratos::aprendizaje::Aprendizaje;
use contratos::avisos::Aviso;
use contratos::balanceador::{Balanceador, Nivel, Opcion, Peticion, PorNivel};
use contratos::capacidades::Capacidades;
use contratos::consumo::Consumos;
use contratos::contexto::Contexto;
use contratos::cuotas::Cuotas;
use contratos::delegacion::Delegacion;
use contratos::escritorio::Escritorio;
use contratos::extensiones::Extensiones;
use contratos::git::{Cambios, Detalle, Git, Juntada};
use contratos::hilos::*;
use contratos::instrucciones::Instrucciones;
use contratos::motores::{Ia, Modelo, Motor};
use contratos::navegador::Navegador;
use contratos::permisos::{Modo, Permisos, Respuesta};
use contratos::proyectos::{AbrirHilos, ErrorProyectos, Proyecto, Proyectos};
use contratos::reparto::{Caso, Eleccion, Empresa, FALLOS, Origen, Regla, Reparto, Sugerida, Tarea};
use encadenar::NoCrea;
use lugares::Lugares;
use nucleo::{Avisos, Base, Turnos};
pub use repositorio::tapar_pendientes;
use repositorio::{Repositorio, en_marcha, espera_sola, estado_tapado, sin_carpeta};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use turno::Salida;

/// Lo que `hilos` pide a los demás módulos.
#[derive(Clone)]
pub struct Servicios {
    pub aislamiento: Arc<dyn Aislamiento>,
    pub proyectos: Arc<dyn Proyectos>,
    pub permisos: Arc<dyn Permisos>,
    pub cuotas: Arc<dyn Cuotas>,
    pub reparto: Arc<dyn Reparto>,
    pub contexto: Arc<dyn Contexto>,
    pub git: Arc<dyn Git>,
    pub consumo: Arc<dyn Consumos>,
    pub aprendizaje: Arc<dyn Aprendizaje>,
    pub balanceador: Arc<dyn Balanceador>,
    pub agentes: Arc<dyn Agentes>,
    pub capacidades: Arc<dyn Capacidades>,
    pub instrucciones: Arc<dyn Instrucciones>,
    pub navegador: Arc<dyn Navegador>,
    pub escritorio: Arc<dyn Escritorio>,
    pub extensiones: Arc<dyn Extensiones>,
    pub delegacion: Arc<dyn Delegacion>,
    /// De toda la app: los comparten los hilos y los pipelines.
    pub turnos: Arc<Turnos>,
    pub motores: Vec<Arc<dyn Motor>>,
    /// Donde nacen las copias de los hilos. Ruta real, sin enlaces.
    pub copias: PathBuf,
    /// Donde se guardan las imágenes de los mensajes.
    pub imagenes: PathBuf,
}

/// Donde quedan las carpetas de los hilos borrados.
pub fn papelera(copias: &Path) -> PathBuf {
    copias.join(".papelera")
}

pub struct ModuloHilos(Arc<Interno>);

/// Un hilo que espera cuota elige cada segundo: a una CLI que falló no se le pregunta cada vez.
const OTRO_INTENTO: Duration = Duration::from_secs(300);

/// Las que se muestran por nivel.
const OPCIONES: usize = 4;

/// Por hilo con un turno en marcha, su señal de detenerse.
type Activos = HashMap<i64, Arc<AtomicBool>>;

struct Interno {
    repo: Repositorio,
    avisos: Avisos,
    servicios: Servicios,
    activos: Mutex<Activos>,
    termino: Condvar,
    cerrado: AtomicBool,
    /// El mensaje de la cola que cada hilo ya le mandó a su IA y ella todavía no toma.
    ofrecidos: Mutex<HashMap<i64, i64>>,
    /// Una sola carpeta de hilo cambia de lugar a la vez.
    mudanza: Mutex<()>,
    /// El principal se despierta de uno en uno.
    retomas: Mutex<()>,
    lugares: Mutex<Lugares>,
    /// El proyecto de cada hilo ciego.
    ciegos: Mutex<HashMap<i64, i64>>,
    /// Lo que cada turno en marcha puede usar de los conectores.
    ventanillas: Mutex<HashMap<i64, Ventanilla>>,
    /// Lo que informó cada CLI la primera vez que contestó.
    /// Lo que contestó cada CLI y cuándo; vacío si no pudo.
    modelos: Mutex<HashMap<Ia, (Instant, Vec<Modelo>)>>,
}

impl ModuloHilos {
    pub fn abrir(base: Base, avisos: Avisos, servicios: Servicios) -> Result<Self, ErrorHilos> {
        let repo = Repositorio::nuevo(base)?;
        let interno = Arc::new(Interno {
            ciegos: Mutex::new(repo.ciegos()?),
            repo,
            avisos,
            servicios,
            activos: Mutex::default(),
            termino: Condvar::new(),
            cerrado: AtomicBool::new(false),
            mudanza: Mutex::default(),
            retomas: Mutex::default(),
            ofrecidos: Mutex::default(),
            lugares: Mutex::default(),
            ventanillas: Mutex::default(),
            modelos: Mutex::default(),
        });
        let a_medias = interno.repo.a_medias()?;
        for (hilo, estado) in &a_medias {
            // Lo que quedó a medias no se reenvía: podría repetir acciones.
            if !espera_sola(estado) {
                interno.interrumpir(*hilo, Motivo::AppCerrada)?;
                let _ = interno.servicios.permisos.vencer(Some(*hilo));
            }
        }
        interno.repo.recuperar_propuestas()?;
        interno.limpiar_imagenes();
        interno.medir_pendientes();
        let mut esperan = Vec::new();
        for (hilo, estado) in a_medias.into_iter().filter(|(_, e)| espera_sola(e)) {
            // Un ayudante no sigue solo si quien lo pidió se detuvo.
            if let Some(padre) = interno.repo.hilo(hilo)?.padre
                && matches!(interno.repo.hilo(padre)?.estado, Estado::Interrumpido(_))
            {
                interno.interrumpir(hilo, Motivo::AppCerrada)?;
                continue;
            }
            esperan.push((interno.repo.espera(hilo)?, hilo, estado));
        }
        // El número del mensaje dice quién llegó primero.
        esperan.sort_by_key(|(salida, ..)| salida.as_ref().map(|s| s.mensaje));
        interno.formar(esperan.iter().filter(|(_, _, e)| *e == Estado::EsperaLugar).map(|(_, hilo, _)| *hilo));
        for (salida, hilo, _) in esperan {
            interno.lanzar(&mut interno.activos(), hilo, salida);
        }
        let con_encadenados = interno.repo.recuperar_encadenados()?;
        if !con_encadenados.is_empty() {
            let suyo = interno.clone();
            std::thread::spawn(move || con_encadenados.into_iter().for_each(|p| suyo.soltar_encadenados(p)));
        }
        Ok(Self(interno))
    }
}

impl Interno {
    fn activos(&self) -> MutexGuard<'_, Activos> {
        self.activos.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ciegos(&self) -> MutexGuard<'_, HashMap<i64, i64>> {
        self.ciegos.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn es_ciego(&self, hilo: i64) -> bool {
        self.ciegos().contains_key(&hilo)
    }

    /// Todo lo de un hilo sale por aquí: lo de un ciego diría quién es.
    fn anunciar(&self, aviso: Aviso) {
        let (hilo, importa) = match &aviso {
            Aviso::Hilo(hilo) => (hilo.id, true),
            Aviso::HiloEstado { hilo, .. } => (*hilo, true),
            Aviso::HiloEvento { hilo, .. } | Aviso::HiloCola { hilo } => (*hilo, false),
            _ => return self.avisos.publicar(aviso),
        };
        let proyecto = self.ciegos().get(&hilo).copied();
        match proyecto {
            None => self.avisos.publicar(aviso),
            Some(proyecto) if importa => self.avisos.publicar(Aviso::Comparacion { proyecto }),
            Some(_) => {}
        }
    }

    fn publicar(&self, hilo: i64, eventos: Vec<Evento>, estado: Option<&Estado>) {
        let termino = eventos.iter().any(|e| e.contenido == Contenido::Fin);
        for evento in eventos {
            self.anunciar(Aviso::HiloEvento { hilo, evento });
        }
        if let Some(estado) = estado {
            self.anunciar(Aviso::HiloEstado { hilo, estado: estado_tapado(estado) });
        }
        // Quedó sin ver. Si no se puede leer, se sabrá al volver a abrir la app.
        if termino && let Ok(hilo) = self.repo.hilo(hilo) {
            self.anunciar(Aviso::Hilo(hilo));
        }
    }

    fn guardar(
        &self,
        hilo: i64,
        turno: i64,
        contenidos: &[Contenido],
        estado: Option<Estado>,
    ) -> Result<(), ErrorHilos> {
        let eventos = self.repo.guardar(hilo, turno, contenidos, estado.as_ref())?;
        self.publicar(hilo, eventos, estado.as_ref());
        Ok(())
    }

    /// Interrumpe fuera de un turno en marcha; el evento va en el último que hubo.
    fn interrumpir(&self, hilo: i64, motivo: Motivo) -> Result<(), ErrorHilos> {
        let estado = Some(Estado::Interrumpido(motivo.clone()));
        let sin_respuesta =
            self.servicios.permisos.pendientes().unwrap_or_default().into_iter().filter(|s| s.hilo == hilo);
        let mut contenidos: Vec<Contenido> = sin_respuesta
            .map(|s| Contenido::PermisoResuelto { solicitud: s.id, respuesta: Respuesta::Vencida })
            .collect();
        match self.repo.ultimo_turno(hilo)? {
            Some((turno, ..)) => {
                contenidos.extend(self.creados_sin_anotar(hilo, turno).map(Contenido::Creados));
                contenidos.push(Contenido::Interrumpido(motivo));
                self.guardar(hilo, turno, &contenidos, estado)
            }
            None => self.guardar(hilo, 0, &[], estado),
        }
    }

    /// Sin turno en marcha, «trabajando» significa que no se pudo guardar el cierre.
    fn reparar(&self, activos: &Activos, hilo: i64) -> Result<Estado, ErrorHilos> {
        let estado = self.repo.hilo(hilo)?.estado;
        if activos.contains_key(&hilo) || !en_marcha(&estado) {
            return Ok(estado);
        }
        let motivo = Motivo::Error("No se pudo guardar cómo terminó el turno".into());
        self.interrumpir(hilo, motivo.clone())?;
        Ok(Estado::Interrumpido(motivo))
    }

    fn proyecto(&self, id: i64) -> Result<Proyecto, ErrorHilos> {
        self.servicios.proyectos.obtener(id).map_err(|e| match e {
            ErrorProyectos::NoExiste => ErrorHilos::NoExiste,
            otro => ErrorHilos::Base(format!("{otro:?}")),
        })
    }

    /// Dónde trabaja el hilo. Se comprueba cada vez: cambiada por un enlace, la IA trabajaría donde nadie aprobó.
    fn carpeta(&self, hilo: &Hilo, proyecto: &Proyecto) -> Result<PathBuf, Motivo> {
        let real = |c: &Path| nucleo::ruta_real(c).is_ok_and(|r| r == c);
        if !real(&proyecto.carpeta) {
            let carpeta = proyecto.carpeta.display();
            return Err(Motivo::Error(format!("La carpeta {carpeta} ya no está ahí o ahora es un enlace a otra")));
        }
        let Some(copia) = &hilo.copia else { return Ok(proyecto.carpeta.clone()) };
        self.copia_valida(proyecto, copia).map_err(Motivo::Error)?;
        Ok(copia.clone())
    }

    fn copia_valida(&self, proyecto: &Proyecto, copia: &Path) -> Result<(), String> {
        // Trabajar ahí se saltaría la lista de IAs del otro proyecto.
        let otros = self.servicios.proyectos.listar().map_err(|e| format!("{e:?}"))?;
        if let Some(otro) = otros.iter().find(|p| p.id != proyecto.id && p.repositorios().any(|r| copia.starts_with(r)))
        {
            return Err(format!("Esa copia está dentro del proyecto «{}»", otro.nombre));
        }
        if self.repo_de(proyecto, copia).is_none() {
            return Err(format!("La carpeta {} ya no es una copia de este proyecto", copia.display()));
        }
        Ok(())
    }

    /// De cuál de los repositorios del proyecto es esa copia.
    fn repo_de<'a>(&self, proyecto: &'a Proyecto, copia: &Path) -> Option<&'a Path> {
        proyecto.repositorios().find(|r| self.servicios.git.reconoce(r, copia))
    }

    /// El mensaje del último turno, si ninguna IA llegó a recibirlo.
    fn no_recibido(&self, hilo: i64) -> Result<Option<Salida>, ErrorHilos> {
        let Some((_, mensaje, false)) = self.repo.ultimo_turno(hilo)? else { return Ok(None) };
        Ok((!self.repo.recibido(mensaje.id, None)?).then(|| Salida::nueva(mensaje.id)))
    }

    /// Las que ofrecen ese modo en ese proyecto.
    fn disponibles(&self, proyecto: i64, modo: Modo) -> Vec<Ia> {
        let sirve = |m: &&Arc<dyn Motor>| m.modos().contains(&modo) && m.puede_en(proyecto).is_ok();
        self.servicios.motores.iter().filter(sirve).map(|m| m.ia()).collect()
    }

    /// Antes de aceptar un mensaje: que alguna IA permitida lo pueda atender.
    /// Lo que no depende de qué IA lo haga.
    pub(crate) fn revisar(&self, proyecto: i64, envio: &Envio) -> Result<(), ErrorHilos> {
        if envio.texto.trim().is_empty() {
            return Err(ErrorHilos::TextoVacio);
        }
        if envio.texto.len() > MENSAJE_MAXIMO {
            return Err(ErrorHilos::MuyLargo);
        }
        // Van como argumento de una CLI: ninguno debe poder parecer otra opción.
        let raro = |n: &String| n.starts_with('-') || n.chars().any(char::is_control);
        if [&envio.modelo, &envio.esfuerzo].into_iter().flatten().any(raro) {
            return Err(ErrorHilos::ModeloInvalido);
        }
        if envio.imagenes.len() > imagenes::VARIAS {
            return Err(imagenes::no(format!("Caben {} imágenes por mensaje.", imagenes::VARIAS)));
        }
        if !self.repo.son_del_proyecto(proyecto, &envio.imagenes)? {
            return Err(imagenes::no("Esa imagen ya no está."));
        }
        Ok(())
    }

    fn comprobar(&self, proyecto: &Proyecto, modo: Modo, pedida: Option<Ia>) -> Result<(), ErrorHilos> {
        let permitidas = &proyecto.reglas.ias;
        if permitidas.is_empty() || pedida.is_some_and(|ia| !permitidas.contains(&ia)) {
            return Err(ErrorHilos::IaNoPermitida);
        }
        // Se enciende en Ajustes, con aviso: un mensaje no puede traerlo por su cuenta.
        if modo == Modo::SinFreno && proyecto.reglas.modo != Modo::SinFreno {
            return Err(ErrorHilos::ModoNoDisponible);
        }
        let disponibles = self.disponibles(proyecto.id, modo);
        let sirve = |ia: &Ia| disponibles.contains(ia) && pedida.is_none_or(|p| p == *ia);
        if permitidas.iter().any(sirve) { Ok(()) } else { Err(ErrorHilos::ModoNoDisponible) }
    }

    /// El mensaje, con las reglas de ahora. `None`: lo retiraron de la cola.
    fn cargar(&self, hilo: i64, salida: &Salida) -> Result<Option<(Hilo, Proyecto, Envio, Autor)>, ErrorHilos> {
        let hilo = self.repo.hilo(hilo)?;
        let proyecto = self.proyecto(hilo.proyecto)?;
        let Some(mut envio) = self.repo.envio(salida.mensaje, salida.en_cola)? else { return Ok(None) };
        let autor = self.repo.autor(salida.mensaje)?;
        // Lo apagaron con el mensaje en cola.
        if envio.modo == Modo::SinFreno && proyecto.reglas.modo != Modo::SinFreno {
            envio.modo = proyecto.reglas.modo;
        }
        // Nunca con más libertad que quien lo pidió, también si ese bajó de modo después.
        if let Some(padre) = hilo.padre {
            let del_padre = self.repo.ultimo_inicio(padre)?.map_or(Modo::Plan, |(.., modo)| modo);
            envio.modo = menor(menor(envio.modo, proyecto.reglas.modo), del_padre);
            // En la carpeta del padre solo se mira.
            if self.comparte_carpeta(&hilo)? {
                envio.modo = Modo::Plan;
            }
        }
        // Sale sin la persona delante: vale lo más estricto entre lo que pidió y lo que dice hoy el proyecto.
        if salida.sola || salida.tarde || espera_sola(&hilo.estado) || autor != Autor::Persona {
            envio.modo = menor(envio.modo, proyecto.reglas.modo);
        }
        if envio.tarea.is_none()
            && let Some((tarea, nivel)) = self.trabajo_del_hilo(&hilo)?
        {
            (envio.tarea, envio.nivel) = (Some(tarea), envio.nivel.or(nivel));
        }
        Ok(Some((hilo, proyecto, envio, autor)))
    }

    /// Las cuotas se leen aquí, cada vez.
    fn elegir(&self, hilo: i64, proyecto: &Proyecto, envio: &Envio, salida: &Salida) -> Result<Eleccion, ErrorHilos> {
        // Solo cuenta lo que la persona eligió de verdad: lo que pide quita el modelo de las reglas.
        let recibido = self.repo.recibido(salida.mensaje, None)?;
        let pedida = salida.forzada.or(envio.ia.filter(|_| !salida.sola && !recibido));
        let fallos = fallos::seguidos(&self.repo.acabados(hilo, fallos::TURNOS)?);
        let mut caso = self.caso(proyecto, envio.modo, envio.tarea, nivel_tras(envio, fallos));
        // A mitad de un mensaje que una IA ya tiene no se vuelve a la primera.
        caso.relevo.volver &= salida.sola || !recibido;
        caso.agotadas.retain(|(ia, _)| salida.forzada != Some(*ia));
        caso.intentadas.clone_from(&salida.intentadas);
        caso.actual = self.repo.ultima_ia(hilo)?;
        caso.fallos = fallos;
        caso.pedida = pedida;
        if envio.tarea == Some(Tarea::Revisar) {
            let inicio = match self.repo.hilo(hilo)?.padre {
                Some(padre) => self.repo.ultimo_inicio(padre)?,
                // En su propio hilo, quien pudo cambiar archivos por última vez.
                None => self.repo.ultimo_que_escribio(hilo)?,
            };
            caso.construyo = inicio.map(|(ia, modelo, _)| Empresa::de(ia, modelo.as_deref()));
        }
        Ok(self.servicios.reparto.elegir(&caso))
    }

    /// Lo que se sabe para una conversación que todavía no tiene historia.
    fn caso(&self, proyecto: &Proyecto, modo: Modo, tarea: Option<Tarea>, nivel: Option<Nivel>) -> Caso {
        let permitidas = proyecto.reglas.ias.clone();
        let agotadas =
            permitidas.iter().filter_map(|ia| Some((*ia, self.servicios.cuotas.agotada(*ia).ok()??))).collect();
        let gastado = self.gastado();
        let disponibles = self.disponibles(proyecto.id, modo);
        let reglas = proyecto.reglas.reparto.clone();
        let piden_modelo = reglas
            .iter()
            .filter(|r| r.encendida && tarea.is_some_and(|t| r.tareas.contains(&t)))
            .flat_map(|r| &r.usa)
            .filter(|p| p.modelo.is_some() && permitidas.contains(&p.ia));
        let modelos = self.modelos(piden_modelo.map(|p| p.ia).collect());
        let sugeridas = match tarea {
            Some(tarea) => self.sugeridas(proyecto, &disponibles, &gastado, tarea, nivel),
            None => Vec::new(),
        };
        Caso {
            disponibles,
            agotadas,
            intentadas: Vec::new(),
            actual: None,
            fallos: 0,
            pedida: None,
            relevo: proyecto.reglas.relevo,
            tarea,
            construyo: None,
            reglas,
            modelos,
            gastado,
            sugeridas,
            permitidas,
        }
    }

    /// Lo gastado de la ventana más llena de cada una. Sin cuotas que leer, reparto sigue el orden del proyecto.
    fn gastado(&self) -> Vec<(Ia, u8)> {
        let todas = self.servicios.cuotas.todas().unwrap_or_default().into_iter();
        let gastado = todas.filter_map(|c| {
            let lleno = c.ventanas.iter().map(|v| v.usado).reduce(f64::max)?;
            Some((c.ia, lleno.round().clamp(0.0, 100.0) as u8))
        });
        gastado.collect()
    }

    fn balance(&self, id: i64, tarea: Tarea) -> Result<Vec<PorNivel>, ErrorHilos> {
        let proyecto = self.proyecto(id)?;
        let disponibles = self.disponibles(id, proyecto.reglas.modo);
        let gastado = self.gastado();
        let por_nivel = |nivel| {
            let mut opciones = self.opciones(&proyecto, &disponibles, &gastado, tarea, nivel);
            opciones.truncate(OPCIONES);
            PorNivel { nivel, opciones }
        };
        Ok(Nivel::TODOS.map(por_nivel).into())
    }

    /// Todas las combinaciones de las IAs del proyecto que se pueden usar, en orden.
    fn opciones(
        &self,
        proyecto: &Proyecto,
        disponibles: &[Ia],
        gastado: &[(Ia, u8)],
        tarea: Tarea,
        nivel: Nivel,
    ) -> Vec<Opcion> {
        let ias = proyecto.reglas.ias.iter().copied().filter(|ia| disponibles.contains(ia)).collect();
        self.servicios.balanceador.ordenar(&Peticion {
            tarea,
            nivel,
            modelos: self.modelos(ias),
            gastado: gastado.to_vec(),
            aparte: proyecto.reglas.balance.aparte.clone(),
        })
    }

    /// Lo que propone el balanceador: lo mejor de cada IA y, dentro de ella, de cada empresa.
    fn sugeridas(
        &self,
        proyecto: &Proyecto,
        disponibles: &[Ia],
        gastado: &[(Ia, u8)],
        tarea: Tarea,
        nivel: Option<Nivel>,
    ) -> Vec<Sugerida> {
        // Si decide una regla de la persona o una aprendida, no hace falta preguntarle a cada CLI.
        let suya = |r: &Regla| r.encendida && r.origen != Origen::Fabrica && r.tareas.contains(&tarea);
        if !proyecto.reglas.balance.encendido || proyecto.reglas.reparto.iter().any(suya) {
            return Vec::new();
        }
        let opciones = self.opciones(proyecto, disponibles, gastado, tarea, nivel.unwrap_or(Nivel::de(tarea)));
        let mut vistas: Vec<(Ia, Empresa)> = Vec::new();
        let nueva = |o: &Opcion| {
            let ya = vistas.contains(&(o.ia, o.empresa));
            vistas.push((o.ia, o.empresa));
            !ya
        };
        let sugerida = |o: Opcion| Sugerida { ia: o.ia, modelo: o.modelo, esfuerzo: o.esfuerzo, por_que: o.por_que };
        opciones.into_iter().filter(nueva).map(sugerida).collect()
    }

    /// Guarda el mensaje antes de volver; el turno corre aparte.
    pub(crate) fn enviar(self: &Arc<Self>, hilo: i64, envio: Envio, autor: Autor) -> Result<EnCola, ErrorHilos> {
        let interno = self;
        let proyecto = interno.repo.hilo(hilo)?.proyecto;
        interno.revisar(proyecto, &envio)?;
        let proyecto = interno.proyecto(proyecto)?;
        interno.comprobar(&proyecto, envio.modo, envio.ia)?;
        interno.darle_carpeta(hilo)?;
        // La eligió viéndola agotada: se intenta de todos modos.
        let insiste = envio.ia.is_some_and(|ia| matches!(interno.servicios.cuotas.agotada(ia), Ok(Some(_))));
        let (id, al_guardar) = interno.repo.encolar(hilo, &envio, insiste, autor)?;
        if al_guardar.situacion != Situacion::Abierto {
            interno.anunciar(Aviso::Hilo(interno.repo.hilo(hilo)?));
        }
        interno.anunciar(Aviso::HiloCola { hilo });

        let mut activos = interno.activos();
        if !activos.contains_key(&hilo) && !interno.cerrado.load(Ordering::SeqCst) {
            // El mensaje ya está guardado: un fallo de aquí en adelante no se le devuelve a quien envió.
            let ahora = interno.repo.hilo(hilo);
            let huerfano = ahora.as_ref().is_ok_and(|h| en_marcha(&h.estado));
            // Lo borraron entretanto: el mensaje espera en la cola.
            let se_fue = ahora.is_ok_and(|h| sin_carpeta(h.situacion));
            // Enviado mientras trabajaba y ese turno se interrumpió: la cola no avanza sola.
            if let Ok(estado) = interno.reparar(&activos, hilo)
                && !se_fue
                && (huerfano || !en_marcha(&al_guardar.estado))
            {
                // El que ninguna IA recibió sale antes, salvo que la persona lo haya detenido.
                let detenido = estado == Estado::Interrumpido(Motivo::Detenido);
                let anterior = if detenido { None } else { interno.no_recibido(hilo).ok().flatten() };
                interno.lanzar(&mut activos, hilo, anterior);
            }
        }
        Ok(EnCola { id, envio, autor })
    }

    /// Preguntar a una CLI tarda: se guarda lo que contesta. Si falla, el turno sigue con su modelo de fábrica.
    fn modelos(&self, ias: Vec<Ia>) -> Vec<(Ia, Vec<Modelo>)> {
        let guardados = || self.modelos.lock().unwrap_or_else(PoisonError::into_inner);
        let de = |ia: Ia| {
            let sirve =
                |(cuando, lista): &&(Instant, Vec<Modelo>)| !lista.is_empty() || cuando.elapsed() < OTRO_INTENTO;
            let guardada = guardados().get(&ia).filter(sirve).map(|(_, lista)| lista.clone());
            guardada.unwrap_or_else(|| {
                let motor = self.servicios.motores.iter().find(|m| m.ia() == ia);
                let lista = motor.and_then(|m| m.modelos().ok()).unwrap_or_default();
                guardados().insert(ia, (Instant::now(), lista.clone()));
                lista
            })
        };
        let mut distintas: Vec<Ia> = Vec::new();
        for ia in ias {
            if !distintas.contains(&ia) {
                distintas.push(ia);
            }
        }
        // A la vez: la primera vez se le pregunta a todas las del proyecto.
        std::thread::scope(|s| {
            let preguntas: Vec<_> = distintas.iter().map(|ia| (*ia, s.spawn(move || de(*ia)))).collect();
            preguntas.into_iter().map(|(ia, p)| (ia, p.join().unwrap_or_default())).collect()
        })
    }
}

/// Tras dos fallos el trabajo pedía más de lo que se creía.
fn nivel_tras(envio: &Envio, fallos: u8) -> Option<Nivel> {
    let nivel = envio.nivel.or(envio.tarea.map(Nivel::de));
    if fallos >= FALLOS { nivel.map(Nivel::sube) } else { nivel }
}

impl Interno {
    /// Con lo que diga la ficha de su agente, si lleva uno.
    fn con_agente(&self, proyecto: i64, mut nuevo: Nuevo) -> Result<Nuevo, ErrorHilos> {
        if let Some(agente) = nuevo.agente {
            let ficha = self.agente(proyecto, |a| a.id == agente)?.ficha;
            let envio = &mut nuevo.envio;
            envio.modo = menor(envio.modo, ficha.modo);
            envio.tarea = envio.tarea.or(Some(ficha.tarea));
            envio.ia = envio.ia.or(ficha.ia);
        }
        Ok(nuevo)
    }
}

/// El que deja menos libertad.
fn menor(a: Modo, b: Modo) -> Modo {
    let orden = [Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno];
    orden.into_iter().find(|m| *m == a || *m == b).unwrap_or(Modo::Plan)
}

impl ModuloHilos {
    /// `propuesta`: el evento del que salió.
    fn abrir_parte(
        &self,
        proyecto: i64,
        nuevo: Nuevo,
        propuesta: Option<i64>,
        autor: Autor,
    ) -> Result<Abierto, ErrorHilos> {
        let nuevo = self.0.con_agente(proyecto, nuevo)?;
        let (hilo, creada) = self.0.crear(proyecto, &nuevo, None).map_err(|e| match e {
            NoCrea::Error(error) => error,
            NoCrea::Choca(archivos) => ErrorHilos::Git(archivos.join(", ")),
        })?;
        if let Some(propuesta) = propuesta {
            let dirigido = self.0.proyecto(proyecto)?.reglas.hilos == AbrirHilos::Solo;
            self.0.repo.salio_de(hilo, propuesta, dirigido)?;
        }
        self.0.enviar(hilo, nuevo.envio, autor)?;
        let hilo = self.0.repo.hilo(hilo)?;
        // De qué plan salió: sin esto, la pantalla no lo pone en él hasta que cambie otra cosa.
        self.0.anunciar(Aviso::Hilo(hilo.clone()));
        Ok(Abierto { hilo, sin_guardar: creada.sin_guardar, con_lfs: creada.con_lfs })
    }

    pub(crate) fn abrir_partes(
        &self,
        hilo: i64,
        propuesta: i64,
        partes: Vec<Nuevo>,
        autor: Autor,
    ) -> Result<Apertura, ErrorHilos> {
        let interno = &self.0;
        let proyecto = interno.repo.hilo(hilo)?.proyecto;
        if !interno.repo.es_propuesta(hilo, propuesta)? {
            return Err(ErrorHilos::NoExiste);
        }
        if partes.is_empty() {
            return Err(ErrorHilos::TextoVacio);
        }
        if !interno.repo.reclamar(propuesta)? {
            return Err(ErrorHilos::YaAbierta);
        }
        let (mut abiertos, mut fallas) = (Vec::new(), Vec::new());
        // En qué quedó cada parte, por su título: de eso dependen las que siguen.
        let mut puestas: HashMap<String, Tras> = HashMap::new();
        let (mut siguen, solas): (Vec<Nuevo>, Vec<Nuevo>) = partes.into_iter().partition(|p| !p.despues_de.is_empty());
        for parte in solas {
            let titulo = parte.titulo.clone();
            match self.abrir_parte(proyecto, parte, Some(propuesta), autor) {
                Ok(abierto) => {
                    puestas.insert(llano(&titulo), Tras::Hilo(abierto.hilo.id));
                    abiertos.push(abierto);
                }
                Err(error) => fallas.push((titulo, error)),
            }
        }
        let mut ids = Vec::new();
        // Cada vuelta guarda una que ya tenga puestas a todas las que espera.
        while let Some(n) = siguen.iter().position(|p| resuelta(p, &puestas).is_some()) {
            let parte = siguen.remove(n);
            let titulo = parte.titulo.clone();
            let despues_de = resuelta(&parte, &puestas).unwrap_or_default();
            let parte = Nuevo { despues_de, ..parte };
            match interno.guardar_encadenado(proyecto, parte, Some(propuesta), autor) {
                Ok(id) => {
                    puestas.insert(llano(&titulo), Tras::Encadenado(id));
                    ids.push(id);
                }
                Err(error) => fallas.push((titulo, error)),
            }
        }
        fallas.extend(siguen.into_iter().map(|p| (p.titulo, ErrorHilos::SinAnterior)));
        if abiertos.is_empty() && ids.is_empty() {
            interno.repo.soltar_propuesta(propuesta)?;
        } else {
            let turno = interno.repo.ultimo_turno(hilo)?.map_or(0, |(turno, ..)| turno);
            interno.guardar(hilo, turno, &[Contenido::PropuestaAbierta { propuesta }], None)?;
        }
        // Puede que ya hubieran acabado los que esperaba.
        interno.soltar_encadenados(proyecto);
        let esperan = interno.encadenados(proyecto)?.into_iter().filter(|e| ids.contains(&e.id)).collect();
        Ok(Apertura { abiertos, esperan, fallas })
    }
}

/// Para reconocer un título aunque cambien las mayúsculas o los espacios.
pub(crate) fn llano(titulo: &str) -> String {
    titulo.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// A quién espera, ya con sus números. `None`: falta alguno.
fn resuelta(parte: &Nuevo, puestas: &HashMap<String, Tras>) -> Option<Vec<Tras>> {
    let cual = |t: &Tras| match t {
        Tras::Parte(titulo) => puestas.get(&llano(titulo)).cloned(),
        otro => Some(otro.clone()),
    };
    parte.despues_de.iter().map(cual).collect()
}

impl Hilos for ModuloHilos {
    fn principal(&self, proyecto: i64) -> Result<Hilo, ErrorHilos> {
        self.0.proyecto(proyecto)?;
        self.0.repo.abrir_hilo(proyecto, "")
    }

    fn de_copia(&self, proyecto: i64, copia: &Path) -> Result<Hilo, ErrorHilos> {
        let proyecto = self.0.proyecto(proyecto)?;
        if copia.starts_with(papelera(&self.0.servicios.copias)) {
            return Err(ErrorHilos::EnPapelera);
        }
        self.0.copia_valida(&proyecto, copia).map_err(ErrorHilos::CopiaInvalida)?;
        let ilegible = || ErrorHilos::CopiaInvalida("El nombre de esa carpeta no se puede guardar".into());
        let ruta = copia.to_str().ok_or_else(ilegible)?;
        // Un segundo hilo ahí escribiría donde ya escribe el ayudante.
        if self.0.repo.de_ayudante(proyecto.id, ruta)? {
            return Err(ErrorHilos::EsAyudante);
        }
        let hilo = self.0.repo.abrir_hilo(proyecto.id, ruta)?;
        match hilo.situacion {
            // Hay otra carpeta donde estaba la suya.
            Situacion::EnPapelera => Err(ErrorHilos::EnPapelera),
            Situacion::Vaciado => self.0.situar(hilo.id, Situacion::Abierto),
            _ => Ok(hilo),
        }
    }

    fn abrir(&self, proyecto: i64, nuevo: Nuevo) -> Result<Abierto, ErrorHilos> {
        self.abrir_parte(proyecto, nuevo, None, Autor::Persona)
    }

    fn abrir_propuesta(&self, hilo: i64, propuesta: i64, partes: Vec<Nuevo>) -> Result<Apertura, ErrorHilos> {
        self.abrir_partes(hilo, propuesta, partes, Autor::Persona)
    }

    fn encadenar(&self, proyecto: i64, nuevo: Nuevo) -> Result<Encadenado, ErrorHilos> {
        let id = self.0.guardar_encadenado(proyecto, nuevo, None, Autor::Persona)?;
        let suyo = self.0.encadenados(proyecto)?.into_iter().find(|e| e.id == id).ok_or(ErrorHilos::NoExiste)?;
        // Aparte: crear su copia puede tardar.
        let interno = self.0.clone();
        std::thread::spawn(move || interno.soltar_encadenados(proyecto));
        Ok(suyo)
    }

    fn encadenados(&self, proyecto: i64) -> Result<Vec<Encadenado>, ErrorHilos> {
        self.0.encadenados(proyecto)
    }

    fn abrir_encadenado(&self, id: i64) -> Result<Abierto, ErrorHilos> {
        let pendiente = self.0.repo.encadenado(id)?.ok_or(ErrorHilos::NoExiste)?;
        self.0.abrir_encadenado(pendiente)
    }

    fn quitar_encadenado(&self, id: i64) -> Result<(), ErrorHilos> {
        let proyecto = self.0.repo.quitar_encadenado(id)?.ok_or(ErrorHilos::NoExiste)?;
        self.0.anunciar(Aviso::Encadenados { proyecto });
        // El principal ya no lo espera.
        let _ = self.0.retomar(proyecto);
        Ok(())
    }

    fn ensayar(&self, proyecto: i64, tarea: Tarea, nivel: Option<Nivel>) -> Result<Eleccion, ErrorHilos> {
        let proyecto = self.0.proyecto(proyecto)?;
        let caso = self.0.caso(&proyecto, proyecto.reglas.modo, Some(tarea), nivel);
        Ok(self.0.servicios.reparto.elegir(&caso))
    }

    fn balance(&self, proyecto: i64, tarea: Tarea) -> Result<Vec<PorNivel>, ErrorHilos> {
        self.0.balance(proyecto, tarea)
    }

    fn avisar_de_github(&self, hilo: i64, texto: &str) -> Result<(), ErrorHilos> {
        self.0.avisar_de_github(hilo, texto)
    }

    fn buscar(&self, que: &str) -> Result<Vec<Encontrado>, ErrorHilos> {
        self.0.buscar(que)
    }

    fn deshacible(&self, hilo: i64) -> Result<Deshacible, ErrorHilos> {
        self.0.deshacible(hilo)
    }

    fn deshacer(&self, hilo: i64, turno: i64) -> Result<Vec<String>, ErrorHilos> {
        self.0.deshacer(hilo, turno)
    }

    fn rehacer(&self, hilo: i64, turno: i64) -> Result<Vec<String>, ErrorHilos> {
        self.0.rehacer(hilo, turno)
    }

    fn bifurcar(&self, hilo: i64, turno: i64, titulo: &str) -> Result<Abierto, ErrorHilos> {
        self.0.bifurcar(hilo, turno, titulo)
    }

    fn terminar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.terminar(hilo)
    }

    fn juntar(&self, hilo: i64) -> Result<Juntada, ErrorHilos> {
        self.0.juntar(hilo)
    }

    fn de_fuera(&self, proyecto: i64) -> Result<Fuera, ErrorHilos> {
        self.0.de_fuera(proyecto)
    }

    fn asomarse(&self, proyecto: i64, cual: &Cual) -> Result<Asomo, ErrorHilos> {
        self.0.asomarse(proyecto, cual)
    }

    fn traer(&self, proyecto: i64, cuales: &[Cual]) -> Result<Traidas, ErrorHilos> {
        self.0.traer(proyecto, cuales)
    }

    fn nombrar(&self, hilo: i64, nombre: &str) -> Result<(), ErrorHilos> {
        self.0.renombrar(hilo, nombre)
    }

    fn archivar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.archivar(hilo)
    }

    fn borrar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.borrar(hilo)
    }

    fn restaurar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.restaurar(hilo)
    }

    fn vaciar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.vaciar(hilo)
    }

    fn estreno(&self, proyecto: i64) -> Result<Option<i64>, ErrorHilos> {
        self.0.repo.estreno(proyecto)
    }

    fn todos(&self, proyecto: i64) -> Result<Vec<Hilo>, ErrorHilos> {
        let ciegos = self.0.ciegos();
        Ok(self.0.repo.todos(proyecto)?.into_iter().filter(|h| !ciegos.contains_key(&h.id)).collect())
    }

    fn ciegos(&self, proyecto: i64) -> Result<Vec<Hilo>, ErrorHilos> {
        let ciegos = self.0.ciegos();
        Ok(self.0.repo.todos(proyecto)?.into_iter().filter(|h| ciegos.contains_key(&h.id)).collect())
    }

    fn descubrir(&self, hilo: i64, titulo: &str) -> Result<Hilo, ErrorHilos> {
        let hilo = self.0.repo.descubrir(hilo, &vida::titulo(titulo))?;
        self.0.ciegos().remove(&hilo.id);
        self.0.anunciar(Aviso::Hilo(hilo.clone()));
        Ok(hilo)
    }

    fn resumen(&self, hilo: i64) -> Result<String, ErrorHilos> {
        Ok(vida::resumen(&self.0.repo.historia(hilo, None, 500)?))
    }

    fn guardar_imagen(&self, proyecto: i64, datos: &[u8]) -> Result<i64, ErrorHilos> {
        self.0.guardar_imagen(proyecto, datos)
    }

    fn imagen(&self, id: i64) -> Result<Vec<u8>, ErrorHilos> {
        let ruta = self.0.ruta_de_imagen(id)?;
        std::fs::read(ruta).map_err(|e| imagenes::no(format!("No pude leerla: {e}.")))
    }

    fn enviar(&self, hilo: i64, envio: Envio) -> Result<EnCola, ErrorHilos> {
        self.0.enviar(hilo, envio, Autor::Persona)
    }

    fn cola(&self, hilo: i64) -> Result<Vec<EnCola>, ErrorHilos> {
        self.0.repo.hilo(hilo)?;
        self.0.repo.cola(hilo)
    }

    fn retirar(&self, mensaje: i64) -> Result<(), ErrorHilos> {
        // La IA ya lo tiene: quitarlo aquí no se lo quita a ella.
        let ofrecidos = self.0.ofrecidos();
        if ofrecidos.values().any(|m| *m == mensaje) {
            return Err(ErrorHilos::YaEnviado);
        }
        let hilo = self.0.repo.retirar(mensaje)?;
        drop(ofrecidos);
        self.0.anunciar(Aviso::HiloCola { hilo });
        Ok(())
    }

    fn detener(&self, hilo: i64) -> Result<(), ErrorHilos> {
        let interno = &self.0;
        let datos = interno.repo.hilo(hilo)?;
        let activos = interno.activos();
        let mut paran = interno.parar_ayudantes(&activos, hilo);
        paran.extend(interno.parar_dirigidos(&activos, &datos));
        if let Some(parar) = activos.get(&hilo) {
            parar.store(true, Ordering::SeqCst);
            paran.push((hilo, parar.clone()));
        } else {
            interno.reparar(&activos, hilo)?;
            if paran.is_empty() {
                return Err(ErrorHilos::SinTurno);
            }
        }
        let sigue =
            |a: &mut Activos| paran.iter().any(|(id, parar)| a.get(id).is_some_and(|otro| Arc::ptr_eq(otro, parar)));
        let _libre = interno.termino.wait_while(activos, sigue).unwrap_or_else(PoisonError::into_inner);
        Ok(())
    }

    fn continuar(&self, hilo: i64, ia: Option<Ia>) -> Result<(), ErrorHilos> {
        let interno = &self.0;
        let proyecto = interno.repo.hilo(hilo)?.proyecto;
        // Un turno que la IA acabó no se repite: solo queda sacar la cola.
        let pendiente = match interno.repo.espera(hilo)? {
            Some(salida) if interno.repo.envio(salida.mensaje, salida.en_cola)?.is_some() => Some(salida),
            _ => match interno.repo.ultimo_turno(hilo)? {
                Some((_, mensaje, false)) => Some(Salida::nueva(mensaje.id)),
                _ => interno.repo.siguiente(hilo)?,
            },
        };
        let pendiente =
            pendiente.map(|s| Salida { forzada: ia.or(s.forzada), en_cola: s.en_cola, ..Salida::nueva(s.mensaje) });
        if let Some(salida) = &pendiente
            && let Some(envio) = interno.repo.envio(salida.mensaje, salida.en_cola)?
        {
            interno.comprobar(&interno.proyecto(proyecto)?, envio.modo, ia)?;
        }

        let mut activos = interno.activos();
        let situacion = interno.repo.hilo(hilo)?.situacion;
        if sin_carpeta(situacion) {
            return Err(ErrorHilos::EnPapelera);
        }
        let estado = interno.reparar(&activos, hilo)?;
        if activos.contains_key(&hilo)
            || interno.cerrado.load(Ordering::SeqCst)
            || !matches!(estado, Estado::Interrumpido(_))
            || pendiente.is_none()
        {
            return Err(ErrorHilos::NadaQueContinuar);
        }
        if situacion != Situacion::Abierto {
            interno.situar(hilo, Situacion::Abierto)?;
        }
        interno.lanzar(&mut activos, hilo, pendiente);
        Ok(())
    }

    fn historia(&self, hilo: i64, antes_de: Option<i64>, cuantos: u32) -> Result<Vec<Evento>, ErrorHilos> {
        self.0.repo.hilo(hilo)?;
        self.0.repo.historia(hilo, antes_de, cuantos)
    }

    fn entorno(&self, hilo: i64) -> Result<Entorno, ErrorHilos> {
        self.0.entorno(hilo)
    }

    fn resultados(&self, proyecto: i64) -> Result<Vec<Resultado>, ErrorHilos> {
        self.0.resultados(proyecto)
    }

    fn visto(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.0.repo.hilo(hilo)?;
        if self.0.repo.visto(hilo)? {
            self.0.anunciar(Aviso::Hilo(self.0.repo.hilo(hilo)?));
        }
        Ok(())
    }

    fn pedir_recorrido(&self, hilo: i64) -> Result<EnCola, ErrorHilos> {
        self.0.pedir_recorrido(hilo)
    }

    fn recorrido(&self, hilo: i64) -> Result<Option<Recorrida>, ErrorHilos> {
        self.0.recorrido(hilo)
    }

    fn capturas(&self, hilo: i64) -> Result<Vec<Captura>, ErrorHilos> {
        self.0.capturas(hilo)
    }

    fn cambios(&self, hilo: i64, periodo: Periodo) -> Result<Cambios, ErrorHilos> {
        self.0.cambios(hilo, periodo)
    }

    fn detalle(&self, hilo: i64, periodo: Periodo, ruta: &str, antes: Option<&str>) -> Result<Detalle, ErrorHilos> {
        self.0.detalle(hilo, periodo, ruta, antes)
    }

    fn archivos(&self, hilo: i64) -> Result<Option<Vec<String>>, ErrorHilos> {
        self.0.archivos(hilo)
    }

    fn archivo(&self, hilo: i64, ruta: &str) -> Result<Detalle, ErrorHilos> {
        self.0.archivo(hilo, ruta)
    }

    fn mapa(&self, proyecto: i64) -> Result<Vec<Mapa>, ErrorHilos> {
        self.0.mapa(proyecto)
    }

    fn notas(&self, hilo: i64) -> Result<Vec<Nota>, ErrorHilos> {
        self.0.repo.hilo(hilo)?;
        self.0.repo.notas(hilo)
    }

    fn anotar(&self, hilo: i64, sobre: Sobre, texto: &str) -> Result<Nota, ErrorHilos> {
        self.0.poner_nota(hilo, sobre, texto)
    }

    fn cambiar_nota(&self, nota: i64, texto: &str) -> Result<Nota, ErrorHilos> {
        self.0.cambiar_nota(nota, texto)
    }

    fn quitar_nota(&self, nota: i64) -> Result<(), ErrorHilos> {
        let quitadas = self.0.repo.quitar_notas(&[nota])?;
        if quitadas == 0 { Err(ErrorHilos::NoExiste) } else { Ok(()) }
    }

    fn enviar_notas(&self, hilo: i64, envio: Envio) -> Result<EnCola, ErrorHilos> {
        let notas = self.notas(hilo)?;
        if notas.is_empty() {
            return Err(ErrorHilos::TextoVacio);
        }
        // Las que puso la persona van primero. Las que no caben se quedan sin imagen, no sin nota.
        let mut imagenes = envio.imagenes.clone();
        for nota in &notas {
            if let Sobre::Elemento { imagen: Some(i), .. } = &nota.sobre
                && !imagenes.contains(i)
                && imagenes.len() < imagenes::VARIAS
                && self.0.ruta_de_imagen(*i).is_ok()
            {
                imagenes.push(*i);
            }
        }
        let texto = cambios::redactar(&envio.texto, &notas, &imagenes);
        let en_cola = self.enviar(hilo, Envio { texto, imagenes, ..envio })?;
        // Ya está en la cola: si esto falla, se ven otra vez, pero no se pierden.
        let _ = self.0.repo.quitar_notas(&notas.iter().map(|n| n.id).collect::<Vec<_>>());
        Ok(en_cola)
    }

    fn desglose(&self, hilo: i64, ia: Ia) -> Result<Option<Desglose>, ErrorHilos> {
        self.0.repo.hilo(hilo)?;
        self.0.desglose(hilo, ia)
    }

    fn liberar(&self, hilo: i64, ia: Ia) -> Result<(), ErrorHilos> {
        let interno = &self.0;
        interno.repo.hilo(hilo)?;
        // Con el candado puesto ningún turno empieza mientras se suelta su sesión.
        let activos = interno.activos();
        if activos.contains_key(&hilo) {
            return Err(ErrorHilos::Ocupado);
        }
        let evento = interno.repo.soltar_sesion(hilo, ia)?.ok_or(ErrorHilos::NadaQueLiberar)?;
        interno.publicar(hilo, vec![evento], None);
        Ok(())
    }

    fn manual(&self, proyecto: i64) -> Result<String, ErrorHilos> {
        self.0.manual_de(proyecto)
    }

    fn cerrar(&self) {
        let interno = &self.0;
        let activos = interno.activos();
        interno.cerrado.store(true, Ordering::SeqCst);
        activos.values().for_each(|parar| parar.store(true, Ordering::SeqCst));
        let _vacio = interno.termino.wait_while(activos, |a| !a.is_empty()).unwrap_or_else(PoisonError::into_inner);
    }
}
