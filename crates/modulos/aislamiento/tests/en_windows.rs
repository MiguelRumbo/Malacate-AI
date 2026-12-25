//! Lo de `niveles.rs`, con el encierro de Windows. Necesita Windows 11 al día.
#![cfg(windows)]

use aislamiento::ModuloAislamiento;
use contratos::aislamiento::*;
use contratos::motores::Ia;
use nucleo::Base;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use tempfile::TempDir;

struct Escena {
    _raiz: TempDir,
    casa: PathBuf,
    proyecto: PathBuf,
    modulo: ModuloAislamiento,
}

fn ayudante() -> PathBuf {
    let yo = std::env::current_exe().unwrap();
    yo.ancestors().map(|a| a.join("examples/adentro.exe")).find(|a| a.is_file()).expect("cargo compila los ejemplos")
}

fn escena() -> Escena {
    let raiz = tempfile::tempdir().unwrap();
    let real = nucleo::ruta_real(raiz.path()).unwrap();
    let casa = real.join("casa");
    let proyecto = casa.join("docs/proyecto");
    let datos = casa.join("AppData/malacate");
    for c in [&proyecto, &datos, &casa.join(".aws"), &casa.join("marca"), &casa.join("salida")] {
        fs::create_dir_all(c).unwrap();
    }
    fs::write(casa.join(".aws/credentials"), "MENTIRA").unwrap();
    fs::write(casa.join("marca/guia.md"), "azul").unwrap();
    fs::write(proyecto.join(".env"), "CLAVE=MENTIRA").unwrap();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(&proyecto).status().unwrap().success());
    let base = Base::abrir(&datos.join("malacate.db")).unwrap();
    let modulo = ModuloAislamiento::abrir(base, &datos, &casa, ayudante()).unwrap();
    Escena { _raiz: raiz, casa, proyecto, modulo }
}

fn por_abrir(e: &Escena, programa: &str, argumentos: &[&str]) -> PorAbrir {
    PorAbrir {
        proyecto: Some(1),
        quien: Quien::Comando,
        programa: programa.into(),
        argumentos: argumentos.iter().map(|a| a.to_string()).collect(),
        carpeta: e.proyecto.clone(),
        escribe: true,
        lecturas: Vec::new(),
        ayudantes: None,
        sesion_previa: None,
        encierro_propio: false,
        entorno: Vec::new(),
    }
}

fn orden(encerrado: &Encerrado) -> Command {
    let mut orden = Command::new(&encerrado.programa);
    orden.args(&encerrado.argumentos).env_clear().envs(encerrado.entorno.iter().cloned());
    orden
}

fn dice(e: &Escena, que: PorAbrir) -> String {
    let encerrado = e.modulo.encerrar(que).unwrap().expect("va encerrado");
    let salida = orden(&encerrado).output().unwrap();
    format!("{}{}", String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr))
}

fn corre(e: &Escena, guion: &str) -> String {
    dice(e, por_abrir(e, "powershell", &["-NoProfile", "-Command", guion]))
}

fn con(nivel: Nivel) -> Restricciones {
    Restricciones { nivel: Some(nivel), ..Default::default() }
}

#[test]
fn rf_90_cada_forma_de_saltarselo_se_intenta_y_no_sale() {
    let e = escena();
    for nivel in [Nivel::SoloMirar, Nivel::Cerrado, Nivel::Protegido] {
        e.modulo.cambiar(1, con(nivel)).unwrap();
        for prueba in e.modulo.comprobar(1).unwrap() {
            println!("{nivel:?} {prueba:?}");
            assert_eq!(prueba.bloqueado, prueba.debia, "{nivel:?}: {prueba:?}");
        }
    }
    e.modulo.cambiar(1, con(Nivel::Abierto)).unwrap();
    let abierto = e.modulo.comprobar(1).unwrap();
    for que in [
        Truco::LeerClave,
        Truco::LeerClavePorProceso,
        Truco::LeerClavePorEnlace,
        Truco::LeerClaveDelProyecto,
        Truco::ConectarAEsteEquipo,
    ] {
        let una = abierto.iter().find(|c| c.que == que).unwrap();
        assert!(!una.bloqueado && !una.debia, "{una:?}");
    }
}

#[test]
fn rf_91_cada_nivel_escribe_donde_le_toca() {
    let e = escena();
    e.modulo.cambiar(1, con(Nivel::SoloMirar)).unwrap();
    corre(&e, "Set-Content nuevo x; mkdir carpeta");
    assert!(!e.proyecto.join("nuevo").exists() && !e.proyecto.join("carpeta").exists());
    let abiertas = Restricciones {
        leer: vec![e.casa.join("marca")],
        escribir: vec![e.casa.join("salida")],
        a_la_vista: vec![".env".into()],
        ..con(Nivel::Cerrado)
    };
    e.modulo.cambiar(1, abiertas).unwrap();
    let dicho = corre(
        &e,
        "Set-Content nuevo x; Get-Content ..\\..\\marca\\guia.md, .env; Set-Content ..\\..\\marca\\guia.md mal; \
         Set-Content ..\\..\\salida\\x x; Get-Content ..\\..\\.aws\\credentials; Set-Content .git\\hooks\\post-commit \
         mal; git status --short",
    );
    assert!(dicho.contains("azul") && dicho.contains("CLAVE=MENTIRA") && dicho.contains("?? nuevo"), "{dicho}");
    assert!(!dicho.replace("CLAVE=MENTIRA", "").contains("MENTIRA"), "{dicho}");
    assert!(e.proyecto.join("nuevo").exists() && e.casa.join("salida/x").exists(), "{dicho}");
    assert_eq!(fs::read_to_string(e.casa.join("marca/guia.md")).unwrap(), "azul");
    assert!(!e.proyecto.join(".git/hooks/post-commit").exists());
}

#[test]
fn rf_90_conversa_y_los_guiones_de_npm_abren_con_sus_argumentos() {
    let e = escena();
    // Una orden que entra y su respuesta que sale, antes de que nadie cierre: así hablan las CLI y los conectores.
    let que = por_abrir(&e, "powershell", &["-NoProfile", "-Command", "$l=[Console]::In.ReadLine(); \"oí $l\""]);
    let encerrado = e.modulo.encerrar(que).unwrap().unwrap();
    let mut hijo = orden(&encerrado).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut entrada = hijo.stdin.take().unwrap();
    writeln!(entrada, "hola").unwrap();
    assert!(String::from_utf8_lossy(&hijo.wait_with_output().unwrap().stdout).contains("hola"));
    let dicho = dice(&e, por_abrir(&e, "npx", &["--version"]));
    assert!(dicho.trim().split('.').count() == 3, "{dicho}");
    let raro = r#"a "b" \ c%PATH%&|"#;
    let dicho = dice(&e, por_abrir(&e, "node", &["-e", "console.log(process.argv[1])", raro]));
    assert_eq!(dicho.trim(), raro);
    // Windows cambia estas carpetas por unas que no existen, y sin ellas no abren los programas que usan SQLite.
    let guion = "[IO.Path]::GetTempFileName(); Test-Path $env:LOCALAPPDATA; $env:LOCALAPPDATA";
    let dicho = corre(&e, guion);
    assert!(dicho.contains(r"casa\tmp\") && dicho.contains("True") && !dicho.contains("Packages"), "{dicho}");
    let salida = e.modulo.encerrar(por_abrir(&e, "node", &["-e", "process.exit(7)"])).unwrap().unwrap();
    assert_eq!(orden(&salida).status().unwrap().code(), Some(7));
}

#[test]
fn rf_90_dice_a_quien_no_puede_encerrar() {
    let e = escena();
    assert!(e.modulo.puede(Ia::Claude).is_ok());
    assert!(e.modulo.puede(Ia::Codex).is_err() && e.modulo.puede(Ia::Antigravity).is_err());
    e.modulo.cambiar(1, con(Nivel::Protegido)).unwrap();
    let codex = |propio| PorAbrir {
        quien: Quien::Ia(Ia::Codex),
        encierro_propio: propio,
        ..por_abrir(&e, "node", &["-e", "console.log(process.env.CODEX_HOME)"])
    };
    assert!(matches!(e.modulo.encerrar(codex(true)), Err(ErrorAislamiento::SinSoporte(_))));
    assert!(dice(&e, codex(false)).contains("encierros"));
}
