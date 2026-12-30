#![cfg(unix)]

use contratos::avisos::Aviso;
use contratos::hilos::{Estado, Hilo, Situacion};
use contratos::terminal::*;
use nucleo::{Avisos, Base, guardar_ajustes, leer_ajustes};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;
use terminal::ModuloTerminal;

const TAMANO: Tamano = Tamano { columnas: 80, filas: 24 };

struct Mundo {
    raiz: TempDir,
    base: Base,
    avisos: Avisos,
    modulo: ModuloTerminal,
}

fn mundo() -> Mundo {
    let raiz = tempfile::tempdir().unwrap();
    let base = Base::abrir(&raiz.path().join("datos.db")).unwrap();
    let avisos = Avisos::default();
    let carpeta = nucleo::ruta_real(raiz.path()).unwrap().join("tienda");
    std::fs::create_dir(&carpeta).unwrap();
    let donde = move |hilo| if hilo < 9 { Ok(carpeta.clone()) } else { Err("Está en la papelera".to_string()) };
    let modulo = ModuloTerminal::abrir(base.clone(), &avisos, Box::new(donde));
    Mundo { raiz, base, avisos, modulo }
}

impl Mundo {
    /// Todo lo que salga hasta que aparezca `busca`.
    fn hasta(&self, hilo: i64, busca: &str) -> String {
        let (mut todo, mut desde, limite) = (String::new(), 0, Instant::now() + Duration::from_secs(20));
        while !todo.contains(busca) {
            assert!(Instant::now() < limite, "no salió {busca}: {todo}");
            let tramo = self.modulo.leer(hilo, desde).unwrap();
            assert!(!tramo.fin || tramo.texto.contains(busca), "acabó sin {busca}: {todo}{}", tramo.texto);
            desde = tramo.hasta;
            todo += &tramo.texto;
        }
        todo
    }
}

fn vive(proceso: &str) -> bool {
    // Un zombi ya acabó.
    std::fs::read_to_string(Path::new("/proc").join(proceso).join("stat")).is_ok_and(|s| !s.contains(") Z "))
}

fn esperar(que: &str, listo: impl Fn() -> bool) {
    let limite = Instant::now() + Duration::from_secs(10);
    while !listo() {
        assert!(Instant::now() < limite, "no llegó: {que}");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn rf_75_se_escribe_y_contesta_en_la_carpeta_del_hilo() {
    let m = mundo();
    m.modulo.abrir(1, TAMANO).unwrap();
    // Partido para no confundir lo que se escribe con lo que contesta.
    m.modulo.escribir(1, "pwd; tty; printf 'a\u{f1}%s\\n' o\r").unwrap();
    let salio = m.hasta(1, "año");
    assert!(salio.contains("/tienda") && !salio.contains("not a tty"), "{salio}");
    m.modulo.ajustar(1, Tamano { columnas: 101, filas: 33 }).unwrap();
    m.modulo.escribir(1, "stty size\r").unwrap();
    m.hasta(1, "33 101");
    // Volver al hilo la encuentra igual, con lo que ya había salido.
    m.modulo.abrir(1, Tamano { columnas: 90, filas: 20 }).unwrap();
    assert!(m.hasta(1, "año").contains("año"));
    // La de otro hilo es otra.
    assert_eq!(m.modulo.leer(2, 0), Err(ErrorTerminal::NoExiste));
    assert_eq!(m.modulo.escribir(1, &"a".repeat(70_000)), Err(ErrorTerminal::MuyLargo));
    m.modulo.cerrar_todas();
    assert_eq!(m.modulo.escribir(1, "ls\r"), Err(ErrorTerminal::NoExiste));
}

#[test]
fn rf_75_al_cerrarla_no_queda_nada_corriendo() {
    let m = mundo();
    let abrir = |hilo: i64| {
        m.modulo.abrir(hilo, TAMANO).unwrap();
        m.modulo.escribir(hilo, "sleep 400 & echo $! > atras; echo lis''to; sleep 401\r").unwrap();
        m.hasta(hilo, "listo");
        std::fs::read_to_string(m.raiz.path().join("tienda/atras")).unwrap().trim().to_string()
    };
    let atras = abrir(1);
    assert!(vive(&atras));
    m.modulo.cerrar(1);
    esperar("que muera lo de atrás", || !vive(&atras));

    // También si su hilo va a la papelera.
    let atras = abrir(2);
    m.avisos.publicar(Aviso::Hilo(hilo(2, Situacion::Abierto)));
    m.avisos.publicar(Aviso::Hilo(hilo(2, Situacion::EnPapelera)));
    esperar("que se cierre sola", || m.modulo.leer(2, i64::MAX).is_err());
    esperar("que muera lo de atrás", || !vive(&atras));
    assert!(m.raiz.path().exists());
}

#[test]
fn rf_75_al_salir_se_dice_y_se_puede_abrir_otra() {
    let m = mundo();
    m.modulo.abrir(1, TAMANO).unwrap();
    m.modulo.escribir(1, "echo adi''os; exit\r").unwrap();
    m.hasta(1, "adios");
    esperar("el fin", || m.modulo.leer(1, i64::MAX).unwrap().fin);
    m.modulo.abrir(1, TAMANO).unwrap();
    m.modulo.escribir(1, "echo nue''va\r").unwrap();
    assert!(!m.hasta(1, "nueva").contains("adios"));

    // Apagada en Ajustes no abre ninguna, y sin carpeta dice por qué.
    assert_eq!(m.modulo.abrir(9, TAMANO), Err(ErrorTerminal::NoAbrio("Está en la papelera".into())));
    let ajustes = leer_ajustes(&m.base).unwrap();
    guardar_ajustes(&m.base, &contratos::ajustes::Ajustes { terminal: false, ..ajustes }).unwrap();
    assert_eq!(m.modulo.abrir(3, TAMANO), Err(ErrorTerminal::Apagada));
    m.modulo.cerrar_todas();
}

#[test]
fn rf_75_un_programa_que_no_calla_no_se_detiene_ni_llena_la_memoria() {
    let m = mundo();
    m.modulo.abrir(1, TAMANO).unwrap();
    m.modulo.escribir(1, "head -c 3000000 /dev/zero | tr '\\0' x; echo fi''n\r").unwrap();
    esperar("el final", || m.modulo.leer(1, 0).unwrap().texto.contains("fin"));
    let guardado = m.modulo.leer(1, 0).unwrap();
    assert!(guardado.texto.len() <= 512 * 1024 && guardado.hasta > 3_000_000);
    m.modulo.cerrar_todas();
}

fn hilo(id: i64, situacion: Situacion) -> Hilo {
    Hilo {
        id,
        proyecto: 1,
        copia: None,
        padre: None,
        titulo: None,
        ia: None,
        situacion,
        estado: Estado::Listo,
        sin_ver: false,
        movido: None,
        antes: None,
        agente: None,
        propuesta: None,
        dirigido: false,
    }
}

#[test]
fn rf_71_corre_un_programa_a_la_vista_sin_que_una_consola_lo_interprete() {
    let m = mundo();
    let carpeta = nucleo::ruta_real(m.raiz.path()).unwrap();
    let orden = |guion: &str| Orden {
        programa: "/bin/sh".into(),
        argumentos: vec!["-c".into(), guion.into(), "x".into(), "$(touch corrio); a b".into()],
        carpeta: carpeta.clone(),
    };
    assert!(!m.modulo.ocupada(1));
    m.modulo.correr(1, TAMANO, orden("pwd; echo \"[$1]\"; read x; echo fin-$x")).unwrap();
    assert!(m.modulo.ocupada(1));
    let dicho = m.hasta(1, "[$(touch corrio); a b]");
    assert!(dicho.contains(&carpeta.display().to_string()), "{dicho}");
    assert_eq!(m.modulo.correr(1, TAMANO, orden("true")), Err(ErrorTerminal::Ocupada));
    // Se le puede contestar, como a cualquier programa.
    m.modulo.escribir(1, "si\n").unwrap();
    m.hasta(1, "fin-si");
    esperar("termina", || !m.modulo.ocupada(1));
    assert!(!carpeta.join("corrio").exists());
    m.modulo.correr(1, TAMANO, orden("echo otra")).unwrap();
}
