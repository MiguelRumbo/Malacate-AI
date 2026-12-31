use contratos::avisos::Aviso;
use contratos::balanceador::Balance;
use contratos::motores::Ia;
use contratos::permisos::Modo;
use contratos::proyectos::{AbrirHilos, ErrorProyectos, Proyectos, Reglas, Relevo};
use contratos::reparto::{Origen, Preferencia, Regla, Tarea, de_fabrica};
use nucleo::{Avisos, Base};
use proyectos::ModuloProyectos;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Barrier;
use tempfile::TempDir;

struct Mesa {
    dir: TempDir,
    avisos: Avisos,
    modulo: ModuloProyectos,
}

impl Mesa {
    fn nueva() -> Mesa {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("casa")).unwrap();
        let avisos = Avisos::default();
        let modulo = abrir(dir.path(), avisos.clone());
        Mesa { dir, avisos, modulo }
    }

    fn carpeta(&self, ruta: &str) -> PathBuf {
        let carpeta = self.dir.path().join(ruta);
        fs::create_dir_all(&carpeta).unwrap();
        nucleo::ruta_real(carpeta).unwrap()
    }

    fn registrar(&self, carpeta: &Path) -> Result<i64, ErrorProyectos> {
        self.modulo.registrar(carpeta, "Otro", Ia::Claude).map(|p| p.id)
    }
}

fn base(dir: &Path) -> Base {
    Base::abrir(&dir.join("datos/base.db")).unwrap()
}

fn abrir(dir: &Path, avisos: Avisos) -> ModuloProyectos {
    ModuloProyectos::abrir(base(dir), avisos, &dir.join("casa")).unwrap()
}

fn en_uso(nombre: &str) -> Result<i64, ErrorProyectos> {
    Err(ErrorProyectos::CarpetaEnUso { proyecto: nombre.into() })
}

fn motivo(resultado: Result<i64, ErrorProyectos>) -> String {
    match resultado {
        Err(ErrorProyectos::CarpetaInvalida(motivo)) => motivo,
        otro => panic!("esperaba CarpetaInvalida, llegó {otro:?}"),
    }
}

#[test]
fn empieza_con_una_ia_y_en_auto() {
    let mesa = Mesa::nueva();
    let carpeta = mesa.carpeta("casa/web");
    let avisos = mesa.avisos.escuchar();

    let proyecto = mesa.modulo.registrar(&carpeta, "  Mi web  ", Ia::Codex).unwrap();

    assert_eq!(proyecto.nombre, "Mi web");
    assert_eq!(proyecto.carpeta, carpeta);
    assert_eq!(
        proyecto.reglas,
        Reglas {
            ias: vec![Ia::Codex],
            modo: Modo::Auto,
            relevo: Relevo::default(),
            reparto: de_fabrica(),
            hilos: AbrirHilos::Solo,
            manual: String::new(),
            preparar: String::new(),
            balance: Balance::default(),
        }
    );
    assert_eq!(mesa.modulo.obtener(proyecto.id), Ok(proyecto.clone()));
    assert_eq!(mesa.modulo.listar(), Ok(vec![proyecto.clone()]));
    assert_eq!(avisos.try_recv(), Ok(Aviso::Proyecto(proyecto)));
}

#[test]
fn un_nombre_vacio_no_se_guarda() {
    let mesa = Mesa::nueva();
    let carpeta = mesa.carpeta("casa/web");
    assert_eq!(mesa.modulo.registrar(&carpeta, "   ", Ia::Claude), Err(ErrorProyectos::NombreVacio));
    assert_eq!(mesa.modulo.listar(), Ok(vec![]));
}

#[cfg(unix)]
#[test]
fn rf_10_la_misma_carpeta_no_entra_dos_veces() {
    let mesa = Mesa::nueva();
    let carpeta = mesa.carpeta("casa/web");
    let enlace = mesa.dir.path().join("enlace");
    std::os::unix::fs::symlink(&carpeta, &enlace).unwrap();
    mesa.modulo.registrar(&enlace, "Web", Ia::Claude).unwrap();
    let avisos = mesa.avisos.escuchar();

    assert_eq!(mesa.modulo.listar().unwrap()[0].carpeta, carpeta);
    assert_eq!(mesa.registrar(&carpeta), en_uso("Web"));
    assert_eq!(mesa.registrar(&enlace), en_uso("Web"));
    assert_eq!(mesa.modulo.listar().unwrap().len(), 1);
    assert!(avisos.try_recv().is_err());
    // La base lo impide por sí sola, sin pasar por el módulo.
    let copia = "INSERT INTO proyectos (nombre, carpeta, reglas) SELECT nombre, carpeta, reglas FROM proyectos";
    assert!(base(mesa.dir.path()).con(|c| c.execute(copia, [])).is_err());
}

#[test]
fn rf_10_ni_una_carpeta_dentro_de_otra() {
    let mesa = Mesa::nueva();
    let fuera = mesa.carpeta("casa/a");
    let dentro = mesa.carpeta("casa/a/b/c");
    mesa.modulo.registrar(&mesa.carpeta("casa/a/b"), "B", Ia::Claude).unwrap();

    assert_eq!(mesa.registrar(&dentro), en_uso("B"));
    assert_eq!(mesa.registrar(&fuera), en_uso("B"));
    // Se compara por partes de la ruta: `a/bc` no está dentro de `a/b`.
    assert!(mesa.registrar(&mesa.carpeta("casa/a/bc")).is_ok());
}

#[test]
fn rechaza_la_carpeta_personal_y_el_disco() {
    let mesa = Mesa::nueva();
    let casa = mesa.carpeta("casa");
    let archivo = mesa.carpeta("casa/web").join("nota.txt");
    fs::write(&archivo, "hola").unwrap();

    let disco = casa.ancestors().last().unwrap();
    assert!(motivo(mesa.registrar(disco)).contains("disco"));
    assert!(motivo(mesa.registrar(&casa)).contains("es tu carpeta personal"));
    assert!(motivo(mesa.registrar(casa.parent().unwrap())).contains("contiene tu carpeta personal"));
    assert!(motivo(mesa.registrar(&archivo)).contains("archivo"));
    assert!(motivo(mesa.registrar(&casa.join("no-esta"))).contains("no existe"));
    assert_eq!(mesa.modulo.listar(), Ok(vec![]));
}

#[test]
fn rechaza_las_carpetas_ocultas_de_la_personal() {
    let mesa = Mesa::nueva();
    for oculta in ["casa/.ssh", "casa/.config/otra"] {
        assert!(motivo(mesa.registrar(&mesa.carpeta(oculta))).contains("ajustes o llaves"));
    }
    mesa.registrar(&mesa.carpeta("casa/web/.interna")).unwrap();
}

#[cfg(unix)]
#[test]
fn rechaza_la_carpeta_personal_aunque_llegue_por_un_enlace() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real");
    fs::create_dir(&real).unwrap();
    std::os::unix::fs::symlink(&real, dir.path().join("casa")).unwrap();
    let modulo = abrir(dir.path(), Avisos::default());
    motivo(modulo.registrar(&real, "Casa", Ia::Claude).map(|p| p.id));
}

#[test]
fn sin_carpeta_personal_no_abre() {
    let dir = tempfile::tempdir().unwrap();
    let resultado = ModuloProyectos::abrir(base(dir.path()), Avisos::default(), &dir.path().join("no-esta"));
    assert!(matches!(resultado, Err(ErrorProyectos::CarpetaInvalida(_))));
}

#[cfg(target_os = "linux")]
#[test]
fn una_ruta_que_no_es_texto_no_se_guarda_con_perdida() {
    use std::os::unix::ffi::OsStrExt;
    let mesa = Mesa::nueva();
    let carpeta = mesa.carpeta("casa").join(std::ffi::OsStr::from_bytes(b"mal\xff"));
    fs::create_dir(&carpeta).unwrap();
    motivo(mesa.registrar(&carpeta));
    assert_eq!(mesa.modulo.listar(), Ok(vec![]));
}

#[test]
fn cambiar_reglas_guarda_y_avisa() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/web")).unwrap();
    let avisos = mesa.avisos.escuchar();
    let reglas = Reglas {
        ias: vec![Ia::Antigravity, Ia::Claude],
        modo: Modo::Plan,
        relevo: Relevo::default(),
        reparto: de_fabrica(),
        hilos: AbrirHilos::ConPermiso,
        manual: String::new(),
        preparar: String::new(),
        balance: Balance::default(),
    };

    let proyecto = mesa.modulo.cambiar_reglas(id, reglas.clone()).unwrap();

    assert_eq!(proyecto.reglas, reglas);
    assert_eq!(mesa.modulo.obtener(id), Ok(proyecto.clone()));
    assert_eq!(avisos.try_recv(), Ok(Aviso::Proyecto(proyecto)));
}

#[test]
fn cambiar_reglas_rechaza_vacia_y_repetida() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/web")).unwrap();
    let antes = mesa.modulo.obtener(id).unwrap();
    let avisos = mesa.avisos.escuchar();

    for reglas in [
        Reglas {
            ias: vec![],
            modo: Modo::Auto,
            relevo: Relevo::default(),
            reparto: de_fabrica(),
            hilos: AbrirHilos::ConPermiso,
            manual: String::new(),
            preparar: String::new(),
            balance: Balance::default(),
        },
        Reglas {
            ias: vec![Ia::Claude, Ia::Codex, Ia::Claude],
            modo: Modo::Auto,
            relevo: Relevo::default(),
            reparto: de_fabrica(),
            hilos: AbrirHilos::ConPermiso,
            manual: String::new(),
            preparar: String::new(),
            balance: Balance::default(),
        },
    ] {
        let resultado = mesa.modulo.cambiar_reglas(id, reglas);
        assert!(matches!(resultado, Err(ErrorProyectos::ReglaInvalida(_))), "{resultado:?}");
    }
    assert_eq!(mesa.modulo.obtener(id), Ok(antes));
    assert!(avisos.try_recv().is_err());
}

#[test]
fn rf_29_sin_freno_se_guarda_por_proyecto() {
    let mesa = Mesa::nueva();
    let [uno, otro] = ["casa/web", "casa/api"].map(|c| mesa.registrar(&mesa.carpeta(c)).unwrap());
    let reglas = Reglas {
        ias: vec![Ia::Claude],
        modo: Modo::SinFreno,
        relevo: Relevo::default(),
        reparto: de_fabrica(),
        hilos: AbrirHilos::ConPermiso,
        manual: String::new(),
        preparar: String::new(),
        balance: Balance::default(),
    };
    mesa.modulo.cambiar_reglas(uno, reglas).unwrap();
    assert_eq!(mesa.modulo.obtener(uno).unwrap().reglas.modo, Modo::SinFreno);
    assert_eq!(mesa.modulo.obtener(otro).unwrap().reglas.modo, Modo::Auto);
}

#[test]
fn cambiar_reglas_de_un_proyecto_que_no_existe() {
    let mesa = Mesa::nueva();
    let reglas = Reglas {
        ias: vec![Ia::Claude],
        modo: Modo::Auto,
        relevo: Relevo::default(),
        reparto: de_fabrica(),
        hilos: AbrirHilos::ConPermiso,
        manual: String::new(),
        preparar: String::new(),
        balance: Balance::default(),
    };
    assert_eq!(mesa.modulo.cambiar_reglas(7, reglas), Err(ErrorProyectos::NoExiste));
    assert_eq!(mesa.modulo.obtener(7), Err(ErrorProyectos::NoExiste));
}

#[test]
fn unas_reglas_ilegibles_son_un_error() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/web")).unwrap();
    base(mesa.dir.path()).con(|c| c.execute("UPDATE proyectos SET reglas = '{}'", [])).unwrap();

    assert!(matches!(mesa.modulo.obtener(id), Err(ErrorProyectos::Base(_))));
    assert!(matches!(mesa.modulo.listar(), Err(ErrorProyectos::Base(_))));
}

#[test]
fn todo_sigue_al_reabrir_la_base() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/web")).unwrap();
    let reglas = Reglas {
        ias: vec![Ia::Codex, Ia::Claude],
        modo: Modo::Preguntar,
        relevo: Relevo::default(),
        reparto: de_fabrica(),
        hilos: AbrirHilos::ConPermiso,
        manual: String::new(),
        preparar: String::new(),
        balance: Balance::default(),
    };
    let guardado = mesa.modulo.cambiar_reglas(id, reglas).unwrap();
    let Mesa { dir, modulo, .. } = mesa;
    drop(modulo);

    assert_eq!(abrir(dir.path(), Avisos::default()).listar(), Ok(vec![guardado]));
}

#[test]
fn dos_registros_a_la_vez_no_se_cuelan() {
    // Dos conexiones distintas: así decide la base y no el candado en memoria.
    for _ in 0..30 {
        let mesa = Mesa::nueva();
        let otro = abrir(mesa.dir.path(), Avisos::default());
        let fuera = mesa.carpeta("casa/a");
        let dentro = mesa.carpeta("casa/a/b");
        let salida = Barrier::new(2);

        let resultados = std::thread::scope(|hilos| {
            let registrar = |modulo, carpeta, nombre| {
                let salida = &salida;
                hilos.spawn(move || {
                    salida.wait();
                    let modulo: &ModuloProyectos = modulo;
                    modulo.registrar(carpeta, nombre, Ia::Claude)
                })
            };
            let a = registrar(&mesa.modulo, &fuera, "Fuera");
            let b = registrar(&otro, &dentro, "Dentro");
            [a.join().unwrap(), b.join().unwrap()]
        });

        assert_eq!(resultados.iter().filter(|r| r.is_ok()).count(), 1, "{resultados:?}");
        assert!(resultados.iter().any(|r| matches!(r, Err(ErrorProyectos::CarpetaEnUso { .. }))), "{resultados:?}");
        assert_eq!(mesa.modulo.listar().unwrap().len(), 1);
    }
}

#[test]
fn rnf_12_un_proyecto_anterior_recibe_el_relevo_de_fabrica() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/web")).unwrap();
    let anterior = r#"{"ias":["Codex"],"modo":"Plan"}"#;
    base(mesa.dir.path()).con(|c| c.execute("UPDATE proyectos SET reglas = ?1", [anterior])).unwrap();
    let reglas = Reglas {
        ias: vec![Ia::Codex],
        modo: Modo::Plan,
        relevo: Relevo::default(),
        reparto: de_fabrica(),
        hilos: AbrirHilos::ConPermiso,
        manual: String::new(),
        preparar: String::new(),
        balance: Balance::default(),
    };
    assert_eq!(mesa.modulo.obtener(id).unwrap().reglas, reglas);
}

fn con_reparto(reparto: Vec<Regla>) -> Reglas {
    Reglas {
        ias: vec![Ia::Claude],
        modo: Modo::Auto,
        relevo: Relevo::default(),
        reparto,
        hilos: AbrirHilos::ConPermiso,
        manual: String::new(),
        preparar: String::new(),
        balance: Balance::default(),
    }
}

fn regla(id: i64) -> Regla {
    let usa = vec![Preferencia { ia: Ia::Claude, modelo: Some("opus".into()), esfuerzo: None }];
    let (texto, tareas) = ("Lo hace Claude".into(), vec![Tarea::Otra]);
    Regla { id, texto, encendida: true, tareas, usa, otra_empresa: false, origen: Origen::Persona }
}

#[test]
fn rf_38_una_regla_mala_no_se_guarda_y_dice_por_que() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/web")).unwrap();
    let antes = mesa.modulo.obtener(id).unwrap();
    let avisos = mesa.avisos.escuchar();
    let cambiada = |cambio: fn(&mut Regla)| {
        let mut mala = regla(1);
        cambio(&mut mala);
        vec![mala]
    };
    let casos = [
        ("mismo número", vec![regla(1), regla(1)]),
        ("texto", cambiada(|r| r.texto = "  ".into())),
        ("300", cambiada(|r| r.texto = "á".repeat(301))),
        ("50", (0..51).map(regla).collect()),
        ("repite", cambiada(|r| r.usa.push(Preferencia { modelo: Some("Opus".into()), ..r.usa[0].clone() }))),
        ("modelo", cambiada(|r| r.usa[0].modelo = Some(" ".into()))),
        ("modelo", cambiada(|r| r.usa[0].modelo = Some("m".repeat(61)))),
        ("esfuerzo", cambiada(|r| r.usa[0].esfuerzo = Some(String::new()))),
        ("esfuerzo", cambiada(|r| r.usa[0].esfuerzo = Some("e".repeat(61)))),
        ("ninguna IA", cambiada(|r| r.usa.clear())),
    ];
    for (palabra, reparto) in casos {
        match mesa.modulo.cambiar_reglas(id, con_reparto(reparto)) {
            Err(ErrorProyectos::ReglaInvalida(motivo)) => assert!(motivo.contains(palabra), "{palabra}: {motivo}"),
            otro => panic!("{palabra}: {otro:?}"),
        }
    }
    assert_eq!(mesa.modulo.obtener(id), Ok(antes));
    assert!(avisos.try_recv().is_err());
}

#[test]
fn rf_38_los_limites_justos_si_se_guardan() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/web")).unwrap();
    let mut reparto: Vec<Regla> = (0..50).map(regla).collect();
    reparto[0].texto = "á".repeat(300);
    reparto[0].usa[0].esfuerzo = Some("e".repeat(60));
    reparto[0].usa.push(Preferencia { ia: Ia::Claude, modelo: None, esfuerzo: None });
    reparto[1] = Regla { usa: vec![], otra_empresa: true, ..regla(1) };
    reparto[2] = Regla { tareas: vec![], usa: vec![], ..regla(2) };
    mesa.modulo.cambiar_reglas(id, con_reparto(reparto)).unwrap();
}

#[test]
fn rf_38_ordenar_y_apagar_sobrevive_a_reabrir() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/web")).unwrap();
    let mut reparto = de_fabrica();
    reparto.reverse();
    reparto[0].encendida = false;
    mesa.modulo.cambiar_reglas(id, con_reparto(reparto.clone())).unwrap();
    let Mesa { dir, modulo, .. } = mesa;
    drop(modulo);

    assert_eq!(abrir(dir.path(), Avisos::default()).obtener(id).unwrap().reglas.reparto, reparto);
}

#[test]
fn rf_38_un_proyecto_sin_reparto_recibe_las_reglas_de_fabrica() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/web")).unwrap();
    let anterior = r#"{"ias":["Claude"],"modo":"Auto","relevo":{"solo":true,"volver":false,"esperar":true}}"#;
    base(mesa.dir.path()).con(|c| c.execute("UPDATE proyectos SET reglas = ?1", [anterior])).unwrap();
    assert_eq!(mesa.modulo.obtener(id).unwrap().reglas.reparto, de_fabrica());
}

#[test]
fn cambiar_el_reparto_no_pisa_lo_demas_y_solo_avisa_si_cambia() {
    let mesa = Mesa::nueva();
    let (modulo, avisos) = (&mesa.modulo, &mesa.avisos);
    let mut p = modulo.registrar(&mesa.carpeta("casa/web"), "Uno", Ia::Claude).unwrap();
    p.reglas.ias = vec![Ia::Codex];
    p.reglas.modo = Modo::Preguntar;
    modulo.cambiar_reglas(p.id, p.reglas.clone()).unwrap();
    let oye = avisos.escuchar();
    modulo.cambiar_reparto(p.id, &mut |_| {}).unwrap();
    assert_eq!(oye.try_iter().count(), 0);
    modulo.cambiar_reparto(p.id, &mut |r| r.truncate(1)).unwrap();
    assert_eq!(oye.try_iter().count(), 1);
    let queda = modulo.obtener(p.id).unwrap().reglas;
    assert_eq!((queda.ias, queda.modo, queda.reparto.len()), (vec![Ia::Codex], Modo::Preguntar, 1));

    let mala = modulo.cambiar_reparto(p.id, &mut |r| r[0].texto.clear());
    assert!(matches!(mala, Err(ErrorProyectos::ReglaInvalida(_))));
    assert_eq!(modulo.obtener(p.id).unwrap().reglas.reparto.len(), 1);
    assert_eq!(modulo.cambiar_reparto(99, &mut |_| {}), Err(ErrorProyectos::NoExiste));
}

#[test]
fn rf_44_un_proyecto_tiene_varios_repositorios_y_ninguno_es_de_dos() {
    let mesa = Mesa::nueva();
    let (web, api, otra) = (mesa.carpeta("casa/web"), mesa.carpeta("casa/api"), mesa.carpeta("casa/otra"));
    let id = mesa.registrar(&web).unwrap();
    let ajeno = mesa.modulo.registrar(&otra, "Ajeno", Ia::Codex).unwrap().id;
    let avisos = mesa.avisos.escuchar();
    let proyecto = mesa.modulo.agregar_repositorio(id, &api).unwrap();
    assert_eq!((proyecto.carpeta.clone(), proyecto.otros.clone()), (web.clone(), vec![api.clone()]));
    assert_eq!(avisos.try_recv().unwrap(), Aviso::Proyecto(proyecto));

    // La lista de IAs vale por carpeta: ninguna puede quedar en dos proyectos.
    let agregar = |quien, carpeta: &Path| mesa.modulo.agregar_repositorio(quien, carpeta).map(|p| p.id);
    assert_eq!(agregar(ajeno, &api), en_uso("Otro"));
    assert_eq!(agregar(ajeno, &mesa.carpeta("casa/api/src")), en_uso("Otro"));
    assert_eq!(agregar(id, &otra), en_uso("Ajeno"));
    assert_eq!(agregar(id, &web), en_uso("Otro"));
    assert_eq!(mesa.registrar(&api), en_uso("Otro"));
    assert!(!motivo(agregar(id, &mesa.carpeta("casa"))).is_empty(), "la carpeta personal tampoco");
    assert_eq!(agregar(99, &mesa.carpeta("casa/libre")), Err(ErrorProyectos::NoExiste));

    // Cambiar las reglas no los pierde.
    assert_eq!(mesa.modulo.cambiar_reglas(id, con_reparto(vec![])).unwrap().otros, vec![api.clone()]);
    let quitar = |carpeta: &Path| mesa.modulo.quitar_repositorio(id, carpeta);
    assert_eq!(quitar(&web), Err(ErrorProyectos::EsPrincipal));
    assert!(quitar(&api).unwrap().otros.is_empty());
    assert!(api.exists());
    assert_eq!(agregar(ajeno, &api), Ok(ajeno));
}

#[test]
fn rnf_12_un_proyecto_anterior_tiene_un_solo_repositorio() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/web")).unwrap();
    // Como quedó la base antes de este cambio.
    let atras = "DROP TABLE proyectos_repositorios; UPDATE migraciones SET version = 1 WHERE modulo = 'proyectos';";
    base(mesa.dir.path()).con(|c| c.execute_batch(atras)).unwrap();
    let modulo = abrir(mesa.dir.path(), Avisos::default());
    let proyecto = modulo.obtener(id).unwrap();
    assert!(proyecto.otros.is_empty());
    assert_eq!(proyecto.repositorios().count(), 1);
    assert_eq!(modulo.agregar_repositorio(id, &mesa.carpeta("casa/api")).unwrap().otros.len(), 1);
}

#[test]
fn rnf_12_la_carpeta_que_guardo_la_0_1_0_en_windows_se_escribe_como_en_git() {
    let mesa = Mesa::nueva();
    let id = mesa.registrar(&mesa.carpeta("casa/tienda")).unwrap();
    let vieja = r"UPDATE proyectos SET carpeta = '\\?\C:\casa\tienda';
        INSERT INTO proyectos_repositorios VALUES ('\\?\UNC\servidor\api', 1);
        UPDATE migraciones SET version = 2 WHERE modulo = 'proyectos';";
    base(mesa.dir.path()).con(|c| c.execute_batch(vieja)).unwrap();
    let proyecto = abrir(mesa.dir.path(), Avisos::default()).obtener(id).unwrap();
    let carpetas: Vec<_> = proyecto.repositorios().collect();
    assert_eq!(carpetas, [Path::new(r"C:\casa\tienda"), Path::new(r"\\servidor\api")]);
}

#[test]
fn rf_109_sugiere_como_preparar_la_copia_y_no_guarda_varias_lineas() {
    let mesa = Mesa::nueva();
    let carpeta = mesa.carpeta("casa/web");
    let id = mesa.registrar(&carpeta).unwrap();
    assert_eq!(mesa.modulo.sugerir_preparar(id), Ok(None));
    fs::write(carpeta.join("package-lock.json"), "").unwrap();
    fs::write(carpeta.join("uv.lock"), "").unwrap();
    assert_eq!(mesa.modulo.sugerir_preparar(id), Ok(Some("npm ci --ignore-scripts && uv sync".into())));
    let con = |preparar: &str| Reglas { preparar: preparar.into(), ..mesa.modulo.obtener(id).unwrap().reglas };
    assert!(mesa.modulo.cambiar_reglas(id, con("npm ci")).is_ok());
    assert!(matches!(mesa.modulo.cambiar_reglas(id, con("a\nb")), Err(ErrorProyectos::ReglaInvalida(_))));
}
