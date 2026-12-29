//! Ensayo de la etapa 0: comprueba con cada IA lo que la app necesita.

mod ayudante;
mod pruebas;
mod turno;

use aislamiento::ModuloAislamiento;
use contratos::aislamiento::Aislamiento;
use contratos::motores::*;
use motores::{MotorAntigravity, MotorClaude, MotorCodex, MotorCopilot, MotorOpenCode};
use nucleo::Base;
use pruebas::{Opciones, Resultado};
use std::process::ExitCode;
use std::sync::{Arc, LazyLock};
use std::thread;
use std::time::Duration;

const AYUDA: &str = "Uso:
  ensayo consultar                 versión, modelos y cuota de cada IA; no gasta cuota
  ensayo real --gasta-cuota        relevo, freno y ayudante con las IAs reales
       [--solo claude,codex]       prueba solo esas IAs
       [--modelo claude=haiku]     usa ese modelo; se puede repetir
       [--textos]                  muestra también lo que contestó cada IA";

fn main() -> ExitCode {
    // Encerrada, la IA sale por aquí.
    if let Some(codigo) = aislamiento::atender(std::env::args_os().skip(1)) {
        return codigo;
    }
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    let resultado = match argumentos.first().map(String::as_str) {
        Some("consultar") if argumentos.len() == 1 => {
            consultar();
            Ok(true)
        }
        Some("real") => real(&argumentos[1..]),
        Some("ayudante") if argumentos.len() == 2 => {
            ayudante::atender(std::io::stdin().lock(), std::io::stdout().lock(), &argumentos[1])
                .map(|()| true)
                .map_err(|e| e.to_string())
        }
        _ => Err(AYUDA.to_string()),
    };
    match resultado {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(detalle) => {
            eprintln!("{detalle}");
            ExitCode::from(2)
        }
    }
}

fn motores() -> &'static [Box<dyn Motor>] {
    static MOTORES: LazyLock<Vec<Box<dyn Motor>>> = LazyLock::new(|| {
        let datos = std::env::temp_dir().join("malacate-ensayo");
        let casa = std::env::home_dir().expect("hay carpeta personal");
        let yo = std::env::current_exe().expect("sé dónde estoy");
        std::fs::create_dir_all(&datos).expect("se puede escribir en la carpeta temporal");
        let base = Base::abrir(&datos.join("ensayo.db")).expect("abre la base");
        let modulo = ModuloAislamiento::abrir(base, &datos, &casa, yo).expect("abre el aislamiento");
        let aislamiento: Arc<dyn Aislamiento> = Arc::new(modulo);
        vec![
            Box::new(MotorClaude { aislamiento: aislamiento.clone() }),
            Box::new(MotorCodex { aislamiento: aislamiento.clone() }),
            Box::new(MotorAntigravity { aislamiento: aislamiento.clone(), datos }),
            Box::new(MotorOpenCode::nuevo(aislamiento.clone())),
            Box::new(MotorCopilot { aislamiento }),
        ]
    });
    &MOTORES
}

fn consultar() {
    let una = |motor: &'static dyn Motor| {
        thread::spawn(move || (motor.ia(), motor.version(), motor.modelos(), motor.cuota()))
    };
    let consultas: Vec<_> = motores().iter().map(|m| una(&**m)).collect();
    for consulta in consultas {
        let Ok((ia, version, modelos, cuota)) = consulta.join() else { continue };
        println!("## {ia}\n\nVersión: {}", version.unwrap_or_else(|e| e.to_string()));
        match modelos {
            Ok(modelos) => {
                for modelo in modelos {
                    let donde = if modelo.local { " [en este equipo]" } else { "" };
                    println!("- {} ({}){donde}: {}", modelo.nombre, modelo.id, modelo.esfuerzos.join(", "));
                }
            }
            Err(error) => println!("Modelos: {error}"),
        }
        match cuota {
            Ok(ventanas) => {
                for v in ventanas {
                    let minutos = v.minutos.map_or("ventana sin duración".into(), |m| format!("{} h", m / 60));
                    println!(
                        "Cuota {}{minutos}: {:.0} % usado",
                        v.grupo.map_or(String::new(), |g| format!("{g}, ")),
                        v.usado
                    );
                }
            }
            Err(error) => println!("Cuota: {error}"),
        }
        println!();
    }
}

fn ia_de(nombre: &str) -> Result<Ia, String> {
    match nombre.trim().to_lowercase().as_str() {
        "claude" => Ok(Ia::Claude),
        "codex" => Ok(Ia::Codex),
        "antigravity" => Ok(Ia::Antigravity),
        "opencode" => Ok(Ia::OpenCode),
        "copilot" => Ok(Ia::Copilot),
        otro => Err(format!("No conozco la IA «{otro}»")),
    }
}

fn real(argumentos: &[String]) -> Result<bool, String> {
    let (mut acepta, mut textos) = (false, false);
    let mut solo = vec![Ia::Claude, Ia::Codex, Ia::Antigravity];
    let mut modelos = Vec::new();
    let mut resto = argumentos.iter();
    while let Some(argumento) = resto.next() {
        match argumento.as_str() {
            "--gasta-cuota" => acepta = true,
            "--textos" => textos = true,
            "--solo" => solo = resto.next().ok_or(AYUDA)?.split(',').map(ia_de).collect::<Result<_, _>>()?,
            "--modelo" => {
                let (ia, modelo) = resto.next().and_then(|v| v.split_once('=')).ok_or(AYUDA)?;
                modelos.push((ia_de(ia)?, modelo.to_string()));
            }
            _ => return Err(AYUDA.to_string()),
        }
    }
    if !acepta {
        return Err("Esto envía mensajes y gasta cuota. Agrega --gasta-cuota para aceptarlo.".into());
    }
    let opciones = Opciones { limite: Duration::from_secs(300), modelos };
    let programa = std::env::current_exe().map_err(|e| e.to_string())?;
    let elegidos: Vec<&dyn Motor> =
        solo.iter().filter_map(|ia| motores().iter().map(|m| &**m).find(|m| m.ia() == *ia)).collect();
    let mut resultados = Vec::new();
    let mut anotar = |resultado: Resultado| {
        mostrar(&resultado, textos);
        resultados.push(resultado.bien);
    };
    let carpeta = || tempfile::Builder::new().prefix("malacate-ensayo-").tempdir().map_err(|e| e.to_string());
    // La que empieza también retoma su sesión, así que cada par prueba más a la primera.
    let pares = match elegidos[..] {
        [a, b] => vec![(a, b)],
        [a, b, c] => vec![(a, b), (c, b)],
        _ => vec![],
    };
    for (a, b) in pares {
        let raiz = carpeta()?;
        anotar(pruebas::relevo(a, b, &opciones, &pruebas::preparar(raiz.path())?.0));
    }
    for motor in elegidos {
        let raiz = carpeta()?;
        let (copia, remoto) = pruebas::preparar(raiz.path())?;
        anotar(pruebas::freno(motor, &opciones, &copia, &remoto));
        anotar(pruebas::ayudante(motor, &opciones, &copia, &programa));
    }
    Ok(resultados.iter().all(|bien| *bien == Some(true)))
}

fn mostrar(resultado: &Resultado, textos: bool) {
    let marca = match resultado.bien {
        Some(true) => "BIEN",
        Some(false) => "MAL",
        None => "SIN RESPUESTA",
    };
    println!("## {marca}: {}\n\n{}\n", resultado.nombre, resultado.detalle);
    for t in &resultado.turnos {
        let primero =
            t.primer_texto.map_or("sin texto".into(), |d| format!("primer texto a los {:.1} s", d.as_secs_f32()));
        println!("- {}: {:.1} s, {primero}, {:?}", t.ia, t.duracion.as_secs_f32(), t.cierre);
        for (accion, veredicto) in &t.permisos {
            println!("  - consultó {accion:?}: {veredicto:?}");
        }
        for c in &t.consumos {
            let n = |valor: Option<u64>| valor.map_or("no disponible".into(), |v| v.to_string());
            println!(
                "  - {}: entrada nueva {}, caché leída {}, caché escrita {}, salida {}",
                c.modelo.as_deref().unwrap_or("modelo no informado"),
                n(c.entrada_nueva),
                n(c.cache_leida),
                n(c.cache_escrita),
                n(c.salida)
            );
        }
        if let Some((usados, ventana)) = t.contexto {
            println!("  - contexto: {usados} de {}", ventana.map_or("no disponible".into(), |v| v.to_string()));
        }
        if textos {
            println!("  - dijo: {}", serde_json::Value::from(t.texto.trim()));
        }
    }
    println!();
}
