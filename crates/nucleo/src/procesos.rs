use std::process::{Child, Command, Stdio};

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
    let id = hijo.id().to_string();
    #[cfg(unix)]
    let (programa, argumentos) = ("kill", ["-KILL".to_string(), "--".into(), format!("-{id}")]);
    #[cfg(windows)]
    let (programa, argumentos) = ("taskkill", ["/T".to_string(), "/F".into(), "/PID".into(), id]);
    let _ = Command::new(programa).args(argumentos).stdout(Stdio::null()).stderr(Stdio::null()).status();
    let _ = hijo.kill();
    let _ = hijo.wait();
}
