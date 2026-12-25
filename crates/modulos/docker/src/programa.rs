//! Abre `docker` con hora límite. Nunca pasa por una consola: cada dato es un argumento aparte.

use contratos::docker::ErrorDocker;
use nucleo::{Dicho, NoCorrio, buscar_programa, correr_programa, tapar};
use serde::de::DeserializeOwned;
use std::process::Command;
use std::time::Duration;

const LIMITE: Duration = Duration::from_secs(20);
const TOPE: u64 = 4 * 1024 * 1024;
const LARGO_ERROR: usize = 300;

pub struct Salida {
    pub codigo: i32,
    pub texto: String,
}

fn abrir(argumentos: &[&str], limite: Duration, juntas: bool) -> Result<Dicho, ErrorDocker> {
    let docker = buscar_programa("docker").ok_or(ErrorDocker::SinPrograma)?;
    let mut orden = Command::new(docker);
    // Fuera del proyecto: así no lee ningún archivo suyo.
    orden.args(argumentos).current_dir(std::env::temp_dir()).env("DOCKER_CLI_HINTS", "false").env("NO_COLOR", "1");
    correr_programa(&mut orden, juntas, limite, TOPE, None).map_err(|e| match e {
        NoCorrio::Tarde | NoCorrio::Detenido => ErrorDocker::Tarde,
        NoCorrio::Demasiado => ErrorDocker::MuyLargo,
        NoCorrio::NoAbre(que) => ErrorDocker::Fallo(que),
    })
}

/// `juntas`: con lo que escribió como error, en su orden.
pub fn correr(argumentos: &[&str], limite: Duration, juntas: bool) -> Result<Salida, ErrorDocker> {
    let dicho = abrir(argumentos, limite, juntas)?;
    let texto = String::from_utf8_lossy(&dicho.salida).into_owned();
    if dicho.codigo == 0 {
        return Ok(Salida { codigo: 0, texto });
    }
    Err(entender(if juntas { &texto } else { std::str::from_utf8(&dicho.errores).unwrap_or_default() }))
}

/// Que la orden acabe mal es su respuesta, no una falla de Docker. Si el contenedor no está o no corre, sí.
pub fn correr_dentro(argumentos: &[&str], limite: Duration) -> Result<Salida, ErrorDocker> {
    let dicho = abrir(argumentos, limite, true)?;
    let texto = String::from_utf8_lossy(&dicho.salida).into_owned();
    if dicho.codigo != 0 && (texto.starts_with("Error response from daemon") || texto.starts_with("Error: No such")) {
        match entender(&texto) {
            ErrorDocker::Fallo(que) if !que.contains("is not running") => {}
            otro => return Err(otro),
        }
    }
    Ok(Salida { codigo: dicho.codigo, texto })
}

pub fn linea(argumentos: &[&str]) -> Result<String, ErrorDocker> {
    correr(argumentos, LIMITE, false).map(|s| s.texto.trim().to_string())
}

/// Un JSON por renglón.
pub fn lineas<T: DeserializeOwned>(argumentos: &[&str]) -> Result<Vec<T>, ErrorDocker> {
    let texto = correr(argumentos, LIMITE, false)?.texto;
    let renglones = texto.lines().filter(|l| !l.trim().is_empty());
    let leidas: Result<Vec<T>, _> = renglones.map(serde_json::from_str).collect();
    leidas.map_err(|_| ErrorDocker::Fallo("Docker contestó algo que no se entiende.".into()))
}

fn entender(errores: &str) -> ErrorDocker {
    let bajo = errores.to_lowercase();
    let hay = |partes: &[&str]| partes.iter().any(|p| bajo.contains(p));
    let renglon = errores.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("Docker falló sin decir por qué.");
    let que: String = tapar(renglon).chars().take(LARGO_ERROR).collect();
    if hay(&[
        "cannot connect to the docker daemon",
        "failed to connect to the docker api",
        "error during connect",
        "permission denied while trying to connect",
    ]) {
        ErrorDocker::SinServicio(que)
    } else if hay(&["no such container", "no such image", "no such object"]) {
        ErrorDocker::NoExiste
    } else if hay(&["container is running", "stop the container before"]) {
        ErrorDocker::EnMarcha
    } else if hay(&["is using its referenced image", "is being used by"]) {
        ErrorDocker::EnUso
    } else {
        ErrorDocker::Fallo(que)
    }
}

/// Sin colores ni controles de consola: solo renglones y tabuladores.
pub fn limpio(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut letras = texto.chars().peekable();
    while let Some(letra) = letras.next() {
        match letra {
            '\u{1b}' => match letras.next() {
                Some('[') => while letras.next().is_some_and(|c| !('\u{40}'..='\u{7e}').contains(&c)) {},
                Some(']') => while letras.next().is_some_and(|c| c != '\u{7}' && c != '\u{1b}') {},
                _ => {}
            },
            '\n' | '\t' => salida.push(letra),
            // Un renglón que se reescribe, como una barra de avance.
            '\r' if letras.peek() != Some(&'\n') => salida.push('\n'),
            c if c.is_control() => {}
            c => salida.push(c),
        }
    }
    salida
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_93_los_errores_dicen_que_hacer() {
        use ErrorDocker::*;
        let casos = [
            ("Error response from daemon: No such container: a1", NoExiste),
            (
                "Error response from daemon: cannot remove container \"/web\": container is running: stop the container before removing or force remove",
                EnMarcha,
            ),
            (
                "Error response from daemon: conflict: unable to delete a1 (cannot be forced) - container b2 is using its referenced image a1",
                EnUso,
            ),
            ("\nalgo raro\nmás", Fallo("algo raro".into())),
        ];
        for (texto, esperado) in casos {
            assert_eq!(entender(texto), esperado);
        }
        assert!(matches!(entender("Cannot connect to the Docker daemon at unix:///x. Is it running?"), SinServicio(_)));
        assert!(matches!(entender("failed to connect to the docker API at npipe"), SinServicio(_)));
    }

    #[test]
    fn rf_93_los_registros_llegan_sin_colores_ni_ordenes_de_consola() {
        assert_eq!(limpio("\u{1b}[31mrojo\u{1b}[0m\r\n10%\r20%\u{1b}]0;título\u{7}\tfin\u{8}"), "rojo\n10%\n20%\tfin");
    }
}
