use super::*;
use contratos::credenciales::{Credencial, Entrada, ErrorCredenciales, PorGuardar};

/// Una página de mentira: contesta lo que se le deja y apunta lo que se le pidió.
#[derive(Default)]
struct Falsa {
    donde: Mutex<Option<String>>,
    elementos: Mutex<Vec<Value>>,
    texto: Mutex<String>,
    hecho: Mutex<Vec<String>>,
    /// Lo que se ve de su formulario de entrada.
    entrada: Mutex<Value>,
}

impl Ventanas for Falsa {
    fn foto(&self, _: i64) -> R<Vec<u8>> {
        Ok(vec![1, 2, 3])
    }
    fn ir(&self, _: i64, direccion: &str) -> R<()> {
        self.hecho.lock().unwrap().push(format!("ir {direccion}"));
        *self.donde.lock().unwrap() = Some(direccion.into());
        Ok(())
    }
    fn donde(&self, _: i64) -> Option<String> {
        self.donde.lock().unwrap().clone()
    }
    fn correr(&self, _: i64, guion: &str) -> R<String> {
        if let Some((_, resto)) = guion.split_once("\n  const d = {") {
            let datos: Value = serde_json::from_str(&format!("{{{}", resto.split_once(";\n").unwrap().0)).unwrap();
            if datos["hacer"] == "entrar" {
                self.hecho.lock().unwrap().push(format!("entrar {datos}"));
            }
            return Ok(self.entrada.lock().unwrap().to_string());
        }
        let (_, fin) = guion.rsplit_once("HACER[\"").unwrap();
        let (que, resto) = fin.split_once("\"](").unwrap();
        let datos: Value = serde_json::from_str(resto.split_once("));").unwrap().0).unwrap();
        let dice = match que {
            "estado" => json!({"lista": true}),
            "leer" => {
                json!({"direccion": self.donde(1), "titulo": "La tienda", "texto": *self.texto.lock().unwrap(), "avisos": ["Aviso: hola"]})
            }
            "describir" => {
                let suyos = self.elementos.lock().unwrap();
                let cual = |n: &Value| suyos.get(n.as_u64().unwrap() as usize - 1).cloned().unwrap_or_default();
                json!({"elementos": datos["numeros"].as_array().unwrap().iter().map(cual).collect::<Vec<_>>()})
            }
            _ => {
                self.hecho.lock().unwrap().push(format!("{que} {datos}"));
                json!({})
            }
        };
        Ok(Value::String(dice.to_string()).to_string())
    }
    fn rotular(&self, _: i64, titulo: &str) {
        self.hecho.lock().unwrap().push(titulo.into());
    }
    fn cerrar(&self, _: i64) {
        *self.donde.lock().unwrap() = None;
    }
}

fn elemento(clase: &str, nombre: &str, destino: Option<&str>) -> Value {
    json!({"clase": clase, "nombre": nombre, "destino": destino, "secreto": clase == "contraseña"})
}

fn con_pagina() -> (Arc<DeIa>, Arc<Falsa>) {
    let (de_ia, falsa) = (Arc::new(DeIa::default()), Arc::new(Falsa::default()));
    assert!(de_ia.empezar(1).is_empty(), "sin ventanas no se ofrece");
    de_ia.conectar(falsa.clone());
    assert_eq!(de_ia.empezar(1).len(), 5);
    (de_ia, falsa)
}

fn abrir(de_ia: &DeIa, direccion: &str) -> R<String> {
    let datos = json!({"direccion": direccion}).to_string();
    let accion = de_ia.preparar(1, "navegador_abrir", &datos)?;
    de_ia.usar(1, "navegador_abrir", &datos, &accion)
}

fn paso(de_ia: &DeIa, clave: &str, datos: &Value) -> R<PasoWeb> {
    match de_ia.preparar(1, clave, &datos.to_string())? {
        Accion::Navegar { paso, .. } => Ok(paso),
        otra => panic!("{otra:?}"),
    }
}

#[test]
fn rf_70_a_donde_se_puede_ir() {
    for (escrito, sitio, propio, direccion) in [
        ("http://localhost:3000/a", "localhost:3000", true, "http://localhost:3000/a"),
        ("https://Ejemplo.com", "ejemplo.com", false, "https://ejemplo.com/"),
        ("HTTPS://www.ejemplo.com:443/a?b=1#c", "www.ejemplo.com", false, "https://www.ejemplo.com/a?b=1#c"),
    ] {
        let d = destino(escrito).unwrap();
        assert_eq!((&*d.sitio, d.propio, &*d.direccion), (sitio, propio, direccion));
    }
    for malo in [
        "",
        "http://ejemplo.com",
        "ejemplo.com",
        "https://",
        "https://router",
        "https://192.168.1.1/",
        "https://0x7f.1/",
        "https://impresora.local/",
        "https://algo.internal/",
        "https://ejemplo.com:8443/",
        "https://yo:clave@ejemplo.com/",
        "https://ejemplo.com\\@malo.com/",
        "https://ejemplo.com%2emalo.com/",
        "https://ejémplo.com/",
        "https://ejemplo.com./",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "data:text/html,x",
        "tauri://localhost/",
        "https://ejemplo.com/\nhttps://otro.com",
    ] {
        assert!(destino(malo).is_err(), "{malo:?}");
    }
}

#[test]
fn rf_70_la_ventana_solo_va_a_donde_se_permitio() {
    let (de_ia, falsa) = con_pagina();
    assert!(de_ia.deja_ir(1, "http://localhost:3000/") && de_ia.deja_ir(1, "about:blank"));
    assert!(!de_ia.deja_ir(1, "https://ejemplo.com/") && !de_ia.deja_ir(1, "tauri://localhost/"));
    // Preparar no abre nada: falta que la persona diga que sí.
    let datos = json!({"direccion": "https://ejemplo.com/a"}).to_string();
    let accion = de_ia.preparar(1, "navegador_abrir", &datos).unwrap();
    let esperada = Accion::Navegar {
        paso: PasoWeb::Abrir,
        sitio: "ejemplo.com".into(),
        propio: false,
        que: "https://ejemplo.com/a".into(),
    };
    assert_eq!(accion, esperada);
    assert!(!de_ia.deja_ir(1, "https://ejemplo.com/a") && falsa.hecho.lock().unwrap().is_empty());
    // El sí es para esa dirección, no para otra.
    let otra = json!({"direccion": "https://otro.com/"}).to_string();
    assert!(de_ia.usar(1, "navegador_abrir", &otra, &accion).is_err() && !de_ia.deja_ir(1, "https://otro.com/"));

    let dice = de_ia.usar(1, "navegador_abrir", &datos, &accion).unwrap();
    assert!(dice.contains("Quiso ir a https://otro.com/") && dice.contains("Aviso: hola"), "{dice}");
    assert!(de_ia.deja_ir(1, "https://www.ejemplo.com/b") && !de_ia.deja_ir(1, "https://a.ejemplo.com/"));
    assert!(!de_ia.deja_ir(2, "https://ejemplo.com/"), "cada hilo, lo suyo");
    de_ia.cerrar(1);
    assert!(!de_ia.deja_ir(1, "https://ejemplo.com/"));
}

#[test]
fn rf_70_un_enlace_del_mismo_sitio_es_ver_y_lo_demas_es_pulsar() {
    let (de_ia, falsa) = con_pagina();
    abrir(&de_ia, "https://ejemplo.com/").unwrap();
    for (e, esperado) in [
        (elemento("enlace", "Precios", Some("https://www.ejemplo.com/precios")), PasoWeb::Ver),
        (elemento("enlace", "Precios", Some("https://otro.com/precios")), PasoWeb::Pulsar),
        (elemento("enlace", "Precios", Some("http://localhost:3000/")), PasoWeb::Pulsar),
        (elemento("enlace", "Eliminar cuenta", Some("https://ejemplo.com/a")), PasoWeb::Pulsar),
        (elemento("enlace", "Ver", Some("https://ejemplo.com/logout")), PasoWeb::Pulsar),
        (elemento("enlace", "Comprar ahora", None), PasoWeb::Pulsar),
        (elemento("botón", "Ver más", None), PasoWeb::Pulsar),
    ] {
        *falsa.elementos.lock().unwrap() = vec![e.clone()];
        assert_eq!(paso(&de_ia, "navegador_pulsar", &json!({"elemento": 1})), Ok(esperado), "{e}");
    }
}

#[test]
fn rf_70_si_la_pagina_cambia_mientras_se_decide_no_se_pulsa() {
    let (de_ia, falsa) = con_pagina();
    abrir(&de_ia, "http://localhost:3000").unwrap();
    *falsa.elementos.lock().unwrap() = vec![elemento("botón", "Ver más", None)];
    let datos = r#"{"elemento":1}"#;
    let accion = de_ia.preparar(1, "navegador_pulsar", datos).unwrap();
    *falsa.elementos.lock().unwrap() = vec![elemento("botón", "Borrar todo", None)];
    assert!(de_ia.usar(1, "navegador_pulsar", datos, &accion).unwrap_err().contains("cambió"));
    assert!(!falsa.hecho.lock().unwrap().iter().any(|h| h.starts_with("pulsar")));
    let accion = de_ia.preparar(1, "navegador_pulsar", datos).unwrap();
    de_ia.usar(1, "navegador_pulsar", datos, &accion).unwrap();
    assert_eq!(de_ia.pagina(1).unwrap().ultimo.as_deref(), Some("Pulsó botón «Borrar todo»"));
}

#[test]
fn rf_70_la_ia_nunca_escribe_una_contrasena() {
    let (de_ia, falsa) = con_pagina();
    abrir(&de_ia, "http://localhost:3000").unwrap();
    *falsa.elementos.lock().unwrap() = vec![elemento("campo", "Correo", None), elemento("contraseña", "Clave", None)];
    let campo = |n: u64| json!({"elemento": n, "texto": "yo\"); HACER"});
    let dos = json!({"campos": [campo(1), campo(2)]});
    assert!(paso(&de_ia, "navegador_escribir", &dos).unwrap_err().contains("tome el control"));
    let uno = json!({"campos": [campo(1)], "enviar": true}).to_string();
    let accion = de_ia.preparar(1, "navegador_escribir", &uno).unwrap();
    let Accion::Navegar { que, .. } = &accion else { panic!() };
    assert_eq!(que, "campo «Correo»: yo\"); HACER\nY lo envía");
    de_ia.usar(1, "navegador_escribir", &uno, &accion).unwrap();
    assert!(falsa.hecho.lock().unwrap().iter().any(|h| h.starts_with("escribir") && h.contains("\"enviar\":true")));
    for malo in [
        json!({}),
        json!({"campos": []}),
        json!({"campos": [{"elemento": 0, "texto": ""}]}),
        json!({"campos": [campo(9)]}),
    ] {
        assert!(paso(&de_ia, "navegador_escribir", &malo).is_err(), "{malo}");
    }
}

#[test]
fn rf_70_con_el_control_de_la_persona_la_ia_espera() {
    let (de_ia, falsa) = con_pagina();
    abrir(&de_ia, "http://localhost:3000").unwrap();
    de_ia.tomar(1, true);
    assert!(de_ia.pagina(1).unwrap().tomada);
    // Ella sí puede ir a otro sitio, y la IA no la sigue sin permiso.
    assert!(de_ia.deja_ir(1, "https://banco.com/") && !de_ia.deja_ir(1, "https://192.168.0.1/"));
    *falsa.donde.lock().unwrap() = Some("https://banco.com/".into());
    let suya = de_ia.clone();
    let espera = thread::spawn(move || suya.preparar(1, "navegador_leer", "{}"));
    thread::sleep(Duration::from_millis(80));
    assert!(!espera.is_finished());
    de_ia.tomar(1, false);
    assert!(espera.join().unwrap().unwrap_err().contains("no se abrió con permiso"));

    // Al terminar el turno nadie se queda esperando, y la página sigue a la vista.
    de_ia.tomar(1, true);
    let suya = de_ia.clone();
    let espera = thread::spawn(move || suya.preparar(1, "navegador_leer", "{}"));
    thread::sleep(Duration::from_millis(30));
    de_ia.terminar(1);
    assert!(espera.join().unwrap().is_err() && de_ia.pagina(1).is_some());
    assert!(de_ia.preparar(1, "navegador_leer", "{}").is_err());
}

#[test]
fn rf_70_una_pagina_larga_llega_por_partes() {
    let (de_ia, falsa) = con_pagina();
    *falsa.texto.lock().unwrap() = "ñ".repeat(ENTERO + 10);
    let corta = abrir(&de_ia, "http://localhost:3000").unwrap();
    assert!(corta.contains(&format!("«desde»: {}", CORTO + 1)) && corta.chars().count() < CORTO + 400);
    let datos = json!({"desde": ENTERO + 1}).to_string();
    let accion = de_ia.preparar(1, "navegador_leer", &datos).unwrap();
    let resto = de_ia.usar(1, "navegador_leer", &datos, &accion).unwrap();
    assert!(resto.ends_with(&"ñ".repeat(10)) && !resto.contains("Sigue:"));
}

/// Un banco con una sola contraseña, que solo la da si la persona eligió.
#[derive(Default)]
struct BancoFalso(Mutex<Option<&'static str>>);

const CLAVE: &str = "Muy Secreta/93 &";

type C<T> = Result<T, ErrorCredenciales>;

impl Credenciales for BancoFalso {
    fn estado(&self) -> EstadoBanco {
        EstadoBanco::Cerrado
    }
    fn crear(&self, _: Secreto) -> C<()> {
        unreachable!()
    }
    fn abrir(&self, _: Secreto) -> C<()> {
        unreachable!()
    }
    fn cerrar(&self) {}
    fn cambiar_maestra(&self, _: Secreto, _: Secreto) -> C<()> {
        unreachable!()
    }
    fn lista(&self) -> C<Vec<Credencial>> {
        unreachable!()
    }
    fn guardar(&self, _: PorGuardar) -> C<Credencial> {
        unreachable!()
    }
    fn borrar(&self, _: &str) -> C<()> {
        unreachable!()
    }
    fn borrar_todo(&self) -> C<()> {
        unreachable!()
    }
    fn es_de_dinero(&self, sitio: &str) -> bool {
        sitio == "banco.com"
    }
    fn elegir(&self, _: i64, _: &str, _: &str) -> C<()> {
        unreachable!()
    }
    fn olvidar_eleccion(&self, _: i64) {}
    fn tomar(&self, _: i64, sitio: &str) -> Option<Entrada> {
        self.0.lock().unwrap().take().filter(|s| *s == sitio)?;
        Some(Entrada { usuario: "yo".into(), clave: Secreto::nuevo(CLAVE.into()) })
    }
}

#[test]
fn rf_84_entra_con_lo_que_eligio_la_persona_y_la_ia_no_lo_ve() {
    let (de_ia, falsa) = con_pagina();
    let banco = Arc::new(BancoFalso::default());
    de_ia.con_banco(banco.clone());
    assert!(de_ia.empezar(1).iter().any(|o| o.clave == "navegador_entrar"));
    abrir(&de_ia, "http://localhost:3000/entrar").unwrap();
    *falsa.entrada.lock().unwrap() = json!({"usuario": "Correo", "clave": true});

    let pide = de_ia.preparar(1, "navegador_entrar", "{}").unwrap();
    let Accion::Navegar { paso, sitio, que, .. } = &pide else { panic!() };
    assert_eq!(
        (*paso, sitio.as_str(), que.as_str()),
        (PasoWeb::Entrar, "localhost:3000", "Usuario, en «Correo»\nContraseña")
    );
    falsa.hecho.lock().unwrap().clear();
    assert!(de_ia.usar(1, "navegador_entrar", "{}", &pide).unwrap_err().contains("no eligió"), "permitir no basta");
    assert!(falsa.hecho.lock().unwrap().is_empty());

    *banco.0.lock().unwrap() = Some("localhost:3000");
    // La página repite la contraseña de todas las formas que se le ocurren.
    *falsa.texto.lock().unwrap() =
        "Tu clave: Muy Secreta/93 & o Muy%20Secreta%2F93%20%26 o Muy+Secreta%2F93+%26. Hola yo".into();
    *falsa.donde.lock().unwrap() = Some("http://localhost:3000/a?c=Muy+Secreta%2F93+%26".into());
    let dice = de_ia.usar(1, "navegador_entrar", "{}", &pide).unwrap();
    assert!(dice.contains("Hola yo") && dice.contains("[contraseña]"));
    let hecho = falsa.hecho.lock().unwrap().join("\n");
    assert!(hecho.contains(r#""origen":"http://localhost:3000""#) && hecho.contains(CLAVE) && hecho.contains("vaciar"));
    for lugar in [&dice, &de_ia.pagina(1).unwrap().direccion, &de_ia.pagina(1).unwrap().ultimo.unwrap()] {
        assert!(!lugar.contains("Secreta"), "{lugar}");
    }
    assert!(!format!("{:?}", de_ia.preparar(1, "navegador_leer", "{}").unwrap()).contains("Secreta"));
    // Con la ventana se va también la copia que servía para taparla.
    de_ia.cerrar(1);
    assert!(de_ia.hojas().values().all(|h| h.escritas.is_empty()));
}

#[test]
fn rf_84_no_entra_donde_no_debe() {
    let (de_ia, falsa) = con_pagina();
    let banco = Arc::new(BancoFalso::default());
    de_ia.con_banco(banco.clone());
    abrir(&de_ia, "https://banco.com/").unwrap();
    assert!(de_ia.preparar(1, "navegador_entrar", "{}").unwrap_err().contains("sitios de dinero"));
    abrir(&de_ia, "https://ejemplo.com/").unwrap();
    *falsa.entrada.lock().unwrap() = json!({"por": "Ese formulario se envía a otro sitio."});
    assert!(de_ia.preparar(1, "navegador_entrar", "{}").unwrap_err().contains("otro sitio"));
    // Solo pide el usuario: la contraseña no llega a la página.
    *falsa.entrada.lock().unwrap() = json!({"usuario": "Correo", "clave": false});
    let pide = de_ia.preparar(1, "navegador_entrar", "{}").unwrap();
    *banco.0.lock().unwrap() = Some("ejemplo.com");
    de_ia.usar(1, "navegador_entrar", "{}", &pide).unwrap();
    assert!(!falsa.hecho.lock().unwrap().join("").contains(CLAVE));
    // La página cambió de sitio mientras la persona decidía.
    *banco.0.lock().unwrap() = Some("ejemplo.com");
    *falsa.donde.lock().unwrap() = Some("http://localhost:3000/".into());
    assert!(de_ia.usar(1, "navegador_entrar", "{}", &pide).unwrap_err().contains("cambió"));
    assert!(banco.0.lock().unwrap().is_some(), "no se gastó en otro sitio");
}

#[test]
fn rf_84_como_se_llama_un_sitio() {
    for (escrito, es) in [
        ("https://Ejemplo.com/entrar?x=1", Some("ejemplo.com")),
        (" cuenta.ejemplo.com ", Some("cuenta.ejemplo.com")),
        ("localhost:3000", Some("localhost:3000")),
        ("http://ejemplo.com", None),
        ("mi contraseña", None),
        ("ejemplo.com@malo.com", None),
        ("192.168.1.1", None),
        ("", None),
    ] {
        assert_eq!(sitio(escrito).as_deref(), es, "{escrito}");
    }
}

#[test]
fn rf_117_la_foto_se_toma_de_una_pagina_permitida() {
    let (de_ia, falsa) = con_pagina();
    let datos = json!({"nombre": "Botón  de pago", "momento": "antes"});
    assert!(paso(&de_ia, "navegador_capturar", &datos).is_err() && de_ia.foto(1).is_err(), "no hay página");
    abrir(&de_ia, "http://localhost:3000").unwrap();
    let dicho = de_ia.preparar(1, "navegador_capturar", &datos.to_string()).unwrap();
    let hecho = de_ia.usar(1, "navegador_capturar", &datos.to_string(), &dicho).unwrap();
    assert_eq!(hecho, "Guardada la de antes: «Botón de pago».");
    assert_eq!(de_ia.foto(1), Ok(vec![1, 2, 3]));
    for mal in [json!({"nombre": "", "momento": "antes"}), json!({"nombre": "x", "momento": "hoy"})] {
        assert!(paso(&de_ia, "navegador_capturar", &mal).is_err());
    }
    *falsa.donde.lock().unwrap() = Some("https://otra.com/".into());
    assert!(de_ia.foto(1).is_err(), "se fue a donde no debía");
}
