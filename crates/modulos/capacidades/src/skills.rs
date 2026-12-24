//! Las skills: una carpeta con un `SKILL.md`, que Malacate copia entera.

use contratos::capacidades::ErrorCapacidades;
use nucleo::{crear_carpeta, es_credencial};
use std::fs;
use std::path::{Path, PathBuf};

const ARCHIVOS: usize = 500;
const BYTES: u64 = 10 << 20;
const NOMBRE: usize = 64;
const DETALLE: usize = 300;
/// Lo que sobra en una copia y puede ser enorme.
const APARTE: &[&str] = &[".git", "node_modules", "__pycache__", ".DS_Store"];
const PROGRAMAS: &[&str] =
    &["sh", "bash", "zsh", "py", "js", "mjs", "cjs", "ts", "rb", "pl", "php", "ps1", "bat", "cmd", "exe"];

pub struct Leida {
    pub nombre: String,
    pub detalle: String,
    pub programas: bool,
    /// Relativas a la carpeta.
    archivos: Vec<PathBuf>,
    raiz: PathBuf,
}

fn de_disco(error: std::io::Error) -> ErrorCapacidades {
    ErrorCapacidades::Base(error.to_string())
}

/// La mira completa antes de copiar nada.
pub fn leer(carpeta: &Path) -> Result<Leida, ErrorCapacidades> {
    let raiz = carpeta.canonicalize().map_err(|_| ErrorCapacidades::NoEsSkill)?;
    let (nombre, detalle) = presentacion(&raiz).ok_or(ErrorCapacidades::NoEsSkill)?;
    let (mut archivos, mut peso, mut programas) = (Vec::new(), 0, false);
    let mut pendientes = vec![PathBuf::new()];
    while let Some(relativa) = pendientes.pop() {
        for entrada in fs::read_dir(raiz.join(&relativa)).map_err(de_disco)? {
            let entrada = entrada.map_err(de_disco)?;
            let suelto = entrada.file_name();
            let (suya, visto) = (relativa.join(&suelto), suelto.to_string_lossy().into_owned());
            if APARTE.contains(&visto.as_str()) {
                continue;
            }
            let tipo = entrada.file_type().map_err(de_disco)?;
            if tipo.is_dir() {
                pendientes.push(suya);
                continue;
            }
            // Un enlace llevaría a la IA a leer otra parte del equipo.
            if !tipo.is_file() {
                return Err(ErrorCapacidades::ConEnlaces(suya.display().to_string()));
            }
            if es_credencial(&visto) {
                return Err(ErrorCapacidades::ConSecreto);
            }
            let datos = entrada.metadata().map_err(de_disco)?;
            peso += datos.len();
            if archivos.len() >= ARCHIVOS || peso > BYTES {
                return Err(ErrorCapacidades::MuyLargo);
            }
            programas |= es_programa(&suya, &datos);
            archivos.push(suya);
        }
    }
    Ok(Leida { nombre, detalle, programas, archivos, raiz })
}

fn es_programa(ruta: &Path, datos: &fs::Metadata) -> bool {
    #[cfg(unix)]
    let ejecutable = std::os::unix::fs::PermissionsExt::mode(&datos.permissions()) & 0o111 != 0;
    #[cfg(not(unix))]
    let ejecutable = false;
    let _ = datos;
    let termina = ruta.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    ejecutable || PROGRAMAS.contains(&termina.as_str())
}

/// Todo o nada.
pub fn copiar(leida: &Leida, destino: &Path) -> Result<(), ErrorCapacidades> {
    let copia = || {
        crear_carpeta(destino)?;
        for archivo in &leida.archivos {
            let nuevo = destino.join(archivo);
            nuevo.parent().map_or(Ok(()), crear_carpeta)?;
            fs::copy(leida.raiz.join(archivo), &nuevo)?;
        }
        Ok(())
    };
    copia().map_err(|e| {
        let _ = fs::remove_dir_all(destino);
        de_disco(e)
    })
}

/// Su nombre y para qué sirve, según ella misma.
pub fn presentacion(carpeta: &Path) -> Option<(String, String)> {
    let archivo = carpeta.join("SKILL.md");
    if !fs::symlink_metadata(&archivo).ok().filter(fs::Metadata::is_file).is_some_and(|m| m.len() <= BYTES) {
        return None;
    }
    let texto = fs::read_to_string(archivo).ok()?;
    let mut lineas = texto.lines();
    let cabecera: Vec<&str> = match lineas.next() {
        Some(primera) if primera.trim_start_matches('\u{feff}').trim() == "---" => {
            lineas.take_while(|l| l.trim_end() != "---").collect()
        }
        _ => Vec::new(),
    };
    let carpeta = carpeta.file_name()?.to_string_lossy().into_owned();
    let nombre = corto(&campo(&cabecera, "name").unwrap_or(carpeta), NOMBRE);
    let detalle = corto(&campo(&cabecera, "description")?, DETALLE);
    (!nombre.is_empty() && !detalle.is_empty()).then_some((nombre, detalle))
}

fn corto(texto: &str, maximo: usize) -> String {
    let visibles = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    visibles.chars().filter(|c| !c.is_control()).take(maximo).collect()
}

/// Un campo de la cabecera, en una línea o en varias con sangría. No es YAML completo: basta para estos dos.
fn campo(cabecera: &[&str], nombre: &str) -> Option<String> {
    let suya = |l: &&str| l.strip_prefix(nombre).and_then(|r| r.trim_start().strip_prefix(':')).is_some();
    let donde = cabecera.iter().position(|l| suya(&l))?;
    let valor = cabecera[donde].split_once(':')?.1.trim();
    let siguen = cabecera[donde + 1..].iter().take_while(|l| l.is_empty() || l.starts_with([' ', '\t']));
    let resto: Vec<&str> = siguen.map(|l| l.trim()).collect();
    let marca = matches!(valor, "" | ">" | "|" | ">-" | "|-" | ">+" | "|+");
    let entero = if marca { resto.join(" ") } else { [&[valor], &resto[..]].concat().join(" ") };
    let entero = entero.trim();
    let sin = |c: char| entero.strip_prefix(c).and_then(|r| r.strip_suffix(c));
    let entero = sin('"').or_else(|| sin('\'')).unwrap_or(entero);
    (!entero.is_empty()).then(|| entero.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_50_entiende_las_cabeceras_comunes() {
        let lee = |texto: &str| {
            let carpeta = tempfile::tempdir().unwrap();
            fs::write(carpeta.path().join("SKILL.md"), texto).unwrap();
            presentacion(carpeta.path())
        };
        let par = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(lee("---\nname: pdf\ndescription: \"Lee: PDF\"\n---\n# Hola"), par("pdf", "Lee: PDF"));
        let varias = "---\nname: x\nlicense: y\ndescription: >-\n  Una cosa\n  y otra\nallowed-tools: Bash\n---\n";
        assert_eq!(lee(varias), par("x", "Una cosa y otra"));
        assert_eq!(lee("---\nname: x\n---\n"), None);
        assert_eq!(lee("# Sin cabecera"), None);
    }
}
