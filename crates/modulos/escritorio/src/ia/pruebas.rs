use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};
use std::thread;

type AlGesto = Box<dyn Fn(&Falsa, &Gesto) + Send + Sync>;

/// Una pantalla de mentira: cada ventana es de un color y apunta lo que se le hizo.
struct Falsa {
    pila: Mutex<Vec<EnPantalla>>,
    /// Lo que cambia dentro de la ventana, sin que se mueva.
    colores: Mutex<HashMap<u32, u8>>,
    raton: Mutex<(i32, i32)>,
    hecho: Mutex<Vec<Gesto>>,
    al_gesto: Mutex<Option<AlGesto>>,
    /// Una mano que mueve el ratón sin parar.
    mano: AtomicI32,
}

struct Prestado(Arc<Falsa>);

impl Manejador for Prestado {
    fn impedimento(&self) -> Option<ErrorEscritorio> {
        None
    }
    fn pila(&self) -> R<Vec<EnPantalla>> {
        Ok(self.0.pila.lock().unwrap().clone())
    }
    fn activa(&self) -> R<Option<u32>> {
        Ok(self.pila()?.iter().find(|v| v.activa).map(|v| v.id))
    }
    fn traer(&self, ventana: &EnPantalla) -> R<()> {
        self.0.al_frente(ventana.id);
        Ok(())
    }
    fn pantalla(&self) -> R<Marco> {
        Ok(Marco { x: 0, y: 0, ancho: 1000, alto: 800 })
    }
    fn foto(&self, marco: Marco) -> R<Foto> {
        let mut foto = Foto::lisa(marco.ancho, marco.alto, [0; 3]);
        let colores = self.0.colores.lock().unwrap();
        for v in self.pila()?.iter().rev() {
            let Some(m) = v.caja.cruce(&marco) else { continue };
            let color = colores.get(&v.id).copied().unwrap_or(v.id as u8 * 20);
            foto.pegar(&Foto::lisa(m.ancho, m.alto, [color; 3]), (m.x - marco.x) as u32, (m.y - marco.y) as u32);
        }
        Ok(foto)
    }
    fn raton(&self) -> R<(i32, i32)> {
        let mut raton = self.0.raton.lock().unwrap();
        raton.0 += self.0.mano.load(Ordering::SeqCst);
        Ok(*raton)
    }
    fn gesto(&self, gesto: &Gesto) -> R<()> {
        if let Gesto::Mover(x, y) = gesto {
            *self.0.raton.lock().unwrap() = (*x, *y);
        }
        self.0.hecho.lock().unwrap().push(gesto.clone());
        let al_gesto = self.0.al_gesto.lock().unwrap().take();
        if let Some(que) = al_gesto {
            que(&self.0, gesto);
            self.0.al_gesto.lock().unwrap().get_or_insert(que);
        }
        Ok(())
    }
}

impl Falsa {
    fn al_frente(&self, id: u32) {
        let mut pila = self.pila.lock().unwrap();
        pila.sort_by_key(|v| v.id != id);
        pila.iter_mut().for_each(|v| v.activa = v.id == id);
    }
    fn abrir(&self, v: EnPantalla) {
        let id = v.id;
        self.pila.lock().unwrap().push(v);
        self.al_frente(id);
    }
    fn quitar_hecho(&self) -> Vec<Gesto> {
        std::mem::take(&mut self.hecho.lock().unwrap())
    }
    /// Lo que quedó apretado.
    fn apretado(&self) -> i32 {
        let suma = |g: &Gesto| match g {
            Gesto::Boton(_, true) | Gesto::Tecla(_, true) => 1,
            Gesto::Boton(_, false) | Gesto::Tecla(_, false) => -1,
            _ => 0,
        };
        self.hecho.lock().unwrap().iter().map(suma).sum()
    }
}

fn ventana(id: u32, pid: u32, app: &str, titulo: &str, (x, y, ancho, alto): (i32, i32, u32, u32)) -> EnPantalla {
    let marco = Marco { x, y, ancho, alto };
    EnPantalla { id, pid, app: app.into(), titulo: titulo.into(), marco, caja: marco, activa: false, emergente: false }
}

/// Blender (1), otra ventana suya (2), una terminal (3) y un navegador encima (4).
fn escena() -> (Arc<DeIa>, Arc<Falsa>) {
    let pila = vec![
        EnPantalla { activa: true, ..ventana(4, 70, "Firefox", "Correo", (600, 0, 300, 300)) },
        ventana(1, 50, "Blender", "casa.blend", (100, 100, 600, 400)),
        ventana(2, 50, "Blender", "otra", (0, 600, 200, 200)),
        ventana(3, 60, "Gnome-terminal", "bash", (0, 0, 300, 300)),
    ];
    let falsa = Arc::new(Falsa {
        pila: Mutex::new(pila),
        colores: Mutex::default(),
        raton: Mutex::new((5, 5)),
        hecho: Mutex::default(),
        al_gesto: Mutex::default(),
        mano: AtomicI32::new(0),
    });
    let de_ia = Arc::new(DeIa::nueva(Box::new(Prestado(falsa.clone()))));
    assert_eq!(de_ia.empezar(1, Ia::Claude).len(), 7);
    (de_ia, falsa)
}

fn pide(de_ia: &DeIa, hilo: i64, cual: &str, datos: Value) -> R<Dicho> {
    let clave = format!("{PREFIJO}{cual}");
    let accion = de_ia.preparar(hilo, &clave, &datos.to_string())?;
    de_ia.usar(hilo, &clave, &datos.to_string(), &accion)
}

/// Con Blender prestada y la captura 1 en la mano.
fn prestada() -> (Arc<DeIa>, Arc<Falsa>) {
    let (de_ia, falsa) = escena();
    de_ia.prestar(1, 1).unwrap();
    let dice = pide(&de_ia, 1, "pedir", json!({"para": "Blender"})).unwrap();
    assert!(dice.texto.contains("Captura 1, de «Blender: casa.blend»: 600 de ancho por 400 de alto"), "{}", dice.texto);
    assert_eq!(dice.imagenes.len(), 1);
    falsa.quitar_hecho();
    (de_ia, falsa)
}

fn pulsa(captura: u64) -> Value {
    json!({"captura": captura, "x": 50, "y": 60, "que": "Abrir el menú"})
}

#[test]
fn rf_72_solo_se_ofrecen_ventanas_que_se_pueden_prestar() {
    let (de_ia, falsa) = escena();
    let ids = || de_ia.ventanas().unwrap().iter().map(|v| (v.id, v.con_sesiones)).collect::<Vec<_>>();
    assert_eq!(ids(), [(4, true), (1, false), (2, false)]);
    for (app, titulo) in [("KeePassXC", "llaves"), ("systemsettings", "x"), ("ApplicationFrameHost", "Configuración")]
    {
        falsa.abrir(ventana(9, 90, app, titulo, (0, 0, 300, 300)));
        assert!(ids().iter().all(|(id, _)| *id != 9), "{app}");
        assert_eq!(de_ia.prestar(1, 9), Err(ErrorEscritorio::NoEsta));
        falsa.pila.lock().unwrap().retain(|v| v.id != 9);
    }
    falsa.abrir(ventana(9, std::process::id(), "Otra", "La propia Malacate", (0, 0, 300, 300)));
    assert!(ids().iter().all(|(id, _)| *id != 9));
    // Sin ventana no hay nada que ver ni que pulsar.
    for cual in ["ver", "pulsar"] {
        assert_eq!(pide(&de_ia, 1, cual, pulsa(1)).unwrap_err(), SIN_VENTANA);
    }
    assert!(pide(&de_ia, 1, "pedir", json!({"para": "Blender"})).unwrap_err().contains("no eligió"));
}

#[test]
fn rf_72_pulsa_donde_dice_la_captura_y_cada_una_sirve_una_vez() {
    let (de_ia, falsa) = prestada();
    let dice =
        pide(&de_ia, 1, "pulsar", json!({"captura": 1, "x": 50, "y": 60, "veces": 2, "con": "ctrl", "que": "Elegir"}));
    assert!(dice.unwrap().texto.starts_with("Captura 2"));
    let clic = [Gesto::Boton(Boton::Izquierdo, true), Gesto::Boton(Boton::Izquierdo, false)];
    let mut espera = vec![Gesto::Mover(150, 160), Gesto::Tecla(Tecla::Ctrl, true)];
    espera.extend([clic.clone(), clic].concat());
    espera.push(Gesto::Tecla(Tecla::Ctrl, false));
    assert_eq!(falsa.quitar_hecho(), espera);
    assert!(pide(&de_ia, 1, "pulsar", pulsa(1)).unwrap_err().contains("la última que recibiste"));
    let fuera = json!({"captura": 2, "x": 700, "y": 10, "que": "x"});
    assert!(pide(&de_ia, 1, "pulsar", fuera).unwrap_err().contains("fuera de la captura"));
    assert!(falsa.quitar_hecho().is_empty());
    let estado = de_ia.estado(1).unwrap();
    assert_eq!((&*estado.app, estado.ultimo.as_deref(), estado.tomada), ("Blender", Some("Elegir"), false));
    assert!(estado.recorte > Some(1) && de_ia.recorte(1).unwrap().starts_with(b"\x89PNG"));
}

#[test]
fn rf_72_si_la_ventana_ya_no_es_la_que_vio_no_hace_nada() {
    // Cambió por dentro.
    let (de_ia, falsa) = prestada();
    falsa.colores.lock().unwrap().insert(1, 250);
    assert!(pide(&de_ia, 1, "pulsar", pulsa(1)).unwrap_err().contains("cambió"));
    assert!(pide(&de_ia, 1, "teclas", json!({"captura": 1, "teclas": ["g"], "que": "x"})).is_err());
    // Se movió.
    let (de_ia, movida) = prestada();
    movida.pila.lock().unwrap().iter_mut().find(|v| v.id == 1).unwrap().marco.x += 1;
    assert!(pide(&de_ia, 1, "pulsar", pulsa(1)).unwrap_err().contains("cambió"));
    // Se cerró: también se acaba el permiso, aunque quede otra del mismo programa.
    let (de_ia, cerrada) = prestada();
    cerrada.pila.lock().unwrap().retain(|v| v.id != 1);
    assert_eq!(pide(&de_ia, 1, "pulsar", pulsa(1)).unwrap_err(), SE_CERRO);
    assert!(de_ia.estado(1).is_none());
    // Vieja.
    let (de_ia, vieja) = prestada();
    de_ia.mesas().get_mut(&1).unwrap().visto.as_mut().unwrap().cuando -= CADUCA + Duration::from_secs(1);
    assert!(pide(&de_ia, 1, "pulsar", pulsa(1)).unwrap_err().contains("vieja"));
    for falsa in [falsa, movida, cerrada, vieja] {
        assert!(falsa.quitar_hecho().is_empty());
    }
}

#[test]
fn rf_72_lo_que_no_se_presto_sale_gris_y_no_se_pulsa() {
    let (de_ia, falsa) = prestada();
    // Siempre encima, como una llamada o un aviso: traer la otra no la quita.
    let mut aviso = ventana(8, 80, "Aviso", "código 1234", (120, 130, 80, 80));
    aviso.emergente = true;
    falsa.pila.lock().unwrap().insert(0, aviso);
    let dice = pide(&de_ia, 1, "ver", json!({})).unwrap();
    assert!(dice.texto.contains("Lo gris es otra ventana"), "{}", dice.texto);
    {
        let mesas = de_ia.mesas();
        let foto = &mesas[&1].visto.as_ref().unwrap().foto;
        let punto = |x: usize, y: usize| foto.rgb[(y * 600 + x) * 3];
        assert_eq!((punto(60, 60), punto(300, 300)), (128, 20));
    }
    assert!(pide(&de_ia, 1, "pulsar", pulsa(2)).unwrap_err().contains("otra ventana encima"));
    let arrastra = json!({"captura": 2, "x": 300, "y": 300, "hasta_x": 60, "hasta_y": 60, "que": "x"});
    assert!(pide(&de_ia, 1, "arrastrar", arrastra).unwrap_err().contains("otra ventana encima"));
    assert!(falsa.quitar_hecho().is_empty());
}

#[test]
fn rf_72_un_dialogo_de_la_app_cuenta_y_sus_otras_ventanas_no() {
    let (de_ia, falsa) = prestada();
    falsa.abrir(ventana(6, 50, "Blender", "Guardar como", (200, 200, 300, 200)));
    let dice = pide(&de_ia, 1, "ver", json!({})).unwrap();
    assert!(dice.texto.contains("Blender: Guardar como»: 300 de ancho"), "{}", dice.texto);
    falsa.pila.lock().unwrap().retain(|v| v.id != 6);
    // La que ya tenía abierta no se prestó: se vuelve a la de antes.
    falsa.al_frente(2);
    let dice = pide(&de_ia, 1, "ver", json!({})).unwrap();
    assert!(dice.texto.contains("casa.blend"), "{}", dice.texto);
}

#[test]
fn rf_72_si_una_tecla_abre_un_dialogo_las_demas_no_se_pulsan() {
    let (de_ia, falsa) = prestada();
    *falsa.al_gesto.lock().unwrap() = Some(Box::new(|falsa, g| {
        if *g == Gesto::Tecla(Tecla::Letra('o'), true) {
            falsa.abrir(ventana(6, 50, "Blender", "Abrir", (200, 200, 300, 200)));
        }
    }));
    let teclas = json!({"captura": 1, "teclas": ["ctrl+o", "Enter", "y"], "que": "Abrir un archivo"});
    let dice = pide(&de_ia, 1, "teclas", teclas).unwrap();
    assert!(dice.texto.starts_with("Se abrió otra ventana tras la tecla 1 de 3."), "{}", dice.texto);
    assert_eq!(falsa.quitar_hecho().len(), 4);

    // Y si pasó adelante otro programa, se para.
    let (de_ia, falsa) = prestada();
    *falsa.al_gesto.lock().unwrap() = Some(Box::new(|falsa, _| falsa.al_frente(4)));
    let largo = json!({"captura": 1, "texto": "a".repeat(100), "que": "Escribir el título"});
    assert!(pide(&de_ia, 1, "escribir", largo).unwrap_err().contains("Otra ventana pasó adelante"));
    assert_eq!(falsa.quitar_hecho(), [Gesto::Texto("a".repeat(TROZO))]);
}

#[test]
fn rf_72_si_la_persona_mueve_el_raton_la_ia_suelta_todo_y_espera() {
    let (de_ia, falsa) = prestada();
    *falsa.al_gesto.lock().unwrap() = Some(Box::new(|falsa, g| {
        if matches!(g, Gesto::Boton(_, true)) {
            falsa.mano.store(3, Ordering::SeqCst);
        }
    }));
    let arrastra = json!({"captura": 1, "x": 50, "y": 60, "hasta_x": 300, "hasta_y": 300, "con": "shift", "que": "x"});
    assert_eq!(pide(&de_ia, 1, "arrastrar", arrastra).unwrap_err(), LA_TOMO);
    assert_eq!(falsa.apretado(), 0);
    assert!(de_ia.estado(1).unwrap().tomada);
    falsa.mano.store(0, Ordering::SeqCst);
    *falsa.al_gesto.lock().unwrap() = None;
    // Ya mira, pero hasta que se lo devuelvan.
    let otra = de_ia.clone();
    let mira = thread::spawn(move || pide(&otra, 1, "ver", json!({})));
    thread::sleep(Duration::from_millis(150));
    assert!(!mira.is_finished());
    de_ia.tomar(1, false);
    assert!(mira.join().unwrap().is_ok());
}

#[test]
fn rf_72_si_la_persona_ya_lo_estaba_moviendo_la_ia_no_empieza() {
    let (de_ia, falsa) = prestada();
    falsa.mano.store(3, Ordering::SeqCst);
    let pulsa = json!({"captura": 1, "x": 50, "y": 60, "que": "x"});
    assert_eq!(pide(&de_ia, 1, "pulsar", pulsa).unwrap_err(), LA_TOMO);
    assert!(de_ia.estado(1).unwrap().tomada && falsa.quitar_hecho().is_empty());
}

#[test]
fn rf_72_un_salto_del_raton_que_hace_el_programa_no_cuenta_como_la_persona() {
    let (de_ia, falsa) = prestada();
    *falsa.al_gesto.lock().unwrap() = Some(Box::new(|falsa, g| {
        if matches!(g, Gesto::Boton(_, true)) {
            falsa.raton.lock().unwrap().0 += 200;
        }
    }));
    let arrastra = json!({"captura": 1, "x": 50, "y": 60, "hasta_x": 300, "hasta_y": 300, "que": "x"});
    pide(&de_ia, 1, "arrastrar", arrastra).unwrap();
}

#[test]
fn rf_72_detener_corta_a_la_mitad_y_no_deja_nada_apretado() {
    let (de_ia, falsa) = prestada();
    let otra = de_ia.clone();
    let largo = json!({"captura": 1, "texto": "a".repeat(5_000), "que": "Escribir"});
    let escribe = thread::spawn(move || pide(&otra, 1, "escribir", largo));
    while falsa.hecho.lock().unwrap().len() < 3 {
        thread::sleep(Duration::from_millis(5));
    }
    let desde = Instant::now();
    de_ia.terminar(1);
    assert_eq!(escribe.join().unwrap().unwrap_err(), SE_ACABO);
    assert!(desde.elapsed() < Duration::from_secs(1) && falsa.hecho.lock().unwrap().len() < 20);

    let (de_ia, falsa) = prestada();
    let otra = de_ia.clone();
    *falsa.al_gesto.lock().unwrap() = Some(Box::new(move |_, g| {
        if matches!(g, Gesto::Boton(_, true)) {
            otra.terminar(1);
        }
    }));
    let arrastra = json!({"captura": 1, "x": 50, "y": 60, "hasta_x": 300, "hasta_y": 300, "con": "ctrl", "que": "x"});
    assert_eq!(pide(&de_ia, 1, "arrastrar", arrastra).unwrap_err(), SE_ACABO);
    assert_eq!(falsa.apretado(), 0);
}

#[test]
fn rf_72_el_permiso_es_de_un_hilo_y_de_una_ia() {
    let (de_ia, _falsa) = prestada();
    // Otro hilo no usa el ratón a la vez.
    de_ia.empezar(2, Ia::Codex);
    de_ia.prestar(2, 4).unwrap();
    assert!(pide(&de_ia, 2, "pedir", json!({"para": "x"})).unwrap_err().contains("Otro hilo"));
    de_ia.terminar(1);
    assert!(pide(&de_ia, 2, "pedir", json!({"para": "x"})).is_ok());
    de_ia.terminar(2);
    assert!(pide(&de_ia, 1, "ver", json!({})).unwrap_err().contains("ya no está disponible"));
    // El turno siguiente la conserva; otra IA la tiene que pedir.
    de_ia.empezar(1, Ia::Claude);
    assert!(pide(&de_ia, 1, "pulsar", pulsa(1)).unwrap_err().contains("captura"), "se mira antes de seguir");
    assert!(pide(&de_ia, 1, "ver", json!({})).is_ok());
    de_ia.terminar(1);
    de_ia.empezar(1, Ia::Codex);
    assert_eq!(pide(&de_ia, 1, "ver", json!({})).unwrap_err(), SIN_VENTANA);
    // Y la persona la quita cuando quiera.
    de_ia.prestar(1, 1).unwrap();
    de_ia.quitar(1);
    assert!(de_ia.estado(1).is_none());
}

#[test]
fn rf_72_lo_delicado_se_reconoce_y_las_contrasenas_no_se_escriben() {
    let (de_ia, _falsa) = prestada();
    let es = |cual: &str, mut datos: Value| {
        datos["captura"] = 1.into();
        match de_ia.preparar(1, &format!("{PREFIJO}{cual}"), &datos.to_string()) {
            Ok(Accion::Manejar { delicado, que, .. }) => Ok((delicado, que)),
            Ok(otra) => panic!("{otra:?}"),
            Err(e) => Err(e),
        }
    };
    let clic = |que: &str| es("pulsar", json!({"x": 1, "y": 2, "que": que})).unwrap().0;
    for que in
        ["Borrar el cubo", "Envía el correo", "Delete everything", "Eliminar", "Pagar ahora", "Vaciar la papelera"]
    {
        assert!(clic(que), "{que}");
    }
    for que in ["Abrir la página 2", "Cambiar el display", "Escoger el environment", "Guardar"] {
        assert!(!clic(que), "{que}");
    }
    assert!(es("pulsar", json!({"x": 1, "y": 2, "que": "Aceptar", "delicado": true})).unwrap().0);
    assert!(es("teclas", json!({"teclas": ["g", "supr"], "que": "Quitarlo"})).unwrap().0);
    assert!(!es("mover", json!({"x": 1, "y": 2, "rueda": 3, "que": "Ver el botón de borrar"})).unwrap().0);
    // Se enseña lo que de verdad se manda.
    let (_, que) = es("escribir", json!({"texto": "rm -rf /", "que": "Poner el título"})).unwrap();
    assert_eq!(que, "Poner el título\nEscribe: rm -rf /");
    for que in ["Escribir la contraseña", "Poner el PIN", "El password de la cuenta", "Número de tarjeta"] {
        assert!(es("escribir", json!({"texto": "1234", "que": que})).unwrap_err().contains("los escribe la persona"));
    }
    assert!(es("pulsar", json!({"x": 1, "y": 2})).unwrap_err().contains("«que»"));
}

#[test]
fn rf_72_una_zona_se_ve_de_cerca_y_sus_puntos_siguen_siendo_los_mismos() {
    let (de_ia, falsa) = prestada();
    let dice = pide(&de_ia, 1, "ver", json!({"zona": [40, 50, 100, 80]})).unwrap();
    assert!(dice.texto.contains("100 de ancho por 80 de alto"), "{}", dice.texto);
    pide(&de_ia, 1, "pulsar", json!({"captura": 2, "x": 10, "y": 10, "que": "Pulsar"})).unwrap();
    assert_eq!(falsa.quitar_hecho()[0], Gesto::Mover(150, 160));
}
