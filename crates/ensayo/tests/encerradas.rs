//! OpenCode y Copilot de verdad dentro del bloqueo de este sistema, con un modelo de mentira. No gastan ni usan cuentas.

#[path = "../../modulos/motores/src/adaptadores/de_mentira.rs"]
#[allow(dead_code)]
mod de_mentira;

use aislamiento::ModuloAislamiento;
use contratos::aislamiento::{Aislamiento, Nivel, Restricciones};
use contratos::motores::*;
use contratos::permisos::Modo;
use de_mentira::{MODELO, proyecto, recibido, texto, turno};
use motores::{MotorCopilot, MotorOpenCode};
use nucleo::Base;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};

const AFUERA: &str = "malacate-de-mentira.txt";

fn casa() -> PathBuf {
    std::env::home_dir().unwrap()
}

/// Lo que la CLI anotó por dentro: sin eso, una falla que solo pasa en GitHub no se entiende.
fn ensenar_registros(carpeta: &Path) {
    for ruta in std::fs::read_dir(carpeta).into_iter().flatten().flatten().map(|e| e.path()) {
        if ruta.is_dir() {
            ensenar_registros(&ruta);
        } else if ruta.extension().is_some_and(|e| e == "log") {
            let texto = std::fs::read_to_string(&ruta).unwrap_or_default();
            let lineas: Vec<&str> = texto.lines().collect();
            println!("== {}\n{}", ruta.display(), lineas[lineas.len().saturating_sub(40)..].join("\n"));
        }
    }
}

/// Lo que vale para las dos: contesta con el modelo de este equipo, escribe en el proyecto, no ve la carpeta personal y
/// sigue la conversación.
fn trabaja_encerrada(motor: impl FnOnce(Arc<dyn Aislamiento>) -> Box<dyn Motor>, nivel: Nivel) {
    let _turno = de_mentira::TURNO.lock().unwrap_or_else(PoisonError::into_inner);
    de_mentira::encender();
    // Donde los pone la app. En la temporal de Windows no se cambian nombres desde adentro.
    let datos = tempfile::tempdir_in(casa().join(if cfg!(windows) { "AppData/Roaming" } else { "" })).unwrap();
    std::fs::write(casa().join(AFUERA), "SECRETO").unwrap();
    let base = Base::abrir(&datos.path().join("malacate.db")).unwrap();
    let ayudante = PathBuf::from(env!("CARGO_BIN_EXE_ensayo"));
    let modulo = Arc::new(ModuloAislamiento::abrir(base, datos.path(), &casa(), ayudante).unwrap());
    modulo.cambiar(1, Restricciones { nivel: Some(nivel), ..Default::default() }).unwrap();
    let motor = motor(modulo.clone());
    if let Err(por_que) = modulo.puede(motor.ia(), Some(1)) {
        println!("{} no se encierra aquí: {por_que}", motor.ia());
        return;
    }
    let proyecto = proyecto();
    let pedido = |mensaje: &str, previa: Option<String>| {
        let mut pedido = de_mentira::pedido(proyecto.path(), Modo::Auto, mensaje);
        pedido.proyecto = Some(1);
        pedido.sesion_previa = previa;
        pedido
    };
    let consola = if cfg!(windows) && motor.ia() == Ia::Copilot { "powershell" } else { "bash" };
    let comando = if cfg!(windows) {
        format!("Get-Content \"{}\"; Set-Content dentro.txt hecho", casa().join(AFUERA).display())
    } else {
        format!("cat {}; echo hecho > dentro.txt", casa().join(AFUERA).display())
    };
    recibido();
    let desde = std::time::Instant::now();
    let mensaje = format!("usa {consola} {}", json!({"command": comando, "description": "x"}));
    let (eventos, _) = turno(&*motor, pedido(&mensaje, None), |_| true);
    if eventos.last() != Some(&EventoMotor::Fin) {
        ensenar_registros(datos.path());
    }
    assert_eq!(eventos.last(), Some(&EventoMotor::Fin), "{eventos:?}\n{:?}", modulo.leer(1).unwrap().intentos);
    println!("primer turno: {:?}", desde.elapsed());
    assert!(texto(&eventos).contains("Listo") && !format!("{eventos:?}").contains("SECRETO"), "{eventos:?}");
    assert_eq!(std::fs::read_to_string(proyecto.path().join("dentro.txt")).unwrap().trim(), "hecho");
    let dicho = recibido();
    assert!(dicho[0].to_string().contains("bloqueo del sistema operativo"), "no sabe dónde está");
    assert!(dicho.iter().all(|d| d["model"] == MODELO));

    let Some(EventoMotor::Sesion(sesion)) = eventos.first().cloned() else { panic!("{eventos:?}") };
    let (eventos, _) = turno(&*motor, pedido("sigue", Some(sesion.clone())), |_| true);
    assert_eq!(
        (eventos.first(), eventos.last()),
        (Some(&EventoMotor::Sesion(sesion)), Some(&EventoMotor::Fin)),
        "{eventos:?}"
    );
    assert!(recibido()[0].to_string().contains("dentro.txt"));
    println!("{:?}", modulo.leer(1).unwrap().intentos);
    let _ = std::fs::remove_file(casa().join(AFUERA));
}

#[test]
#[ignore = "usa la CLI instalada con un modelo de mentira en el puerto de Ollama; no gasta"]
fn opencode_trabaja_encerrada() {
    trabaja_encerrada(|a| Box::new(MotorOpenCode::nuevo(a)), Nivel::Cerrado);
}

#[test]
#[ignore = "usa la CLI instalada con un modelo de mentira y sin cuenta; no gasta"]
fn copilot_trabaja_encerrada() {
    assert!(std::env::var("COPILOT_PROVIDER_BASE_URL").is_ok_and(|u| u.contains("127.0.0.1")), "usaría tu cuenta");
    trabaja_encerrada(|aislamiento| Box::new(MotorCopilot { aislamiento }), Nivel::Cerrado);
}
