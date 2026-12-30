use contratos::git::Git;
use contratos::github::*;
use contratos::motores::Ia;
use contratos::nube::*;
use contratos::terminal::*;
use nube::{ModuloNube, Piezas, argumentos, enlace};
use nucleo::{Avisos, Base, guardar_ajustes, leer_ajustes};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

#[test]
fn rf_71_el_encargo_es_un_solo_argumento_y_nunca_una_opcion() {
    assert_eq!(argumentos(Ia::Claude, "Arregla el pago; rm -rf /"), ["--cloud", "Arregla el pago; rm -rf /"]);
    assert_eq!(argumentos(Ia::Codex, "Arregla el pago"), ["exec", "--cloud", "Arregla el pago"]);
    for raro in ["--dangerously-skip-permissions ya", "-p", "session_01ABCDEF", "https://claude.ai/code/session_1"] {
        assert_eq!(argumentos(Ia::Claude, raro)[1], format!("Encargo: {raro}"));
    }
}

#[test]
fn rf_71_solo_se_guarda_un_enlace_de_su_sitio() {
    let sesion = "https://claude.ai/code/session_01HJKLMN";
    for dicho in [
        format!("View: {sesion}?from=cli&m=0\n"),
        format!("\u{1b}[1mVer\u{1b}[0m \u{1b}]8;;https://malo.test\u{7}{sesion}\u{1b}]8;;\u{7}\r\n"),
    ] {
        assert_eq!(enlace(&dicho).as_deref(), Some(sesion), "{dicho:?}");
    }
    assert_eq!(enlace(&format!("View: {sesion}")), None, "puede faltar un pedazo");
    for nada in [
        "",
        "https://claude.ai/login ",
        "https://claude.ai.malo.test/code/session_01HJKLMN ",
        "https://claude.ai/code/ ",
    ] {
        assert_eq!(enlace(nada), None, "{nada}");
    }
}

/// Lo que cambia de una prueba a otra. Lo demás no se llama.
struct Servicios {
    salida: Mutex<Salida>,
    alla: Mutex<Option<String>>,
    aparte: Mutex<Vec<(PathBuf, String)>>,
    corrio: Mutex<Vec<Orden>>,
    ocupada: Mutex<bool>,
    dice: String,
}

macro_rules! nadie_llama {
    ($($nombre:ident($($de:ty),*) -> $a:ty;)*) => {
        $(fn $nombre(&self, $(_: $de),*) -> $a { unreachable!() })*
    };
}

impl GitHub for Servicios {
    nadie_llama! {
        repositorio(&Path) -> Result<Repositorio, ErrorGitHub>;
        pulls(&Path) -> Result<Vec<Pull>, ErrorGitHub>;
        pull(&Path, u64) -> Result<PullDetalle, ErrorGitHub>;
        issues(&Path) -> Result<Vec<Issue>, ErrorGitHub>;
        issue(&Path, u64) -> Result<IssueDetalle, ErrorGitHub>;
        guardar(&Path, &str) -> Result<(), ErrorGitHub>;
        publicar(&Path, &str, Option<NuevoPull>) -> Result<Option<u64>, ErrorGitHub>;
        traer(&Path, u64) -> Result<String, ErrorGitHub>;
        comentar(&Path, u64, &str) -> Result<(), ErrorGitHub>;
        pedir_revision(&Path, u64, &str) -> Result<(), ErrorGitHub>;
        unir(&Path, u64, &str) -> Result<(), ErrorGitHub>;
    }
    fn salida(&self, _: &Path) -> Result<Salida, ErrorGitHub> {
        Ok(self.salida.lock().unwrap().clone())
    }
    fn en_el_servidor(&self, _: &Path, rama: &str) -> Result<Option<String>, ErrorGitHub> {
        assert_eq!(rama, "hilo/pago");
        Ok(self.alla.lock().unwrap().clone())
    }
}

mod sin_git {
    use contratos::git::*;
    use std::path::Path;

    impl Git for super::Servicios {
        nadie_llama! {
            estado(&Path) -> Result<Option<EstadoGit>, ErrorGit>;
            inventario(&Path) -> Result<Option<Inventario>, ErrorGit>;
            copias(&Path) -> Result<Vec<Copia>, ErrorGit>;
            reconoce(&Path, &Path) -> bool;
            crear(&Path, &Path, &str, Option<&str>) -> Result<Creada, ErrorGit>;
            mover(&Path, &Path, &Path) -> Result<(), ErrorGit>;
            eliminar(&Path, &Path, &Path) -> Result<(), ErrorGit>;
            juntar(&Path, &Path, &str) -> Result<Juntada, ErrorGit>;
            cambiados(&Path, &str) -> Result<Vec<String>, ErrorGit>;
            cambios(&Path, Option<&str>) -> Result<Cambios, ErrorGit>;
            detalle(&Path, Option<&str>, &str, Option<&str>) -> Result<Detalle, ErrorGit>;
            archivo(&Path, &str) -> Result<Detalle, ErrorGit>;
            marcar(&Path) -> Result<Option<String>, ErrorGit>;
            regresar(&Path, &str, &str) -> Result<Vec<String>, ErrorGit>;
            poner(&Path, &str) -> Result<(), ErrorGit>;
            soltar_marcas(&Path, &[String]) -> Result<(), ErrorGit>;
            publicado(&Path) -> Result<Option<Publicado>, ErrorGit>;
            union(&Path, &str, Option<&str>) -> Result<Union, ErrorGit>;
            remoto(&Path) -> Result<Option<String>, ErrorGit>;
            guardar(&Path, &str) -> Result<String, ErrorGit>;
            por_salir(&Path) -> Result<PorSalir, ErrorGit>;
            publicar(&Path, &Publicacion) -> Result<(), ErrorGit>;
            traer(&Path, &Traida) -> Result<(), ErrorGit>;
        }
        fn aparte(&self, _: &Path, lugar: &Path, url: &str) -> Result<(), ErrorGit> {
            std::fs::create_dir_all(lugar).unwrap();
            self.aparte.lock().unwrap().push((lugar.into(), url.into()));
            Ok(())
        }
    }
}

impl Terminales for Servicios {
    nadie_llama! {
        abrir(i64, Tamano) -> Result<(), ErrorTerminal>;
        escribir(i64, &str) -> Result<(), ErrorTerminal>;
        ajustar(i64, Tamano) -> Result<(), ErrorTerminal>;
        cerrar(i64) -> ();
        cerrar_todas() -> ();
    }
    fn correr(&self, _: i64, _: Tamano, orden: Orden) -> Result<(), ErrorTerminal> {
        self.corrio.lock().unwrap().push(orden);
        Ok(())
    }
    fn ocupada(&self, _: i64) -> bool {
        *self.ocupada.lock().unwrap()
    }
    /// De a pocas letras, como una terminal.
    fn leer(&self, _: i64, desde: i64) -> Result<Tramo, ErrorTerminal> {
        let texto: String = self.dice.chars().skip(desde as usize).take(7).collect();
        let hasta = desde + texto.chars().count() as i64;
        Ok(Tramo { fin: hasta as usize == self.dice.chars().count(), texto, hasta })
    }
}

fn mundo(dice: &str) -> (TempDir, Base, Arc<Servicios>, ModuloNube) {
    let carpeta = tempfile::tempdir().unwrap();
    let base = Base::abrir(&carpeta.path().join("base.sqlite")).unwrap();
    let salida = Salida {
        repositorio: Repositorio {
            nombre: "ana/tienda".into(),
            publico: false,
            principal: "main".into(),
            puede_publicar: true,
        },
        rama: "hilo/pago".into(),
        commit: "c1".into(),
        titulos: vec![],
        total: 1,
        sin_guardar: 0,
        cambios: contratos::git::Cambios::default(),
        con_secretos: vec![],
        pull: None,
    };
    let servicios = Arc::new(Servicios {
        salida: Mutex::new(salida),
        alla: Mutex::new(Some("c1".into())),
        aparte: Mutex::default(),
        corrio: Mutex::default(),
        ocupada: Mutex::default(),
        dice: dice.into(),
    });
    let git: Arc<dyn Git> = servicios.clone();
    let piezas = Piezas {
        git,
        github: servicios.clone(),
        terminal: servicios.clone(),
        donde: Box::new(|proyecto, hilo| (proyecto == 1 && hilo == 7).then(|| "/copia".into())),
        programa: Box::new(|ia| (ia == Ia::Claude).then(|| ("/bin/claude".into(), vec![]))),
    };
    let nube = ModuloNube::abrir(base.clone(), Avisos::default(), carpeta.path(), piezas).unwrap();
    (carpeta, base, servicios, nube)
}

fn encender(base: &Base) {
    let ajustes = leer_ajustes(base).unwrap();
    assert!(!ajustes.nube, "viene apagada");
    guardar_ajustes(base, &contratos::ajustes::Ajustes { nube: true, ..ajustes }).unwrap();
}

const TAMANO: Tamano = Tamano { columnas: 80, filas: 24 };

#[test]
fn rf_71_no_sale_nada_sin_encenderla_permitir_esa_ia_y_ver_lo_que_va() {
    let (_carpeta, base, s, nube) = mundo("");
    let que = |ia, commit: &str, encargo: &str| PorEncargar { ia, commit: commit.into(), encargo: encargo.into() };
    let bueno = que(Ia::Claude, "c1", "Arregla el pago");
    let mandar = |que: &PorEncargar| nube.mandar(1, 7, que, TAMANO).unwrap_err();
    assert_eq!(nube.revisar(1, 7), Err(ErrorNube::Apagada));
    assert_eq!(mandar(&bueno), ErrorNube::Apagada);
    encender(&base);
    assert_eq!(nube.revisar(2, 7), Err(ErrorNube::NoExiste), "el hilo es de otro proyecto");
    let visto = nube.revisar(1, 7).unwrap();
    assert_eq!(
        (visto.repositorio.as_str(), visto.rama.as_str(), visto.commit.as_str()),
        ("ana/tienda", "hilo/pago", "c1")
    );
    assert!(visto.permitidas.is_empty());
    assert_eq!(mandar(&bueno), ErrorNube::SinPermiso(Ia::Claude));
    assert_eq!(nube.permitir(1, Ia::Antigravity, true), Err(ErrorNube::NoRecibe(Ia::Antigravity)));
    nube.permitir(2, Ia::Claude, true).unwrap();
    assert_eq!(mandar(&bueno), ErrorNube::SinPermiso(Ia::Claude), "vale por proyecto");
    [Ia::Claude, Ia::Codex].into_iter().for_each(|ia| nube.permitir(1, ia, true).unwrap());
    assert_eq!(mandar(&que(Ia::Codex, "c1", "x")), ErrorNube::NoInstalada(Ia::Codex));
    assert_eq!(mandar(&que(Ia::Claude, "c1", "  ")), ErrorNube::TextoVacio);
    assert_eq!(mandar(&que(Ia::Claude, "c0", "x")), ErrorNube::Cambio);
    for alla in [None, Some("c0".to_string())] {
        *s.alla.lock().unwrap() = alla;
        assert_eq!(nube.revisar(1, 7), Err(ErrorNube::SinPublicar));
        assert_eq!(mandar(&bueno), ErrorNube::SinPublicar);
    }
    *s.alla.lock().unwrap() = Some("c1".into());
    *s.ocupada.lock().unwrap() = true;
    assert_eq!(mandar(&bueno), ErrorNube::Ocupada);
    *s.ocupada.lock().unwrap() = false;
    nube.permitir(1, Ia::Claude, false).unwrap();
    assert_eq!(mandar(&bueno), ErrorNube::SinPermiso(Ia::Claude));
    assert!(s.corrio.lock().unwrap().is_empty() && s.aparte.lock().unwrap().is_empty());
    assert!(nube.mandados(1).unwrap().is_empty());
}

#[test]
fn rf_71_corre_en_una_copia_que_solo_tiene_lo_publicado_y_guarda_donde_verlo() {
    let (carpeta, base, s, nube) = mundo("Creada.\r\nView: https://claude.ai/code/session_01HJKLMN?m=0\r\n");
    encender(&base);
    nube.permitir(1, Ia::Claude, true).unwrap();
    let que = PorEncargar { ia: Ia::Claude, commit: "c1".into(), encargo: " Arregla el pago ".into() };
    let mandado = nube.mandar(1, 7, &que, TAMANO).unwrap();
    let (lugar, url) = s.aparte.lock().unwrap()[0].clone();
    assert!(lugar.starts_with(carpeta.path().join("nube")));
    assert_eq!(url, "https://github.com/ana/tienda.git");
    let orden = s.corrio.lock().unwrap()[0].clone();
    assert_eq!((orden.programa, orden.carpeta), (PathBuf::from("/bin/claude"), lugar.clone()));
    assert_eq!(orden.argumentos, ["--cloud", "Arregla el pago"]);

    let hasta = Instant::now() + Duration::from_secs(10);
    let visto = loop {
        let uno = nube.mandados(1).unwrap().remove(0);
        if uno.enlace.is_some() {
            break uno;
        }
        assert!(Instant::now() < hasta);
        thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(visto.enlace.as_deref(), Some("https://claude.ai/code/session_01HJKLMN"));
    while lugar.exists() {
        assert!(Instant::now() < hasta, "la copia suelta se queda");
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!((visto.id, visto.rama.as_str(), visto.encargo.as_str()), (mandado.id, "hilo/pago", "Arregla el pago"));
    assert!(nube.mandados(2).unwrap().is_empty());
    nube.olvidar(visto.id).unwrap();
    assert!(nube.mandados(1).unwrap().is_empty());
}
