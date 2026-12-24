//! Dobles de Motor, Proyectos y Permisos: un módulo no depende de otro ni en pruebas.

use contratos::hilos::*;
use contratos::motores::*;
use contratos::permisos::*;
use contratos::proyectos::*;
use hilos::ModuloHilos;
use nucleo::{Avisos, Base};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Default)]
pub struct Llave(Arc<AtomicBool>);

impl Llave {
    pub fn abrir(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

#[derive(Clone)]
pub enum Paso {
    Emite(EventoMotor),
    /// Pide escribir ese archivo; solo lo escribe si le contestan que sí.
    Pide(&'static str),
    /// Se detiene hasta que se contesten todas las peticiones.
    Respuestas,
    Espera(Llave),
    Panico,
}

pub fn texto(t: &str) -> Paso {
    Paso::Emite(EventoMotor::Texto(t.into()))
}

pub fn fin() -> Paso {
    Paso::Emite(EventoMotor::Fin)
}

#[derive(Default)]
pub struct Registro {
    pub recibidos: Mutex<Vec<Pedido>>,
    /// Lo que ya estaba en disco cada vez que se inició un turno.
    pub en_disco: Mutex<Vec<Vec<String>>>,
    pub respuestas: Mutex<Vec<(String, Decision)>>,
    pub abiertas: AtomicUsize,
    pub lecturas: AtomicUsize,
}

impl Registro {
    pub fn mensajes(&self) -> Vec<String> {
        self.recibidos.lock().unwrap().iter().map(|p| p.mensaje.clone()).collect()
    }
}

pub struct MotorDoble {
    ia: Ia,
    guiones: Mutex<VecDeque<Result<Vec<Paso>, ErrorMotor>>>,
    pub registro: Arc<Registro>,
    base: Base,
    /// La IA retira toda petición antes de recibir la respuesta.
    pub retira: AtomicBool,
}

impl MotorDoble {
    pub fn guion(&self, pasos: Vec<Paso>) {
        self.guiones.lock().unwrap().push_back(Ok(pasos));
    }
    pub fn falla_al_iniciar(&self, error: ErrorMotor) {
        self.guiones.lock().unwrap().push_back(Err(error));
    }
}

impl Motor for MotorDoble {
    fn ia(&self) -> Ia {
        self.ia
    }
    fn modos(&self) -> Vec<Modo> {
        vec![Modo::Plan, Modo::Preguntar, Modo::Auto]
    }
    fn version(&self) -> Result<String, ErrorMotor> {
        Ok("doble".into())
    }
    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        Ok(Vec::new())
    }
    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        Ok(Vec::new())
    }
    fn iniciar(&self, pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        let disco = self
            .base
            .con(|c| c.prepare("SELECT contenido FROM eventos ORDER BY numero")?.query_map([], |f| f.get(0))?.collect())
            .unwrap();
        self.registro.en_disco.lock().unwrap().push(disco);
        let carpeta = pedido.carpeta.clone();
        self.registro.recibidos.lock().unwrap().push(pedido);
        // Sin guion: responde y termina.
        let pasos = self.guiones.lock().unwrap().pop_front().unwrap_or_else(|| Ok(vec![fin()]))?;
        self.registro.abiertas.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(SesionDoble {
            carpeta,
            pasos: pasos.into(),
            pendientes: HashMap::new(),
            pedidas: 0,
            retira: self.retira.load(Ordering::SeqCst),
            registro: self.registro.clone(),
        }))
    }
}

struct SesionDoble {
    carpeta: PathBuf,
    pasos: VecDeque<Paso>,
    pendientes: HashMap<String, &'static str>,
    pedidas: usize,
    retira: bool,
    registro: Arc<Registro>,
}

impl Drop for SesionDoble {
    fn drop(&mut self) {
        self.registro.abiertas.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Sesion for SesionDoble {
    fn siguiente(&mut self, espera: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
        self.registro.lecturas.fetch_add(1, Ordering::SeqCst);
        let detenida = match self.pasos.front() {
            Some(Paso::Espera(llave)) => !llave.0.load(Ordering::SeqCst),
            Some(Paso::Respuestas) => !self.pendientes.is_empty(),
            None => true,
            _ => false,
        };
        if detenida {
            thread::sleep(espera.min(Duration::from_millis(2)));
            return Ok(None);
        }
        Ok(match self.pasos.pop_front() {
            Some(Paso::Emite(evento)) => Some(evento),
            Some(Paso::Pide(archivo)) => {
                self.pedidas += 1;
                let id = format!("p{}", self.pedidas);
                self.pendientes.insert(id.clone(), archivo);
                Some(EventoMotor::Permiso(SolicitudPermiso {
                    id,
                    accion: Accion::Escribir { rutas: vec![archivo.into()] },
                }))
            }
            Some(Paso::Panico) => panic!("pánico de prueba"),
            _ => None,
        })
    }

    fn responder(&mut self, permiso: &str, decision: Decision) -> Result<(), ErrorMotor> {
        self.registro.respuestas.lock().unwrap().push((permiso.into(), decision.clone()));
        let archivo = self.pendientes.remove(permiso).ok_or(ErrorMotor::PermisoVencido)?;
        if self.retira {
            return Err(ErrorMotor::PermisoVencido);
        }
        if decision == Decision::Permitir {
            std::fs::write(self.carpeta.join(archivo), "hecho").unwrap();
        }
        Ok(())
    }

    fn interrumpir(&mut self) -> Result<(), ErrorMotor> {
        self.pendientes.clear();
        let consumo = Consumo { salida: Some(7), ..Consumo::default() };
        self.pasos =
            [Paso::Emite(EventoMotor::Consumo(consumo)), Paso::Emite(EventoMotor::Error("Interrumpido".into()))].into();
        Ok(())
    }
}

pub struct ProyectosDoble(pub Mutex<Proyecto>);

impl ProyectosDoble {
    pub fn ias(&self, ias: Vec<Ia>) {
        self.0.lock().unwrap().reglas.ias = ias;
    }
}

impl Proyectos for ProyectosDoble {
    fn registrar(&self, _: &Path, _: &str, _: Ia) -> Result<Proyecto, ErrorProyectos> {
        Err(ErrorProyectos::NombreVacio)
    }
    fn listar(&self) -> Result<Vec<Proyecto>, ErrorProyectos> {
        Ok(vec![self.0.lock().unwrap().clone()])
    }
    fn obtener(&self, id: i64) -> Result<Proyecto, ErrorProyectos> {
        let proyecto = self.0.lock().unwrap().clone();
        if proyecto.id == id { Ok(proyecto) } else { Err(ErrorProyectos::NoExiste) }
    }
    fn cambiar_reglas(&self, _: i64, _: Reglas) -> Result<Proyecto, ErrorProyectos> {
        Err(ErrorProyectos::NoExiste)
    }
}

pub struct PermisosDoble {
    pub veredicto: Mutex<Veredicto>,
    pub solicitudes: Mutex<Vec<(Solicitud, Option<Respuesta>)>>,
    pub falla_pedir: AtomicBool,
    pub falla_respuesta: AtomicBool,
}

impl Permisos for PermisosDoble {
    fn evaluar(&self, _: Modo, _: &Accion, _: &Path) -> Veredicto {
        self.veredicto.lock().unwrap().clone()
    }
    fn pedir(&self, hilo: i64, accion: &Accion, motivo: &str) -> Result<Solicitud, ErrorPermisos> {
        if self.falla_pedir.load(Ordering::SeqCst) {
            return Err(ErrorPermisos::Base("sin disco".into()));
        }
        let mut todas = self.solicitudes.lock().unwrap();
        let solicitud =
            Solicitud { id: todas.len() as i64 + 1, hilo, accion: accion.clone(), motivo: motivo.into(), creada: 0 };
        todas.push((solicitud.clone(), None));
        Ok(solicitud)
    }
    fn respuesta(&self, id: i64) -> Result<Option<Respuesta>, ErrorPermisos> {
        if self.falla_respuesta.load(Ordering::SeqCst) {
            return Err(ErrorPermisos::Base("sin disco".into()));
        }
        Ok(self.solicitudes.lock().unwrap()[id as usize - 1].1)
    }
    fn resolver(&self, id: i64, permitir: bool) -> Result<(), ErrorPermisos> {
        let respuesta = if permitir { Respuesta::Permitida } else { Respuesta::Negada };
        self.solicitudes.lock().unwrap()[id as usize - 1].1 = Some(respuesta);
        Ok(())
    }
    fn pendientes(&self) -> Result<Vec<Solicitud>, ErrorPermisos> {
        let todas = self.solicitudes.lock().unwrap();
        Ok(todas.iter().filter(|s| s.1.is_none()).map(|s| s.0.clone()).collect())
    }
    fn vencer(&self, hilo: Option<i64>) -> Result<(), ErrorPermisos> {
        for (solicitud, respuesta) in self.solicitudes.lock().unwrap().iter_mut() {
            if respuesta.is_none() && hilo.is_none_or(|h| h == solicitud.hilo) {
                *respuesta = Some(Respuesta::Vencida);
            }
        }
        Ok(())
    }
}

pub struct Mundo {
    pub carpeta: tempfile::TempDir,
    pub base: Base,
    pub avisos: Avisos,
    pub claude: Arc<MotorDoble>,
    pub codex: Arc<MotorDoble>,
    pub proyectos: Arc<ProyectosDoble>,
    pub permisos: Arc<PermisosDoble>,
    pub hilos: Arc<ModuloHilos>,
    pub hilo: i64,
}

pub fn motor(ia: Ia, base: &Base) -> Arc<MotorDoble> {
    Arc::new(MotorDoble {
        ia,
        guiones: Mutex::default(),
        registro: Arc::default(),
        base: base.clone(),
        retira: AtomicBool::new(false),
    })
}

impl Mundo {
    pub fn nuevo() -> Self {
        let carpeta = tempfile::tempdir().unwrap();
        let base = Base::abrir(&carpeta.path().join("datos/malacate.db")).unwrap();
        let avisos = Avisos::default();
        let claude = motor(Ia::Claude, &base);
        let codex = motor(Ia::Codex, &base);
        let proyectos = Arc::new(ProyectosDoble(Mutex::new(Proyecto {
            id: 1,
            nombre: "prueba".into(),
            carpeta: carpeta.path().into(),
            reglas: Reglas { ias: vec![Ia::Claude], modo: Modo::Auto },
        })));
        let permisos = Arc::new(PermisosDoble {
            veredicto: Mutex::new(Veredicto::Preguntar { motivo: "cambia un archivo".into() }),
            solicitudes: Mutex::default(),
            falla_pedir: AtomicBool::new(false),
            falla_respuesta: AtomicBool::new(false),
        });
        let motores: Vec<Arc<dyn Motor>> = vec![claude.clone(), codex.clone()];
        let hilos = Arc::new(
            ModuloHilos::abrir(base.clone(), avisos.clone(), proyectos.clone(), permisos.clone(), motores).unwrap(),
        );
        let hilo = hilos.principal(1).unwrap().id;
        Mundo { carpeta, base, avisos, claude, codex, proyectos, permisos, hilos, hilo }
    }

    pub fn enviar(&self, texto: &str) -> EnCola {
        self.hilos.enviar(self.hilo, envio(texto)).unwrap()
    }

    pub fn estado(&self) -> Estado {
        self.hilos.principal(1).unwrap().estado
    }

    pub fn esperar_estado(&self, estado: Estado) {
        esperar(&format!("estado {estado:?}"), || self.estado() == estado);
    }

    pub fn contenidos(&self) -> Vec<Contenido> {
        self.hilos.historia(self.hilo, None, 500).unwrap().into_iter().map(|e| e.contenido).collect()
    }

    pub fn cola(&self) -> Vec<String> {
        self.hilos.cola(self.hilo).unwrap().into_iter().map(|c| c.envio.texto).collect()
    }

    pub fn escrito(&self, archivo: &str) -> bool {
        self.carpeta.path().join(archivo).exists()
    }

    pub fn resolver(&self, id: i64, permitir: bool) {
        esperar("la solicitud", || self.permisos.solicitudes.lock().unwrap().len() >= id as usize);
        self.permisos.resolver(id, permitir).unwrap();
    }

    /// Deja que el turno lea varias veces más: lo que iba a hacer solo ya lo hizo.
    pub fn dejar_leer(&self) {
        let hasta = self.claude.registro.lecturas.load(Ordering::SeqCst) + 5;
        esperar("más lecturas", || self.claude.registro.lecturas.load(Ordering::SeqCst) >= hasta);
    }

    pub fn abiertas(&self) -> usize {
        self.claude.registro.abiertas.load(Ordering::SeqCst)
    }
}

pub fn envio(texto: &str) -> Envio {
    Envio { texto: texto.into(), modelo: Some("m1".into()), esfuerzo: Some("alto".into()), modo: Modo::Auto }
}

pub fn esperar(que: &str, mut condicion: impl FnMut() -> bool) {
    let hasta = Instant::now() + Duration::from_secs(10);
    while !condicion() {
        assert!(Instant::now() < hasta, "no llegó: {que}");
        thread::sleep(Duration::from_millis(1));
    }
}
