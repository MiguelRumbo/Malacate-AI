//! Ordena IA, modelo y esfuerzo para cada trabajo, con pruebas publicadas y con lo que ya le salió bien a la persona.

mod afinar;
mod banco;
mod catalogo;
mod nombre;
mod notas;

use catalogo::{Catalogo, Medido};
use contratos::aprendizaje::{Aprendizaje, Probado, Rendido};
use contratos::avisos::Aviso;
use contratos::balanceador::*;
use contratos::motores::{Ia, Modelo, Motor};
use contratos::permisos::Modo;
use contratos::proyectos::Proyectos;
use contratos::reparto::{Empresa, Tarea};
use nucleo::rusqlite::OptionalExtension;
use nucleo::{Avisos, Base, ErrorBase, ahora, crear_carpeta, ruta_real};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

/// Trae el catálogo más nuevo. `None`: todavía no se publica ninguno.
pub type Bajar = Box<dyn Fn() -> Result<Option<String>, String> + Send + Sync>;

/// Menos puntos que esto no distinguen a dos modelos.
const EMPATE: i32 = 30;

const PASOS: &[&str] =
    &["CREATE TABLE balanceador_catalogo (uno INTEGER PRIMARY KEY CHECK (uno = 1), datos TEXT NOT NULL)"];

/// Lo que el módulo pide a los demás.
pub struct Piezas {
    pub aprendizaje: Arc<dyn Aprendizaje>,
    pub proyectos: Arc<dyn Proyectos>,
    pub motores: Vec<Arc<dyn Motor>>,
    pub bajar: Bajar,
    /// Donde contestan las IAs en la prueba. Se vacía cada vez.
    pub aparte: PathBuf,
}

/// Más que esto en una ronda es gastar por gastar.
const TOPE: u32 = 128;

pub struct ModuloBalanceador {
    base: Base,
    avisos: Avisos,
    piezas: Piezas,
    catalogo: RwLock<Catalogo>,
    /// La señal de la prueba en marcha.
    probando: Mutex<Option<Arc<AtomicBool>>>,
}

impl ModuloBalanceador {
    pub fn abrir(base: Base, avisos: Avisos, piezas: Piezas) -> Result<Self, ErrorBalanceador> {
        base.migrar("balanceador", PASOS).map_err(de_base)?;
        let guardado: Option<String> = base
            .con(|c| c.query_row("SELECT datos FROM balanceador_catalogo", [], |f| f.get(0)).optional())
            .map_err(de_base)?;
        let suyo = Catalogo::de_fabrica();
        // Gana el más nuevo: una versión nueva de la app puede traer uno más reciente que el último bajado.
        let bajado = guardado.and_then(|t| Catalogo::leer(&t).ok()).filter(|c| c.fecha > suyo.fecha);
        let catalogo = RwLock::new(bajado.unwrap_or(suyo));
        Ok(Self { base, avisos, piezas, catalogo, probando: Mutex::default() })
    }

    /// Las que más conviene comparar: las primeras para un trabajo medio y para uno exigente, por turnos.
    fn por_probar(&self, proyecto: i64) -> Result<Vec<Probada>, ErrorBalanceador> {
        let reglas = self.piezas.proyectos.obtener(proyecto);
        let reglas = reglas.map_err(|e| ErrorBalanceador::Fallo(format!("{e:?}")))?.reglas;
        let sirve = |m: &&Arc<dyn Motor>| {
            reglas.ias.contains(&m.ia()) && m.modos().contains(&Modo::Plan) && m.puede_en(proyecto).is_ok()
        };
        let motores = self.piezas.motores.iter().filter(sirve);
        let modelos: Vec<_> = motores.map(|m| (m.ia(), m.modelos().unwrap_or_default())).collect();
        let de = |nivel| {
            let (modelos, aparte) = (modelos.clone(), reglas.balance.aparte.clone());
            self.ordenar(&Peticion { tarea: Tarea::Implementar, nivel, modelos, gastado: vec![], aparte })
        };
        let (medio, alto) = (de(Nivel::Medio), de(Nivel::Alto));
        let mut salen: Vec<Probada> = Vec::new();
        for i in 0..medio.len().max(alto.len()) {
            for o in [medio.get(i), alto.get(i)].into_iter().flatten() {
                let nueva = afinar::combinacion(o.ia, &o.modelo, &o.nombre, o.esfuerzo.as_ref());
                if !salen.contains(&nueva) {
                    salen.push(nueva);
                }
            }
        }
        Ok(salen)
    }

    fn probando(&self) -> std::sync::MutexGuard<'_, Option<Arc<AtomicBool>>> {
        self.probando.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn catalogo(&self) -> Catalogo {
        self.catalogo.read().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

fn de_base(e: ErrorBase) -> ErrorBalanceador {
    ErrorBalanceador::Fallo(e.to_string())
}

/// También tras un fallo o un pánico: si no, no se podría volver a probar.
struct AlAcabar<'a>(&'a ModuloBalanceador);

impl Drop for AlAcabar<'_> {
    fn drop(&mut self) {
        *self.0.probando() = None;
    }
}

impl Balanceador for ModuloBalanceador {
    fn ordenar(&self, peticion: &Peticion) -> Vec<Opcion> {
        // Sin lo aprendido se ordena con lo publicado.
        let rendido = self.piezas.aprendizaje.rendido().unwrap_or_default();
        ordenar(&self.catalogo(), &rendido, peticion, notas::CASOS_DE_LO_PUBLICADO)
    }

    fn estado(&self) -> EstadoDelBalanceador {
        let c = self.catalogo();
        EstadoDelBalanceador {
            fecha: c.fecha,
            pruebas: c.pruebas.into_iter().map(|p| p.publicada).collect(),
            modelos: c.modelos.len() as u32,
        }
    }

    fn actualizar(&self) -> Result<bool, ErrorBalanceador> {
        let Some(texto) = (self.piezas.bajar)().map_err(ErrorBalanceador::NoSePudoBajar)? else { return Ok(false) };
        let nuevo = Catalogo::leer(&texto)?;
        if nuevo.fecha <= self.catalogo().fecha {
            return Ok(false);
        }
        self.base
            .con(|c| c.execute("INSERT OR REPLACE INTO balanceador_catalogo VALUES (1, ?1)", [&texto]).map(drop))
            .map_err(de_base)?;
        *self.catalogo.write().unwrap_or_else(PoisonError::into_inner) = nuevo;
        Ok(true)
    }

    fn planear(&self, proyecto: i64, tope: u32) -> Result<PlanDeAfinar, ErrorBalanceador> {
        Ok(afinar::plan(self.por_probar(proyecto)?, tope.min(TOPE)))
    }

    fn afinar(&self, proyecto: i64, tope: u32) -> Result<Afinado, ErrorBalanceador> {
        let parar = Arc::new(AtomicBool::new(false));
        {
            let mut probando = self.probando();
            if probando.is_some() {
                return Err(ErrorBalanceador::Ocupado);
            }
            *probando = Some(parar.clone());
        }
        let _libre = AlAcabar(self);
        let tope = tope.min(TOPE);
        let plan = self.planear(proyecto, tope)?;
        let _ = std::fs::remove_dir_all(&self.piezas.aparte);
        let carpeta = crear_carpeta(&self.piezas.aparte).and_then(|()| ruta_real(&self.piezas.aparte));
        let carpeta = carpeta.map_err(|e| ErrorBalanceador::Fallo(e.to_string()))?;
        let de = plan.mensajes;
        let prueba = afinar::Prueba {
            motores: &self.piezas.motores,
            proyecto,
            carpeta: &carpeta,
            parar: &parar,
            contar: &|van| self.avisos.publicar(Aviso::Afinando { van, de }),
            anotar: &|quien, pregunta, bien| {
                let probado = Probado {
                    ia: quien.ia,
                    modelo: quien.modelo.clone(),
                    esfuerzo: quien.esfuerzo.clone(),
                    tarea: Tarea::Implementar,
                    nivel: pregunta.nivel,
                    bien,
                    cuando: ahora(),
                };
                // Si no se guarda, la persona igual ve el resultado.
                let _ = self.piezas.aprendizaje.anotar_prueba(&probado);
            },
        };
        Ok(prueba.correr(plan, tope, ahora() as u64))
    }

    fn detener(&self) {
        if let Some(parar) = &*self.probando() {
            parar.store(true, Ordering::SeqCst);
        }
    }
}

struct Hallado<'a> {
    ia: Ia,
    modelo: &'a Modelo,
    medido: &'a Medido,
    mismo: bool,
}

fn hallar<'a>(c: &'a Catalogo, p: &'a Peticion) -> Vec<Hallado<'a>> {
    let aparte = |m: &Medido| p.aparte.iter().any(|a| m.familia.split('-').any(|parte| parte.eq_ignore_ascii_case(a)));
    let suyo = |ia: Ia, modelo: &'a Modelo| {
        // Uno que solo conversa no puede hacer el trabajo.
        if modelo.nombre.contains("solo conversa") {
            return None;
        }
        let por = |texto: &str| c.buscar(&nombre::leer(texto), ia == Ia::Claude);
        let (medido, mismo) = por(&modelo.id).or_else(|| por(&modelo.nombre))?;
        (!aparte(medido)).then_some(Hallado { ia, modelo, medido, mismo })
    };
    let mut hallados: Vec<Hallado> = Vec::new();
    for h in p.modelos.iter().flat_map(|(ia, lista)| lista.iter().filter_map(move |m| suyo(*ia, m))) {
        // `opus` y `opus[1m]` son el mismo: basta el primero que da la CLI.
        let igual = |otro: &Hallado| otro.ia == h.ia && otro.mismo == h.mismo && std::ptr::eq(otro.medido, h.medido);
        if !hallados.iter().any(igual) {
            hallados.push(h);
        }
    }
    hallados
}

/// Todas las combinaciones, de la que conviene a la que menos.
fn ordenar(c: &Catalogo, rendido: &[Rendido], p: &Peticion, de_antes: f64) -> Vec<Opcion> {
    let habilidad = Habilidad::de(p.tarea);
    let exige = Nivel::TODOS.map(|n| notas::exigencia(c, habilidad, n));
    let exigencia = |n: Nivel| exige[n as usize];
    let pide = exigencia(p.nivel);
    // Unos guardan «opus» y otros «claude-opus-5-6»: se comparan por el modelo del catálogo.
    let de_esto = rendido.iter().filter(|r| Habilidad::de(r.tarea) == habilidad);
    let propios: Vec<(&Medido, &Rendido)> = de_esto
        .filter_map(|r| c.buscar(&nombre::leer(&r.modelo), r.ia == Ia::Claude).map(|(medido, _)| (medido, r)))
        .collect();
    let mut opciones = Vec::new();
    for h in hallar(c, p) {
        let suyos: Vec<&Rendido> =
            propios.iter().filter(|(de, _)| std::ptr::eq(*de, h.medido)).map(|(_, r)| *r).collect();
        let minimo = notas::esfuerzo_minimo(p.nivel);
        let sabe: Vec<&String> = h.modelo.esfuerzos.iter().filter(|e| nombre::puesto(e).is_some()).collect();
        // Si ninguno llega al del nivel, el más alto que tenga.
        let tope = sabe.iter().filter_map(|e| nombre::puesto(e)).max().unwrap_or(0);
        let mut esfuerzos: Vec<Option<&String>> =
            sabe.into_iter().filter(|e| nombre::puesto(e) >= Some(minimo.min(tope))).map(Some).collect();
        if esfuerzos.is_empty() {
            esfuerzos.push(None);
        }
        for esfuerzo in esfuerzos {
            let como = esfuerzo.map(String::as_str);
            let Some(nota) = notas::publicada(c, h.medido, h.mismo, como, habilidad) else { continue };
            let es_esta = |r: &Rendido| r.ia == h.ia && r.esfuerzo.as_deref() == como;
            let casos: Vec<_> = suyos
                .iter()
                .map(|r| {
                    // Se le compara con lo que se esperaba de él entonces, con el esfuerzo que llevaba.
                    let suya = notas::publicada(c, h.medido, h.mismo, r.esfuerzo.as_deref(), habilidad);
                    let puntos = suya.map_or(nota.puntos, |n| n.puntos);
                    notas::caso(r, es_esta(r), puntos, exigencia(r.nivel))
                })
                .collect();
            let exactos = || suyos.iter().filter(|r| es_esta(r));
            let aprendido = notas::aprendido(&casos, de_antes);
            let puntos = nota.puntos + aprendido;
            opciones.push(Opcion {
                ia: h.ia,
                modelo: h.modelo.id.clone(),
                nombre: h.modelo.nombre.clone(),
                esfuerzo: esfuerzo.cloned(),
                empresa: Empresa::de(h.ia, Some(&h.modelo.id)),
                nota: puntos.round() as i32,
                aprendido: aprendido.round() as i32,
                duda: nota.duda.round() as i32,
                sustento: nota.sustento,
                alcanza: puntos - nota.duda >= pide,
                gasto: if h.modelo.local { Some(0.0) } else { notas::gasto(c, h.medido, como) },
                casos: exactos().map(|r| r.de).sum(),
                bien: exactos().map(|r| r.bien).sum(),
                por_que: String::new(),
            });
        }
    }
    // Lo que le queda poco de su límite cuesta más: con la mitad, el doble.
    let costo = |o: &Opcion| {
        let gastado = p.gastado.iter().find(|(ia, _)| *ia == o.ia).map_or(0.0, |(_, g)| f64::from((*g).min(95)));
        o.gasto.unwrap_or(f64::MAX) / (1.0 - gastado / 100.0)
    };
    let seguro = |o: &Opcion| o.nota - o.duda;
    let mejor = opciones.iter().map(seguro).max().unwrap_or(0);
    // Lo crítico va a la mejor, y lo que nadie alcanza, a la que más se acerca. Entre las que casi empatan, la que gasta menos.
    let sirve = |o: &Opcion| if p.nivel == Nivel::Critico || !o.alcanza { seguro(o) >= mejor - EMPATE } else { true };
    opciones.sort_by(|a, b| {
        let grupo = |o: &Opcion| (o.alcanza && p.nivel != Nivel::Critico, sirve(o));
        grupo(b).cmp(&grupo(a)).then_with(|| {
            let por_costo = costo(a).total_cmp(&costo(b));
            let por_nota = seguro(b).cmp(&seguro(a));
            if sirve(a) { por_costo.then(por_nota) } else { por_nota.then(por_costo) }
        })
    });
    for (i, o) in opciones.iter_mut().enumerate() {
        o.por_que = por_que(o, p.nivel, i == 0);
    }
    opciones
}

/// Lo que lee la persona cuando esa combinación hace el trabajo.
fn por_que(o: &Opcion, nivel: Nivel, primera: bool) -> String {
    let trabajo = match nivel {
        Nivel::Ligero => "ligero",
        Nivel::Medio => "medio",
        Nivel::Alto => "exigente",
        Nivel::Critico => "crítico",
    };
    let motivo = match (primera, o.alcanza, nivel) {
        (true, _, Nivel::Critico) => "es de lo mejor que tienes para esto",
        (true, true, _) => "da el nivel y es lo que menos gasta",
        (true, false, _) => "es lo que más se acerca",
        (false, true, _) => "también da el nivel",
        (false, false, _) => "es lo que sigue",
    };
    let contigo = if o.casos > 0 { format!(" Contigo: {} de {} bien.", o.bien, o.casos) } else { String::new() };
    format!("Balanceador, trabajo {trabajo}: {motivo}.{contigo}")
}

#[cfg(test)]
mod pruebas;
