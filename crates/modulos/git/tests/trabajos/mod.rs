//! Qué está publicado y qué se puede unir, sin tocar archivos.

use super::*;
use contratos::git::Union;

fn cabeza(carpeta: &Path) -> String {
    let s = Command::new("git").current_dir(carpeta).args(["rev-parse", "HEAD"]).output().unwrap();
    String::from_utf8(s.stdout).unwrap().trim().to_string()
}

#[test]
fn rf_42_lo_publicado_es_lo_del_servidor_si_se_conoce() {
    let t = tempdir().unwrap();
    let base = nucleo::ruta_real(t.path()).unwrap();
    let r = base.join("tienda");
    repo(&r);
    assert_eq!(ModuloGit.publicado(&r).unwrap(), None);
    assert_eq!(ModuloGit.publicado(&base).unwrap(), None);
    guardar(&r, "uno");
    let p = ModuloGit.publicado(&r).unwrap().unwrap();
    assert_eq!((p.rama.as_str(), p.commit, p.fechas.len(), p.remoto), ("main", cabeza(&r), 1, false));

    let servidor = base.join("servidor.git");
    git(&base, &["init", "-q", "--bare", servidor.to_str().unwrap()]);
    git(&r, &["remote", "add", "origin", servidor.to_str().unwrap()]);
    git(&r, &["push", "-q", "origin", "main"]);
    let publicado = cabeza(&r);
    guardar(&r, "dos, sin publicar");
    let p = ModuloGit.publicado(&r).unwrap().unwrap();
    assert_eq!((p.rama.as_str(), p.commit, p.remoto), ("origin/main", publicado, true));
}

#[test]
fn rnf_08_la_copia_se_lista_escrita_igual_que_al_crearla() {
    let t = tempdir().unwrap();
    let base = nucleo::ruta_real(t.path()).unwrap();
    let r = base.join("tienda");
    repo(&r);
    guardar(&r, "uno");
    let creada = ModuloGit.crear(&r, &base.join("copias"), "pago", None).unwrap();
    let copias = ModuloGit.copias(&r).unwrap();
    assert_eq!(copias.len(), 1);
    assert_eq!(copias[0].carpeta.to_str(), creada.carpeta.to_str(), "la pantalla las compara como texto");
}

#[test]
fn rf_42_dice_si_choca_si_avanzo_y_si_ya_se_unio() {
    let t = tempdir().unwrap();
    let r = con_copias(t.path(), &["pago", "envio"]);
    let desde = cabeza(&r);
    let copia = |n: &str| r.parent().unwrap().join(n);
    let ver = |n: &str| ModuloGit.union(&copia(n), &cabeza(&r), Some(&desde)).unwrap();
    assert_eq!(ver("pago"), Union { adelante: 0, unida: false, choca: Some(vec![]) }, "recién nacida no está unida");

    escribir(&copia("pago"), "a.txt", "pago\n");
    guardar(&copia("pago"), "pago");
    escribir(&copia("envio"), "envio.txt", "envío\n");
    guardar(&copia("envio"), "envío");
    escribir(&r, "a.txt", "otra cosa\n");
    guardar(&r, "otra cosa");
    let antes = estado(&copia("pago"));
    assert_eq!(ver("pago"), Union { adelante: 1, unida: false, choca: Some(vec!["a.txt".into()]) });
    assert_eq!(ver("envio"), Union { adelante: 1, unida: false, choca: Some(vec![]) });
    assert_eq!(estado(&copia("pago")), antes, "comparar no cambia nada");

    git(&r, &["-c", "commit.gpgsign=false", "merge", "-q", "--no-ff", "-m", "une envío", "envio"]);
    assert!(ver("envio").unida);
    assert!(ModuloGit.union(&copia("envio"), &cabeza(&r), None).unwrap().unida, "también sin saber de dónde nació");
    assert!(ModuloGit.union(&copia("envio"), "--output=x", None).is_err());
}

/// Una regla del repositorio puede pedir un programa para unir ciertos archivos.
#[cfg(unix)]
#[test]
fn rf_42_comparar_no_ejecuta_nada_del_repositorio() {
    let t = tempdir().unwrap();
    let r = con_copias(t.path(), &["pago"]);
    let desde = cabeza(&r);
    let copia = r.parent().unwrap().join("pago");
    let testigo = r.parent().unwrap().join("testigo");
    escribir(&r, "a.txt", "principal\n");
    escribir(&r, ".gitattributes", "*.txt merge=malo\n");
    guardar(&r, "principal");
    escribir(&copia, "a.txt", "copia\n");
    guardar(&copia, "copia");
    git(&r, &["config", "merge.malo.driver", &format!("touch '{}'", testigo.display())]);
    let control = Command::new("git")
        .current_dir(&r)
        .args(["merge-tree", "--write-tree", &cabeza(&r), &cabeza(&copia)])
        .output()
        .unwrap();
    assert!(testigo.exists(), "el control no probó nada: {}", String::from_utf8_lossy(&control.stderr));
    fs::remove_file(&testigo).unwrap();
    let u = ModuloGit.union(&copia, &cabeza(&r), Some(&desde)).unwrap();
    assert!(!testigo.exists());
    assert_eq!(u.choca, Some(vec!["a.txt".into()]), "ante la duda, choca");
}
