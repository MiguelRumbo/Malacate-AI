use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// Dónde está, solo en carpetas absolutas del PATH: uno puesto en el proyecto no se ejecuta. En Windows prueba también `.cmd`: Rust solo encuentra `.exe` por sí mismo.
pub fn buscar_programa(nombre: &str) -> Option<PathBuf> {
    let ruta = Path::new(nombre);
    if ruta.is_absolute() {
        return ruta.is_file().then(|| ruta.to_path_buf());
    }
    let terminaciones: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat"] } else { &[""] };
    let carpetas = std::env::var_os("PATH")?;
    std::env::split_paths(&carpetas)
        .filter(|c| c.is_absolute())
        .flat_map(|c| terminaciones.iter().map(move |t| c.join(format!("{nombre}{t}"))))
        .find(|r| r.is_file())
}

/// Todo programa que se abre pasa por aquí o por `en_su_grupo`: Malacate no tiene consola, y sin esto Windows abre una
/// ventana negra por cada uno.
pub fn sin_consola(orden: &mut Command) -> &mut Command {
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(orden, 0x0800_0000);
    orden
}

/// Además en su propio grupo, para poder cortar también lo que abra.
pub fn en_su_grupo(orden: &mut Command) -> &mut Command {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(orden, 0);
    sin_consola(orden)
}

/// Corta un programa abierto con `en_su_grupo` y todo lo que dejó corriendo, aunque él ya haya acabado.
pub fn cortar(hijo: &mut Child) {
    // En Windows, con él ya cerrado no hay cómo encontrar lo suyo, y `taskkill` solo fallaría.
    if cfg!(unix) || matches!(hijo.try_wait(), Ok(None)) {
        cortar_grupo(hijo.id());
    }
    let _ = hijo.kill();
    let _ = hijo.wait();
}

/// Le avisa a una consola que se cerró, para que ella cierre lo que dejó en segundo plano. En Windows no existe.
pub fn colgar(id: u32) {
    if cfg!(unix) {
        let id = id.to_string();
        let _ = Command::new("kill").args(["-HUP", &id]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}

/// Lo mismo, de un proceso que encabeza su grupo.
pub fn cortar_grupo(id: u32) {
    let id = id.to_string();
    #[cfg(unix)]
    let (programa, argumentos) = ("kill", ["-KILL".to_string(), "--".into(), format!("-{id}")]);
    #[cfg(windows)]
    let (programa, argumentos) = ("taskkill", ["/T".to_string(), "/F".into(), "/PID".into(), id]);
    let mut orden = Command::new(programa);
    let _ = sin_consola(&mut orden).args(argumentos).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

#[cfg(test)]
mod pruebas {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn fuentes(carpeta: &Path, van: &mut Vec<PathBuf>) {
        for entrada in fs::read_dir(carpeta).unwrap().flatten() {
            let ruta = entrada.path();
            let nombre = entrada.file_name().to_string_lossy().into_owned();
            if ruta.is_dir() && !["tests", "target", "node_modules"].contains(&nombre.as_str()) {
                fuentes(&ruta, van);
            } else if nombre.ends_with(".rs") && !nombre.contains("pruebas") {
                van.push(ruta);
            }
        }
    }

    /// Un `taskkill` abierto a secas hacía parpadear una ventana por cada consulta.
    #[test]
    fn rf_111_ningun_programa_se_abre_con_ventana() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut archivos = Vec::new();
        fuentes(&raiz.join("crates"), &mut archivos);
        fuentes(&raiz.join("app/src-tauri/src"), &mut archivos);
        assert!(archivos.len() > 100, "{}", archivos.len());
        let ocultan = ["sin_consola(", "en_su_grupo(", "correr_programa(", "creation_flags("];
        for archivo in archivos {
            let texto = fs::read_to_string(&archivo).unwrap();
            let sin_pruebas = texto.split("mod pruebas {").next().unwrap();
            // Los que solo existen en Linux no abren ventanas.
            if archivo.ends_with("aislamiento/src/linux.rs") || archivo.ends_with("aislamiento/src/adentro.rs") {
                continue;
            }
            let abre = sin_pruebas.contains("Command::new(");
            assert!(!abre || ocultan.iter().any(|o| sin_pruebas.contains(o)), "{} abre con ventana", archivo.display());
        }
    }
}
