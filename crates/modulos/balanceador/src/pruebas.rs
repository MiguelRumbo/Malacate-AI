use super::*;
use crate::banco::Azar;
use contratos::aprendizaje::{Aprendido, Calificado, Comparado, ErrorAprendizaje, Hecho};
use contratos::motores::{Decision, ErrorMotor, EventoMotor, Pedido, Sesion, Ventana};
use contratos::proyectos::{AbrirHilos, ErrorProyectos, Proyecto, Reglas, Relevo};
use contratos::reparto::Regla;
use std::path::Path;
use std::time::Duration;

pub fn modelos() -> Vec<(Ia, Vec<Modelo>)> {
    let m = |id: &str, esfuerzos: &[&str]| Modelo {
        id: id.into(),
        nombre: id.into(),
        esfuerzos: esfuerzos.iter().map(|e| (*e).into()).collect(),
        local: false,
    };
    let todos = &nombre::ESFUERZOS[..];
    vec![
        (Ia::Claude, vec![m("fable", todos), m("opus", todos), m("sonnet", todos), m("haiku", todos)]),
        (Ia::Codex, ["gpt-6.3-astra", "gpt-6.2-sol", "gpt-6.1-terra", "gpt-6-luna"].map(|x| m(x, todos)).to_vec()),
        (
            Ia::Antigravity,
            vec![
                m("gemini-4-neon", &["low", "medium", "high", "xhigh"]),
                m("gemini-4-carbon", &["high"]),
                m("gemini-helium", &[]),
            ],
        ),
    ]
}

pub fn pide(tarea: Tarea, nivel: Nivel) -> Peticion {
    Peticion { tarea, nivel, modelos: modelos(), gastado: vec![], aparte: vec!["fable".into()] }
}

fn primera(p: &Peticion) -> (Ia, String, String) {
    let o = ordenar(&Catalogo::de_fabrica(), &[], p, notas::CASOS_DE_LO_PUBLICADO).remove(0);
    (o.ia, o.modelo, o.esfuerzo.unwrap_or_default())
}

impl Azar {
    fn normal(&mut self, ancho: f64) -> f64 {
        let (a, b) = (self.uno().max(1e-12), self.uno());
        ancho * (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
    }
}

/// Una persona inventada: a ella cada modelo le rinde distinto que en lo publicado.
struct Persona {
    suyo: std::collections::HashMap<(String, Option<String>), f64>,
}

impl Persona {
    fn nueva(azar: &mut Azar, por_modelo: f64) -> Self {
        let mut suyo = std::collections::HashMap::new();
        for (_, lista) in modelos() {
            for m in lista {
                let del_modelo = azar.normal(por_modelo);
                let esfuerzos = m.esfuerzos.iter().cloned().map(Some).chain([None]);
                for e in esfuerzos {
                    suyo.insert((m.id.clone(), e), del_modelo + azar.normal(por_modelo / 2.0));
                }
            }
        }
        Self { suyo }
    }
}

#[derive(Clone, Copy)]
enum Como {
    /// Siempre el mismo modelo fuerte, con el esfuerzo de en medio.
    Fijo,
    /// Lo publicado y, con este peso, lo aprendido. `None`: sin aprender.
    Balance(Option<f64>),
}

/// Cuántos trabajos de cada cien salen bien y cuánto gasta cada uno, en los primeros cien y en los demás.
fn vivir(como: Como, personas: u64, trabajos: usize, por_modelo: f64) -> [(f64, f64); 2] {
    let c = Catalogo::de_fabrica();
    let mut suma = [(0.0, 0.0, 0.0); 2];
    for quien in 0..personas {
        let mut azar = Azar::nuevo(quien + 1);
        let persona = Persona::nueva(&mut azar, por_modelo);
        let mut rendido: Vec<Rendido> = Vec::new();
        for i in 0..trabajos {
            let nivel = match azar.uno() {
                x if x < 0.30 => Nivel::Ligero,
                x if x < 0.75 => Nivel::Medio,
                x if x < 0.95 => Nivel::Alto,
                _ => Nivel::Critico,
            };
            let p = pide(Tarea::Implementar, nivel);
            let sabe = if matches!(como, Como::Balance(Some(_))) { &rendido[..] } else { &[] };
            let de_antes = if let Como::Balance(Some(n)) = como { n } else { 10.0 };
            let mut opciones = ordenar(&c, sabe, &p, de_antes);
            let cual = match como {
                Como::Fijo => opciones.iter().position(|o| o.modelo == "opus").unwrap_or(0),
                Como::Balance(_) => 0,
            };
            let o = opciones.swap_remove(cual);
            let suyo = persona.suyo[&(o.modelo.clone(), o.esfuerzo.clone())];
            let verdad = f64::from(o.nota - o.aprendido) + suyo;
            let bien = azar.uno() < notas::acierto(verdad, notas::exigencia(&c, Habilidad::Codigo, nivel));
            let parte = &mut suma[usize::from(i >= 100)];
            *parte = (parte.0 + f64::from(u8::from(bien)), parte.1 + o.gasto.unwrap_or(0.0), parte.2 + 1.0);
            // Solo se sabe cómo quedó 6 de cada 10, y 1 de cada 10 de esas veces la señal engaña.
            if azar.uno() < 0.6 {
                let visto = bien != (azar.uno() < 0.1);
                let suyo = |r: &&mut Rendido| (&r.modelo, &r.esfuerzo, r.nivel) == (&o.modelo, &o.esfuerzo, nivel);
                if let Some(r) = rendido.iter_mut().find(suyo) {
                    r.bien += u32::from(visto);
                    r.de += 1;
                } else {
                    let (ia, modelo, esfuerzo) = (o.ia, o.modelo, o.esfuerzo);
                    let bien = u32::from(visto);
                    rendido.push(Rendido {
                        ia,
                        modelo,
                        esfuerzo,
                        tarea: p.tarea,
                        nivel,
                        bien,
                        de: 1,
                        de_prueba: false,
                    });
                }
            }
        }
    }
    suma.map(|(bien, gasto, de)| (100.0 * bien / de, gasto / de))
}

/// La tabla del documento: `cargo test -p balanceador --release simular -- --ignored --nocapture`.
#[test]
#[ignore = "tarda; imprime la tabla con que se eligió el peso de lo publicado"]
fn simular() {
    for por_modelo in [40.0, 80.0, 140.0] {
        println!("Cada modelo rinde ±{por_modelo} puntos distinto a cada persona");
        let formas = [("siempre Opus", Como::Fijo), ("solo lo publicado", Como::Balance(None))];
        let pesos = [3.0, 5.0, 10.0, 20.0, 40.0].map(|n| (format!("con lo aprendido, {n}"), Como::Balance(Some(n))));
        for (nombre, como) in formas.map(|(n, c)| (n.to_string(), c)).into_iter().chain(pesos) {
            let [(b1, g1), (b2, g2)] = vivir(como, 60, 300, por_modelo);
            println!("  {nombre:26} primeros 100: {b1:.1} % ${g1:.2} · después: {b2:.1} % ${g2:.2}");
        }
    }
}

#[test]
fn rf_130_solo_con_claude_da_la_tabla_de_siempre() {
    let casos = [
        (Nivel::Ligero, "haiku", "low"),
        (Nivel::Medio, "sonnet", "medium"),
        (Nivel::Alto, "opus", "high"),
        (Nivel::Critico, "opus", "xhigh"),
    ];
    for (nivel, modelo, esfuerzo) in casos {
        let mut p = pide(Tarea::Implementar, nivel);
        p.modelos.retain(|(ia, _)| *ia == Ia::Claude);
        assert_eq!(primera(&p), (Ia::Claude, modelo.into(), esfuerzo.into()), "{nivel:?}");
    }
}

#[test]
fn rf_130_lo_que_queda_de_cuota_cambia_la_eleccion() {
    let mut p = pide(Tarea::Implementar, Nivel::Alto);
    let (antes, ..) = primera(&p);
    p.gastado = vec![(antes, 90)];
    assert_ne!(primera(&p).0, antes);
    // En lo crítico manda la nota, no el gasto.
    p.nivel = Nivel::Critico;
    p.gastado = vec![(Ia::Claude, 90)];
    assert_eq!(primera(&p).1, "opus");
}

#[test]
fn rf_130_la_familia_aparte_solo_si_se_pide() {
    let mut p = pide(Tarea::Planear, Nivel::Critico);
    let hay = |p: &Peticion| ordenar(&Catalogo::de_fabrica(), &[], p, 10.0).iter().any(|o| o.modelo == "fable");
    assert!(!hay(&p));
    p.aparte.clear();
    assert!(hay(&p));
}

#[test]
fn rf_130_el_que_solo_conversa_o_nadie_conoce_no_entra() {
    let modelo =
        |id: &str, nombre: &str, local| Modelo { id: id.into(), nombre: nombre.into(), esfuerzos: vec![], local };
    let lista = vec![
        modelo("anthropic/claude-opus-5-6", "Claude Opus 5.6 · OpenRouter · solo conversa", false),
        modelo("otra/claude-sonnet-5-6", "Claude Sonnet 5.6 · Otra · solo conversa", false),
        modelo("nadie/modelo-9", "Modelo 9", false),
        modelo("anthropic/claude-sonnet-5-6", "Claude Sonnet 5.6 · OpenRouter", false),
    ];
    let p = Peticion { modelos: vec![(Ia::OpenCode, lista)], ..pide(Tarea::Implementar, Nivel::Medio) };
    let opciones = ordenar(&Catalogo::de_fabrica(), &[], &p, 10.0);
    assert_eq!(opciones.iter().map(|o| o.modelo.as_str()).collect::<Vec<_>>(), ["anthropic/claude-sonnet-5-6"]);
    assert_eq!(opciones[0].esfuerzo, None);
}

#[test]
fn rf_131_lo_que_te_sale_mal_baja_y_lo_que_te_sale_bien_sube() {
    let c = Catalogo::de_fabrica();
    let p = pide(Tarea::Implementar, Nivel::Medio);
    let (ia, modelo, esfuerzo) = primera(&p);
    let veces = |bien, de| Rendido {
        ia,
        modelo: modelo.clone(),
        esfuerzo: Some(esfuerzo.clone()),
        tarea: Tarea::Depurar,
        nivel: Nivel::Medio,
        bien,
        de,
        de_prueba: false,
    };
    let queda = |r: Rendido| {
        let opciones = ordenar(&c, &[r], &p, notas::CASOS_DE_LO_PUBLICADO);
        opciones.iter().position(|o| o.modelo == modelo && o.esfuerzo.as_ref() == Some(&esfuerzo)).unwrap()
    };
    // Dos tropiezos no la quitan; seis de ocho, sí. Buscar en la web no dice nada de programar.
    assert_eq!(queda(veces(0, 2)), 0);
    assert_ne!(queda(veces(2, 8)), 0);
    assert_eq!(queda(veces(8, 8)), 0);
    assert_eq!(queda(Rendido { tarea: Tarea::Investigar, ..veces(0, 8) }), 0);
}

#[test]
fn rf_131_con_el_uso_acierta_mas_que_solo_con_lo_publicado() {
    let [_, (fijo, _)] = vivir(Como::Balance(None), 6, 200, 140.0);
    let [_, (aprende, _)] = vivir(Como::Balance(Some(notas::CASOS_DE_LO_PUBLICADO)), 6, 200, 140.0);
    assert!(aprende > fijo + 2.0, "{aprende} {fijo}");
}

fn modulo(base: &Base, trae: &Arc<Mutex<Option<String>>>) -> ModuloBalanceador {
    con_motores(base, trae, vec![], Arc::default())
}

fn con_motores(
    base: &Base,
    trae: &Arc<Mutex<Option<String>>>,
    motores: Vec<Arc<dyn Motor>>,
    aprendizaje: Arc<SinAprender>,
) -> ModuloBalanceador {
    let trae = trae.clone();
    let piezas = Piezas {
        aprendizaje,
        proyectos: Arc::new(UnProyecto),
        motores,
        bajar: Box::new(move || Ok(trae.lock().unwrap().clone())),
        aparte: std::env::temp_dir().join(format!("malacate-balanceador-{}", std::process::id())),
    };
    ModuloBalanceador::abrir(base.clone(), Avisos::default(), piezas).unwrap()
}

/// Contesta bien siempre, nunca, o se queda sin cuota, según el modelo.
struct MotorDoble {
    ia: Ia,
    sabe: Vec<&'static str>,
    sin_cuota: bool,
    preguntas: Mutex<Vec<(String, Option<String>)>>,
}

struct Dicho(std::vec::IntoIter<EventoMotor>);

impl Sesion for Dicho {
    fn siguiente(&mut self, _: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
        Ok(self.0.next())
    }
    fn responder(&mut self, _: &str, _: Decision) -> Result<(), ErrorMotor> {
        Ok(())
    }
    fn interrumpir(&mut self) -> Result<(), ErrorMotor> {
        Ok(())
    }
}

impl Motor for MotorDoble {
    fn ia(&self) -> Ia {
        self.ia
    }
    fn modos(&self) -> Vec<Modo> {
        vec![Modo::Plan]
    }
    fn version(&self) -> Result<String, ErrorMotor> {
        unimplemented!()
    }
    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        Ok(modelos().into_iter().find(|(ia, _)| *ia == self.ia).unwrap().1)
    }
    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        unimplemented!()
    }
    fn iniciar(&self, pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        assert_eq!((pedido.modo, pedido.proyecto, pedido.sesion_previa), (Modo::Plan, Some(1), None));
        assert_eq!(std::fs::read_dir(&pedido.carpeta).unwrap().count(), 0);
        let modelo = pedido.modelo.unwrap();
        // La respuesta no viaja en el mensaje: se vuelve a calcular con las mismas semillas.
        let bien = respuesta_de(&pedido.mensaje).filter(|_| self.sabe.contains(&modelo.as_str()));
        self.preguntas.lock().unwrap().push((modelo, pedido.esfuerzo));
        let eventos = if self.sin_cuota {
            vec![EventoMotor::Limite { reinicio: None, detalle: "x".into() }]
        } else {
            let json = serde_json::json!({"respuesta": bien.unwrap_or("ni idea".into())}).to_string();
            vec![EventoMotor::Texto(json), EventoMotor::Fin]
        };
        Ok(Box::new(Dicho(eventos.into_iter())))
    }
}

/// Las de las rondas con semilla fija.
static BANCO: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn respuesta_de(texto: &str) -> Option<String> {
    BANCO.lock().unwrap().iter().find(|(t, _)| t == texto).map(|(_, r)| r.clone())
}

#[test]
fn rf_132_la_ronda_descarta_pronto_y_no_pasa_del_tope() {
    let mut azar = Azar::nuevo(5);
    for (_, cuantas) in afinar::vueltas(8, 32) {
        let suyas = banco::preguntas(cuantas, &mut azar).into_iter().map(|p| (p.texto, p.respuesta));
        BANCO.lock().unwrap().extend(suyas);
    }
    let motor = |ia, sabe: &[&'static str], sin_cuota| {
        Arc::new(MotorDoble { ia, sabe: sabe.to_vec(), sin_cuota, preguntas: Mutex::default() })
    };
    let (claude, codex, sin) = (
        motor(Ia::Claude, &["sonnet"], false),
        motor(Ia::Codex, &["gpt-6.3-astra"], false),
        motor(Ia::Antigravity, &[], true),
    );
    let motores: Vec<Arc<dyn Motor>> = vec![claude.clone(), codex.clone(), sin.clone()];
    let combinacion = |ia, modelo: &str| afinar::combinacion(ia, modelo, modelo, None);
    let lista = [
        (Ia::Claude, "opus"),
        (Ia::Antigravity, "gemini-4-neon"),
        (Ia::Claude, "haiku"),
        (Ia::Codex, "gpt-6.3-astra"),
        (Ia::Antigravity, "gemini-4-carbon"),
        (Ia::Codex, "gpt-6-luna"),
        (Ia::Claude, "sonnet"),
        (Ia::Codex, "gpt-6.2-sol"),
        (Ia::Codex, "gpt-6.1-terra"),
    ];
    let plan = afinar::plan(lista.iter().map(|(ia, m)| combinacion(*ia, m)).collect(), 32);
    assert_eq!((plan.mensajes, plan.combinaciones.len()), (32, 8));

    let carpeta = tempfile::tempdir().unwrap();
    let (parar, anotadas, ultima) = (AtomicBool::new(false), Mutex::new(0), Mutex::new(0));
    let prueba = afinar::Prueba {
        motores: &motores,
        proyecto: 1,
        carpeta: carpeta.path(),
        parar: &parar,
        contar: &|van| {
            let mut ultima = ultima.lock().unwrap();
            *ultima = van.max(*ultima);
        },
        anotar: &|_, _, _| *anotadas.lock().unwrap() += 1,
    };
    let salida = prueba.correr(plan, 32, 5);
    let de = |modelo: &str| salida.combinaciones.iter().find(|p| p.modelo == modelo).unwrap();
    // Las dos buenas llegan al final con las mismas preguntas; las demás se fueron antes.
    let mejores: Vec<_> = salida.combinaciones[..2].iter().map(|p| (p.modelo.as_str(), p.bien, p.de)).collect();
    assert_eq!(mejores, [("gpt-6.3-astra", 8, 8), ("sonnet", 8, 8)]);
    assert_eq!((de("haiku").bien, de("haiku").de <= 4), (0, true));
    // Sin cuota no es contestar mal, y no se insiste.
    assert_eq!((de("gemini-4-neon").de, de("gemini-4-neon").fallo.as_deref()), (0, Some("Se quedó sin cuota.")));
    assert!(sin.preguntas.lock().unwrap().len() <= 2);
    let mandados = [&claude, &codex, &sin].iter().map(|m| m.preguntas.lock().unwrap().len()).sum::<usize>();
    assert!(mandados <= 32 && salida.mensajes as usize == mandados && *ultima.lock().unwrap() as usize == mandados);
    assert_eq!(*anotadas.lock().unwrap(), salida.combinaciones.iter().map(|p| p.de).sum::<u32>());

    // Detenida, no manda ni uno.
    parar.store(true, Ordering::SeqCst);
    let plan = afinar::plan(vec![combinacion(Ia::Claude, "opus"), combinacion(Ia::Claude, "haiku")], 32);
    let salida = prueba.correr(plan, 32, 5);
    assert_eq!((salida.mensajes, salida.detenida), (0, true));
}

#[test]
fn rf_132_planear_no_manda_nada_y_afinar_guarda_lo_que_supo() {
    let carpeta = tempfile::tempdir().unwrap();
    let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
    let claude = Arc::new(MotorDoble { ia: Ia::Claude, sabe: vec![], sin_cuota: false, preguntas: Mutex::default() });
    let codex = Arc::new(MotorDoble { ia: Ia::Codex, sabe: vec![], sin_cuota: false, preguntas: Mutex::default() });
    let sabe = Arc::new(SinAprender::default());
    let m = con_motores(&base, &Arc::default(), vec![claude.clone(), codex.clone()], sabe.clone());
    let plan = m.planear(1, 16).unwrap();
    assert_eq!((plan.mensajes, plan.combinaciones.len()), (16, 4));
    assert!(plan.combinaciones.iter().all(|p| p.modelo != "fable"));
    // Codex no está en el proyecto.
    assert!(plan.combinaciones.iter().all(|p| p.ia == Ia::Claude));
    assert!(claude.preguntas.lock().unwrap().is_empty());
    let salida = m.afinar(1, 16).unwrap();
    assert_eq!((salida.mensajes, sabe.0.lock().unwrap().len()), (16, 16));
    assert!(codex.preguntas.lock().unwrap().is_empty());
    // Se puede repetir: nada quedó tomado.
    assert!(m.afinar(1, 4).is_ok());
    assert!(m.planear(1, 9_999).unwrap().mensajes <= TOPE);
}

/// Descartar pronto contra probar todo por igual: qué tan lejos de la mejor queda la que gana.
#[test]
#[ignore = "imprime la tabla del documento"]
fn simular_la_ronda() {
    let c = Catalogo::de_fabrica();
    let p = pide(Tarea::Implementar, Nivel::Alto);
    let opciones = ordenar(&c, &[], &p, 10.0);
    let exige = notas::exigencia(&c, Habilidad::Codigo, Nivel::Alto);
    println!("{} combinaciones", opciones.len());
    for tope in [16u32, 32, 64, 128, 512] {
        let (mut pronto, mut todas, mut publicado) = (0.0, 0.0, 0.0);
        const PERSONAS: u64 = 4_000;
        for quien in 0..PERSONAS {
            let mut azar = Azar::nuevo(quien + 1);
            let suya: Vec<f64> = opciones.iter().map(|o| f64::from(o.nota) + azar.normal(80.0)).collect();
            let mejor = suya.iter().copied().fold(f64::MIN, f64::max);
            let mut acierta = |i: usize| u32::from(azar.uno() < notas::acierto(suya[i], exige));
            let mut siguen: Vec<usize> = (0..opciones.len()).collect();
            siguen.sort_by_key(|i| std::cmp::Reverse(opciones[*i].nota));
            publicado += mejor - suya[siguen[0]];
            let orden = siguen.clone();
            let mut cuenta = vec![(0u32, 0u32); opciones.len()];
            for (quedan, cuantas) in afinar::vueltas(siguen.len(), tope) {
                siguen.truncate(quedan);
                for i in &siguen {
                    (0..cuantas).for_each(|_| cuenta[*i] = (cuenta[*i].0 + acierta(*i), cuenta[*i].1 + 1));
                }
                siguen.sort_by_key(|i| std::cmp::Reverse(cuenta[*i].0 * 1_000 / cuenta[*i].1.max(1)));
            }
            pronto += mejor - suya[siguen[0]];
            let cada = (tope as usize / opciones.len()).max(1);
            let probadas = orden.iter().take(tope as usize);
            let gana = probadas.map(|i| (std::cmp::Reverse((0..cada).map(|_| acierta(*i)).sum::<u32>()), *i));
            todas += mejor - suya[gana.min_by_key(|(bien, _)| *bien).unwrap().1];
        }
        let n = PERSONAS as f64;
        println!(
            "  {tope:3} mensajes: descartando pronto {:.0} puntos por debajo de la mejor · todas por igual {:.0} · sin probar {:.0}",
            pronto / n,
            todas / n,
            publicado / n
        );
    }
}

struct UnProyecto;

impl Proyectos for UnProyecto {
    fn obtener(&self, id: i64) -> Result<Proyecto, ErrorProyectos> {
        let reglas = Reglas {
            ias: vec![Ia::Claude],
            modo: Modo::Auto,
            relevo: Relevo::default(),
            reparto: vec![],
            hilos: AbrirHilos::ConPermiso,
            manual: String::new(),
            preparar: String::new(),
            balance: Balance::default(),
        };
        Ok(Proyecto { id, nombre: "p".into(), carpeta: "/p".into(), otros: vec![], reglas })
    }
    fn registrar(&self, _: &Path, _: &str, _: Ia) -> Result<Proyecto, ErrorProyectos> {
        unimplemented!()
    }
    fn listar(&self) -> Result<Vec<Proyecto>, ErrorProyectos> {
        unimplemented!()
    }
    fn agregar_repositorio(&self, _: i64, _: &Path) -> Result<Proyecto, ErrorProyectos> {
        unimplemented!()
    }
    fn quitar_repositorio(&self, _: i64, _: &Path) -> Result<Proyecto, ErrorProyectos> {
        unimplemented!()
    }
    fn sugerir_preparar(&self, _: i64) -> Result<Option<String>, ErrorProyectos> {
        unimplemented!()
    }
    fn cambiar_reglas(&self, _: i64, _: Reglas) -> Result<Proyecto, ErrorProyectos> {
        unimplemented!()
    }
    fn cambiar_reparto(&self, _: i64, _: &mut dyn FnMut(&mut Vec<Regla>)) -> Result<(), ErrorProyectos> {
        unimplemented!()
    }
}

#[test]
fn rf_128_se_queda_con_el_catalogo_mas_nuevo_que_sirva() {
    let carpeta = tempfile::tempdir().unwrap();
    let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
    let trae = Arc::new(Mutex::new(None));
    let m = modulo(&base, &trae);
    let de_fabrica = m.estado().fecha;
    assert_eq!(m.actualizar(), Ok(false));

    let con_fecha = |fecha: &str| {
        let suyo = include_str!("../../../../catalogo/catalogo.json");
        suyo.replacen(&format!("\"fecha\": \"{de_fabrica}\""), &format!("\"fecha\": \"{fecha}\""), 1)
    };
    *trae.lock().unwrap() = Some(con_fecha("2020-01-01"));
    assert_eq!(m.actualizar(), Ok(false));
    *trae.lock().unwrap() = Some("{}".into());
    assert!(matches!(m.actualizar(), Err(ErrorBalanceador::CatalogoInvalido(_))));
    assert_eq!(m.estado().fecha, de_fabrica);
    *trae.lock().unwrap() = Some(con_fecha("2031-01-01"));
    assert_eq!(m.actualizar(), Ok(true));
    // Y sigue ahí al volver a abrir.
    assert_eq!(modulo(&base, &trae).estado().fecha, "2031-01-01");
}

#[derive(Default)]
struct SinAprender(Mutex<Vec<Probado>>);

impl Aprendizaje for SinAprender {
    fn observar(&self, _: &Hecho) -> Result<(), ErrorAprendizaje> {
        Ok(())
    }
    fn comparar(&self, _: &Comparado) -> Result<(), ErrorAprendizaje> {
        Ok(())
    }
    fn calificar(&self, _: &Calificado) -> Result<(), ErrorAprendizaje> {
        Ok(())
    }
    fn olvidar_calificacion(&self, _: i64) -> Result<(), ErrorAprendizaje> {
        Ok(())
    }
    fn anotar_prueba(&self, probado: &Probado) -> Result<(), ErrorAprendizaje> {
        self.0.lock().unwrap().push(probado.clone());
        Ok(())
    }
    fn borrar_pruebas(&self) -> Result<(), ErrorAprendizaje> {
        Ok(())
    }
    fn rendido(&self) -> Result<Vec<Rendido>, ErrorAprendizaje> {
        Ok(vec![])
    }
    fn aprendido(&self, _: i64) -> Result<Aprendido, ErrorAprendizaje> {
        unreachable!()
    }
    fn responder(&self, _: i64, _: bool) -> Result<(), ErrorAprendizaje> {
        unreachable!()
    }
    fn deshacer(&self, _: i64) -> Result<(), ErrorAprendizaje> {
        unreachable!()
    }
    fn pausar(&self, _: i64, _: bool) -> Result<(), ErrorAprendizaje> {
        unreachable!()
    }
    fn borrar(&self, _: i64) -> Result<(), ErrorAprendizaje> {
        unreachable!()
    }
}
