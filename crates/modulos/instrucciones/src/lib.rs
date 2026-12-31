//! Los archivos que cada proyecto trae para las IAs: cuáles hay, qué dicen, quién los lee y cuántas veces. Nunca los
//! cambia. Lo que dicen no vale hasta que la persona lo enciende. Ver el ADR 0040.

mod buscar;
mod directo;
mod interprete;
mod repositorio;

use buscar::{Hallado, MAXIMO, Vista, clase, leer, relativa};
use contratos::agentes::{Agentes, ErrorAgentes};
use contratos::consumo::{Consumos, Medicion};
use contratos::cuotas::Cuotas;
use contratos::instrucciones::*;
use contratos::motores::{Consumo, Decision, ErrorMotor, EventoMotor, Ia, Motor, Pedido};
use contratos::permisos::{ClaseRegla, ErrorPermisos, Modo, Permisos};
use contratos::proyectos::{ErrorProyectos, Proyecto, Proyectos};
use contratos::reparto::Tarea;
use interprete::PorLeer;
use nucleo::{Base, ErrorBase, ahora, crear_carpeta, ruta_real, tapar};
use repositorio::{Fila, Leido, Nueva, numero};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const PASO: Duration = Duration::from_millis(100);
/// Más, y la CLI se quedó colgada.
const PLAZO: Duration = Duration::from_secs(5 * 60);
/// Lo que se le da a una IA al empezar.
const DADO: usize = 16 * 1024;
const FRENO: usize = 120;
/// En `consumo`, donde un hilo de verdad nunca es cero.
const SIN_HILO: i64 = 0;

/// Lo que este módulo pide a los demás.
#[derive(Clone)]
pub struct Piezas {
    pub proyectos: Arc<dyn Proyectos>,
    pub permisos: Arc<dyn Permisos>,
    pub agentes: Arc<dyn Agentes>,
    pub cuotas: Arc<dyn Cuotas>,
    pub consumo: Arc<dyn Consumos>,
    pub motores: Vec<Arc<dyn Motor>>,
}

pub struct ModuloInstrucciones {
    base: Base,
    piezas: Piezas,
    /// Donde trabaja la IA que interpreta: siempre vacía.
    aparte: PathBuf,
    /// Por proyecto, la que interpreta y su señal de detenerse.
    en_marcha: Mutex<HashMap<i64, (Ia, Arc<AtomicBool>)>>,
}

type R<T> = Result<T, ErrorInstrucciones>;

fn de_base(error: ErrorBase) -> ErrorInstrucciones {
    ErrorInstrucciones::Base(error.to_string())
}

/// FNV-1a: igual en cualquier versión de la app. Solo dice si algo cambió; no protege de nadie.
fn huella(texto: &str) -> u64 {
    texto.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// Palabras que sirven para reconocer un comando o una ruta. Dos letras aparecerían en todo.
fn freno_util(texto: &str) -> Option<String> {
    let texto = texto.trim();
    let letras = texto.chars().filter(|c| c.is_alphanumeric()).count();
    (letras >= 3 && texto.chars().count() <= FRENO && tapar(texto) == texto).then(|| texto.into())
}

/// Quita a la que interpreta por la vía que sea.
struct Turno<'a>(&'a ModuloInstrucciones, i64);

impl Drop for Turno<'_> {
    fn drop(&mut self) {
        self.0.en_marcha().remove(&self.1);
    }
}

/// Lo que hay ahora en un repositorio.
struct Repo {
    raiz: PathBuf,
    hallados: Vec<Hallado>,
    /// El texto de los que se entienden, por su ruta.
    textos: HashMap<String, String>,
}

impl ModuloInstrucciones {
    pub fn abrir(base: Base, datos: &Path, piezas: Piezas) -> R<Self> {
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self { base, piezas, aparte: datos.join("interpretar"), en_marcha: Mutex::default() })
    }

    fn en_marcha(&self) -> MutexGuard<'_, HashMap<i64, (Ia, Arc<AtomicBool>)>> {
        self.en_marcha.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn proyecto(&self, id: i64) -> R<Proyecto> {
        self.piezas.proyectos.obtener(id).map_err(|e| match e {
            ErrorProyectos::NoExiste => ErrorInstrucciones::NoExiste,
            otro => ErrorInstrucciones::Base(format!("{otro:?}")),
        })
    }

    /// Mira las carpetas y guarda lo que se entiende sin IA.
    fn repos(&self, proyecto: &Proyecto) -> R<Vec<Repo>> {
        let mut repos = Vec::new();
        for raiz in proyecto.repositorios() {
            // Cambiada por un enlace, sería otra carpeta.
            if !ruta_real(raiz).is_ok_and(|r| r == raiz) {
                continue;
            }
            let hallados = buscar::buscar(raiz);
            let entiende = |h: &&Hallado| !matches!(h.clase, ClaseDeArchivo::Skill | ClaseDeArchivo::Conectores);
            let textos: HashMap<String, String> =
                hallados.iter().filter(entiende).filter_map(|h| Some((h.ruta.clone(), leer(raiz, &h.ruta)?))).collect();
            let directas = directas(&hallados, &textos);
            let nuevas: Vec<Nueva> = directas.iter().map(|(archivo, que, cita)| Nueva { archivo, que, cita }).collect();
            repositorio::sumar_directas(&self.base, proyecto.id, raiz, &nuevas).map_err(de_base)?;
            repos.push(Repo { raiz: raiz.into(), hallados, textos });
        }
        Ok(repos)
    }

    /// Los que faltan por interpretar, hasta lo que cabe en un mensaje.
    fn faltan(&self, proyecto: i64, repo: &Repo) -> R<Vec<PorLeer>> {
        let huellas = repositorio::huellas(&self.base, proyecto, &repo.raiz).map_err(de_base)?;
        let (mut faltan, mut suma, mut vistos) = (Vec::new(), 0, Vec::new());
        for h in &repo.hallados {
            // `CLAUDE.md` puede ser un enlace a `AGENTS.md`: es el mismo.
            if estado(h, repo, &huellas).is_some_and(|e| e != EstadoDeArchivo::Interpretado)
                && !vistos.contains(&&h.real)
            {
                suma += h.bytes;
                if suma > interprete::TOPE {
                    break;
                }
                vistos.push(&h.real);
                faltan.push(PorLeer { ruta: h.ruta.clone(), texto: repo.textos[&h.ruta].clone() });
            }
        }
        Ok(faltan)
    }

    fn archivos(&self, proyecto: &Proyecto, repo: &Repo) -> R<Vec<ArchivoDeIa>> {
        let huellas = repositorio::huellas(&self.base, proyecto.id, &repo.raiz).map_err(de_base)?;
        let cuentas = repositorio::cuentas(&self.base, proyecto.id, &repo.raiz).map_err(de_base)?;
        let vista = Vista::de(&repo.raiz).con(self.manda(proyecto.id));
        let lector = |ia: Ia, ruta: &str| {
            let suyas = || cuentas.iter().filter(|c| c.ruta == ruta && c.ia == ia.to_string());
            let veces = |como| suyas().find(|c| c.como == numero(como)).map_or(0, |c| c.veces);
            let informa = self.piezas.motores.iter().any(|m| m.ia() == ia && m.dice_que_carga());
            Lector {
                ia,
                carga: vista.carga(ia, ruta),
                solas: informa.then(|| veces(Como::Sola)),
                abiertas: veces(Como::Abierta),
                entregadas: veces(Como::Entregada),
                ultima: suyas().map(|c| c.ultima).max(),
            }
        };
        let archivo = |h: &Hallado| ArchivoDeIa {
            repositorio: repo.raiz.clone(),
            ruta: h.ruta.clone(),
            clase: h.clase,
            bytes: h.bytes,
            estado: estado(h, repo, &huellas).unwrap_or(if h.clase == ClaseDeArchivo::Instrucciones {
                EstadoDeArchivo::MuyGrande
            } else {
                EstadoDeArchivo::SinIa
            }),
            lectores: if h.clase == ClaseDeArchivo::Instrucciones {
                proyecto.reglas.ias.iter().map(|ia| lector(*ia, &h.ruta)).collect()
            } else {
                Vec::new()
            },
        };
        Ok(repo.hallados.iter().map(archivo).collect())
    }

    /// Como están ahora: la persona pudo quitar la regla o el agente desde su pantalla.
    fn propuestas(&self, proyecto: i64, repos: &[Repo]) -> R<Vec<Propuesta>> {
        let filas = repositorio::propuestas(&self.base, proyecto).map_err(de_base)?;
        if filas.is_empty() {
            return Ok(Vec::new());
        }
        let reglas = self.piezas.permisos.reglas(proyecto).map_err(|e| ErrorInstrucciones::Base(format!("{e:?}")))?;
        let agentes = self.piezas.agentes.todos(proyecto).map_err(|e| ErrorInstrucciones::Base(format!("{e:?}")))?;
        let hay = |clase, texto: &str| reglas.iter().any(|r| r.clase == clase && r.texto == texto);
        let mut lista = Vec::new();
        for f in filas {
            let vigente = match &f.que {
                QueDice::Instruccion { .. } | QueDice::Bloqueo { freno: None, .. } => true,
                QueDice::Bloqueo { freno: Some(freno), .. } => hay(ClaseRegla::Freno, freno),
                QueDice::Permiso { comando } => hay(ClaseRegla::Permiso, comando),
                QueDice::Agente(_) => agentes.iter().any(|a| Some(a.id) == f.enlace && a.encendido),
            };
            let encendida = f.encendida && vigente;
            let vieja = !sigue(&f, repos);
            // Una que nadie encendió y el archivo ya no dice no le sirve a nadie.
            if vieja && !encendida {
                continue;
            }
            lista.push(Propuesta {
                id: f.id,
                proyecto,
                repositorio: f.repositorio.into(),
                archivo: f.archivo,
                que: f.que,
                cita: f.cita,
                encendida,
                vieja,
            });
        }
        Ok(lista)
    }

    /// Lleva el mensaje y devuelve lo que contestó. Todo lo que pida se niega: no le hace falta nada.
    fn preguntar(
        &self,
        motor: &dyn Motor,
        proyecto: i64,
        carpeta: PathBuf,
        mensaje: String,
        parar: &AtomicBool,
        gastado: &mut Vec<Consumo>,
    ) -> R<String> {
        let de_motor = |e: ErrorMotor| match e {
            ErrorMotor::SinSesion => ErrorInstrucciones::SinSesion,
            otro => ErrorInstrucciones::Fallo(otro.to_string()),
        };
        let pedido = Pedido {
            // Trabaja con el mismo bloqueo que las demás de ese proyecto.
            proyecto: Some(proyecto),
            carpeta,
            mensaje,
            modo: Modo::Plan,
            modelo: None,
            esfuerzo: None,
            sesion_previa: None,
            ayudantes: None,

            filtro: None,
            skills: Vec::new(),
            ofrecidas: Vec::new(),
            de_cuenta: Vec::new(),
            sin_archivos: false,
            lecturas: Vec::new(),
            imagenes: Vec::new(),
            formato: Some(interprete::ESQUEMA.into()),
            revisor: None,
        };
        let mut sesion = motor.iniciar(pedido).map_err(de_motor)?;
        let (desde, mut texto, mut con_formato) = (Instant::now(), String::new(), None);
        loop {
            if parar.load(Ordering::SeqCst) {
                let _ = sesion.interrumpir();
                return Err(ErrorInstrucciones::Detenida);
            }
            if desde.elapsed() > PLAZO {
                return Err(ErrorInstrucciones::Fallo("La IA tardó más de 5 minutos".into()));
            }
            match sesion.siguiente(PASO).map_err(de_motor)? {
                None => {}
                Some(EventoMotor::Permiso(p)) => {
                    let motivo = "Aquí no se usa ninguna herramienta. Contesta solo con el JSON.".into();
                    match sesion.responder(&p.id, Decision::Negar { motivo }) {
                        Ok(()) | Err(ErrorMotor::PermisoVencido) => {}
                        Err(e) => return Err(de_motor(e)),
                    }
                }
                Some(EventoMotor::Texto(t)) if texto.len() < 256 * 1024 => texto.push_str(&t),
                Some(EventoMotor::ConFormato(json)) => con_formato = Some(json),
                Some(EventoMotor::Consumo(c)) => gastado.push(c),
                Some(EventoMotor::Cuota(ventanas)) => _ = self.piezas.cuotas.anotar(motor.ia(), &ventanas),
                Some(EventoMotor::Limite { reinicio, .. }) => {
                    let hasta = self.piezas.cuotas.anotar_limite(motor.ia(), reinicio).ok().flatten();
                    return Err(ErrorInstrucciones::SinCuota(hasta));
                }
                Some(EventoMotor::Error(detalle)) => return Err(ErrorInstrucciones::Fallo(tapar(&detalle))),
                Some(EventoMotor::Fin) => return Ok(con_formato.unwrap_or(texto)),
                Some(_) => {}
            }
        }
    }

    /// Se mide como cualquier mensaje, sin hilo. Que no se pueda anotar no pierde lo interpretado.
    fn medir(&self, proyecto: i64, ia: Ia, inicio: i64, tokens: Vec<Consumo>) {
        let Ok(corrida) = repositorio::corrida(&self.base, proyecto) else { return };
        let _ = self.piezas.consumo.anotar(&Medicion {
            // Los turnos de verdad son positivos.
            turno: -corrida,
            hilo: SIN_HILO,
            proyecto,
            ia,
            modelo: None,
            esfuerzo: None,
            modo: Modo::Plan,
            tarea: Some(Tarea::Otra),
            inicio,
            fin: ahora(),
            primer_texto: None,
            espera_permiso: 0,
            espera_cuota: 0,
            tokens,
            // Se le niega toda herramienta.
            usos: Some(Vec::new()),
        });
    }

    fn guardar(&self, proyecto: i64, repo: &Repo, leidos: &[PorLeer], hallazgos: &[interprete::Hallazgo]) -> R<()> {
        let filas = repositorio::propuestas(&self.base, proyecto).map_err(de_base)?;
        let suyas: Vec<&Fila> = filas
            .iter()
            .filter(|f| f.interpretada && Path::new(&f.repositorio) == repo.raiz)
            .filter(|f| leidos.iter().any(|l| l.ruta == f.archivo))
            .collect();
        let sigue = |f: &&&Fila| leidos.iter().any(|l| l.ruta == f.archivo && interprete::dice(&l.texto, &f.cita));
        let sobran: Vec<i64> = suyas.iter().filter(|f| !sigue(f)).map(|f| f.id).collect();
        // Con otras palabras, la IA repetiría lo que ya estaba.
        let ya = |h: &&interprete::Hallazgo| {
            let igual = |f: &&Fila| {
                f.archivo == h.ruta
                    && f.cita == h.cita
                    && std::mem::discriminant(&f.que) == std::mem::discriminant(&h.que)
            };
            suyas.iter().any(igual)
        };
        let nuevas: Vec<Nueva> = hallazgos
            .iter()
            .filter(|h| !ya(h))
            .map(|h| Nueva { archivo: &h.ruta, que: &h.que, cita: &h.cita })
            .collect();
        // Los que son el mismo archivo con otro nombre también quedan interpretados.
        let reales: Vec<&PathBuf> =
            repo.hallados.iter().filter(|h| leidos.iter().any(|l| l.ruta == h.ruta)).map(|h| &h.real).collect();
        let mismos = repo.hallados.iter().filter(|h| reales.contains(&&h.real));
        let archivos: Vec<(String, i64)> =
            mismos.filter_map(|h| Some((h.ruta.clone(), huella(repo.textos.get(&h.ruta)?).cast_signed()))).collect();
        repositorio::guardar_interpretado(&self.base, proyecto, &repo.raiz, &archivos, &nuevas, &sobran)
            .map_err(de_base)
    }
}

/// Lo que dicen los agentes y los ajustes, sin preguntar a ninguna IA.
fn directas(hallados: &[Hallado], textos: &HashMap<String, String>) -> Vec<(String, QueDice, String)> {
    let suyas = |h: &Hallado| -> Vec<(String, QueDice, String)> {
        let dichas = textos.get(&h.ruta).map(|texto| directo::entender(&h.ruta, h.clase, texto)).unwrap_or_default();
        dichas.into_iter().map(|(que, cita)| (h.ruta.clone(), que, cita)).collect()
    };
    // Con un secreto dentro no se guarda ni se enseña.
    let limpia = |(_, que, _): &(String, QueDice, String)| serde_json::to_string(que).is_ok_and(|t| tapar(&t) == t);
    hallados.iter().flat_map(suyas).filter(limpia).collect()
}

/// `None`: no son instrucciones, o no se puede leer entero.
fn estado(h: &Hallado, repo: &Repo, huellas: &[(String, i64)]) -> Option<EstadoDeArchivo> {
    let texto = repo.textos.get(&h.ruta).filter(|_| h.clase == ClaseDeArchivo::Instrucciones)?;
    if h.bytes > interprete::TOPE.min(MAXIMO) {
        return None;
    }
    Some(match huellas.iter().find(|(ruta, _)| *ruta == h.ruta) {
        None => EstadoDeArchivo::Nuevo,
        Some((_, antes)) if *antes == huella(texto).cast_signed() => EstadoDeArchivo::Interpretado,
        Some(_) => EstadoDeArchivo::Cambio,
    })
}

/// El archivo sigue diciendo eso.
fn sigue(f: &Fila, repos: &[Repo]) -> bool {
    let Some(repo) = repos.iter().find(|r| r.raiz == Path::new(&f.repositorio)) else { return false };
    let (Some(texto), Some(h)) = (repo.textos.get(&f.archivo), repo.hallados.iter().find(|h| h.ruta == f.archivo))
    else {
        return false;
    };
    if f.interpretada {
        interprete::dice(texto, &f.cita)
    } else {
        directo::entender(&h.ruta, h.clase, texto).iter().any(|(que, _)| *que == f.que)
    }
}

fn de_permisos(error: ErrorPermisos) -> ErrorInstrucciones {
    match error {
        ErrorPermisos::NoRecordable => ErrorInstrucciones::NoRecordable,
        ErrorPermisos::MuyLargo => ErrorInstrucciones::MuyLargo,
        otro => ErrorInstrucciones::Fallo(format!("{otro:?}")),
    }
}

/// Lo encendido que esa IA no carga sola.
fn dado(filas: impl Iterator<Item = Fila>, vista: &Vista, ia: Ia) -> Option<Dado> {
    let mut grupos: Vec<(String, Vec<String>)> = Vec::new();
    for f in filas.filter(|f| f.encendida) {
        let texto = match f.que {
            QueDice::Instruccion { texto } => texto,
            QueDice::Bloqueo { texto, .. } => format!("Prohibido sin permiso de la persona: {texto}"),
            QueDice::Permiso { .. } | QueDice::Agente(_) => continue,
        };
        // Quien ya carga el archivo no lo recibe dos veces. Los ajustes de Claude Code los aplica él.
        let suyo = ia == Ia::Claude && clase(&f.archivo) == Some(ClaseDeArchivo::Permisos);
        if suyo || vista.carga(ia, &f.archivo) != Carga::No {
            continue;
        }
        match grupos.iter_mut().find(|(archivo, _)| *archivo == f.archivo) {
            Some((_, textos)) => textos.push(texto),
            None => grupos.push((f.archivo, vec![texto])),
        }
    }
    if grupos.is_empty() {
        return None;
    }
    let mut texto = String::from(
        "Lo que la persona aprobó de los archivos de instrucciones de este proyecto. Respétalo. Lo de una \
         subcarpeta vale al trabajar en ella. Si un archivo del proyecto dice lo contrario, vale esta lista. \
         Reemplaza cualquier otra que hayas recibido:\n",
    );
    let mut archivos = Vec::new();
    'todo: for (archivo, textos) in grupos {
        texto += &format!("De {archivo}:\n");
        archivos.push(archivo);
        for t in textos {
            if texto.len() + t.len() > DADO {
                texto += "Hay más, que no cupo: lee esos archivos.\n";
                break 'todo;
            }
            texto += &format!("- {t}\n");
        }
    }
    Some(Dado { texto, archivos })
}

fn de_agentes(error: ErrorAgentes) -> ErrorInstrucciones {
    match error {
        ErrorAgentes::YaEsta => ErrorInstrucciones::YaEsta,
        ErrorAgentes::MuyLargo => ErrorInstrucciones::MuyLargo,
        otro => ErrorInstrucciones::Fallo(format!("{otro:?}")),
    }
}

impl Instrucciones for ModuloInstrucciones {
    fn del_proyecto(&self, id: i64) -> R<DelProyecto> {
        let proyecto = self.proyecto(id)?;
        let repos = self.repos(&proyecto)?;
        let (mut archivos, mut faltan) = (Vec::new(), Vec::new());
        for repo in &repos {
            archivos.extend(self.archivos(&proyecto, repo)?);
            // De un repositorio a la vez: un mensaje por cada uno.
            if faltan.is_empty() {
                faltan = self.faltan(id, repo)?;
            }
        }
        // Unos cuatro bytes por token. La CLI suma lo suyo, que Malacate no ve.
        let tokens = if faltan.is_empty() { 0 } else { interprete::mensaje(&faltan).len().div_ceil(4) };
        Ok(DelProyecto {
            manda: self.manda(id),
            archivos,
            propuestas: self.propuestas(id, &repos)?,
            por_interpretar: faltan.into_iter().map(|f| f.ruta).collect(),
            tokens: tokens.try_into().unwrap_or(u32::MAX),
            dijo_no: repositorio::dijo_no(&self.base, id).map_err(de_base)?,
            en_marcha: self.en_marcha().get(&id).map(|(ia, _)| *ia),
        })
    }

    fn interpretar(&self, id: i64, ia: Ia) -> R<()> {
        let proyecto = self.proyecto(id)?;
        let motor = self
            .piezas
            .motores
            .iter()
            .find(|m| m.ia() == ia && m.modos().contains(&Modo::Plan) && m.puede_en(id).is_ok());
        let motor = motor.filter(|_| proyecto.reglas.ias.contains(&ia)).ok_or(ErrorInstrucciones::IaNoPermitida)?;
        if let Some(hasta) = self.piezas.cuotas.agotada(ia).ok().flatten() {
            return Err(ErrorInstrucciones::SinCuota(Some(hasta)));
        }
        let parar = Arc::new(AtomicBool::new(false));
        {
            let mut en_marcha = self.en_marcha();
            if en_marcha.contains_key(&id) {
                return Err(ErrorInstrucciones::EnMarcha);
            }
            en_marcha.insert(id, (ia, parar.clone()));
        }
        let _turno = Turno(self, id);
        let mut elegido = None;
        for repo in self.repos(&proyecto)? {
            let faltan = self.faltan(id, &repo)?;
            if !faltan.is_empty() {
                elegido = Some((repo, faltan));
                break;
            }
        }
        let (repo, faltan) = elegido.ok_or(ErrorInstrucciones::NadaQueInterpretar)?;
        // Es de Malacate y aquí no se guarda nada.
        let carpeta = self.aparte.join(id.to_string());
        let _ = std::fs::remove_dir_all(&carpeta);
        let lista = crear_carpeta(&carpeta).and_then(|()| ruta_real(&carpeta));
        let carpeta = lista.map_err(|e| ErrorInstrucciones::Base(e.to_string()))?;
        let (inicio, mut gastado) = (ahora(), Vec::new());
        let dicho = self.preguntar(&**motor, id, carpeta, interprete::mensaje(&faltan), &parar, &mut gastado);
        if dicho.is_ok() || !gastado.is_empty() {
            self.medir(id, ia, inicio, gastado);
        }
        let dicho = dicho?;
        let _ = self.piezas.cuotas.quitar_limite(ia);
        let hallazgos = interprete::leer(&dicho, &faltan).ok_or(ErrorInstrucciones::NoSeEntendio)?;
        self.guardar(id, &repo, &faltan, &hallazgos)?;
        self.decir_no(id, false)
    }

    fn detener(&self, proyecto: i64) {
        if let Some((_, parar)) = self.en_marcha().get(&proyecto) {
            parar.store(true, Ordering::SeqCst);
        }
    }

    fn decir_no(&self, proyecto: i64, no: bool) -> R<()> {
        repositorio::decir_no(&self.base, proyecto, no).map_err(de_base)
    }

    fn mandar(&self, proyecto: i64, manda: Manda) -> R<()> {
        repositorio::mandar(&self.base, proyecto, manda == Manda::Encendido).map_err(de_base)
    }

    fn manda(&self, proyecto: i64) -> Manda {
        match repositorio::solo_encendido(&self.base, proyecto) {
            Ok(true) => Manda::Encendido,
            _ => Manda::Archivos,
        }
    }

    fn traer_agente(&self, proyecto: i64, nombre: &str, ruta: &Path, texto: &str) -> R<()> {
        let entendido = directo::agente(&ruta.to_string_lossy().replace('\\', "/"), texto);
        let mut ficha = entendido.ok_or(ErrorInstrucciones::NoSeEntendio)?;
        ficha.nombre = nombre.chars().take(directo::NOMBRE).collect();
        self.piezas.agentes.crear(proyecto, &ficha).map(drop).map_err(de_agentes)
    }

    fn encender(&self, id: i64, encendida: bool) -> R<()> {
        let f = repositorio::propuesta(&self.base, id).map_err(de_base)?.ok_or(ErrorInstrucciones::NoExiste)?;
        let Piezas { permisos, agentes, .. } = &self.piezas;
        let enlace = match (&f.que, encendida) {
            (QueDice::Bloqueo { freno: Some(freno), .. }, true) => match permisos.agregar_freno(f.proyecto, freno) {
                Ok(regla) => Some(regla.id),
                // Lo puso la persona: al apagar este, el suyo se queda.
                Err(ErrorPermisos::YaEsta) => f.enlace,
                Err(e) => return Err(de_permisos(e)),
            },
            (QueDice::Permiso { comando }, true) => {
                match permisos.permitir_comando(f.proyecto, Path::new(&f.repositorio), comando) {
                    Ok(regla) => Some(regla.id),
                    Err(ErrorPermisos::YaEsta) => return Err(ErrorInstrucciones::YaProcede),
                    Err(e) => return Err(de_permisos(e)),
                }
            }
            (QueDice::Bloqueo { .. } | QueDice::Permiso { .. }, false) => {
                if let Some(regla) = f.enlace {
                    match permisos.quitar_regla(regla) {
                        Ok(()) | Err(ErrorPermisos::NoExiste) => {}
                        Err(e) => return Err(de_permisos(e)),
                    }
                }
                None
            }
            (QueDice::Agente(ficha), true) => match f.enlace.map(|a| agentes.encender(a, true)) {
                Some(Ok(agente)) => Some(agente.id),
                // Nunca se sumó, o la persona lo quitó.
                None | Some(Err(ErrorAgentes::NoExiste)) => {
                    Some(agentes.crear(f.proyecto, ficha).map_err(de_agentes)?.id)
                }
                Some(Err(e)) => return Err(de_agentes(e)),
            },
            (QueDice::Agente(_), false) => {
                match f.enlace.map(|a| agentes.encender(a, false)) {
                    None | Some(Ok(_) | Err(ErrorAgentes::NoExiste)) => {}
                    Some(Err(e)) => return Err(de_agentes(e)),
                }
                f.enlace
            }
            _ => None,
        };
        repositorio::encender(&self.base, id, encendida, enlace).map_err(de_base)
    }

    fn para(&self, sitio: &Sitio, ia: Ia) -> Option<Dado> {
        let filas = repositorio::propuestas(&self.base, sitio.proyecto).ok()?;
        let vista = Vista::de(&sitio.carpeta).con(self.manda(sitio.proyecto));
        dado(filas.into_iter().filter(|f| Path::new(&f.repositorio) == sitio.repositorio), &vista, ia)
    }

    fn anotar(&self, lectura: &Lectura) {
        let Lectura { sitio, turno, ia, rutas, como } = *lectura;
        let vista = Vista::de(&sitio.carpeta);
        let suya = |ruta: &PathBuf| {
            let entera = sitio.carpeta.join(ruta);
            // La CLI puede nombrar la carpeta por un enlace.
            let ruta =
                relativa(&sitio.carpeta, &entera).or_else(|| relativa(&sitio.carpeta, &ruta_real(&entera).ok()?))?;
            let cuenta = como != Como::Abierta || clase(&ruta).is_some() || vista.importa(&ruta);
            cuenta.then_some(ruta)
        };
        let rutas: Vec<String> = rutas.iter().filter_map(suya).collect();
        let leido =
            Leido { proyecto: sitio.proyecto, repositorio: &sitio.repositorio, ia, turno, como, cuando: ahora() };
        // Perder una cuenta no detiene el trabajo.
        let _ = repositorio::anotar(&self.base, &leido, &rutas);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn fila(archivo: &str, texto: &str, encendida: bool) -> Fila {
        Fila {
            id: 1,
            proyecto: 1,
            repositorio: String::new(),
            archivo: archivo.into(),
            que: QueDice::Instruccion { texto: texto.into() },
            cita: String::new(),
            interpretada: true,
            encendida,
            enlace: None,
        }
    }

    #[test]
    fn rf_121_con_solo_lo_encendido_claude_recibe_eso_y_no_su_archivo() {
        let carpeta = tempfile::tempdir().unwrap();
        for archivo in ["CLAUDE.md", "AGENTS.md"] {
            std::fs::write(carpeta.path().join(archivo), "Usa pnpm").unwrap();
        }
        let da = |ia, manda| {
            let vista = Vista::de(carpeta.path()).con(manda);
            let filas = [fila("CLAUDE.md", "Usa pnpm", true), fila("CLAUDE.md", "Habla en inglés", false)];
            dado(filas.into_iter().chain([fila("AGENTS.md", "Corre las pruebas", true)]), &vista, ia)
        };
        // De fábrica carga su archivo completo: solo le falta lo de otro.
        let completo = da(Ia::Claude, Manda::Archivos).unwrap();
        assert_eq!(completo.archivos, ["AGENTS.md"]);
        assert!(completo.texto.contains("dice lo contrario, vale esta lista"));
        let solo = da(Ia::Claude, Manda::Encendido).unwrap();
        assert_eq!(solo.archivos, ["CLAUDE.md", "AGENTS.md"]);
        assert!(solo.texto.contains("Usa pnpm") && !solo.texto.contains("inglés"));
        // Copilot los carga los dos y Antigravity el suyo, y no hay cómo quitárselos.
        assert_eq!(da(Ia::Copilot, Manda::Encendido), None);
        assert_eq!(da(Ia::Antigravity, Manda::Encendido).unwrap().archivos, ["CLAUDE.md"]);
        // Codex no carga ninguno del proyecto: le da igual.
        assert_eq!(da(Ia::Codex, Manda::Archivos), da(Ia::Codex, Manda::Encendido));
    }
}
