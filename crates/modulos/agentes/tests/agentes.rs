use agentes::ModuloAgentes;
use contratos::agentes::*;
use contratos::motores::Ia;
use contratos::permisos::Modo;
use contratos::reparto::Tarea;
use nucleo::Base;

fn ficha(nombre: &str) -> Ficha {
    Ficha {
        nombre: nombre.into(),
        figura: Figura::Hexagono,
        instrucciones: "Busca contraseñas a la vista.".into(),
        tarea: Tarea::Revisar,
        modo: Modo::Plan,
        ia: Some(Ia::Codex),
    }
}

#[test]
fn rf_51_se_crean_cambian_apagan_y_quitan() {
    let carpeta = tempfile::tempdir().unwrap();
    let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
    let modulo = ModuloAgentes::abrir(base.clone()).unwrap();
    let nombres = |m: &ModuloAgentes, p| m.todos(p).unwrap().into_iter().map(|a| a.ficha.nombre).collect::<Vec<_>>();
    assert_eq!(nombres(&modulo, 1).len(), 8);
    assert!(modulo.todos(1).unwrap().iter().all(|a| a.encendido && a.ficha.ia.is_none()));

    let nuevo = modulo.crear(1, &ficha("  Revisor  de\nseguridad ")).unwrap();
    assert_eq!((nuevo.ficha.nombre.as_str(), nuevo.encendido), ("Revisor de seguridad", true));
    let crear = |f: Ficha| modulo.crear(1, &f).unwrap_err();
    assert_eq!(crear(ficha("REVISOR de seguridad")), ErrorAgentes::YaEsta);
    assert_eq!(crear(ficha(" ")), ErrorAgentes::NombreVacio);
    assert_eq!(crear(ficha(&"a".repeat(41))), ErrorAgentes::MuyLargo);
    assert_eq!(crear(Ficha { instrucciones: " ".into(), ..ficha("Otro") }), ErrorAgentes::TextoVacio);
    let con_llave = Ficha { instrucciones: "Entra con password=Xk39dkLmmq2".into(), ..ficha("Otro") };
    assert_eq!(crear(con_llave), ErrorAgentes::ConSecreto);
    modulo.crear(2, &ficha("Revisor de seguridad")).unwrap();

    // Cambiarse a sí mismo no choca con su propio nombre.
    let cambiado = modulo.cambiar(nuevo.id, &Ficha { ia: None, ..ficha("revisor de seguridad") }).unwrap();
    assert_eq!((cambiado.id, cambiado.ficha.ia), (nuevo.id, None));
    assert_eq!(modulo.cambiar(nuevo.id, &ficha("Construye")), Err(ErrorAgentes::YaEsta));
    assert!(!modulo.encender(nuevo.id, false).unwrap().encendido);
    for agente in modulo.todos(1).unwrap() {
        modulo.quitar(agente.id).unwrap();
    }
    assert_eq!(modulo.quitar(nuevo.id), Err(ErrorAgentes::NoExiste));
    assert_eq!(modulo.encender(nuevo.id, true), Err(ErrorAgentes::NoExiste));

    // Los de fábrica no vuelven solos.
    drop(modulo);
    let modulo = ModuloAgentes::abrir(base).unwrap();
    assert!(nombres(&modulo, 1).is_empty());
    assert_eq!(nombres(&modulo, 2).len(), 9);
}

#[test]
fn rnf_12_las_figuras_de_antes_siguen_abriendo() {
    let carpeta = tempfile::tempdir().unwrap();
    let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
    let modulo = ModuloAgentes::abrir(base.clone()).unwrap();
    let nuevos: Vec<_> = modulo.todos(1).unwrap().into_iter().map(|a| a.ficha.figura).collect();
    let antes = ["venado", "arana", "tecolote", "mariposa", "conejo", "murcielago", "jaguar", "rana"];
    let ids: Vec<i64> = modulo.todos(1).unwrap().iter().map(|a| a.id).collect();
    for (id, vieja) in ids.iter().zip(antes) {
        let cambio = "UPDATE agentes SET ficha = json_set(ficha, '$.figura', ?2) WHERE id = ?1";
        assert_eq!(base.con(|c| c.execute(cambio, (id, vieja))).unwrap(), 1);
    }
    let leidas: Vec<_> = modulo.todos(1).unwrap().into_iter().map(|a| a.ficha.figura).collect();
    assert_eq!(leidas, nuevos);
}
