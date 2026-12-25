//! Guardar lo de una copia y saber qué saldría.

use super::*;

/// Que las pruebas no dependan del nombre configurado en el equipo.
fn con_nombre(r: &Path) {
    git(r, &["config", "user.name", "Persona"]);
    git(r, &["config", "user.email", "persona@ejemplo.test"]);
}

#[test]
fn rf_41_guardar_no_corre_nada_y_dice_que_saldria() {
    let t = tempdir().unwrap();
    let r = nucleo::ruta_real(t.path()).unwrap().join("tienda");
    repo(&r);
    con_nombre(&r);
    escribir(&r, "a.txt", "uno\n");
    guardar(&r, "uno");
    git(&r, &["switch", "-qc", "hilo/pago"]);
    escribir(&r, ".git/hooks/pre-commit", "#!/bin/sh\nexit 1\n");
    #[cfg(unix)]
    fs::set_permissions(r.join(".git/hooks/pre-commit"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    escribir(&r, "a.txt", "dos\n");
    escribir(&r, "-raro *.txt", "x\n");
    assert_eq!(ModuloGit.por_salir(&r).unwrap().sin_guardar, 2);
    assert!(ModuloGit.guardar(&r, "  ").is_err());

    let commit = ModuloGit.guardar(&r, "Cobra con tarjeta\n\n# esto también\n").unwrap();
    let s = ModuloGit.por_salir(&r).unwrap();
    assert_eq!((s.rama.as_str(), &s.commit, s.sin_guardar), ("hilo/pago", &commit, 0));
    assert_eq!(s.titulos[0], "Cobra con tarjeta");
    assert!(ModuloGit.guardar(&r, "otra vez").is_err(), "sin cambios no hace un commit vacío");
    assert!(estado(&r).unwrap().cambios.is_empty());
}

#[test]
fn rf_41_no_guarda_a_medias_lo_que_pasa_por_un_filtro() {
    let t = tempdir().unwrap();
    let r = nucleo::ruta_real(t.path()).unwrap().join("tienda");
    repo(&r);
    con_nombre(&r);
    escribir(&r, ".gitattributes", "*.psd filter=lfs\n");
    guardar(&r, "uno");
    escribir(&r, "a.txt", "se puede\n");
    ModuloGit.guardar(&r, "texto").unwrap();
    escribir(&r, "logo.psd", "pesado\n");
    assert!(ModuloGit.guardar(&r, "imagen").unwrap_err().0.contains("Git LFS"));
}

#[test]
fn rf_41_el_remoto_es_el_que_esta_escrito() {
    let t = tempdir().unwrap();
    let r = nucleo::ruta_real(t.path()).unwrap().join("tienda");
    repo(&r);
    assert_eq!(ModuloGit.remoto(&r).unwrap(), None);
    git(&r, &["remote", "add", "origin", "git@github.com:persona/tienda.git"]);
    git(&r, &["config", "url.https://otro.test/.insteadOf", "git@github.com:"]);
    assert_eq!(ModuloGit.remoto(&r).unwrap().as_deref(), Some("git@github.com:persona/tienda.git"));
}

#[test]
fn rf_40_juntar_lleva_todo_o_nada() {
    let t = tempdir().unwrap();
    let base = nucleo::ruta_real(t.path()).unwrap();
    let r = base.join("tienda");
    repo(&r);
    con_nombre(&r);
    escribir(&r, "a.txt", "uno\n");
    escribir(&r, "otro.txt", "uno\n");
    guardar(&r, "uno");
    escribir(&r, ".git/hooks/post-merge", &format!("#!/bin/sh\ntouch {}\n", base.join("corrio").display()));
    #[cfg(unix)]
    fs::set_permissions(r.join(".git/hooks/post-merge"), std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let nueva = |nombre: &str| ModuloGit.crear(&r, &base.join("copias"), nombre, None).unwrap().carpeta;
    let ver = |ruta: &str| fs::read_to_string(r.join(ruta)).unwrap();
    let (pago, choque) = (nueva("pago"), nueva("choque"));
    assert_eq!(ModuloGit.juntar(&r, &pago, "Pago").unwrap().archivos, 0, "sin nada nuevo no hace un commit");

    // Lo guardado y lo que falta por guardar. Lo que la persona tiene a medias en otro archivo se queda.
    escribir(&pago, "b.txt", "dos\n");
    guardar(&pago, "dos");
    escribir(&pago, "a.txt", "del hilo\n");
    escribir(&r, "otro.txt", "a medias\n");
    let j = ModuloGit.juntar(&r, &pago, "Pago").unwrap();
    assert_eq!((j.rama.as_str(), j.archivos, j.choca.len()), ("main", 2, 0));
    assert_eq!(
        (ver("a.txt"), ver("b.txt"), ver("otro.txt")),
        ("del hilo\n".into(), "dos\n".into(), "a medias\n".into())
    );
    assert_eq!(estado(&r).unwrap().commits[0], "Juntar hilo/pago: Pago");
    assert!(!base.join("corrio").exists());
    assert_eq!(ModuloGit.juntar(&r, &pago, "Pago").unwrap().archivos, 0);

    // Si los dos cambiaron lo mismo, lo dice y no toca nada.
    let antes = (ModuloGit.por_salir(&r).unwrap().commit, estado(&r).unwrap().cambios);
    escribir(&choque, "a.txt", "otra idea\n");
    let j = ModuloGit.juntar(&r, &choque, "Choque").unwrap();
    assert_eq!((j.archivos, j.choca), (0, vec!["a.txt".to_string()]));
    assert_eq!((ModuloGit.por_salir(&r).unwrap().commit, estado(&r).unwrap().cambios), antes);

    // Tampoco pisa lo que la persona no ha guardado, esté en Git o no.
    let tercera = nueva("tercera");
    escribir(&tercera, "otro.txt", "del hilo\n");
    assert!(ModuloGit.juntar(&r, &tercera, "Tercera").unwrap_err().0.contains("sin guardar"));
    let cuarta = nueva("cuarta");
    escribir(&cuarta, "suelto.txt", "del hilo\n");
    escribir(&r, "suelto.txt", "de la persona\n");
    assert!(ModuloGit.juntar(&r, &cuarta, "Cuarta").unwrap_err().0.contains("sin guardar"));
    assert_eq!((ver("otro.txt"), ver("suelto.txt")), ("a medias\n".into(), "de la persona\n".into()));

    escribir(&cuarta, ".gitattributes", "*.psd filter=lfs\n");
    guardar(&cuarta, "atributos");
    escribir(&cuarta, "x.psd", "ref\n");
    git(&cuarta, &["-c", "filter.lfs.clean=cat", "add", "-A"]);
    git(&cuarta, &["-c", "filter.lfs.clean=cat", "commit", "-qm", "pesado"]);
    assert!(ModuloGit.juntar(&r, &cuarta, "Cuarta").unwrap_err().0.contains("Git LFS"));
}
