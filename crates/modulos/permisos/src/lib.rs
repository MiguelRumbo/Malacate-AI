//! Decide si una acción procede, se niega o se pregunta, y guarda lo que espera a la persona.

mod filtro;
mod ordenes;
mod reglas;
mod repositorio;
mod rutas;
mod separador;
mod solicitudes;

pub use filtro::filtrar;
pub use solicitudes::ModuloPermisos;

use contratos::permisos::{Accion, Lugar, Modo, PasoEscritorio, PasoExtension, PasoWeb, Veredicto};
use nucleo::es_credencial;
use ordenes::Revision;
use rutas::{Alcanza, CREDENCIAL, Carpeta, R, RUTA_DUDOSA, sin_credenciales};
use std::path::{Path, PathBuf};

const DUDOSO: &str = "No se pudo comprobar qué hace este comando";
const DE_CONECTOR: &str = "Un conector puede leer y cambiar datos fuera de tu equipo";
const POR_MODO: &str = "En este modo se pregunta antes de actuar";
const COMANDO_MAXIMO: usize = 16 * 1024;
const RUTAS_MAXIMAS: usize = 1000;

/// `carpeta` es la copia de trabajo del hilo.
pub fn evaluar(modo: Modo, accion: &Accion, carpeta: &Path) -> Veredicto {
    evaluar_en(modo, accion, &Lugar { carpeta: carpeta.into(), ..Lugar::default() })
}

pub fn evaluar_en(modo: Modo, accion: &Accion, lugar: &Lugar) -> Veredicto {
    evaluar_con(modo, accion, lugar, &[])
}

/// `programas`: los que la persona permitió en ese hilo. Solo valen en Auto.
fn evaluar_con(modo: Modo, accion: &Accion, lugar: &Lugar, programas: &[String]) -> Veredicto {
    if let Accion::Navegar { paso, propio, .. } = accion {
        return navegar(modo, *paso, *propio);
    }
    if let Accion::Manejar { paso, delicado, .. } = accion {
        return manejar(modo, *paso, *delicado);
    }
    if let Accion::Extension { paso, .. } = accion {
        return de_extension(modo, *paso);
    }
    if matches!(accion, Accion::Preguntar { .. }) {
        return pregunta("La IA espera tu respuesta para seguir");
    }
    // No se sabe si un conector solo lee o también envía.
    if modo == Modo::SinFreno && !matches!(accion, Accion::Conector { .. }) {
        return filtrar(accion, lugar).map_or(Veredicto::Permitir, pregunta);
    }
    if modo == Modo::Plan && matches!(accion, Accion::Escribir { .. }) {
        return Veredicto::Negar { motivo: "En modo Plan no se cambian archivos".into() };
    }
    let mut faltan = Vec::new();
    let programas = if modo == Modo::Auto { programas } else { &[] };
    match revisar(accion, lugar, programas, &mut faltan) {
        Ok(alcance)
            if modo == Modo::Auto
                || alcance == Alcance::Lee
                || (alcance == Alcance::Consulta && modo == Modo::Plan) =>
        {
            Veredicto::Permitir
        }
        Ok(_) => pregunta(POR_MODO),
        // El único motivo es que no se entiende: nada apunta a la lista fija.
        Err(motivo) if motivo == DUDOSO => {
            // Solo se ofrece si con eso basta: ni un freno ni otra duda.
            let juntos = [programas, &faltan].concat();
            let basta = modo == Modo::Auto && revisar(accion, lugar, &juntos, &mut Vec::new()).is_ok();
            let recordable = reglas::recordable(accion, lugar);
            Veredicto::Preguntar { motivo, recordable, programas: if basta { faltan } else { Vec::new() } }
        }
        Err(motivo) if motivo == DE_CONECTOR => {
            Veredicto::Preguntar { motivo, recordable: true, programas: Vec::new() }
        }
        Err(motivo) => pregunta(motivo),
    }
}

/// Fuera de este equipo se pregunta también en Sin freno: ahí una página ajena puede comprar, publicar o llevarse datos.
fn navegar(modo: Modo, paso: PasoWeb, propio: bool) -> Veredicto {
    match (paso, propio) {
        (PasoWeb::Ver, _) => Veredicto::Permitir,
        (PasoWeb::Pulsar | PasoWeb::Escribir | PasoWeb::Entrar, _) if modo == Modo::Plan => {
            Veredicto::Negar { motivo: "En modo Plan solo se miran páginas".into() }
        }
        // También en este equipo y en Sin freno: la persona elige con cuál.
        (PasoWeb::Entrar, _) => pregunta("Usa una de tus contraseñas guardadas. La IA no la ve"),
        (PasoWeb::Abrir, true) if modo != Modo::Preguntar => Veredicto::Permitir,
        (_, true) if modo != Modo::Preguntar => Veredicto::Permitir,
        (_, true) => pregunta(POR_MODO),
        (PasoWeb::Abrir, false) => {
            Veredicto::Preguntar { motivo: "Abre un sitio de internet".into(), recordable: true, programas: Vec::new() }
        }
        (PasoWeb::Pulsar, false) => pregunta("Pulsa algo en un sitio de internet: puede enviar, comprar o publicar"),
        (PasoWeb::Escribir, false) => pregunta("Escribe en un sitio de internet: ese texto sale de tu equipo"),
    }
}

/// La persona presta la ventana una vez, en cualquier modo; lo delicado se pregunta también en Sin freno.
fn manejar(modo: Modo, paso: PasoEscritorio, delicado: bool) -> Veredicto {
    match paso {
        PasoEscritorio::Pedir => pregunta("Lo que se vea en esa ventana se le manda a la IA"),
        PasoEscritorio::Ver => Veredicto::Permitir,
        _ if modo == Modo::Plan => Veredicto::Negar { motivo: "En modo Plan solo se mira la ventana".into() },
        _ if delicado => pregunta("Puede borrar, enviar, comprar o cerrar algo"),
        _ if modo == Modo::Preguntar => pregunta(POR_MODO),
        _ => Veredicto::Permitir,
    }
}

/// La persona ya eligió qué le presta a la IA y hasta dónde: leer eso no se vuelve a preguntar en Auto. Cambiar se
/// pregunta también en Sin freno: un contenedor o una base pueden ser de otro equipo, y ahí no hay papelera.
fn de_extension(modo: Modo, paso: PasoExtension) -> Veredicto {
    match (paso, modo) {
        (PasoExtension::Cambiar, Modo::Plan) => {
            Veredicto::Negar { motivo: "En modo Plan solo se mira lo que prestaste".into() }
        }
        (PasoExtension::Cambiar, _) => pregunta("Puede cambiar o borrar algo que no se recupera"),
        (PasoExtension::Leer, Modo::Preguntar) => pregunta(POR_MODO),
        _ => Veredicto::Permitir,
    }
}

fn pregunta(motivo: impl Into<String>) -> Veredicto {
    Veredicto::Preguntar { motivo: motivo.into(), recordable: false, programas: Vec::new() }
}

/// Hasta dónde llega una acción que se reconoce como segura.
#[derive(PartialEq)]
enum Alcance {
    Lee,
    /// Un comando que solo lee.
    Consulta,
    Cambia,
}

/// En `faltan` quedan los programas que no reconoció.
fn revisar(accion: &Accion, lugar: &Lugar, programas: &[String], faltan: &mut Vec<String>) -> Result<Alcance, String> {
    let mut carpeta = Carpeta::abrir(&lugar.carpeta)?;
    carpeta.lecturas.clone_from(&lugar.lecturas);
    match accion {
        Accion::Leer { rutas } => {
            let mut presupuesto = 50_000;
            for ruta in revisables(rutas)? {
                let real = carpeta.leer_adjunto(&carpeta.real, ruta)?.real;
                sin_credenciales(&real, &Alcanza { ocultos: true, ..Default::default() }, &mut presupuesto)?;
            }
            Ok(Alcance::Lee)
        }
        Accion::Escribir { rutas } => {
            for ruta in revisables(rutas)? {
                // Escribir «en una carpeta» sería un permiso sobre todo lo que hay dentro.
                if carpeta.escribir(&carpeta.real, ruta)?.real.is_dir() {
                    return Err(RUTA_DUDOSA.into());
                }
            }
            Ok(Alcance::Cambia)
        }
        Accion::Ejecutar { comando, carpeta: donde } => {
            if comando.len() > COMANDO_MAXIMO {
                return Err("El comando es demasiado largo para comprobarlo".into());
            }
            let base = match donde {
                Some(d) => carpeta.leer(&carpeta.real, d)?,
                None => carpeta.leer(&carpeta.real, Path::new("."))?,
            };
            if base.por_enlace || !base.real.is_dir() {
                return Err(RUTA_DUDOSA.into());
            }
            let mut revision = Revision::nueva(&carpeta, base.real, programas);
            revision.guion(comando, 0);
            faltan.append(&mut revision.faltan);
            // De un programa que solo la persona conoce, los frenos se buscan por sus palabras.
            let sin_frenos = !revision.uso_permitido || frenos(comando).is_empty();
            if revision.motivos.is_empty() && sin_frenos {
                return Ok(if revision.cambia { Alcance::Cambia } else { Alcance::Consulta });
            }
            for motivo in frenos(comando) {
                revision.anotar(motivo);
            }
            if revision.motivos.len() > 1 {
                revision.motivos.retain(|m| *m != DUDOSO);
            }
            Err(revision.motivos.join("; "))
        }
        Accion::Herramienta { nombre }
            if nombre.strip_prefix("malacate/").is_some_and(|n| DE_MALACATE.contains(&n)) =>
        {
            Ok(Alcance::Cambia)
        }
        Accion::Conector { .. }
        | Accion::Navegar { .. }
        | Accion::Manejar { .. }
        | Accion::Extension { .. }
        | Accion::Preguntar { .. } => Err(DE_CONECTOR.into()),
        Accion::Herramienta { .. } => Err("Usa una herramienta que Malacate no conoce".into()),
        Accion::Red { .. } => Err("Se conecta a internet".into()),
        Accion::Desconocida { .. } => Err("Malacate no reconoce esta acción".into()),
    }
}

/// Tienen sus propios límites: nadie recibe más libertad que quien las usa.
const DE_MALACATE: [&str; 10] = [
    "leer_conversacion",
    "delegar",
    "estado",
    "resultado",
    "proponer_recuerdo",
    "abrir_hilos",
    "ver_hilos",
    "ver_cambios",
    "escribir_a_hilo",
    "detener_hilo",
];

fn revisables(rutas: &[PathBuf]) -> R<&[PathBuf]> {
    let comodin = |r: &PathBuf| r.to_string_lossy().contains(['*', '?']);
    if rutas.is_empty() || rutas.len() > RUTAS_MAXIMAS || rutas.iter().any(comodin) {
        return Err(RUTA_DUDOSA);
    }
    Ok(rutas)
}

/// Explica en llano lo que ya se decidió preguntar. No decide nada.
fn frenos(comando: &str) -> Vec<&'static str> {
    let limpio = comando.replace(['\'', '"', '\\'], "");
    let partes: Vec<&str> = limpio.split(|c: char| !(c.is_alphanumeric() || "._-/@".contains(c))).collect();
    let palabras: Vec<&str> = partes.iter().filter_map(|p| p.rsplit('/').next()).collect();
    let hay = |lista: &[&str]| palabras.iter().any(|p| lista.contains(p));
    let git = hay(&["git"]);
    let casos = [
        (hay(&["push", "publish", "gh", "deploy", "release", "send-email"]), "Publica cambios fuera de tu equipo"),
        (
            hay(&["rm", "rmdir", "unlink", "shred", "truncate", "dd", "-delete"])
                || git && hay(&["reset", "clean", "restore", "checkout", "drop", "clear", "-D"]),
            "Puede borrar trabajo que no se recupera",
        ),
        (
            git && hay(&[
                "--amend",
                "rebase",
                "filter-branch",
                "filter-repo",
                "--force",
                "--force-with-lease",
                "reflog",
            ]),
            "Reescribe la historia de Git",
        ),
        (
            hay(&["curl", "wget", "ssh", "scp", "sftp", "rsync", "nc", "telnet"]),
            "Se conecta a internet o a otro equipo",
        ),
        (
            hay(&[
                "sudo",
                "doas",
                "su",
                "pkexec",
                "apt",
                "apt-get",
                "dnf",
                "pacman",
                "snap",
                "brew",
                "systemctl",
                "mount",
                "chown",
            ]) || hay(&["cargo"]) && hay(&["install"])
                || hay(&["npm", "pnpm", "yarn"]) && hay(&["-g", "--global", "global"]),
            "Cambia el sistema o pide permisos de administrador",
        ),
        (
            hay(&["aws", "gcloud", "az", "terraform", "pulumi", "kubectl", "stripe", "vercel", "heroku"]),
            "Puede gastar dinero o cambiar servicios en la nube",
        ),
        (
            hay(&["claude", "claude-code", "codex", "agy", "gemini", "opencode", "copilot"]),
            "Abre otra IA por su cuenta y puede gastar cuota",
        ),
        (partes.iter().any(|p| p.split('/').any(es_credencial)), CREDENCIAL),
    ];
    casos.into_iter().filter_map(|(si, motivo)| si.then_some(motivo)).collect()
}
