//! Dobles de los demás módulos: uno no depende de otro ni en pruebas.

use contratos::agentes::*;
use contratos::aislamiento::{
    Aislamiento, Comprobado, Encerrado, ErrorAislamiento, PorAbrir, Proteccion, Restricciones,
};
use contratos::aprendizaje::{
    Aprendido, Aprendizaje, Calificado, Comparado, ErrorAprendizaje, Hecho, Probado, Rendido,
};
use contratos::balanceador::*;
use contratos::capacidades::*;
use contratos::consumo::Filtro;
use contratos::consumo::*;
use contratos::contexto::{self, Adjunto, Candidato, Contexto, ErrorContexto, Material, Paquete};
use contratos::cuotas::*;
use contratos::delegacion::{Alcance, Ayudantes, Delegacion, Dicho, ImagenDicha};
use contratos::escritorio::{ErrorEscritorio, Escritorio, EscritorioDeIa, VentanaAbierta};
use contratos::extensiones::{EstadoExtension, Extension, Extensiones};
use contratos::git::*;
use contratos::hilos::*;
use contratos::instrucciones::*;
use contratos::motores::*;
use contratos::navegador::{ErrorNavegador, Navegador, PaginaDeIa, Senalado, Ventanas};
use contratos::permisos::*;
use contratos::proyectos::*;
use contratos::reparto::{Caso, Eleccion, PorQue, Reparto, de_fabrica};
use hilos::{ModuloHilos, Servicios};
use nucleo::{Avisos, Base, ahora};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Weak};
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
    /// Se detiene hasta que le agreguen algo, y lo toma.
    Toma,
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
    /// Con el mensaje sin el manual de Malacate, que va en `manuales`.
    pub recibidos: Mutex<Vec<Pedido>>,
    pub manuales: Mutex<Vec<Option<String>>>,
    /// Lo que ya estaba en disco cada vez que se inició un turno.
    pub en_disco: Mutex<Vec<Vec<String>>>,
    pub respuestas: Mutex<Vec<(String, Decision)>>,
    pub abiertas: AtomicUsize,
    pub lecturas: AtomicUsize,
    pub modelos: AtomicUsize,
    /// La CLI no informa sus modelos.
    pub sin_modelos: AtomicBool,
    /// Recibe mensajes a media tarea.
    pub admite: AtomicBool,
    pub agregados: Mutex<Vec<String>>,
}

impl Registro {
    pub fn mensajes(&self) -> Vec<String> {
        self.recibidos.lock().unwrap().iter().map(|p| p.mensaje.clone()).collect()
    }
}

/// Una conversación de fuera, con lo que se dijo.
pub type Entera = (Previa, Vec<Intercambio>);

pub struct MotorDoble {
    ia: Ia,
    guiones: Mutex<VecDeque<Result<Vec<Paso>, ErrorMotor>>>,
    pub registro: Arc<Registro>,
    base: Base,
    /// La IA retira toda petición antes de recibir la respuesta.
    pub retira: AtomicBool,
    /// En este proyecto no puede trabajar.
    pub aqui_no: AtomicBool,
    /// Las que guarda su CLI. `None`: no las deja leer.
    pub previas: Mutex<Option<Vec<Entera>>>,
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
        vec![Modo::Plan, Modo::Preguntar, Modo::Auto, Modo::SinFreno]
    }
    fn puede_en(&self, _: i64) -> Result<(), String> {
        if self.aqui_no.load(Ordering::SeqCst) { Err("aquí no".into()) } else { Ok(()) }
    }
    fn filtra(&self) -> bool {
        true
    }
    /// El texto es el comando, o lo que usa de «Notas», un conector de la cuenta.
    fn del_filtro(&self, dicho: &str) -> Option<Accion> {
        if let Some(datos) = dicho.strip_prefix("notas ") {
            let (conector, herramienta) = ("Notas".into(), "buscar".into());
            return Some(Accion::Conector { conector, herramienta, datos: datos.into() });
        }
        (!dicho.is_empty()).then(|| Accion::Ejecutar { comando: dicho.into(), carpeta: None })
    }
    fn version(&self) -> Result<String, ErrorMotor> {
        Ok("doble".into())
    }
    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        self.registro.modelos.fetch_add(1, Ordering::SeqCst);
        if self.registro.sin_modelos.load(Ordering::SeqCst) {
            return Err(ErrorMotor::Falla("sin lista".into()));
        }
        Ok(vec![Modelo { id: "opus-9".into(), nombre: "Opus".into(), esfuerzos: Vec::new(), local: false }])
    }
    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        Ok(Vec::new())
    }
    fn previas(&self) -> Result<Option<Vec<Previa>>, ErrorMotor> {
        Ok(self.previas.lock().unwrap().as_ref().map(|p| p.iter().map(|(p, _)| p.clone()).collect()))
    }
    fn previa(&self, id: &str) -> Result<(Previa, Vec<Intercambio>), ErrorMotor> {
        let todas = self.previas.lock().unwrap();
        let suya = todas.iter().flatten().find(|(p, _)| p.id == id).cloned();
        suya.ok_or_else(|| ErrorMotor::NoDisponible("ya no está".into()))
    }
    fn iniciar(&self, mut pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        let manual = pedido.mensaje.split_once("\n</malacate>\n\n").map(|(m, r)| (m.to_string(), r.to_string()));
        self.registro.manuales.lock().unwrap().push(manual.as_ref().map(|m| m.0.clone()));
        if let Some((_, resto)) = manual {
            pedido.mensaje = resto;
        }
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
            agregado: None,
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
    agregado: Option<String>,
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
            Some(Paso::Toma) => self.agregado.is_none(),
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
            Some(Paso::Toma) => self.agregado.take().map(EventoMotor::Agregado),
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

    fn agregar(&mut self, id: &str, texto: &str) -> Result<bool, ErrorMotor> {
        if !self.registro.admite.load(Ordering::SeqCst) {
            return Ok(false);
        }
        self.registro.agregados.lock().unwrap().push(texto.into());
        self.agregado = Some(id.into());
        Ok(true)
    }
}

/// Lo segundo, los demás proyectos.
pub struct ProyectosDoble(pub Mutex<Proyecto>, pub Mutex<Vec<Proyecto>>);

impl ProyectosDoble {
    pub fn ias(&self, ias: Vec<Ia>) {
        self.0.lock().unwrap().reglas.ias = ias;
    }
    pub fn modo(&self, modo: Modo) {
        self.0.lock().unwrap().reglas.modo = modo;
    }
    pub fn hilos(&self, hilos: AbrirHilos) {
        self.0.lock().unwrap().reglas.hilos = hilos;
    }
    pub fn relevo(&self, relevo: Relevo) {
        self.0.lock().unwrap().reglas.relevo = relevo;
    }
}

impl Proyectos for ProyectosDoble {
    fn agregar_repositorio(&self, _: i64, _: &Path) -> Result<Proyecto, ErrorProyectos> {
        Err(ErrorProyectos::NoExiste)
    }
    fn quitar_repositorio(&self, _: i64, _: &Path) -> Result<Proyecto, ErrorProyectos> {
        Err(ErrorProyectos::NoExiste)
    }
    fn registrar(&self, _: &Path, _: &str, _: Ia) -> Result<Proyecto, ErrorProyectos> {
        Err(ErrorProyectos::NombreVacio)
    }
    fn listar(&self) -> Result<Vec<Proyecto>, ErrorProyectos> {
        let otros = self.1.lock().unwrap().clone();
        Ok(std::iter::once(self.0.lock().unwrap().clone()).chain(otros).collect())
    }
    fn obtener(&self, id: i64) -> Result<Proyecto, ErrorProyectos> {
        self.listar()?.into_iter().find(|p| p.id == id).ok_or(ErrorProyectos::NoExiste)
    }
    fn sugerir_preparar(&self, _: i64) -> Result<Option<String>, ErrorProyectos> {
        unimplemented!()
    }
    fn cambiar_reglas(&self, _: i64, _: Reglas) -> Result<Proyecto, ErrorProyectos> {
        Err(ErrorProyectos::NoExiste)
    }
    fn cambiar_reparto(
        &self,
        _: i64,
        _: &mut dyn FnMut(&mut Vec<contratos::reparto::Regla>),
    ) -> Result<(), ErrorProyectos> {
        Err(ErrorProyectos::NoExiste)
    }
}

pub struct PermisosDoble {
    pub contestado: Mutex<HashMap<i64, Vec<Vec<String>>>>,
    pub veredicto: Mutex<Veredicto>,
    pub solicitudes: Mutex<Vec<(Solicitud, Option<Respuesta>)>>,
    pub falla_pedir: AtomicBool,
    pub falla_respuesta: AtomicBool,
}

impl Permisos for PermisosDoble {
    fn filtrar(&self, accion: &Accion, _: &Lugar) -> Option<String> {
        matches!(accion, Accion::Ejecutar { comando, .. } if comando == "git push").then(|| "Publica".into())
    }
    fn evaluar(&self, _: Modo, _: &Accion, _: &Lugar) -> Veredicto {
        self.veredicto.lock().unwrap().clone()
    }
    fn pedir(
        &self,
        hilo: i64,
        _: i64,
        accion: &Accion,
        motivo: &str,
        _: bool,
        _: &[String],
    ) -> Result<Solicitud, ErrorPermisos> {
        if self.falla_pedir.load(Ordering::SeqCst) {
            return Err(ErrorPermisos::Base("sin disco".into()));
        }
        let mut todas = self.solicitudes.lock().unwrap();
        let solicitud = Solicitud {
            id: todas.len() as i64 + 1,
            hilo,
            accion: accion.clone(),
            motivo: motivo.into(),
            creada: 0,
            recordable: false,
            programas: Vec::new(),
        };
        todas.push((solicitud.clone(), None));
        Ok(solicitud)
    }
    fn respuesta(&self, id: i64) -> Result<Option<Respuesta>, ErrorPermisos> {
        if self.falla_respuesta.load(Ordering::SeqCst) {
            return Err(ErrorPermisos::Base("sin disco".into()));
        }
        Ok(self.solicitudes.lock().unwrap()[id as usize - 1].1)
    }
    fn contestar(&self, id: i64, respuestas: &[Vec<String>]) -> Result<(), ErrorPermisos> {
        self.contestado.lock().unwrap().insert(id, respuestas.to_vec());
        self.resolver(id, true)
    }
    fn contestado(&self, id: i64) -> Result<Vec<Vec<String>>, ErrorPermisos> {
        Ok(self.contestado.lock().unwrap().remove(&id).unwrap_or_default())
    }
    fn resolver(&self, id: i64, permitir: bool) -> Result<(), ErrorPermisos> {
        let respuesta = if permitir { Respuesta::Permitida } else { Respuesta::Negada };
        self.solicitudes.lock().unwrap()[id as usize - 1].1 = Some(respuesta);
        Ok(())
    }
    fn permitir_programas(&self, _: i64) -> Result<(), ErrorPermisos> {
        Err(ErrorPermisos::NoRecordable)
    }
    fn permitir_siempre(&self, _: i64) -> Result<Regla, ErrorPermisos> {
        Err(ErrorPermisos::NoRecordable)
    }
    fn reglas(&self, _: i64) -> Result<Vec<Regla>, ErrorPermisos> {
        Ok(Vec::new())
    }
    fn agregar_freno(&self, _: i64, _: &str) -> Result<Regla, ErrorPermisos> {
        Err(ErrorPermisos::TextoVacio)
    }
    fn permitir_comando(&self, _: i64, _: &Path, _: &str) -> Result<Regla, ErrorPermisos> {
        unimplemented!("los hilos no permiten comandos")
    }
    fn quitar_regla(&self, _: i64) -> Result<(), ErrorPermisos> {
        Err(ErrorPermisos::NoExiste)
    }
    fn pendientes(&self) -> Result<Vec<Solicitud>, ErrorPermisos> {
        let todas = self.solicitudes.lock().unwrap();
        Ok(todas.iter().filter(|s| s.1.is_none()).map(|s| s.0.clone()).collect())
    }
    fn vencer_una(&self, _: i64) -> Result<(), ErrorPermisos> {
        Ok(())
    }
    fn olvidar(&self, _: &str, _: Option<&[String]>) -> Result<(), ErrorPermisos> {
        Ok(())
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

/// Hasta cuándo no tiene cuota cada IA. Con lo segundo, preguntar la hora de un límite tarda.
#[derive(Default)]
pub struct CuotasDoble(pub Mutex<HashMap<Ia, i64>>, pub AtomicBool);

impl Cuotas for CuotasDoble {
    fn todas(&self) -> Result<Vec<CuotaDeIa>, ErrorCuotas> {
        let ventana = |usado| Ventana { grupo: None, minutos: None, usado, reinicio: None };
        let ventanas = vec![ventana(10.0), ventana(70.4)];
        Ok(vec![CuotaDeIa { ia: Ia::Claude, ventanas, leida: None, limite: None, problema: None }])
    }
    fn actualizar(&self, _: Ia) -> Result<(), ErrorCuotas> {
        Ok(())
    }
    fn anotar(&self, _: Ia, _: &[Ventana]) -> Result<(), ErrorCuotas> {
        Ok(())
    }
    fn anotar_limite(&self, ia: Ia, reinicio: Option<i64>) -> Result<Option<i64>, ErrorCuotas> {
        if self.1.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_secs(4));
        }
        // Con un solo candado: hay pruebas que borran los límites a la vez.
        let mut limites = self.0.lock().unwrap();
        if let Some(reinicio) = reinicio {
            limites.insert(ia, reinicio);
        }
        Ok(limites.get(&ia).copied().filter(|r| *r > ahora() / 1000))
    }
    fn quitar_limite(&self, ia: Ia) -> Result<(), ErrorCuotas> {
        self.0.lock().unwrap().remove(&ia);
        Ok(())
    }
    fn agotada(&self, ia: Ia) -> Result<Option<i64>, ErrorCuotas> {
        Ok(self.0.lock().unwrap().get(&ia).copied().filter(|r| *r > ahora() / 1000))
    }
}

/// La pedida, la actual o la primera de la lista que tenga cuota.
#[derive(Default)]
pub struct RepartoDoble(pub Mutex<Vec<Caso>>);

impl Reparto for RepartoDoble {
    fn elegir(&self, caso: &Caso) -> Eleccion {
        self.0.lock().unwrap().push(caso.clone());
        let sigue = caso.actual.filter(|_| !caso.relevo.volver);
        let orden: Vec<Ia> = [caso.pedida, sigue]
            .into_iter()
            .flatten()
            .filter(|ia| caso.permitidas.contains(ia))
            .chain(caso.permitidas.clone())
            .filter(|ia| caso.disponibles.contains(ia))
            .collect();
        let agotada = |ia: &Ia| caso.agotadas.iter().any(|(a, _)| a == ia) || caso.intentadas.contains(ia);
        let Some(primera) = orden.first() else { return Eleccion::SinPermitidas };
        match orden.iter().find(|ia| !agotada(ia)) {
            Some(ia) => {
                let de = caso.actual.unwrap_or(*primera);
                let por_que = if caso.pedida == Some(*ia) { PorQue::APeticion } else { PorQue::SinCuota };
                if de != *ia && por_que == PorQue::SinCuota && !caso.relevo.solo {
                    return Eleccion::Pregunta;
                }
                let aplica = caso.reglas.iter().find(|r| caso.tarea.is_some_and(|t| r.tareas.contains(&t)));
                let preferida = aplica.and_then(|r| r.usa.iter().find(|p| p.ia == *ia));
                Eleccion::Trabaja {
                    ia: *ia,
                    modelo: preferida.and_then(|p| p.modelo.clone()),
                    esfuerzo: preferida.and_then(|p| p.esfuerzo.clone()),
                    regla: aplica.map(|r| r.texto.clone()),
                    releva: (de != *ia).then_some((de, por_que)),
                }
            }
            None => match caso.agotadas.iter().min_by_key(|(_, hasta)| *hasta) {
                Some((ia, hasta)) if caso.relevo.esperar => Eleccion::Espera { ia: *ia, hasta: *hasta },
                otra => Eleccion::SinCuota { reinicio: otra.map(|(_, hasta)| *hasta) },
            },
        }
    }
}

/// Las llaves abiertas ahora y lo que se pidió. Con `apagada`, no da ninguna.
#[derive(Default)]
pub struct DelegacionDoble {
    pub abiertas: Mutex<HashMap<i64, Alcance>>,
    pub pedidas: Mutex<Vec<(i64, Alcance)>>,
    pub apagada: AtomicBool,
}

impl Delegacion for DelegacionDoble {
    fn abrir(&self, hilo: i64, alcance: Alcance) -> Option<ServidorAyudantes> {
        self.pedidas.lock().unwrap().push((hilo, alcance));
        if self.apagada.load(Ordering::SeqCst) {
            return None;
        }
        self.abiertas.lock().unwrap().insert(hilo, alcance);
        Some(ServidorAyudantes {
            nombre: "malacate".into(),
            programa: "m".into(),
            argumentos: Vec::new(),
            llave: None,
            web: None,
        })
    }
    fn filtro(&self, _: i64) -> Option<contratos::motores::Filtro> {
        Some(contratos::motores::Filtro { programa: "m".into(), argumentos: Vec::new(), llave: "l".into() })
    }
    fn cerrar(&self, hilo: i64) {
        self.abiertas.lock().unwrap().remove(&hilo);
    }
    fn conectar(&self, _: Weak<dyn Ayudantes>) {}
}

/// Lo que se ofrece a cada IA, los turnos abiertos y lo que se usó.
#[derive(Default)]
pub struct CapacidadesDoble {
    pub ofrece: Mutex<Vec<(Ia, Ofrecida)>>,
    pub skills: Mutex<Vec<SkillDada>>,
    pub de_cuenta: Mutex<Vec<(Ia, DeCuenta)>>,
    pub abiertos: Mutex<Vec<i64>>,
    pub usadas: Mutex<Vec<(i64, String, String)>>,
}

impl Capacidades for CapacidadesDoble {
    fn conectores(&self, _: i64) -> Result<Vec<Conector>, ErrorCapacidades> {
        Ok(Vec::new())
    }
    fn crear(&self, _: i64, _: &FichaConector, _: &[Ia]) -> Result<i64, ErrorCapacidades> {
        Err(ErrorCapacidades::NoExiste)
    }
    fn cambiar(&self, _: i64, _: &FichaConector) -> Result<(), ErrorCapacidades> {
        Err(ErrorCapacidades::NoExiste)
    }
    fn encender(&self, _: i64, _: i64, _: &FichaConector) -> Result<(), ErrorCapacidades> {
        Err(ErrorCapacidades::NoExiste)
    }
    fn apagar(&self, _: i64) -> Result<(), ErrorCapacidades> {
        Err(ErrorCapacidades::NoExiste)
    }
    fn skills(&self, _: i64) -> Result<Vec<Skill>, ErrorCapacidades> {
        Ok(Vec::new())
    }
    fn sumar_skill(&self, _: i64, _: &Path, _: &[Ia]) -> Result<i64, ErrorCapacidades> {
        Err(ErrorCapacidades::NoEsSkill)
    }
    fn quitar(&self, _: Capacidad) -> Result<(), ErrorCapacidades> {
        Err(ErrorCapacidades::NoExiste)
    }
    fn repartir(&self, _: i64, _: Capacidad, _: &[Ia]) -> Result<(), ErrorCapacidades> {
        Err(ErrorCapacidades::NoExiste)
    }
    fn en_tu_equipo(&self, _: i64) -> Vec<EnTuEquipo> {
        Vec::new()
    }
    fn agente_hallado(&self, _: Ia, _: &str) -> Option<(PathBuf, String)> {
        None
    }
    fn anotar_complementos(&self, _: Ia, _: Vec<Complemento>) {}
    fn anotar_cuenta(&self, _: Ia, _: &[DeCuenta]) -> Result<(), ErrorCapacidades> {
        Ok(())
    }
    fn de_cuenta(&self, _: i64) -> Result<Vec<ConectorDeCuenta>, ErrorCapacidades> {
        Ok(Vec::new())
    }
    fn usar_de_cuenta(&self, _: i64, _: Ia, _: &str, _: bool) -> Result<(), ErrorCapacidades> {
        Err(ErrorCapacidades::NoExiste)
    }
    fn elegidos_de_cuenta(&self, _: i64, ia: Ia) -> Vec<DeCuenta> {
        self.de_cuenta.lock().unwrap().iter().filter(|(de, _)| *de == ia).map(|(_, d)| d.clone()).collect()
    }
    fn sumar_hallada(&self, _: i64, _: Ia, _: &str, _: &[Ia]) -> Result<i64, ErrorCapacidades> {
        Err(ErrorCapacidades::NoExiste)
    }
    fn empezar(&self, hilo: i64, _: i64, ia: Ia) -> Vec<Ofrecida> {
        self.abiertos.lock().unwrap().push(hilo);
        self.ofrece.lock().unwrap().iter().filter(|(de, _)| *de == ia).map(|(_, o)| o.clone()).collect()
    }
    fn usar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Dicho, FalloAlUsar> {
        self.usadas.lock().unwrap().push((hilo, clave.into(), datos.into()));
        Ok("3 pedidos".to_string().into())
    }
    fn terminar(&self, hilo: i64) {
        self.abiertos.lock().unwrap().retain(|h| *h != hilo);
    }
    fn skills_de(&self, _: i64, _: Ia, _: Modo) -> Vec<SkillDada> {
        self.skills.lock().unwrap().clone()
    }
}

/// `ofrece` vacío: como si estuviera apagado.
#[derive(Default)]
pub struct NavegadorDoble {
    pub ofrece: AtomicBool,
    pub fotografia: AtomicBool,
    pub usadas: Mutex<Vec<(i64, String, Accion)>>,
    pub terminados: Mutex<Vec<i64>>,
}

impl Navegador for NavegadorDoble {
    fn foto(&self, _: i64) -> Result<Vec<u8>, String> {
        Ok(b"\x89PNG\r\n\x1a\nfoto".to_vec())
    }
    fn con_banco(&self, _: Arc<dyn contratos::credenciales::Credenciales>) {}
    fn sitio(&self, _: &str) -> Option<String> {
        None
    }
    fn servidores(&self) -> Vec<u16> {
        Vec::new()
    }
    fn direccion(&self, _: &str) -> Result<String, ErrorNavegador> {
        Err(ErrorNavegador::Afuera)
    }
    fn guion(&self, _: bool) -> String {
        String::new()
    }
    fn pregunta(&self) -> &'static str {
        ""
    }
    fn entender(&self, _: &str) -> (bool, Option<(Senalado, Option<contratos::navegador::Recuadro>)>) {
        (false, None)
    }
    fn conectar(&self, _: Arc<dyn Ventanas>) {}
    fn empezar(&self, _: i64) -> Vec<Ofrecida> {
        let suya = Ofrecida {
            clave: "navegador_abrir".into(),
            conector: "Navegador".into(),
            herramienta: "abrir".into(),
            detalle: String::new(),
            entrada: "{}".into(),
        };
        let foto = Ofrecida { clave: "navegador_capturar".into(), herramienta: "capturar".into(), ..suya.clone() };
        let da = |si: &AtomicBool, cual| si.load(Ordering::SeqCst).then_some(cual);
        da(&self.ofrece, suya).into_iter().chain(da(&self.fotografia, foto)).collect()
    }
    fn preparar(&self, _: i64, _: &str, datos: &str) -> Result<Accion, String> {
        if datos == "{}" {
            return Err("Falta la dirección".into());
        }
        Ok(Accion::Navegar {
            paso: contratos::permisos::PasoWeb::Abrir,
            sitio: "ejemplo.com".into(),
            propio: false,
            que: datos.into(),
        })
    }
    fn usar(&self, hilo: i64, clave: &str, _: &str, permitida: &Accion) -> Result<String, String> {
        self.usadas.lock().unwrap().push((hilo, clave.into(), permitida.clone()));
        Ok("la página".into())
    }
    fn terminar(&self, hilo: i64) {
        self.terminados.lock().unwrap().push(hilo);
    }
    fn deja_ir(&self, _: i64, _: &str) -> bool {
        false
    }
    fn de_ia(&self, _: i64) -> Option<PaginaDeIa> {
        None
    }
    fn tomar(&self, _: i64, _: bool) {}
    fn cerrar(&self, _: i64) {}
}

#[derive(Default)]
pub struct EscritorioDoble {
    pub usadas: Mutex<Vec<(i64, String, Accion)>>,
    pub terminados: Mutex<Vec<i64>>,
}

impl Escritorio for EscritorioDoble {
    fn ventanas(&self) -> Result<Vec<VentanaAbierta>, ErrorEscritorio> {
        Ok(Vec::new())
    }
    fn prestar(&self, _: i64, _: u32) -> Result<(), ErrorEscritorio> {
        Ok(())
    }
    fn quitar(&self, _: i64) {}
    fn empezar(&self, _: i64, _: Ia) -> Vec<Ofrecida> {
        vec![Ofrecida {
            clave: "escritorio_ver".into(),
            conector: "Escritorio".into(),
            herramienta: "ver".into(),
            detalle: String::new(),
            entrada: "{}".into(),
        }]
    }
    fn preparar(&self, _: i64, _: &str, datos: &str) -> Result<Accion, String> {
        let paso = contratos::permisos::PasoEscritorio::Ver;
        Ok(Accion::Manejar { paso, ventana: "Blender".into(), delicado: false, que: datos.into() })
    }
    fn usar(&self, hilo: i64, clave: &str, _: &str, permitida: &Accion) -> Result<Dicho, String> {
        self.usadas.lock().unwrap().push((hilo, clave.into(), permitida.clone()));
        let foto = ImagenDicha { tipo: "image/png".into(), datos: "iVBO".into() };
        Ok(Dicho { texto: "la ventana".into(), imagenes: vec![foto] })
    }
    fn terminar(&self, hilo: i64) {
        self.terminados.lock().unwrap().push(hilo);
    }
    fn recorte(&self, _: i64) -> Option<Vec<u8>> {
        None
    }
    fn de_ia(&self, _: i64) -> Option<EscritorioDeIa> {
        None
    }
    fn tomar(&self, _: i64, _: bool) {}
}

#[derive(Default)]
pub struct ExtensionesDoble {
    pub ofrece: AtomicBool,
    pub usadas: Mutex<Vec<(String, Accion)>>,
}

impl Extensiones for ExtensionesDoble {
    fn lista(&self) -> Result<Vec<EstadoExtension>, String> {
        Ok(Vec::new())
    }
    fn poner(&self, _: Extension, _: bool) -> Result<(), String> {
        Ok(())
    }
    fn ofrecidas(&self) -> Vec<Ofrecida> {
        let suya = Ofrecida {
            clave: "extension_docker_mover".into(),
            conector: "Docker".into(),
            herramienta: "encender o detener".into(),
            detalle: String::new(),
            entrada: "{}".into(),
        };
        if self.ofrece.load(Ordering::SeqCst) { vec![suya] } else { Vec::new() }
    }
    fn preparar(&self, _: &str, datos: &str) -> Result<Accion, String> {
        if datos == "{}" {
            return Err("Falta el contenedor".into());
        }
        let paso = contratos::permisos::PasoExtension::Cambiar;
        Ok(Accion::Extension { paso, donde: "Docker: web".into(), que: datos.into() })
    }
    fn usar(&self, clave: &str, _: &str, permitida: &Accion) -> Result<String, String> {
        self.usadas.lock().unwrap().push((clave.into(), permitida.clone()));
        Ok("Hecho.".into())
    }
}

#[derive(Default)]
pub struct ContextoDoble {
    pub armados: Mutex<Vec<Material>>,
    pub decisiones: Mutex<Vec<String>>,
    pub lecturas: Mutex<Vec<(Ia, PathBuf)>>,
    pub propuestos: Mutex<Vec<(i64, Ia, String)>>,
}

impl Contexto for ContextoDoble {
    fn armar(&self, material: &Material) -> Result<Paquete, ErrorContexto> {
        let mut armados = self.armados.lock().unwrap();
        armados.push(material.clone());
        let id = armados.len() as i64;
        let objetivo = material.objetivo.clone();
        let turnos = material.historia.len() as u32;
        let texto = format!("PAQUETE {id}");
        Ok(Paquete { id, texto, objetivo, decisiones: 0, adjuntos: 0, archivos: None, turnos, omitidos: 0 })
    }
    fn para_ella(&self, _: i64, ia: Ia, texto: &str) -> Result<String, ErrorContexto> {
        Ok(texto.replace(&format!("ajeno para {ia}"), "[no]"))
    }
    fn paquete(&self, _: i64) -> Result<Paquete, ErrorContexto> {
        Err(ErrorContexto::NoExiste)
    }
    fn decisiones(&self, proyecto: i64) -> Result<Vec<contexto::Decision>, ErrorContexto> {
        let textos = self.decisiones.lock().unwrap().clone();
        Ok(textos
            .into_iter()
            .map(|texto| contexto::Decision {
                id: 1,
                proyecto,
                texto,
                propuso: None,
                hilo: None,
                guardada: None,
                prueba: None,
            })
            .collect())
    }
    fn guardar_decision(&self, _: i64, _: &str) -> Result<contexto::Decision, ErrorContexto> {
        Err(ErrorContexto::NoExiste)
    }
    fn guardar_leccion(
        &self,
        _: i64,
        _: &str,
        _: &contexto::Prueba,
        _: Option<i64>,
    ) -> Result<contexto::Decision, ErrorContexto> {
        unimplemented!()
    }
    fn cambiar_decision(&self, _: i64, _: &str) -> Result<contexto::Decision, ErrorContexto> {
        Err(ErrorContexto::NoExiste)
    }
    fn quitar_decision(&self, _: i64) -> Result<(), ErrorContexto> {
        Err(ErrorContexto::NoExiste)
    }
    fn proponer_recuerdo(&self, _: i64, hilo: i64, ia: Ia, texto: &str) -> Result<(), ErrorContexto> {
        let mut propuestos = self.propuestos.lock().unwrap();
        if propuestos.iter().any(|(.., t)| t == texto) {
            return Err(ErrorContexto::YaEsta);
        }
        propuestos.push((hilo, ia, texto.into()));
        Ok(())
    }
    fn recuerdos(&self, _: i64) -> Result<Vec<contexto::Recuerdo>, ErrorContexto> {
        unimplemented!()
    }
    fn responder_recuerdo(&self, _: i64, _: Option<&str>) -> Result<Option<contexto::Decision>, ErrorContexto> {
        unimplemented!()
    }
    fn adjuntos(&self, _: i64) -> Result<Vec<Adjunto>, ErrorContexto> {
        Ok(Vec::new())
    }
    fn revisar(&self, _: &Path) -> Candidato {
        unimplemented!()
    }
    fn adjuntar(&self, _: i64, _: &Path, _: bool, _: &[Ia]) -> Result<Adjunto, ErrorContexto> {
        Err(ErrorContexto::NoExiste)
    }
    fn adjuntar_enlace(&self, _: i64, _: &str, _: &[Ia]) -> Result<Adjunto, ErrorContexto> {
        Err(ErrorContexto::NoExiste)
    }
    fn cambiar_adjunto(&self, _: i64, _: bool, _: &[Ia]) -> Result<Adjunto, ErrorContexto> {
        Err(ErrorContexto::NoExiste)
    }
    fn quitar_adjunto(&self, _: i64) -> Result<(), ErrorContexto> {
        Err(ErrorContexto::NoExiste)
    }
    fn lecturas(&self, _: i64, ia: Ia) -> Result<Vec<PathBuf>, ErrorContexto> {
        Ok(self.lecturas.lock().unwrap().iter().filter(|(de, _)| *de == ia).map(|(_, r)| r.clone()).collect())
    }
    fn conoce(&self, _: i64, ia: Ia, _: Option<&str>) -> Result<String, ErrorContexto> {
        let (decisiones, lecturas) = (self.decisiones.lock().unwrap(), self.lecturas(0, ia)?);
        Ok(if decisiones.is_empty() && lecturas.is_empty() {
            "[]".into()
        } else {
            format!("{decisiones:?}{lecturas:?}")
        })
    }
}

/// Git no contesta su estado. Mientras tanto puede pasar algo. Lo segundo son las copias que reconoce: carpetas
/// corrientes, que sí se crean y se mueven.
#[derive(Default)]
pub struct GitRoto(
    pub Mutex<Option<Box<dyn FnOnce() + Send>>>,
    pub Mutex<Vec<PathBuf>>,
    /// Desde qué carpeta se creó cada copia.
    pub Mutex<Vec<PathBuf>>,
    /// Si hay, lo que contesta de su estado.
    pub Mutex<Option<EstadoGit>>,
    /// Las marcas que siguen guardadas: `m1`, `m2`…
    pub Mutex<Vec<String>>,
    /// Nada cambió desde que nació cada copia.
    pub AtomicBool,
    /// Lo que cambió una copia: su ruta, lo de adentro y si falta guardarlo.
    pub Mutex<Vec<(String, Detalle, bool)>>,
    /// De qué marca a cuál se regresó.
    pub Mutex<Vec<(String, String)>>,
);

impl GitRoto {
    /// Lo que una copia cambió desde que nació, sin guardar.
    pub fn cambia(&self, rutas: &[&str]) {
        let puesto = |r: &&str| (r.to_string(), Detalle::Binario, true);
        self.6.lock().unwrap().extend(rutas.iter().map(puesto));
    }
}

impl Git for GitRoto {
    fn estado(&self, _: &Path) -> Result<Option<EstadoGit>, ErrorGit> {
        self.0.lock().unwrap().take().into_iter().for_each(|pasa| pasa());
        if let Some(estado) = self.3.lock().unwrap().clone() {
            return Ok(Some(estado));
        }
        Err(ErrorGit("no contesta".into()))
    }
    /// Lo que hay en la carpeta, sin bajar a otras.
    fn inventario(&self, carpeta: &Path) -> Result<Option<Inventario>, ErrorGit> {
        let entradas = std::fs::read_dir(carpeta).map_err(|e| ErrorGit(e.to_string()))?;
        let archivos = entradas.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        Ok(Some(Inventario { rama: None, archivos }))
    }
    fn copias(&self, _: &Path) -> Result<Vec<Copia>, ErrorGit> {
        Err(ErrorGit("no contesta".into()))
    }
    fn reconoce(&self, _: &Path, copia: &Path) -> bool {
        self.1.lock().unwrap().iter().any(|c| c == copia)
    }
    fn juntar(&self, carpeta: &Path, copia: &Path, titulo: &str) -> Result<Juntada, ErrorGit> {
        Ok(Juntada {
            rama: format!("{} en {}", titulo, carpeta.display()),
            archivos: 1,
            choca: vec![copia.display().to_string()],
        })
    }
    fn aparte(&self, _: &Path, _: &Path, _: &str) -> Result<(), ErrorGit> {
        Err(ErrorGit("no contesta".into()))
    }
    fn traer(&self, _: &Path, _: &Traida) -> Result<(), ErrorGit> {
        Err(ErrorGit("no contesta".into()))
    }
    fn crear(&self, desde: &Path, lugar: &Path, nombre: &str, commit: Option<&str>) -> Result<Creada, ErrorGit> {
        self.2.lock().unwrap().push(desde.into());
        let mut carpeta = lugar.join(nombre);
        for n in 2.. {
            if !carpeta.exists() {
                break;
            }
            carpeta = lugar.join(format!("{nombre}-{n}"));
        }
        std::fs::create_dir_all(&carpeta).map_err(|e| ErrorGit(e.to_string()))?;
        self.1.lock().unwrap().push(carpeta.clone());
        Ok(Creada {
            carpeta,
            rama: format!("hilo/{nombre}"),
            desde: commit.unwrap_or("c0").into(),
            sin_guardar: 2,
            con_lfs: false,
        })
    }
    fn mover(&self, _: &Path, copia: &Path, destino: &Path) -> Result<(), ErrorGit> {
        std::fs::create_dir_all(destino.parent().unwrap()).unwrap();
        std::fs::rename(copia, destino).map_err(|e| ErrorGit(e.to_string()))?;
        self.1.lock().unwrap().iter_mut().filter(|c| *c == copia).for_each(|c| *c = destino.into());
        Ok(())
    }
    fn eliminar(&self, _: &Path, copia: &Path, papelera: &Path) -> Result<(), ErrorGit> {
        assert_eq!(copia.parent(), Some(papelera));
        self.1.lock().unwrap().retain(|c| c != copia);
        std::fs::remove_dir_all(copia).map_err(|e| ErrorGit(e.to_string()))
    }
    fn cambiados(&self, copia: &Path, desde: &str) -> Result<Vec<String>, ErrorGit> {
        assert_eq!(desde, "c0");
        if self.5.load(Ordering::SeqCst) {
            return Ok(Vec::new());
        }
        Ok(self.inventario(copia)?.unwrap().archivos.into_iter().collect())
    }
    /// Un solo archivo, que se llama como el punto de partida.
    fn cambios(&self, _: &Path, desde: Option<&str>) -> Result<Cambios, ErrorGit> {
        let puestos = self.6.lock().unwrap();
        if !puestos.is_empty() {
            let van = puestos.iter().filter(|p| desde.is_some() || p.2);
            let uno = |ruta: &String| Cambio {
                ruta: ruta.clone(),
                antes: None,
                clase: ClaseCambio::Nuevo,
                mas: None,
                menos: None,
            };
            let archivos: Vec<Cambio> = van.map(|p| uno(&p.0)).collect();
            return Ok(Cambios { total: archivos.len() as u32, archivos });
        }
        let ruta = desde.unwrap_or("HEAD").to_string();
        let archivos = vec![Cambio { ruta, antes: None, clase: ClaseCambio::Nuevo, mas: Some(1), menos: Some(0) }];
        Ok(Cambios { archivos, total: 1 })
    }
    fn detalle(&self, _: &Path, _: Option<&str>, ruta: &str, _: Option<&str>) -> Result<Detalle, ErrorGit> {
        let puestos = self.6.lock().unwrap();
        Ok(puestos.iter().find(|p| p.0 == ruta).map_or(Detalle::Binario, |p| p.1.clone()))
    }
    fn archivo(&self, _: &Path, _: &str) -> Result<Detalle, ErrorGit> {
        Ok(Detalle::Binario)
    }
    fn marcar(&self, _: &Path) -> Result<Option<String>, ErrorGit> {
        static CUENTA: AtomicUsize = AtomicUsize::new(1);
        let marca = format!("m{}", CUENTA.fetch_add(1, Ordering::SeqCst));
        self.4.lock().unwrap().push(marca.clone());
        Ok(Some(marca))
    }
    fn poner(&self, _: &Path, _: &str) -> Result<(), ErrorGit> {
        Ok(())
    }
    fn regresar(&self, _: &Path, de: &str, a: &str) -> Result<Vec<String>, ErrorGit> {
        self.7.lock().unwrap().push((de.into(), a.into()));
        Ok(Vec::new())
    }
    fn soltar_marcas(&self, _: &Path, marcas: &[String]) -> Result<(), ErrorGit> {
        self.4.lock().unwrap().retain(|m| !marcas.contains(m));
        Ok(())
    }
    fn publicado(&self, _: &Path) -> Result<Option<Publicado>, ErrorGit> {
        Ok(None)
    }
    fn union(&self, _: &Path, _: &str, _: Option<&str>) -> Result<Union, ErrorGit> {
        Err(ErrorGit("no contesta".into()))
    }
    fn remoto(&self, _: &Path) -> Result<Option<String>, ErrorGit> {
        Ok(None)
    }
    fn guardar(&self, _: &Path, _: &str) -> Result<String, ErrorGit> {
        unimplemented!("en estas copias nunca falta guardar")
    }
    fn por_salir(&self, copia: &Path) -> Result<PorSalir, ErrorGit> {
        let rama = copia.file_name().unwrap_or_default().to_string_lossy().into_owned();
        Ok(PorSalir { rama, commit: "c0".into(), desde: None, titulos: Vec::new(), total: 0, sin_guardar: 0 })
    }
    fn publicar(&self, _: &Path, _: &Publicacion) -> Result<(), ErrorGit> {
        unimplemented!("hilos no publica")
    }
}

#[derive(Default)]
pub struct AgentesDoble(pub Mutex<Vec<Agente>>);

impl Agentes for AgentesDoble {
    fn todos(&self, _: i64) -> Result<Vec<Agente>, ErrorAgentes> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn uno(&self, id: i64) -> Result<Agente, ErrorAgentes> {
        self.0.lock().unwrap().iter().find(|a| a.id == id).cloned().ok_or(ErrorAgentes::NoExiste)
    }
    fn crear(&self, _: i64, _: &Ficha) -> Result<Agente, ErrorAgentes> {
        unimplemented!()
    }
    fn cambiar(&self, _: i64, _: &Ficha) -> Result<Agente, ErrorAgentes> {
        unimplemented!()
    }
    fn encender(&self, _: i64, _: bool) -> Result<Agente, ErrorAgentes> {
        unimplemented!()
    }
    fn quitar(&self, _: i64) -> Result<(), ErrorAgentes> {
        unimplemented!()
    }
}

#[derive(Default)]
pub struct AprendizajeDoble(pub Mutex<Vec<Hecho>>, pub Mutex<BTreeMap<i64, Calificado>>);

/// Vacío, deciden las reglas de fábrica.
#[derive(Default)]
pub struct BalanceadorDoble {
    pub opciones: Mutex<Vec<contratos::balanceador::Opcion>>,
    pub pedidas: Mutex<Vec<Peticion>>,
}

impl Balanceador for BalanceadorDoble {
    fn ordenar(&self, peticion: &Peticion) -> Vec<contratos::balanceador::Opcion> {
        self.pedidas.lock().unwrap().push(peticion.clone());
        self.opciones.lock().unwrap().clone()
    }
    fn estado(&self) -> EstadoDelBalanceador {
        unimplemented!()
    }
    fn actualizar(&self) -> Result<bool, ErrorBalanceador> {
        unimplemented!()
    }
    fn planear(&self, _: i64, _: u32) -> Result<PlanDeAfinar, ErrorBalanceador> {
        unimplemented!()
    }
    fn afinar(&self, _: i64, _: u32) -> Result<Afinado, ErrorBalanceador> {
        unimplemented!()
    }
    fn detener(&self) {}
}

impl Aprendizaje for AprendizajeDoble {
    fn observar(&self, hecho: &Hecho) -> Result<(), ErrorAprendizaje> {
        self.0.lock().unwrap().push(hecho.clone());
        match hecho.a_mano {
            None => Ok(()),
            Some(_) => Err(ErrorAprendizaje::Fallo("no estorba".into())),
        }
    }
    fn comparar(&self, _: &Comparado) -> Result<(), ErrorAprendizaje> {
        unimplemented!()
    }
    fn calificar(&self, calificado: &Calificado) -> Result<(), ErrorAprendizaje> {
        self.1.lock().unwrap().insert(calificado.turno, calificado.clone());
        Ok(())
    }
    fn olvidar_calificacion(&self, turno: i64) -> Result<(), ErrorAprendizaje> {
        self.1.lock().unwrap().remove(&turno);
        Ok(())
    }
    fn anotar_prueba(&self, _: &Probado) -> Result<(), ErrorAprendizaje> {
        unimplemented!()
    }
    fn borrar_pruebas(&self) -> Result<(), ErrorAprendizaje> {
        unimplemented!()
    }
    fn rendido(&self) -> Result<Vec<Rendido>, ErrorAprendizaje> {
        unimplemented!("los hilos no lo leen")
    }
    fn aprendido(&self, _: i64) -> Result<Aprendido, ErrorAprendizaje> {
        unimplemented!()
    }
    fn responder(&self, _: i64, _: bool) -> Result<(), ErrorAprendizaje> {
        unimplemented!()
    }
    fn deshacer(&self, _: i64) -> Result<(), ErrorAprendizaje> {
        unimplemented!()
    }
    fn pausar(&self, _: i64, _: bool) -> Result<(), ErrorAprendizaje> {
        unimplemented!()
    }
    fn borrar(&self, _: i64) -> Result<(), ErrorAprendizaje> {
        unimplemented!()
    }
}

#[derive(Default)]
pub struct ConsumosDoble(pub Mutex<Vec<Medicion>>);

impl Consumos for ConsumosDoble {
    fn anotar(&self, medicion: &Medicion) -> Result<(), ErrorConsumo> {
        let mut todas = self.0.lock().unwrap();
        todas.retain(|m| m.turno != medicion.turno);
        todas.push(medicion.clone());
        Ok(())
    }
    fn mediciones(&self, _: i64) -> Result<Vec<Medicion>, ErrorConsumo> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn informe(&self, _: Filtro, _: Por) -> Result<Informe, ErrorConsumo> {
        unimplemented!("los hilos no piden informes")
    }
    fn usos(&self, _: Filtro) -> Result<InformeDeUsos, ErrorConsumo> {
        unimplemented!("los hilos no piden informes")
    }
    fn exportar(&self, _: Filtro) -> Result<String, ErrorConsumo> {
        unimplemented!("los hilos no exportan")
    }
    fn pausar(&self, _: i64, _: bool) -> Result<(), ErrorConsumo> {
        unimplemented!("los hilos no pausan")
    }
    fn en_pausa(&self, _: i64) -> Result<bool, ErrorConsumo> {
        Ok(false)
    }
    fn borrar(&self, _: Option<i64>) -> Result<(), ErrorConsumo> {
        unimplemented!("los hilos no borran")
    }
    fn buscar_anterior(&self, _: i64, _: &[PathBuf], _: i64) -> Result<Hallazgo, ErrorConsumo> {
        Ok(Hallazgo::default())
    }
    fn sumar_anterior(&self, _: i64, _: &[PathBuf], _: i64) -> Result<Hallazgo, ErrorConsumo> {
        Ok(Hallazgo::default())
    }
    fn quitar_anterior(&self, _: i64) -> Result<(), ErrorConsumo> {
        Ok(())
    }
}

/// Guarda lo que se le anota y da lo que se le puso.
#[derive(Default)]
pub struct InstruccionesDoble {
    pub da: Mutex<Option<Dado>>,
    pub manda: Mutex<Manda>,
    pub anotadas: Mutex<Vec<(Ia, Como, Vec<PathBuf>)>>,
}

impl Instrucciones for InstruccionesDoble {
    fn del_proyecto(&self, _: i64) -> Result<DelProyecto, ErrorInstrucciones> {
        unimplemented!("los hilos no miran los archivos")
    }
    fn interpretar(&self, _: i64, _: Ia) -> Result<(), ErrorInstrucciones> {
        unimplemented!("los hilos no interpretan")
    }
    fn detener(&self, _: i64) {}
    fn decir_no(&self, _: i64, _: bool) -> Result<(), ErrorInstrucciones> {
        unimplemented!("los hilos no contestan por la persona")
    }
    fn encender(&self, _: i64, _: bool) -> Result<(), ErrorInstrucciones> {
        unimplemented!("los hilos no encienden nada")
    }
    fn mandar(&self, _: i64, _: Manda) -> Result<(), ErrorInstrucciones> {
        unimplemented!("los hilos no deciden quién manda")
    }
    fn manda(&self, _: i64) -> Manda {
        *self.manda.lock().unwrap()
    }
    fn traer_agente(&self, _: i64, _: &str, _: &Path, _: &str) -> Result<(), ErrorInstrucciones> {
        unimplemented!("los hilos no traen agentes")
    }
    fn para(&self, _: &Sitio, _: Ia) -> Option<Dado> {
        self.da.lock().unwrap().clone()
    }
    fn anotar(&self, l: &Lectura) {
        self.anotadas.lock().unwrap().push((l.ia, l.como, l.rutas.to_vec()));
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
    pub cuotas: Arc<CuotasDoble>,
    pub contexto: Arc<ContextoDoble>,
    pub consumo: Arc<ConsumosDoble>,
    pub aprendizaje: Arc<AprendizajeDoble>,
    pub balanceador: Arc<BalanceadorDoble>,
    pub agentes: Arc<AgentesDoble>,
    pub capacidades: Arc<CapacidadesDoble>,
    pub instrucciones: Arc<InstruccionesDoble>,
    pub navegador: Arc<NavegadorDoble>,
    pub escritorio: Arc<EscritorioDoble>,
    pub extensiones: Arc<ExtensionesDoble>,
    pub git: Arc<GitRoto>,
    pub reparto: Arc<RepartoDoble>,
    pub delegacion: Arc<DelegacionDoble>,
    pub turnos: Arc<nucleo::Turnos>,
    pub servicios: Servicios,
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
        aqui_no: AtomicBool::new(false),
        previas: Mutex::default(),
    })
}

impl Mundo {
    pub fn nuevo() -> Self {
        let carpeta = tempfile::tempdir().unwrap();
        let base = Base::abrir(&carpeta.path().join("datos/malacate.db")).unwrap();
        let avisos = Avisos::default();
        let claude = motor(Ia::Claude, &base);
        let codex = motor(Ia::Codex, &base);
        let proyectos = Arc::new(ProyectosDoble(
            Mutex::new(Proyecto {
                id: 1,
                nombre: "prueba".into(),
                carpeta: carpeta.path().into(),
                otros: vec![],
                reglas: Reglas {
                    ias: vec![Ia::Claude],
                    modo: Modo::Auto,
                    relevo: Relevo::default(),
                    reparto: de_fabrica(),
                    hilos: AbrirHilos::ConPermiso,
                    manual: String::new(),
                    preparar: String::new(),
                    balance: Balance::default(),
                },
            }),
            Mutex::default(),
        ));
        let permisos = Arc::new(PermisosDoble {
            contestado: Mutex::default(),
            veredicto: Mutex::new(Veredicto::Preguntar {
                motivo: "cambia un archivo".into(),
                recordable: false,
                programas: Vec::new(),
            }),
            solicitudes: Mutex::default(),
            falla_pedir: AtomicBool::new(false),
            falla_respuesta: AtomicBool::new(false),
        });
        let (cuotas, contexto, consumo) = <(Arc<CuotasDoble>, Arc<ContextoDoble>, Arc<ConsumosDoble>)>::default();
        let aprendizaje = Arc::new(AprendizajeDoble::default());
        let balanceador = Arc::new(BalanceadorDoble::default());
        let agentes = Arc::new(AgentesDoble::default());
        let git = Arc::new(GitRoto::default());
        let capacidades = Arc::new(CapacidadesDoble::default());
        let navegador = Arc::new(NavegadorDoble::default());
        let escritorio = Arc::new(EscritorioDoble::default());
        let instrucciones = Arc::new(InstruccionesDoble::default());
        let extensiones = Arc::new(ExtensionesDoble::default());
        let (reparto, delegacion) = <(Arc<RepartoDoble>, Arc<DelegacionDoble>)>::default();
        let turnos = Arc::new(nucleo::Turnos::default());
        let servicios = Servicios {
            aislamiento: Arc::new(SinBloqueo),
            proyectos: proyectos.clone(),
            permisos: permisos.clone(),
            cuotas: cuotas.clone(),
            reparto: reparto.clone(),
            delegacion: delegacion.clone(),
            turnos: turnos.clone(),
            contexto: contexto.clone(),
            git: git.clone(),
            consumo: consumo.clone(),
            aprendizaje: aprendizaje.clone(),
            balanceador: balanceador.clone(),
            agentes: agentes.clone(),
            capacidades: capacidades.clone(),
            instrucciones: instrucciones.clone(),
            navegador: navegador.clone(),
            escritorio: escritorio.clone(),
            extensiones: extensiones.clone(),
            motores: vec![claude.clone(), codex.clone()],
            copias: carpeta.path().join("Malacate"),
            imagenes: carpeta.path().join("imagenes"),
        };
        let hilos = Arc::new(ModuloHilos::abrir(base.clone(), avisos.clone(), servicios.clone()).unwrap());
        let hilo = hilos.principal(1).unwrap().id;
        Mundo {
            carpeta,
            base,
            avisos,
            claude,
            codex,
            proyectos,
            permisos,
            cuotas,
            contexto,
            consumo,
            aprendizaje,
            balanceador,
            agentes,
            capacidades,
            instrucciones,
            navegador,
            escritorio,
            extensiones,
            git,
            reparto,
            delegacion,
            turnos,
            servicios,
            hilos,
            hilo,
        }
    }

    pub fn enviar(&self, texto: &str) -> EnCola {
        self.hilos.enviar(self.hilo, envio(texto)).unwrap()
    }

    pub fn estado(&self) -> Estado {
        self.hilos.principal(1).unwrap().estado
    }

    /// El estado se guarda un instante antes de soltar el hilo.
    pub fn continuar(&self, hilo: i64, ia: Option<Ia>) {
        let mut dijo = Ok(());
        esperar("que suelte", || {
            dijo = self.hilos.continuar(hilo, ia);
            dijo != Err(ErrorHilos::NadaQueContinuar)
        });
        dijo.unwrap();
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
    Envio {
        texto: texto.into(),
        ia: Some(Ia::Claude),
        modelo: Some("m1".into()),
        esfuerzo: Some("alto".into()),
        modo: Modo::Auto,
        tarea: None,
        nivel: None,
        imagenes: Vec::new(),
        formato: None,
        revisor: None,
    }
}

pub fn esperar(que: &str, mut condicion: impl FnMut() -> bool) {
    let hasta = Instant::now() + Duration::from_secs(10);
    while !condicion() {
        assert!(Instant::now() < hasta, "no llegó: {que}");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Un proyecto en Abierto.
struct SinBloqueo;

impl Aislamiento for SinBloqueo {
    fn puede(&self, _: Ia, _: Option<i64>) -> Result<(), String> {
        Ok(())
    }
    fn leer(&self, _: i64) -> Result<Proteccion, ErrorAislamiento> {
        unreachable!()
    }
    fn cambiar(&self, _: i64, _: Restricciones) -> Result<Proteccion, ErrorAislamiento> {
        unreachable!()
    }
    fn encerrar(&self, que: PorAbrir) -> Result<Option<Encerrado>, ErrorAislamiento> {
        assert_eq!((que.quien, que.proyecto), (contratos::aislamiento::Quien::Comando, Some(1)));
        Ok(None)
    }
    fn comprobar(&self, _: i64) -> Result<Vec<Comprobado>, ErrorAislamiento> {
        unreachable!()
    }
    fn contenedor_de_aws(&self, _: &Path, _: &str) -> Result<Vec<String>, ErrorAislamiento> {
        unreachable!()
    }
    fn tapados(&self, _: i64, _: &Path) -> Result<Vec<PathBuf>, ErrorAislamiento> {
        unreachable!()
    }
}
