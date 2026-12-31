use super::*;
use Ia::*;
use contratos::balanceador::{Balance, Nivel};
use contratos::cuotas::{CuotaDeIa, ErrorCuotas};
use contratos::motores::Ventana;
use contratos::permisos::Modo;
use contratos::proyectos::{AbrirHilos, Proyecto, Relevo};
use contratos::reparto::de_fabrica;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use tempfile::TempDir;

const DIA: i64 = 86_400_000;
const INICIO: i64 = 1_700_000_000_000;

/// Usa la misma base que el módulo: si este la tuviera tomada al llamar, la prueba se colgaría.
struct Proyectan {
    base: Base,
    reglas: Mutex<Reglas>,
    falla: AtomicBool,
    se_corta: AtomicBool,
}

impl Proyectan {
    fn proyecto(&self) -> Proyecto {
        self.base.con(|_| Ok(())).unwrap();
        let reglas = self.reglas.lock().unwrap().clone();
        Proyecto { id: 1, nombre: "p".into(), carpeta: "/p".into(), otros: vec![], reglas }
    }
}

impl Proyectos for Proyectan {
    fn agregar_repositorio(&self, _: i64, _: &Path) -> Result<Proyecto, ErrorProyectos> {
        Err(ErrorProyectos::NoExiste)
    }
    fn quitar_repositorio(&self, _: i64, _: &Path) -> Result<Proyecto, ErrorProyectos> {
        Err(ErrorProyectos::NoExiste)
    }
    fn registrar(&self, _: &Path, _: &str, _: Ia) -> Result<Proyecto, ErrorProyectos> {
        unimplemented!()
    }
    fn listar(&self) -> Result<Vec<Proyecto>, ErrorProyectos> {
        unimplemented!()
    }
    fn obtener(&self, id: i64) -> Result<Proyecto, ErrorProyectos> {
        if id != 1 {
            return Err(ErrorProyectos::NoExiste);
        }
        Ok(self.proyecto())
    }
    fn sugerir_preparar(&self, _: i64) -> Result<Option<String>, ErrorProyectos> {
        unimplemented!()
    }
    fn cambiar_reglas(&self, _: i64, _: Reglas) -> Result<Proyecto, ErrorProyectos> {
        unimplemented!("aprendizaje solo cambia el reparto")
    }
    fn cambiar_reparto(&self, id: i64, cambio: &mut dyn FnMut(&mut Vec<Regla>)) -> Result<(), ErrorProyectos> {
        let mut reglas = self.obtener(id)?.reglas;
        let antes = reglas.reparto.clone();
        cambio(&mut reglas.reparto);
        if reglas.reparto == antes {
            return Ok(());
        }
        assert!(!self.se_corta.swap(false, Ordering::SeqCst), "corte");
        if self.falla.load(Ordering::SeqCst) {
            return Err(ErrorProyectos::Base("lleno".into()));
        }
        *self.reglas.lock().unwrap() = reglas;
        Ok(())
    }
}

struct Miden(Mutex<Vec<CuotaDeIa>>);

impl Cuotas for Miden {
    fn todas(&self) -> Result<Vec<CuotaDeIa>, ErrorCuotas> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn actualizar(&self, _: Ia) -> Result<(), ErrorCuotas> {
        unimplemented!()
    }
    fn anotar(&self, _: Ia, _: &[Ventana]) -> Result<(), ErrorCuotas> {
        unimplemented!()
    }
    fn anotar_limite(&self, _: Ia, _: Option<i64>) -> Result<Option<i64>, ErrorCuotas> {
        unimplemented!()
    }
    fn quitar_limite(&self, _: Ia) -> Result<(), ErrorCuotas> {
        unimplemented!()
    }
    fn agotada(&self, _: Ia) -> Result<Option<i64>, ErrorCuotas> {
        unimplemented!()
    }
}

struct Mundo {
    carpeta: TempDir,
    proyectos: Arc<Proyectan>,
    cuotas: Arc<Miden>,
    modulo: ModuloAprendizaje,
    turno: AtomicI64,
}

fn cuota(ia: Ia, usado: f64) -> CuotaDeIa {
    let ventanas = vec![Ventana { grupo: None, minutos: None, usado, reinicio: None }];
    CuotaDeIa { ia, ventanas, leida: Some(INICIO), limite: None, problema: None }
}

fn mundo() -> Mundo {
    let carpeta = TempDir::new().unwrap();
    let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
    let reglas = Reglas {
        ias: vec![Claude, Codex, Antigravity],
        modo: Modo::Auto,
        relevo: Relevo::default(),
        reparto: de_fabrica(),
        hilos: AbrirHilos::ConPermiso,
        manual: String::new(),
        preparar: String::new(),
        balance: Balance::default(),
    };
    let proyectos = Arc::new(Proyectan {
        base: base.clone(),
        reglas: Mutex::new(reglas),
        falla: AtomicBool::new(false),
        se_corta: AtomicBool::new(false),
    });
    let cuotas = Arc::new(Miden(Mutex::new(vec![cuota(Claude, 80.0), cuota(Codex, 40.0), cuota(Antigravity, 10.0)])));
    let modulo = ModuloAprendizaje::abrir(base, proyectos.clone(), cuotas.clone()).unwrap();
    Mundo { carpeta, proyectos, cuotas, modulo, turno: AtomicI64::new(1) }
}

fn hecho_de(turno: i64, ia: Ia) -> Hecho {
    Hecho {
        turno,
        proyecto: 1,
        ia,
        modelo: Some(format!("{ia}-1")),
        esfuerzo: None,
        tarea: Some(Tarea::Implementar),
        a_mano: None,
        regla: None,
        resultado: Final::Termino,
        cuando: INICIO + turno,
    }
}

impl Mundo {
    fn hecho(&self, dia: i64, ia: Ia) -> Hecho {
        let hecho = hecho_de(self.turno.fetch_add(1, Ordering::SeqCst), ia);
        Hecho { cuando: hecho.cuando + dia * DIA, ..hecho }
    }
    fn ve(&self, hecho: Hecho) {
        self.modulo.observar(&hecho).unwrap();
    }
    /// Un turno de Claude al día, del `desde` al `hasta`, los dos incluidos.
    fn dias(&self, desde: i64, hasta: i64) {
        (desde..=hasta).for_each(|dia| self.ve(self.hecho(dia, Claude)));
    }
    fn sin_cuota(&self, dia: i64, ia: Ia) {
        self.ve(Hecho { resultado: Final::SinCuota, ..self.hecho(dia, ia) });
    }
    fn elige_a_mano(&self, dia: i64, ia: Ia) {
        let a_mano = Some(Preferencia { ia, modelo: None, esfuerzo: None });
        self.ve(Hecho { a_mano, ..self.hecho(dia, ia) });
    }
    fn aprendido(&self) -> Aprendido {
        self.modulo.aprendido(1).unwrap()
    }
    fn ajustes(&self) -> Vec<(Que, Situacion)> {
        self.aprendido().ajustes.into_iter().map(|a| (a.que, a.situacion)).collect()
    }
    fn unico(&self) -> Ajuste {
        let mut ajustes = self.aprendido().ajustes;
        assert_eq!(ajustes.len(), 1, "{ajustes:?}");
        ajustes.remove(0)
    }
    fn reglas(&self) -> Reglas {
        self.proyectos.reglas.lock().unwrap().clone()
    }
    fn aprendidas(&self) -> Vec<Regla> {
        self.reglas().reparto.into_iter().filter(|r| r.origen == Origen::Aprendida).collect()
    }
    fn editar(&self, cambio: impl FnOnce(&mut Vec<Regla>)) {
        cambio(&mut self.proyectos.reglas.lock().unwrap().reparto);
    }
    fn usa(&self, ias: &[(Ia, f64)]) {
        *self.cuotas.0.lock().unwrap() = ias.iter().map(|(ia, usado)| cuota(*ia, *usado)).collect();
    }
    /// La primera de la regla que vale para esta tarea. Con `reparto` de verdad se prueba en `taller.rs`.
    fn elige(&self, tarea: Tarea) -> (Ia, Option<String>) {
        let reglas = self.reglas();
        let valen = || reglas.reparto.iter().filter(|r| r.encendida && r.tareas.contains(&tarea));
        let suya = valen().any(|r| r.origen == Origen::Persona);
        let regla = valen().filter(|r| !suya || r.origen != Origen::Aprendida).min_by_key(|r| r.tareas.len());
        regla.map_or((reglas.ias[0], None), |r| (r.usa[0].ia, Some(r.texto.clone())))
    }
    /// A Claude se le acaba la cuota tres veces: queda la pregunta.
    fn pregunta(&self) -> Ajuste {
        (0..3).for_each(|dia| self.sin_cuota(dia, Claude));
        self.unico()
    }
}

const ESCRIBE: &str = "Antigravity escribe la documentación";

fn documenta(situacion: Situacion) -> Vec<(Que, Situacion)> {
    vec![(Que::Documenta { ia: Antigravity }, situacion)]
}

fn programa() -> Que {
    Que::Programa { ia: Antigravity, cansada: Claude }
}

#[test]
fn rf_48_antigravity_pasa_a_documentar_y_dice_por_que() {
    let m = mundo();
    m.dias(0, 13);
    assert_eq!(m.ajustes(), []);
    m.dias(14, 14);
    let ajuste = m.unico();
    assert_eq!((ajuste.que, ajuste.situacion), (Que::Documenta { ia: Antigravity }, Situacion::Activo));
    assert_eq!(ajuste.casos, 14);
    assert!(ajuste.desde >= INICIO + 14 * DIA);
    assert_eq!(m.elige(Tarea::Documentar), (Antigravity, Some(ESCRIBE.into())));
    m.dias(15, 17);
    assert_eq!((m.aprendidas().len(), m.ajustes()), (1, documenta(Situacion::Activo)));
}

#[test]
fn rf_48_apagada_en_el_proyecto_no_recibe_nada() {
    let m = mundo();
    m.proyectos.reglas.lock().unwrap().ias = vec![Claude, Codex];
    m.dias(0, 20);
    assert_eq!((m.ajustes(), m.aprendidas()), (vec![], vec![]));
}

#[test]
fn rf_48_sin_el_dato_o_sin_hueco_no_se_ajusta() {
    let casos: [&dyn Fn(&Mundo); 6] = [
        &|m| m.usa(&[(Claude, 80.0), (Codex, 40.0)]),
        &|m| m.usa(&[(Claude, 80.0), (Codex, 40.0), (Antigravity, 31.0)]),
        &|m| m.usa(&[(Claude, 69.0), (Codex, 40.0), (Antigravity, 10.0)]),
        &|m| m.usa(&[(Antigravity, 10.0)]),
        &|m| m.cuotas.0.lock().unwrap()[2].limite = Some((INICIO + 30 * DIA) / 1000),
        // Ya la usa más de una de cada diez veces.
        &|m| (0..3).for_each(|dia| m.ve(m.hecho(dia + 2, Antigravity))),
    ];
    for (i, prepara) in casos.iter().enumerate() {
        let m = mundo();
        m.dias(0, 1);
        prepara(&m);
        m.dias(5, 15);
        assert_eq!(m.ajustes(), [], "caso {i}");
    }
}

#[test]
fn rf_48_la_regla_de_la_persona_gana() {
    let m = mundo();
    let persona = |tareas: Vec<Tarea>| Regla {
        id: 40,
        texto: "Documenta Codex".into(),
        encendida: true,
        tareas,
        usa: vec![Preferencia { ia: Codex, modelo: None, esfuerzo: None }],
        otra_empresa: false,
        origen: Origen::Persona,
    };
    m.editar(|r| r.push(persona(vec![Tarea::Documentar])));
    m.dias(0, 20);
    assert_eq!(m.ajustes(), []);
    // Ya aprendido, una regla suya más ancha también manda.
    m.editar(|r| r.retain(|r| r.id != 40));
    m.dias(21, 21);
    assert_eq!(m.elige(Tarea::Documentar).0, Antigravity);
    m.editar(|r| r.push(persona(vec![Tarea::Documentar, Tarea::Pruebas])));
    assert_eq!(m.elige(Tarea::Documentar).0, Codex);
}

#[test]
fn rf_48_deja_puesto_lo_que_la_persona_elige_siempre() {
    let m = mundo();
    let prefiere = |ia| vec![(Que::Prefiere(Preferencia { ia, modelo: None, esfuerzo: None }), Situacion::Activo)];
    m.elige_a_mano(0, Codex);
    m.elige_a_mano(0, Codex);
    assert_eq!(m.ajustes(), []);
    // Lo que elige Malacate no rompe la racha.
    m.dias(0, 0);
    m.elige_a_mano(0, Codex);
    assert_eq!(m.ajustes(), prefiere(Codex));
    (0..2).for_each(|_| m.elige_a_mano(1, Claude));
    assert_eq!(m.ajustes(), prefiere(Codex));
    m.elige_a_mano(1, Claude);
    assert_eq!(m.ajustes(), prefiere(Claude));
    assert_eq!(m.aprendidas(), []);
    m.proyectos.reglas.lock().unwrap().ias = vec![Codex];
    assert_eq!(m.ajustes(), []);
}

#[test]
fn rf_48_lo_que_eligio_por_falta_de_cuota_no_es_un_gusto() {
    let m = mundo();
    m.usa(&[(Claude, 50.0), (Codex, 50.0), (Antigravity, 50.0)]);
    m.sin_cuota(0, Claude);
    (0..4).for_each(|_| m.elige_a_mano(0, Codex));
    assert_eq!(m.ajustes(), []);
    // Claude ya volvió a trabajar: ahora sí la elige.
    m.dias(1, 1);
    (0..3).for_each(|_| m.elige_a_mano(1, Codex));
    assert_eq!(m.unico().que, Que::Prefiere(Preferencia { ia: Codex, modelo: None, esfuerzo: None }));
}

#[test]
fn rf_48_deja_de_ponerlo_cuando_ya_estorba() {
    let m = mundo();
    (0..3).for_each(|_| m.elige_a_mano(0, Codex));
    for ia in [Claude, Antigravity] {
        m.elige_a_mano(0, ia);
    }
    assert_eq!(m.ajustes().len(), 1);
    m.elige_a_mano(0, Claude);
    assert_eq!(m.ajustes(), []);
    // Para volver a ponerlo hacen falta tres elecciones nuevas.
    (0..2).for_each(|_| m.elige_a_mano(0, Claude));
    assert_eq!(m.ajustes(), []);
    m.elige_a_mano(0, Claude);
    assert_eq!(m.unico().que, Que::Prefiere(Preferencia { ia: Claude, modelo: None, esfuerzo: None }));
}

/// Los umbrales, con personas inventadas: cuántas veces lo que se deja puesto acierta y cuántas estorba, de cada 100.
#[test]
fn rf_48_lo_que_deja_puesto_acierta_mas_de_lo_que_estorba() {
    let reglas = mundo().reglas();
    let mide = |persona: &dyn Fn(u64, u64) -> Ia| {
        let (mut acierta, mut estorba) = (0, 0);
        for semilla in 1..=200u64 {
            let mut azar = semilla.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let (mut hechos, mut desde, mut puesta) = (vec![], 0, None::<Preferencia>);
            for vez in 0..60 {
                azar ^= azar << 13;
                azar ^= azar >> 7;
                azar ^= azar << 17;
                let ia = persona(vez, azar >> 20);
                let elegida = Preferencia { ia, modelo: None, esfuerzo: None };
                match &puesta {
                    Some(p) if *p == elegida => acierta += 1,
                    Some(_) => estorba += 1,
                    None => {}
                }
                hechos.push(Hecho { a_mano: Some(elegida), ..hecho_de(vez as i64, ia) });
                if let Some((Que::Prefiere(p), _)) = umbrales::prefiere(&hechos[desde..], &reglas) {
                    puesta = Some(p);
                } else if puesta.as_ref().is_some_and(|p| umbrales::ya_no_prefiere(&hechos[desde..], p)) {
                    (puesta, desde) = (None, hechos.len());
                }
            }
        }
        (acierta / 120, estorba / 120)
    };
    let otra = |n: u64| [Codex, Antigravity][(n / 100 % 2) as usize];
    let casi = |de_cada_100: u64| move |_: u64, n: u64| if n % 100 < de_cada_100 { Claude } else { otra(n) };
    let cambia = |vez: u64, n: u64| if n % 100 >= 95 { Antigravity } else { [Claude, Codex][(vez / 30) as usize] };
    let sin_gusto = |_: u64, n: u64| [Claude, Codex, Antigravity][(n % 3) as usize];
    let medidas = [mide(&casi(90)), mide(&casi(75)), mide(&cambia), mide(&sin_gusto)];
    println!("{medidas:?}");
    let [fiel, casi_siempre, cambio, ninguno] = medidas;
    assert!(fiel.0 >= 75 && fiel.1 <= 12, "{medidas:?}");
    assert!(casi_siempre.0 >= 2 * casi_siempre.1, "{medidas:?}");
    assert!(cambio.0 >= 75 && cambio.1 <= 12, "{medidas:?}");
    assert!(ninguno.1 <= 25, "{medidas:?}");
}

#[test]
fn rf_49_sin_respuesta_no_cambia_nada() {
    let m = mundo();
    let antes = m.reglas();
    let ajuste = m.pregunta();
    assert_eq!((ajuste.que, ajuste.situacion, ajuste.casos), (programa(), Situacion::Pregunta, 3));
    (3..6).for_each(|dia| m.sin_cuota(dia, Claude));
    assert_eq!(m.unico().situacion, Situacion::Pregunta);
    assert_eq!(m.reglas(), antes);

    m.modulo.responder(ajuste.id, true).unwrap();
    assert_eq!(m.unico().situacion, Situacion::Activo);
    let texto = "El código empieza con Antigravity; después, Claude";
    for tarea in [Tarea::Implementar, Tarea::Reorganizar, Tarea::Depurar] {
        assert_eq!(m.elige(tarea), (Antigravity, Some(texto.into())));
    }
    // La familia de modelo que ya se usaba se conserva.
    assert_eq!(m.aprendidas()[0].usa[1].modelo.as_deref(), Some("opus"));
    assert_eq!(m.modulo.responder(ajuste.id, true), Err(ErrorAprendizaje::YaResuelto));
    assert_eq!(m.modulo.responder(999, true), Err(ErrorAprendizaje::NoExiste));
    assert_eq!(m.aprendidas().len(), 1);
}

#[test]
fn rf_49_con_un_no_no_se_vuelve_a_preguntar() {
    let m = mundo();
    // Libre para programar, pero no tanto como para que además le toque documentar.
    m.usa(&[(Claude, 90.0), (Antigravity, 50.0)]);
    let ajuste = m.pregunta();
    let antes = m.reglas();
    m.modulo.responder(ajuste.id, false).unwrap();
    assert_eq!(m.ajustes(), []);
    (20..30).for_each(|dia| m.sin_cuota(dia, Claude));
    assert_eq!((m.ajustes(), m.reglas()), (vec![], antes));
    assert_eq!(m.modulo.responder(ajuste.id, true), Err(ErrorAprendizaje::YaResuelto));
}

#[test]
fn rf_53_deshacer_devuelve_la_conducta_anterior() {
    let m = mundo();
    let antes = m.reglas();
    let conducta = m.elige(Tarea::Documentar);
    m.dias(0, 14);
    let id = m.unico().id;
    m.modulo.deshacer(id).unwrap();
    assert_eq!((m.reglas(), m.elige(Tarea::Documentar), m.ajustes()), (antes, conducta, vec![]));
    assert_eq!(m.modulo.deshacer(id), Err(ErrorAprendizaje::YaResuelto));
    assert_eq!(m.modulo.deshacer(999), Err(ErrorAprendizaje::NoExiste));
    // Con lo de antes no se vuelve a aprender: hacen falta otros 14 días.
    m.dias(15, 28);
    assert_eq!(m.ajustes(), []);
    m.dias(29, 29);
    assert_eq!(m.ajustes(), documenta(Situacion::Activo));
}

#[test]
fn rf_53_quitada_o_apagada_a_mano_queda_deshecha_y_editada_es_de_la_persona() {
    let quitar: fn(&mut Vec<Regla>) = |r| r.retain(|r| r.origen != Origen::Aprendida);
    let apagar: fn(&mut Vec<Regla>) = |r| r[0].encendida = false;
    let editar: fn(&mut Vec<Regla>) = |r| (r[0].origen, r[0].texto) = (Origen::Persona, "Mía".into());
    for cambio in [quitar, apagar, editar] {
        let m = mundo();
        m.dias(0, 14);
        let id = m.unico().id;
        m.editar(cambio);
        let mut suyas = m.reglas();
        // Una aprendida que la persona tocó ya es suya.
        suyas
            .reparto
            .iter_mut()
            .for_each(|r| r.origen = if r.origen == Origen::Aprendida { Origen::Persona } else { r.origen });
        m.dias(15, 20);
        assert_eq!((m.ajustes(), m.reglas()), (vec![], suyas.clone()));
        assert_eq!(m.modulo.deshacer(id), Err(ErrorAprendizaje::YaResuelto));
        m.modulo.pausar(1, true).unwrap();
        m.modulo.pausar(1, false).unwrap();
        assert_eq!(m.reglas(), suyas);
    }
}

#[test]
fn rf_53_al_borrar_no_queda_ningun_conteo() {
    let m = mundo();
    let antes = m.reglas();
    m.dias(0, 14);
    (0..3).for_each(|_| m.elige_a_mano(14, Codex));
    (15..18).for_each(|dia| m.sin_cuota(dia, Claude));
    assert_eq!(m.ajustes().len(), 3);
    m.modulo.pausar(1, true).unwrap();
    m.modulo.borrar(1).unwrap();
    let vacio = m.aprendido();
    assert!(vacio.pausa);
    assert_eq!(vacio.ajustes, []);
    assert!(vacio.por_saber.iter().all(|c| c.casos == 0 && c.modelo.is_none()), "{vacio:?}");
    assert_eq!(m.reglas(), antes);
    let filas = |tabla: &str| {
        let sql = format!("SELECT count(*) FROM {tabla}");
        m.proyectos.base.con(|c| c.query_row(&sql, [], |f| f.get::<_, i64>(0))).unwrap()
    };
    assert_eq!((filas("aprendizaje_hechos"), filas("aprendizaje_ajustes")), (0, 0));
}

#[test]
fn rf_53_en_pausa_no_aprende_ni_aplica() {
    let m = mundo();
    m.dias(0, 14);
    m.modulo.pausar(1, true).unwrap();
    assert!(m.aprendido().pausa);
    assert!(!m.aprendidas()[0].encendida);
    assert_ne!(m.elige(Tarea::Documentar).0, Antigravity);
    (15..18).for_each(|dia| m.sin_cuota(dia, Claude));
    (0..3).for_each(|_| m.elige_a_mano(18, Codex));
    assert_eq!(m.ajustes(), documenta(Situacion::Activo));
    m.modulo.pausar(1, false).unwrap();
    assert!(!m.aprendido().pausa);
    assert_eq!(m.elige(Tarea::Documentar).0, Antigravity);
    assert_eq!(m.ajustes(), documenta(Situacion::Activo));

    // Un sí dado en pausa queda guardado, sin aplicarse hasta reanudar.
    let m = mundo();
    let id = m.pregunta().id;
    m.modulo.pausar(1, true).unwrap();
    m.modulo.responder(id, true).unwrap();
    assert!(!m.aprendidas()[0].encendida);
    m.modulo.pausar(1, false).unwrap();
    assert!(m.aprendidas()[0].encendida);
}

#[test]
fn una_version_nueva_empieza_en_cero() {
    let m = mundo();
    m.dias(0, 4);
    m.ve(Hecho { tarea: Some(Tarea::Documentar), ..m.hecho(5, Claude) });
    m.ve(Hecho { resultado: Final::Fallo, ..m.hecho(5, Claude) });
    let conteo = |ia, modelo: Option<&str>, casos| Conteo { ia, modelo: modelo.map(Into::into), casos };
    let claude = |m: &Mundo| m.aprendido().por_saber.remove(0);
    assert_eq!(claude(&m), conteo(Claude, Some("Claude-1"), 5));
    assert_eq!(m.aprendido().por_saber[1], conteo(Codex, None, 0));
    assert_eq!(m.aprendido().hacen_falta, 30);
    m.ve(Hecho { modelo: Some("Claude-2".into()), ..m.hecho(6, Claude) });
    assert_eq!(claude(&m), conteo(Claude, Some("Claude-2"), 1));
}

#[test]
fn tres_fallos_apagan_el_ajuste() {
    let m = mundo();
    m.dias(0, 14);
    let con = |resultado| {
        let regla = Some(ESCRIBE.to_string());
        m.ve(Hecho { regla, resultado, ..m.hecho(15, Antigravity) });
    };
    use Final::*;
    [Fallo, Fallo, Termino, Fallo, Detenido, SinCuota, Fallo].into_iter().for_each(con);
    assert_eq!(m.ajustes(), documenta(Situacion::Activo));
    con(Fallo);
    assert_eq!(m.ajustes(), documenta(Situacion::Apagado));
    assert!(!m.aprendidas()[0].encendida);
    m.dias(16, 40);
    m.modulo.pausar(1, true).unwrap();
    m.modulo.pausar(1, false).unwrap();
    assert_eq!(m.ajustes(), documenta(Situacion::Apagado));
    assert!(!m.aprendidas()[0].encendida);
    m.modulo.deshacer(m.unico().id).unwrap();
    assert_eq!(m.aprendidas(), []);
}

#[test]
fn si_no_se_puede_guardar_la_regla_no_queda_ajuste_y_se_reintenta() {
    let m = mundo();
    m.dias(0, 13);
    m.proyectos.falla.store(true, Ordering::SeqCst);
    assert!(matches!(m.modulo.observar(&m.hecho(14, Claude)), Err(ErrorAprendizaje::Fallo(_))));
    assert_eq!((m.ajustes(), m.aprendidas()), (vec![], vec![]));
    m.proyectos.falla.store(false, Ordering::SeqCst);
    m.dias(15, 15);
    assert_eq!((m.ajustes(), m.aprendidas().len()), (documenta(Situacion::Activo), 1));

    let m = mundo();
    let id = m.pregunta().id;
    m.proyectos.falla.store(true, Ordering::SeqCst);
    assert!(m.modulo.responder(id, true).is_err());
    assert_eq!(m.unico().situacion, Situacion::Pregunta);
}

#[test]
fn un_corte_a_media_aplicacion_no_duplica_ni_deja_reglas_sueltas() {
    let m = mundo();
    m.dias(0, 13);
    m.proyectos.se_corta.store(true, Ordering::SeqCst);
    let ultimo = m.hecho(14, Claude);
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| m.modulo.observar(&ultimo))).is_err());
    assert_eq!(m.aprendidas(), []);
    m.ve(ultimo);
    assert_eq!((m.ajustes(), m.aprendidas().len()), (documenta(Situacion::Activo), 1));
}

#[test]
fn llamadas_a_la_vez_no_duplican() {
    let m = mundo();
    m.dias(0, 13);
    std::thread::scope(|hilos| {
        for _ in 0..8 {
            hilos.spawn(|| m.ve(m.hecho(14, Claude)));
        }
    });
    assert_eq!((m.ajustes(), m.aprendidas().len()), (documenta(Situacion::Activo), 1));
    let m = mundo();
    let id = m.pregunta().id;
    let bien = std::thread::scope(|hilos| {
        let todos: Vec<_> = (0..8).map(|_| hilos.spawn(|| m.modulo.responder(id, true).is_ok())).collect();
        todos.into_iter().map(|h| h.join()).filter(|r| matches!(r, Ok(true))).count()
    });
    assert_eq!((bien, m.aprendidas().len()), (1, 1));
}

#[test]
fn el_mismo_turno_cuenta_una_vez_y_sobrevive_a_reabrir() {
    let m = mundo();
    let repetido = Hecho { resultado: Final::SinCuota, ..m.hecho(0, Claude) };
    (0..3).for_each(|_| m.ve(repetido.clone()));
    assert_eq!(m.ajustes(), []);
    (1..3).for_each(|dia| m.sin_cuota(dia, Claude));
    let base = Base::abrir(&m.carpeta.path().join("datos.db")).unwrap();
    let otro = ModuloAprendizaje::abrir(base, m.proyectos.clone(), m.cuotas.clone()).unwrap();
    assert_eq!(otro.aprendido(1).unwrap().ajustes, [m.unico()]);
    assert_eq!(otro.aprendido(7), Err(ErrorAprendizaje::NoExiste));
}

#[test]
fn nunca_toca_permisos_ias_apagadas_ni_dinero() {
    let m = mundo();
    m.proyectos.reglas.lock().unwrap().ias = vec![Claude, Codex];
    m.usa(&[(Claude, 90.0), (Codex, 5.0), (Antigravity, 0.0)]);
    let antes = m.reglas();
    m.dias(0, 14);
    (15..18).for_each(|dia| m.sin_cuota(dia, Claude));
    let preguntas: Vec<i64> =
        m.aprendido().ajustes.iter().filter(|a| a.situacion == Situacion::Pregunta).map(|a| a.id).collect();
    preguntas.iter().for_each(|id| m.modulo.responder(*id, true).unwrap());
    let despues = m.reglas();
    assert_eq!((&despues.ias, despues.modo, despues.relevo), (&antes.ias, antes.modo, antes.relevo));
    let aprendidas = m.aprendidas();
    assert_eq!(aprendidas.len(), 2);
    assert!(aprendidas.iter().flat_map(|r| &r.usa).all(|p| p.ia != Antigravity));
    let mut ids: Vec<i64> = despues.reparto.iter().map(|r| r.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), despues.reparto.len());
    let resto: Vec<Regla> = despues.reparto.into_iter().filter(|r| r.origen != Origen::Aprendida).collect();
    assert_eq!(resto, antes.reparto);
}

#[test]
fn recorrido_de_60_dias_inventados() {
    let m = mundo();
    let mut respondida = false;
    for dia in 0..60 {
        // Claude casi siempre; cada cinco días se le acaba la cuota y la persona pide Codex.
        m.ve(m.hecho(dia, Claude));
        if dia % 5 == 4 {
            m.sin_cuota(dia, Claude);
            m.elige_a_mano(dia, Codex);
        }
        let pregunta = m.aprendido().ajustes.into_iter().find(|a| a.situacion == Situacion::Pregunta);
        if let Some(pregunta) = pregunta {
            assert!(!respondida, "solo pregunta una vez");
            m.modulo.responder(pregunta.id, true).unwrap();
            respondida = true;
        }
    }
    // Codex siempre fue por necesidad: no es lo que prefiere.
    let mut hay: Vec<Que> = m.aprendido().ajustes.into_iter().map(|a| a.que).collect();
    hay.sort_by_key(|que| format!("{que:?}"));
    assert_eq!(hay, [Que::Documenta { ia: Antigravity }, programa()]);
    assert_eq!(m.aprendidas().len(), 2);
    assert_eq!(m.elige(Tarea::Documentar).0, Antigravity);
    assert_eq!(m.elige(Tarea::Implementar).0, Antigravity);
    let por_saber = m.aprendido().por_saber;
    assert_eq!(por_saber.iter().map(|c| c.casos).collect::<Vec<_>>(), [60, 12, 0]);
}

#[test]
fn rf_53_apagar_y_encender_a_mano_no_deja_una_regla_sin_dueno() {
    let m = mundo();
    m.dias(0, 14);
    m.editar(|r| r[0].encendida = false);
    assert_eq!(m.ajustes(), vec![]);
    m.editar(|r| r[0].encendida = true);
    m.dias(15, 20);
    assert_eq!((m.aprendidas(), m.ajustes()), (vec![], vec![]));
}

#[test]
fn rf_49_tres_hilos_que_topan_a_la_vez_son_un_solo_corte() {
    let m = mundo();
    for minuto in 0..3 {
        let mut hecho = m.hecho(0, Claude);
        (hecho.resultado, hecho.cuando) = (Final::SinCuota, hecho.cuando + minuto * 60_000);
        m.ve(hecho);
    }
    assert_eq!(m.ajustes(), vec![]);
}

#[test]
fn con_veinte_mil_turnos_aprender_no_hace_esperar() {
    let m = mundo();
    m.dias(0, 0);
    m.modulo
        .base
        .con(|c| {
            c.execute_batch(
                "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000)
                 INSERT INTO aprendizaje_hechos SELECT h.turno + 100000 + i, h.proyecto, h.cuando + i, h.datos
                 FROM aprendizaje_hechos h, n;",
            )
        })
        .unwrap();
    let empezo = std::time::Instant::now();
    m.dias(1, 1);
    // Sin optimizar y en una máquina ocupada tiene que sobrar.
    assert!(empezo.elapsed().as_millis() < 900, "{:?}", empezo.elapsed());
    assert_eq!(repositorio::hechos(&m.modulo.base, 1).unwrap().len(), 20_002);
}

#[test]
fn rf_131_suma_lo_que_quedo_bien_por_combinacion() {
    let m = mundo();
    let base = |turno, proyecto, bien| Calificado {
        turno,
        proyecto,
        ia: Claude,
        modelo: "opus".into(),
        esfuerzo: Some("high".into()),
        tarea: Tarea::Depurar,
        nivel: Nivel::Alto,
        bien,
        cuando: INICIO,
    };
    let califica = |c: Calificado| m.modulo.calificar(&c).unwrap();
    let suma = || {
        let todo = m.modulo.rendido().unwrap();
        todo.into_iter().map(|r| (r.nivel, r.bien, r.de, r.de_prueba)).collect::<Vec<_>>()
    };
    califica(base(1, 1, true));
    califica(base(2, 1, false));
    // La última palabra del mismo turno reemplaza a la anterior.
    califica(base(2, 1, true));
    califica(Calificado { nivel: Nivel::Medio, ..base(3, 1, false) });
    assert_eq!(suma(), [(Nivel::Alto, 2, 2, false), (Nivel::Medio, 0, 1, false)]);
    m.modulo.olvidar_calificacion(3).unwrap();
    assert_eq!(suma(), [(Nivel::Alto, 2, 2, false)]);

    // Las pruebas van aparte y se quitan sin tocar lo demás.
    let Calificado { ia, modelo, esfuerzo, tarea, nivel, .. } = base(0, 1, true);
    m.modulo.anotar_prueba(&Probado { ia, modelo, esfuerzo, tarea, nivel, bien: false, cuando: INICIO }).unwrap();
    assert_eq!(suma(), [(Nivel::Alto, 2, 2, false), (Nivel::Alto, 0, 1, true)]);
    m.modulo.borrar_pruebas().unwrap();
    assert_eq!(suma(), [(Nivel::Alto, 2, 2, false)]);

    // En pausa no se usa ni se guarda; al borrar, no queda nada.
    m.modulo.pausar(1, true).unwrap();
    califica(base(4, 1, true));
    assert_eq!(suma(), []);
    m.modulo.pausar(1, false).unwrap();
    assert_eq!(suma(), [(Nivel::Alto, 2, 2, false)]);
    m.modulo.borrar(1).unwrap();
    assert_eq!(suma(), []);
}
