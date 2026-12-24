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
    let r = t.path().canonicalize().unwrap().join("tienda");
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
    let r = t.path().canonicalize().unwrap().join("tienda");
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
    let r = t.path().canonicalize().unwrap().join("tienda");
    repo(&r);
    assert_eq!(ModuloGit.remoto(&r).unwrap(), None);
    git(&r, &["remote", "add", "origin", "git@github.com:persona/tienda.git"]);
    git(&r, &["config", "url.https://otro.test/.insteadOf", "git@github.com:"]);
    assert_eq!(ModuloGit.remoto(&r).unwrap().as_deref(), Some("git@github.com:persona/tienda.git"));
}
