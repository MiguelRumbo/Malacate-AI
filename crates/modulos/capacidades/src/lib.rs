//! Conectores y skills que se configuran una vez y usa la IA que la persona elija. Ver el ADR 0027.

mod cliente;
mod equipo;
mod repositorio;
mod skills;
mod web;

pub use equipo::Lugares;

use cliente::{Cliente, Encierro};
use contratos::aislamiento::{Aislamiento, Nivel};
use contratos::capacidades::*;
use contratos::delegacion::Dicho;
use contratos::motores::Ia;
use contratos::permisos::{Modo, Permisos};
use nucleo::{Base, ErrorBase, tapar};
use repositorio::{Fila, FilaSkill};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const NOMBRE: usize = 40;
const PARA_QUE: usize = 120;
const ARGUMENTOS: usize = 40;
const LARGO: usize = 1_000;
const VARIABLES: usize = 20;
/// Las CLIs anteponen `mcp__malacate__` y no aceptan más de 64.
const CLAVE: usize = 48;
const DEL_CONECTOR: usize = 16;
/// Lo que se cuenta de cada herramienta: va en cada conversación.
const DETALLE: usize = 1_000;

/// Una herramienta tal como la describió su conector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Definicion {
    nombre: String,
    detalle: String,
    entrada: String,
}

/// Un conector dentro de un turno.
#[derive(Default)]
struct Lugar {
    /// Uno solo lo abre; los demás esperan aquí. `true`: ya se presentó.
    listo: Mutex<bool>,
    cliente: Mutex<Option<Arc<Cliente>>>,
    cerrado: AtomicBool,
}

impl Lugar {
    fn cerrar(&self) {
        self.cerrado.store(true, Ordering::SeqCst);
        if let Some(cliente) = candado(&self.cliente).take() {
            cliente.cerrar();
        }
    }
}

/// Lo que se le dio a una IA. Dura lo que su turno.
#[derive(Default)]
struct Turno {
    proyecto: i64,
    ofrecidas: HashMap<String, (i64, Definicion)>,
    lugares: HashMap<i64, Arc<Lugar>>,
}

pub struct ModuloCapacidades {
    base: Base,
    permisos: Arc<dyn Permisos>,
    aislamiento: Arc<dyn Aislamiento>,
    datos: PathBuf,
    lugares: Lugares,
    turnos: Mutex<HashMap<i64, Turno>>,
    /// Los de cada cuenta, como los dijo su CLI.
    complementos: Mutex<HashMap<Ia, Vec<Complemento>>>,
}

fn candado<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn de_base(error: ErrorBase) -> ErrorCapacidades {
    ErrorCapacidades::Base(error.to_string())
}

fn una_linea(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Letras y números en minúscula: con esto se comparan los nombres y se arma la clave que ve la IA.
fn llano(nombre: &str) -> String {
    let nombre = nombre.to_lowercase();
    let letras = nombre.chars().map(|c| match c {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' | 'ü' => 'u',
        'ñ' => 'n',
        c if c.is_ascii_alphanumeric() => c,
        _ => '_',
    });
    let partes: String = letras.collect();
    partes.split('_').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("_")
}

/// Lo que la persona aprueba. El nombre y para qué sirve pueden cambiar sin volver a preguntar.
fn lo_que_abre(ficha: &FichaConector) -> String {
    serde_json::json!([ficha.programa, ficha.argumentos, ficha.variables]).to_string()
}

/// La ficha como se puede guardar.
pub(crate) fn ficha_valida(ficha: &FichaConector) -> Result<FichaConector, ErrorCapacidades> {
    use ErrorCapacidades as E;
    let (nombre, para_que) = (una_linea(&ficha.nombre), una_linea(&ficha.para_que));
    if nombre.is_empty() {
        return Err(E::NombreVacio);
    }
    // La diagonal separa al conector de su herramienta en los permisos.
    if llano(&nombre).is_empty() || nombre.contains(['/', '\\']) || nombre.chars().any(char::is_control) {
        return Err(E::NombreInvalido);
    }
    let programa = ficha.programa.trim().to_string();
    let raro = |t: &str| t.chars().any(char::is_control);
    let direccion = web::es_direccion(&programa);
    if direccion && !(web::se_puede(&programa) && ficha.argumentos.is_empty()) {
        return Err(E::DireccionInvalida);
    }
    let suelto = !programa.contains(['/', '\\']) && !programa.contains(char::is_whitespace);
    if programa.is_empty()
        || raro(&programa)
        || programa.starts_with('-')
        || !(suelto || direccion || Path::new(&programa).is_absolute())
    {
        return Err(E::ProgramaInvalido);
    }
    if ficha.argumentos.iter().any(|a| raro(a)) {
        return Err(E::ProgramaInvalido);
    }
    let mut variables: Vec<String> = Vec::new();
    for variable in ficha.variables.iter().map(|v| v.trim()).filter(|v| !v.is_empty()) {
        // Una llave como `ghp_…` tiene forma de nombre.
        if tapar(variable) != variable {
            return Err(E::ConSecreto);
        }
        let empieza = variable.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
        if !empieza || !variable.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            // Lo de después del igual puede ser la clave: no se repite.
            let antes = variable.split('=').next().unwrap_or_default();
            return Err(E::VariableInvalida(antes.chars().take(NOMBRE).collect()));
        }
        if !variables.iter().any(|v| v == variable) {
            variables.push(variable.into());
        }
    }
    // La clave va en una sola cabecera.
    if direccion && variables.len() > 1 {
        return Err(E::DireccionInvalida);
    }
    let largos = ficha.argumentos.iter().chain([&programa]).chain(&variables).any(|a| a.chars().count() > LARGO);
    let muchos = ficha.argumentos.len() > ARGUMENTOS || variables.len() > VARIABLES;
    if largos || muchos || nombre.chars().count() > NOMBRE || para_que.chars().count() > PARA_QUE {
        return Err(E::MuyLargo);
    }
    // Juntos: «--token» y su valor son dos argumentos.
    let argumentos = ficha.argumentos.clone();
    let junto = [&nombre, &para_que, &programa, &argumentos.join(" ")].map(String::as_str).join("\n");
    let clave_suelta = argumentos.windows(2).any(|p| lleva_clave(&p[0]) && !p[1].starts_with('-'));
    let en_la_direccion = direccion && web::datos(&programa).any(lleva_clave);
    if tapar(&junto) != junto || clave_suelta || en_la_direccion {
        return Err(E::ConSecreto);
    }
    Ok(FichaConector { nombre, para_que, programa, argumentos, variables })
}

/// `--token algo`: el argumento que sigue sería la clave, a la vista de cualquier programa del equipo.
fn lleva_clave(bandera: &str) -> bool {
    let bandera = bandera.trim_start_matches('-').to_lowercase().replace('_', "-");
    let nombres =
        ["token", "api-key", "apikey", "key", "secret", "password", "access-token", "auth-token", "client-secret"];
    nombres.contains(&bandera.as_str())
}

impl ModuloCapacidades {
    pub fn abrir(
        base: Base,
        permisos: Arc<dyn Permisos>,
        aislamiento: Arc<dyn Aislamiento>,
        datos: &Path,
        lugares: Lugares,
    ) -> Result<Self, ErrorCapacidades> {
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self {
            base,
            permisos,
            aislamiento,
            datos: datos.into(),
            lugares,
            turnos: Mutex::default(),
            complementos: Mutex::default(),
        })
    }

    fn fila(&self, id: i64) -> Result<Fila, ErrorCapacidades> {
        repositorio::conector(&self.base, id).map_err(de_base)?.ok_or(ErrorCapacidades::NoExiste)
    }

    fn encendido(fila: &Fila) -> bool {
        fila.aprobada.as_deref() == Some(&lo_que_abre(&fila.ficha))
    }

    fn revisar(&self, ficha: &FichaConector, suyo: Option<i64>) -> Result<FichaConector, ErrorCapacidades> {
        let ficha = ficha_valida(ficha)?;
        let igual = |f: &Fila| Some(f.id) != suyo && llano(&f.ficha.nombre) == llano(&ficha.nombre);
        if repositorio::conectores(&self.base).map_err(de_base)?.iter().any(igual) {
            return Err(ErrorCapacidades::YaEsta);
        }
        Ok(ficha)
    }

    fn olvidar(&self, conector: &str, cuales: Option<&[String]>) -> Result<(), ErrorCapacidades> {
        self.permisos.olvidar(conector, cuales).map_err(|e| ErrorCapacidades::Base(format!("{e:?}")))
    }

    /// Lo que ya estuviera abierto en algún turno deja de contestar.
    fn cortar(&self, id: i64) {
        let abiertos: Vec<Arc<Lugar>> =
            candado(&self.turnos).values_mut().filter_map(|t| t.lugares.remove(&id)).collect();
        abiertos.iter().for_each(|l| l.cerrar());
    }

    fn carpeta_de(&self, id: i64) -> PathBuf {
        self.datos.join("conectores").join(id.to_string())
    }

    fn carpeta_de_skill(&self, id: i64) -> PathBuf {
        self.datos.join("skills").join(id.to_string())
    }

    /// Anota lo que ofrece hoy. Lo que cambió o ya no está pierde el permiso que tuviera.
    fn anotar(&self, fila: &Fila, nuevas: &[Definicion]) -> Result<(), ErrorCapacidades> {
        let cambiadas: Vec<String> =
            fila.herramientas.iter().filter(|h| !nuevas.contains(h)).map(|h| h.nombre.clone()).collect();
        if !cambiadas.is_empty() {
            self.olvidar(&fila.ficha.nombre, Some(&cambiadas))?;
        }
        repositorio::abrio(&self.base, fila.id, nuevas).map_err(de_base)
    }

    /// Cómo se abriría ahí una IA. Sin saberlo, encerrada: es cuando menos carga sola.
    fn como(&self, proyecto: i64, libre: bool) -> equipo::Como {
        let encerrada = self.aislamiento.leer(proyecto).map_or(true, |p| p.nivel != Nivel::Abierto);
        equipo::Como { encerrada, libre }
    }

    fn complementos(&self, ia: Ia) -> Vec<Complemento> {
        candado(&self.complementos).get(&ia).cloned().unwrap_or_default()
    }

    fn hallado(&self, ia: Ia, clase: ClaseDeHallazgo, nombre: &str) -> Option<PathBuf> {
        let como = equipo::Como { encerrada: true, libre: false };
        equipo::buscar(&self.lugares, ia, como, &self.complementos(ia))
            .into_iter()
            .find(|h| h.es(ia, clase, nombre))?
            .ruta
    }

    fn no_abrio(&self, id: i64, por: String) -> String {
        let por: String = por.chars().take(2_000).collect();
        let _ = repositorio::fallo(&self.base, id, &por);
        por
    }

    /// El programa de ese conector para ese turno, ya presentado.
    fn abierto(&self, proyecto: i64, fila: &Fila, lugar: &Lugar) -> Result<Arc<Cliente>, FalloAlUsar> {
        let mut listo = candado(&lugar.listo);
        if let Some(cliente) = candado(&lugar.cliente).clone().filter(|c| *listo && c.vive()) {
            return Ok(cliente);
        }
        *listo = false;
        let faltan = cliente::faltan(&fila.ficha);
        if !faltan.is_empty() {
            return Err(FalloAlUsar::Fallo(format!("Le falta a la persona poner {}", faltan.join(", "))));
        }
        let encierro = Encierro { aislamiento: &*self.aislamiento, proyecto, conector: fila.id };
        let cliente = Cliente::lanzar(&fila.ficha, &self.carpeta_de(fila.id), &encierro);
        let cliente = Arc::new(cliente.map_err(|e| FalloAlUsar::Fallo(self.no_abrio(fila.id, e)))?);
        // Se guarda antes de saludar: si el turno termina mientras abre, alguien lo corta.
        *candado(&lugar.cliente) = Some(cliente.clone());
        if lugar.cerrado.load(Ordering::SeqCst) {
            lugar.cerrar();
            return Err(FalloAlUsar::NoToca);
        }
        let nuevas = cliente.presentarse().map_err(|e| {
            if lugar.cerrado.load(Ordering::SeqCst) {
                return FalloAlUsar::NoToca;
            }
            FalloAlUsar::Fallo(self.no_abrio(fila.id, e))
        })?;
        self.anotar(fila, &nuevas).map_err(|e| FalloAlUsar::Fallo(format!("{e:?}")))?;
        *listo = true;
        Ok(cliente)
    }
}

impl Capacidades for ModuloCapacidades {
    fn conectores(&self, proyecto: i64) -> Result<Vec<Conector>, ErrorCapacidades> {
        let usan = repositorio::en_uso(&self.base, proyecto, false).map_err(de_base)?;
        let filas = repositorio::conectores(&self.base).map_err(de_base)?;
        let vista = |f: Fila| {
            let faltan = cliente::faltan(&f.ficha);
            let estado = if !Self::encendido(&f) {
                EstadoConector::Apagado
            } else if !faltan.is_empty() {
                EstadoConector::FaltanVariables(faltan)
            } else {
                f.fallo.map_or(EstadoConector::Listo, EstadoConector::NoAbrio)
            };
            let herramientas =
                f.herramientas.into_iter().map(|h| Herramienta { nombre: h.nombre, detalle: una_linea(&h.detalle) });
            Conector {
                id: f.id,
                ficha: f.ficha,
                estado,
                herramientas: herramientas.collect(),
                ias: usan.iter().filter(|(id, _)| *id == f.id).map(|(_, ia)| *ia).collect(),
            }
        };
        Ok(filas.into_iter().map(vista).collect())
    }

    fn crear(&self, proyecto: i64, ficha: &FichaConector, ias: &[Ia]) -> Result<i64, ErrorCapacidades> {
        let ficha = self.revisar(ficha, None)?;
        // De uno que ya no está podría quedar un permiso con su nombre.
        self.olvidar(&ficha.nombre, None)?;
        repositorio::crear(&self.base, proyecto, &ficha, ias).map_err(de_base)
    }

    fn cambiar(&self, id: i64, ficha: &FichaConector) -> Result<(), ErrorCapacidades> {
        let antes = self.fila(id)?;
        let ficha = self.revisar(ficha, Some(id))?;
        if lo_que_abre(&antes.ficha) != lo_que_abre(&ficha) || antes.ficha.nombre != ficha.nombre {
            self.olvidar(&antes.ficha.nombre, None)?;
            self.olvidar(&ficha.nombre, None)?;
        }
        repositorio::cambiar(&self.base, id, &ficha).map_err(de_base)?;
        self.cortar(id);
        Ok(())
    }

    fn encender(&self, proyecto: i64, id: i64, visto: &FichaConector) -> Result<(), ErrorCapacidades> {
        let fila = self.fila(id)?;
        if fila.ficha != *visto {
            return Err(ErrorCapacidades::Cambio);
        }
        repositorio::aprobar(&self.base, id, Some(&lo_que_abre(visto))).map_err(de_base)?;
        // El motivo queda en su estado: encenderlo sí se pudo.
        match self.abierto(proyecto, &fila, &Lugar::default()) {
            Err(FalloAlUsar::Fallo(_)) | Ok(_) => Ok(()),
            Err(_) => Err(ErrorCapacidades::Cambio),
        }
    }

    fn apagar(&self, id: i64) -> Result<(), ErrorCapacidades> {
        self.fila(id)?;
        repositorio::aprobar(&self.base, id, None).map_err(de_base)?;
        self.cortar(id);
        Ok(())
    }

    fn skills(&self, proyecto: i64) -> Result<Vec<Skill>, ErrorCapacidades> {
        let usan = repositorio::en_uso(&self.base, proyecto, true).map_err(de_base)?;
        let filas = repositorio::skills(&self.base).map_err(de_base)?;
        let ias = |id| usan.iter().filter(|(suya, _)| *suya == id).map(|(_, ia)| *ia).collect();
        let vista =
            |FilaSkill { id, nombre, detalle, programas }| Skill { id, nombre, detalle, programas, ias: ias(id) };
        Ok(filas.into_iter().map(vista).collect())
    }

    fn sumar_skill(&self, proyecto: i64, carpeta: &Path, ias: &[Ia]) -> Result<i64, ErrorCapacidades> {
        let leida = skills::leer(carpeta)?;
        let igual = |s: &FilaSkill| llano(&s.nombre) == llano(&leida.nombre);
        if repositorio::skills(&self.base).map_err(de_base)?.iter().any(igual) {
            return Err(ErrorCapacidades::YaEsta);
        }
        let (nombre, detalle, programas) = (leida.nombre.clone(), leida.detalle.clone(), leida.programas);
        let fila = FilaSkill { id: 0, nombre, detalle, programas };
        let id = repositorio::crear_skill(&self.base, proyecto, &fila, ias).map_err(de_base)?;
        skills::copiar(&leida, &self.carpeta_de_skill(id)).inspect_err(|_| {
            let _ = repositorio::quitar(&self.base, true, id);
        })?;
        Ok(id)
    }

    fn quitar(&self, cual: Capacidad) -> Result<(), ErrorCapacidades> {
        let (skill, id) = match cual {
            Capacidad::Conector(id) => {
                self.olvidar(&self.fila(id)?.ficha.nombre, None)?;
                (false, id)
            }
            Capacidad::Skill(id) => (true, id),
        };
        if !repositorio::quitar(&self.base, skill, id).map_err(de_base)? {
            return Err(ErrorCapacidades::NoExiste);
        }
        if !skill {
            self.cortar(id);
        }
        // Las dos son copias o carpetas de Malacate. La original de una skill no se toca.
        let suya = if skill { self.carpeta_de_skill(id) } else { self.carpeta_de(id) };
        let _ = std::fs::remove_dir_all(suya);
        Ok(())
    }

    fn repartir(&self, proyecto: i64, cual: Capacidad, ias: &[Ia]) -> Result<(), ErrorCapacidades> {
        let (skill, id) = match cual {
            Capacidad::Conector(id) => (false, self.fila(id)?.id),
            Capacidad::Skill(id) => (true, id),
        };
        if skill && !repositorio::skills(&self.base).map_err(de_base)?.iter().any(|s| s.id == id) {
            return Err(ErrorCapacidades::NoExiste);
        }
        repositorio::repartir(&self.base, proyecto, skill, id, ias).map_err(de_base)
    }

    fn en_tu_equipo(&self, proyecto: i64) -> Vec<EnTuEquipo> {
        let como = self.como(proyecto, false);
        let de = |ia: Ia| equipo::buscar(&self.lugares, ia, como, &self.complementos(ia));
        Ia::TODAS.into_iter().flat_map(de).map(|h| h.visto).collect()
    }

    fn sumar_hallada(&self, proyecto: i64, ia: Ia, nombre: &str, ias: &[Ia]) -> Result<i64, ErrorCapacidades> {
        let carpeta = self.hallado(ia, ClaseDeHallazgo::Skill, nombre).ok_or(ErrorCapacidades::NoExiste)?;
        self.sumar_skill(proyecto, &carpeta, ias)
    }

    fn agente_hallado(&self, ia: Ia, nombre: &str) -> Option<(PathBuf, String)> {
        let ruta = self.hallado(ia, ClaseDeHallazgo::Agente, nombre)?;
        let texto = std::fs::read_to_string(&ruta).ok()?;
        Some((ruta, texto))
    }

    fn anotar_cuenta(&self, ia: Ia, hay: &[DeCuenta]) -> Result<(), ErrorCapacidades> {
        repositorio::anotar_cuenta(&self.base, ia, hay).map_err(de_base)
    }

    fn anotar_complementos(&self, ia: Ia, hay: Vec<Complemento>) {
        candado(&self.complementos).insert(ia, hay);
    }

    fn de_cuenta(&self, proyecto: i64) -> Result<Vec<ConectorDeCuenta>, ErrorCapacidades> {
        let vista = |(ia, d, usa): (Ia, DeCuenta, bool)| {
            let DeCuenta { id, nombre, listo, .. } = d;
            ConectorDeCuenta { ia, id, nombre, listo, usa }
        };
        let filas = repositorio::de_cuenta(&self.base, proyecto).map_err(de_base)?;
        Ok(filas.into_iter().map(vista).collect())
    }

    fn usar_de_cuenta(&self, proyecto: i64, ia: Ia, id: &str, si: bool) -> Result<(), ErrorCapacidades> {
        let habia = repositorio::usar_de_cuenta(&self.base, proyecto, ia, id, si).map_err(de_base)?;
        habia.then_some(()).ok_or(ErrorCapacidades::NoExiste)
    }

    fn elegidos_de_cuenta(&self, proyecto: i64, ia: Ia) -> Vec<DeCuenta> {
        let filas = repositorio::de_cuenta(&self.base, proyecto).unwrap_or_default();
        filas.into_iter().filter(|(suya, d, usa)| *suya == ia && d.listo && *usa).map(|(_, d, _)| d).collect()
    }

    fn empezar(&self, hilo: i64, proyecto: i64, ia: Ia) -> Vec<Ofrecida> {
        self.terminar(hilo);
        let usan = repositorio::en_uso(&self.base, proyecto, false).unwrap_or_default();
        let filas = repositorio::conectores(&self.base).unwrap_or_default();
        let (mut turno, mut dadas) = (Turno { proyecto, ..Turno::default() }, Vec::new());
        for fila in filas.into_iter().filter(|f| Self::encendido(f) && usan.contains(&(f.id, ia))) {
            if !cliente::faltan(&fila.ficha).is_empty() {
                continue;
            }
            turno.lugares.insert(fila.id, Arc::default());
            let prefijo: String = llano(&fila.ficha.nombre).chars().take(DEL_CONECTOR).collect();
            for h in fila.herramientas {
                let limpio: String =
                    h.nombre.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
                let entera: String = format!("{prefijo}__{limpio}").chars().take(CLAVE).collect();
                let repetidas = (2..).map(|n| {
                    let fin = format!("_{n}");
                    entera.chars().take(CLAVE - fin.len()).collect::<String>() + &fin
                });
                let libre = std::iter::once(entera.clone()).chain(repetidas).find(|c| !turno.ofrecidas.contains_key(c));
                let clave = libre.unwrap_or(entera);
                dadas.push(Ofrecida {
                    clave: clave.clone(),
                    conector: fila.ficha.nombre.clone(),
                    herramienta: h.nombre.clone(),
                    detalle: h.detalle.chars().take(DETALLE).collect(),
                    entrada: h.entrada.clone(),
                });
                turno.ofrecidas.insert(clave, (fila.id, h));
            }
        }
        if !dadas.is_empty() {
            candado(&self.turnos).insert(hilo, turno);
        }
        dadas
    }

    fn usar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Dicho, FalloAlUsar> {
        let (proyecto, id, dada, lugar) = {
            let turnos = candado(&self.turnos);
            let turno = turnos.get(&hilo).ok_or(FalloAlUsar::NoToca)?;
            let (id, dada) = turno.ofrecidas.get(clave).ok_or(FalloAlUsar::NoToca)?;
            (turno.proyecto, *id, dada.clone(), turno.lugares.get(id).ok_or(FalloAlUsar::NoToca)?.clone())
        };
        let datos: Value = serde_json::from_str(datos).map_err(|_| FalloAlUsar::Fallo("Datos ilegibles".into()))?;
        // La persona pudo apagarlo a mitad del turno.
        let fila = self.fila(id).ok().filter(Self::encendido).ok_or(FalloAlUsar::NoToca)?;
        let cliente = self.abierto(proyecto, &fila, &lugar)?;
        let hoy = self.fila(id).map_err(|_| FalloAlUsar::NoToca)?;
        if !hoy.herramientas.contains(&dada) {
            return Err(FalloAlUsar::Cambio);
        }
        cliente.usar(&dada.nombre, &datos).map_err(FalloAlUsar::Fallo)
    }

    fn terminar(&self, hilo: i64) {
        // El candado se suelta antes de cortar: tarda.
        let turno = candado(&self.turnos).remove(&hilo);
        turno.into_iter().flat_map(|t| t.lugares.into_values()).for_each(|l| l.cerrar());
    }

    fn skills_de(&self, proyecto: i64, ia: Ia, modo: Modo) -> Vec<SkillDada> {
        let usan = repositorio::en_uso(&self.base, proyecto, true).unwrap_or_default();
        let filas = repositorio::skills(&self.base).unwrap_or_default();
        let repartida = |s: FilaSkill| {
            let carpeta = self.carpeta_de_skill(s.id);
            SkillDada { nombre: s.nombre, detalle: s.detalle, raiz: carpeta.clone(), carpeta }
        };
        let repartidas = filas.into_iter().filter(|s| usan.contains(&(s.id, ia))).map(repartida);
        let mut todas: Vec<SkillDada> = repartidas.filter(|s| s.carpeta.join("SKILL.md").is_file()).collect();
        // A Claude le llegan todas: no hay que leerlas en cada turno.
        if ia == Ia::Claude {
            return todas;
        }
        for h in equipo::por_dar(&self.lugares, ia, self.como(proyecto, modo == Modo::SinFreno), &self.complementos(ia))
        {
            let (nombre, detalle) = (h.visto.nombre, h.visto.detalle);
            // Si ya se le repartió la copia, manda esa.
            if let Some(carpeta) = h.ruta.filter(|_| !todas.iter().any(|s| llano(&s.nombre) == llano(&nombre))) {
                todas.push(SkillDada { nombre, detalle, carpeta, raiz: h.raiz });
            }
        }
        todas
    }
}
