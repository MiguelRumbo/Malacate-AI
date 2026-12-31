//! Traer las conversaciones de fuera, cada una a su proyecto (RF-118).

use crate::ayudantes::*;
use crate::comun::*;
use contratos::hilos::*;
use contratos::motores::{Dicha, Ia, Intercambio, Previa};
use contratos::proyectos::Proyecto;
use std::path::PathBuf;

const LLAVE: &str = "ghp_0123456789abcdefghijklmnopqrstuvwxyzAB";

/// `mundo` con otro proyecto al lado y otro adentro.
fn con_vecinos() -> (Mundo, PathBuf) {
    let mundo = Mundo::nuevo();
    let raiz = nucleo::ruta_real(mundo.carpeta.path()).unwrap();
    let mio = raiz.join("tienda");
    let mut proyecto = mundo.proyectos.0.lock().unwrap();
    proyecto.carpeta = mio.clone();
    proyecto.nombre = "tienda".into();
    let otro = |id, nombre: &str, carpeta: PathBuf| {
        std::fs::create_dir_all(&carpeta).unwrap();
        Proyecto { id, nombre: nombre.into(), carpeta, otros: vec![], reglas: proyecto.reglas.clone() }
    };
    // Su nombre empieza igual: no es una carpeta de adentro.
    let vecinos = vec![otro(2, "tienda vieja", raiz.join("tienda-vieja")), otro(3, "app", mio.join("app"))];
    drop(proyecto);
    *mundo.proyectos.1.lock().unwrap() = vecinos;
    (mundo, raiz)
}

fn previa(id: &str, carpetas: &[PathBuf], movida: i64) -> (Previa, Vec<Intercambio>) {
    let dichas = vec![
        Intercambio {
            cuando: movida - 5,
            persona: format!("Arregla el cobro con {LLAVE}"),
            modelo: Some("opus-8".into()),
            partes: vec![Dicha::Accion("Bash: ls".into()), Dicha::Texto("Ya cobra.".into())],
        },
        Intercambio {
            cuando: movida,
            persona: "Y el recibo".into(),
            modelo: None,
            partes: vec![Dicha::Texto("También.".into())],
        },
    ];
    (Previa { id: id.into(), titulo: format!("La {id}"), carpetas: carpetas.to_vec(), movida }, dichas)
}

fn cual(id: &str) -> Cual {
    Cual { ia: Ia::Codex, id: id.into() }
}

fn puestas(mundo: &Mundo, todas: Vec<(Previa, Vec<Intercambio>)>) {
    *mundo.codex.previas.lock().unwrap() = Some(todas);
}

#[test]
fn rf_118_cada_conversacion_se_ofrece_solo_en_el_proyecto_de_su_carpeta() {
    let (mundo, raiz) = con_vecinos();
    let copia = raiz.join("aparte/tienda-azul");
    std::fs::create_dir_all(copia.join("src")).unwrap();
    mundo.git.1.lock().unwrap().push(copia.clone());
    puestas(
        &mundo,
        vec![
            previa("mia", &[raiz.join("tienda/src")], 1),
            previa("borrada", &[raiz.join("tienda/ya-no-existe")], 2),
            previa("en-copia", &[copia.join("src")], 3),
            previa("vecina", &[raiz.join("tienda-vieja")], 4),
            previa("de-adentro", &[raiz.join("tienda/app/src")], 5),
            previa("suelta", &[raiz.join("otra")], 6),
            previa("de-dos", &[raiz.join("tienda"), raiz.join("tienda-vieja/src")], 7),
            previa("de-malacate", &[raiz.join("tienda")], 8),
        ],
    );
    // Una que abrió Malacate y que ya no es la última de su hilo.
    for sesion in ["de-malacate", "otra"] {
        let guardar = "INSERT OR REPLACE INTO sesiones (hilo, ia, sesion) VALUES (?1, '\"Codex\"', ?2)";
        mundo.base.con(|c| c.execute(guardar, nucleo::rusqlite::params![mundo.hilo, sesion])).unwrap();
    }
    let ve = |proyecto| {
        let fuera = mundo.hilos.de_fuera(proyecto).unwrap();
        let ids: Vec<_> = fuera.conversaciones.iter().map(|c| (c.id.clone(), c.de.clone())).collect();
        (ids, fuera.ajenas)
    };
    let de = |id: &str, de| (id.to_string(), de);
    let varios = |nombre: &str| Duenio::Varios(vec![nombre.into()]);
    // El doble de git reconoce la copia desde cualquier repositorio: es del primero que la pide.
    let mias = [
        de("de-dos", varios("tienda vieja")),
        de("suelta", Duenio::Nadie),
        de("en-copia", Duenio::Este),
        de("borrada", Duenio::Este),
        de("mia", Duenio::Este),
    ];
    assert_eq!(ve(1), (mias.to_vec(), 2));
    assert_eq!(
        ve(2),
        (vec![de("de-dos", varios("tienda")), de("suelta", Duenio::Nadie), de("vecina", Duenio::Este)], 4)
    );
    assert_eq!(ve(3).0, [de("suelta", Duenio::Nadie), de("de-adentro", Duenio::Este)]);
    // Claude, en este doble, no las deja leer.
    assert_eq!(mundo.hilos.de_fuera(1).unwrap().sin_leer, [(Ia::Claude, None)]);
}

#[test]
fn rf_118_entra_completa_sin_carpeta_y_no_dos_veces_ni_donde_no_es() {
    let (mundo, raiz) = con_vecinos();
    puestas(
        &mundo,
        vec![
            previa("mia", &[raiz.join("tienda")], 1_000),
            previa("vecina", &[raiz.join("tienda-vieja")], 9),
            previa("suelta", &[], 9),
        ],
    );
    let asomo = mundo.hilos.asomarse(1, &cual("mia")).unwrap();
    assert_eq!((asomo.mensajes, asomo.ultimo.as_str()), (2, "También."));
    assert!(asomo.primero.starts_with("Arregla") && !asomo.primero.contains(LLAVE));
    assert_eq!(mundo.hilos.asomarse(1, &cual("vecina")), Err(ErrorHilos::DeOtroProyecto));

    let traidas = mundo.hilos.traer(1, &[cual("mia"), cual("mia"), cual("vecina"), cual("nada")]).unwrap();
    let por_que: Vec<_> = traidas.fallas.iter().map(|(c, e)| (c.id.as_str(), e.clone())).collect();
    assert_eq!(
        por_que,
        [
            ("mia", ErrorHilos::YaAbierta),
            ("vecina", ErrorHilos::DeOtroProyecto),
            ("nada", ErrorHilos::NoSeLee("ya no está".into()))
        ]
    );
    let [hilo] = &traidas.hilos[..] else { panic!("{traidas:?}") };
    assert_eq!(
        (hilo.situacion, hilo.titulo.as_deref(), hilo.ia, hilo.sin_ver, hilo.movido),
        (Situacion::Traido, Some("La mia"), Some(Ia::Codex), false, Some(1_000))
    );
    assert!(!hilo.copia.as_ref().unwrap().exists() && mundo.git.2.lock().unwrap().is_empty(), "todavía no ocupa disco");
    let historia = mundo.hilos.historia(hilo.id, None, 500).unwrap();
    let dice = serde_json::to_string(&historia).unwrap();
    assert!(!dice.contains(LLAVE) && dice.contains("Bash: ls") && dice.contains("opus-8"));
    assert_eq!((historia[0].cuando, historia.iter().filter(|e| e.contenido == Contenido::Fin).count()), (995, 2));
    assert!(matches!(&historia.last().unwrap().contenido, Contenido::Traida { ia: Ia::Codex, recortados: 0, .. }));

    // La de nadie, al traerla, ya es de este proyecto.
    mundo.hilos.traer(1, &[cual("suelta")]).unwrap();
    let en = |proyecto| {
        mundo.hilos.de_fuera(proyecto).unwrap().conversaciones.into_iter().map(|c| (c.id, c.traida)).collect::<Vec<_>>()
    };
    assert_eq!(en(1), [("mia".to_string(), true), ("suelta".into(), true)]);
    assert_eq!(en(2), [("vecina".to_string(), false)]);
    // Quitarla no toca la suya: se puede volver a traer.
    mundo.hilos.borrar(hilo.id).unwrap();
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 2);
    assert_eq!(mundo.hilos.traer(1, &[cual("mia")]).unwrap().hilos.len(), 1);
}

#[test]
fn rf_118_al_escribirle_nace_su_copia_y_la_ia_recibe_lo_de_antes() {
    let (mundo, raiz) = con_vecinos();
    std::fs::create_dir_all(raiz.join("tienda")).unwrap();
    puestas(&mundo, vec![previa("mia", &[raiz.join("tienda")], 1_000)]);
    let id = mundo.hilos.traer(1, &[cual("mia")]).unwrap().hilos[0].id;
    assert_eq!(mundo.hilos.terminar(id), Err(ErrorHilos::EnPapelera), "no trabajó aquí: nada que entregar");
    mundo.hilos.enviar(id, envio("Sigue con el envío")).unwrap();
    quieto(&mundo, id);
    let ahora = hilo(&mundo.hilos, id);
    assert_eq!((ahora.situacion, ahora.ia), (Situacion::Abierto, Some(Ia::Claude)));
    assert!(ahora.copia.as_ref().unwrap().exists());
    assert_eq!(*mundo.git.2.lock().unwrap(), [raiz.join("tienda")]);
    let recibido = pedido(&mundo, 0);
    assert_eq!((recibido.sesion_previa, recibido.carpeta), (None, ahora.copia.unwrap()));
    assert!(recibido.mensaje.contains("PAQUETE"));
    let material = mundo.contexto.armados.lock().unwrap()[0].clone();
    assert_eq!(material.historia.len(), 2);
    assert!(material.objetivo.unwrap().starts_with("Arregla el cobro") && material.puede_leer);
    // Las de Malacate quedan fuera de la lista; la suya sigue ahí como traída.
    assert!(mundo.hilos.de_fuera(1).unwrap().conversaciones[0].traida);
}
