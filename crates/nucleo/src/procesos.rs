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

/// En su propio grupo, para poder cortar también lo que abra. En Windows, sin una consola a la vista.
pub fn en_su_grupo(orden: &mut Command) -> &mut Command {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(orden, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(orden, 0x0800_0000);
    orden
}

/// Corta un programa abierto con `en_su_grupo` y todo lo que dejó corriendo, aunque él ya haya acabado.
pub fn cortar(hijo: &mut Child) {
    cortar_grupo(hijo.id());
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
    let _ = Command::new(programa).args(argumentos).stdout(Stdio::null()).stderr(Stdio::null()).status();
}
