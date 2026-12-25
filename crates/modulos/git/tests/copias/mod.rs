//! Crear, mover y quitar copias: aquí se puede perder trabajo.

use super::*;
use contratos::git::{Creada, ErrorGit};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Un repositorio con un commit y el lugar de sus copias, que todavía no existe.
fn proyecto(t: &tempfile::TempDir) -> (PathBuf, PathBuf) {
    let r = con_copias(t.path(), &[]);
    let lugar = r.parent().unwrap().join("Malacate/tienda");
    (r, lugar)
}

fn salida(carpeta: &Path, argumentos: &[&str]) -> String {
    let s = Command::new("git").current_dir(carpeta).args(argumentos).output().unwrap();
    String::from_utf8(s.stdout).unwrap().trim().to_string()
}

/// Cada archivo con su contenido, sin `.git`.
fn todo(carpeta: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut archivos = BTreeMap::new();
    let mut faltan = vec![carpeta.to_path_buf()];
    while let Some(c) = faltan.pop() {
        for e in fs::read_dir(c).unwrap().flatten().filter(|e| e.file_name() != ".git") {
            if e.file_type().unwrap().is_dir() {
                faltan.push(e.path());
            } else {
                archivos.insert(e.path().strip_prefix(carpeta).unwrap().into(), fs::read(e.path()).unwrap());
            }
        }
    }
    archivos
}

#[test]
fn rf_31_cada_hilo_tiene_su_carpeta_y_su_rama() {
    let t = tempdir().unwrap();
    let (r, lugar) = proyecto(&t);
    escribir(&r, "a.txt", "sin guardar\n");
    escribir(&r, "nuevo.txt", "n\n");
    let desde = salida(&r, &["rev-parse", "HEAD"]);

    let una = ModuloGit.crear(&r, &lugar, "pago", None).unwrap();
    let esperada =
        Creada { carpeta: lugar.join("pago"), rama: "hilo/pago".into(), desde, sin_guardar: 2, con_lfs: false };
    assert_eq!(una, esperada);
    assert_eq!(fs::read_to_string(una.carpeta.join("a.txt")).unwrap(), "a\n", "nace de lo guardado en Git");
    assert!(ModuloGit.reconoce(&r, &una.carpeta));

    let otra = ModuloGit.crear(&r, &lugar, "pago", None).unwrap();
    assert_eq!((otra.carpeta, otra.rama), (lugar.join("pago-2"), "hilo/pago-2".into()));
    // Basta con que exista la rama o la carpeta.
    git(&r, &["branch", "hilo/envio"]);
    fs::create_dir(lugar.join("envio-2")).unwrap();
    assert_eq!(ModuloGit.crear(&r, &lugar, "envio", None).unwrap().rama, "hilo/envio-3");
    assert_eq!(estado(&r).unwrap().total, 2, "la carpeta del proyecto no cambia");
}

#[test]
fn rf_31_sin_git_sin_commits_o_con_mal_nombre_no_crea_nada() {
    let t = tempdir().unwrap();
    let (r, lugar) = proyecto(&t);
    for nombre in ["", "-b", "../fuera", "con espacio", "Mayúscula", "a/b", ".."] {
        assert!(ModuloGit.crear(&r, &lugar, nombre, None).is_err(), "{nombre}");
    }
    assert!(ModuloGit.crear(t.path(), &lugar, "a", None).unwrap_err().0.contains("no es un repositorio"));
    let vacio = r.parent().unwrap().join("vacio");
    repo(&vacio);
    assert!(ModuloGit.crear(&vacio, &lugar, "a", None).unwrap_err().0.contains("nada guardado"));
    assert!(!lugar.exists());
}

#[cfg(unix)]
#[test]
fn rf_31_no_escribe_por_un_enlace() {
    let t = tempdir().unwrap();
    let (r, lugar) = proyecto(&t);
    let fuera = r.parent().unwrap().join("fuera");
    fs::create_dir(&fuera).unwrap();
    std::os::unix::fs::symlink(&fuera, lugar.parent().unwrap()).unwrap();
    assert!(ModuloGit.crear(&r, &lugar, "pago", None).unwrap_err().0.contains("enlace"));
    assert_eq!(fs::read_dir(&fuera).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn rf_31_crear_y_mover_no_ejecutan_nada_del_repositorio() {
    let t = tempdir().unwrap();
    let (r, lugar) = proyecto(&t);
    let testigos = r.parent().unwrap().join("testigos");
    fs::create_dir(&testigos).unwrap();
    let trampa = |via: &str| format!("touch '{}'", testigos.join(via).display());
    let vistos = || {
        let mut v: Vec<_> = fs::read_dir(&testigos).unwrap().map(|a| a.unwrap().file_name()).collect();
        v.sort();
        v
    };
    escribir(&r, ".gitattributes", "*.txt filter=malo\n*.bin filter=lfs\n");
    guardar(&r, "atributos");
    for gancho in ["post-checkout", "reference-transaction", "post-index-change"] {
        let ruta = r.join(".git/hooks").join(gancho);
        // Lo escribe otro proceso: así ningún hijo de otra prueba lo retiene abierto al ejecutarlo.
        let orden = "printf '#!/bin/sh\\n%s\\n' \"$1\" > \"$0\" && chmod +x \"$0\"";
        assert!(Command::new("sh").args(["-c", orden]).arg(ruta).arg(trampa(gancho)).status().unwrap().success());
    }
    git(&r, &["config", "filter.malo.smudge", &format!("{}; cat", trampa("smudge"))]);
    git(&r, &["config", "filter.malo.required", "true"]);
    git(&r, &["config", "core.fsmonitor", &format!("{}; false", trampa("fsmonitor"))]);

    git(&r, &["worktree", "add", "-q", "-b", "control", "../control"]);
    for via in ["post-checkout", "reference-transaction", "smudge"] {
        assert!(testigos.join(via).exists(), "el control no probó {via}");
    }
    for testigo in fs::read_dir(&testigos).unwrap() {
        fs::remove_file(testigo.unwrap().path()).unwrap();
    }

    let c = ModuloGit.crear(&r, &lugar, "pago", None).unwrap();
    assert!(c.con_lfs);
    assert_eq!(fs::read_to_string(c.carpeta.join("a.txt")).unwrap(), "a\n");
    assert_eq!(ModuloGit.cambiados(&c.carpeta, &c.desde), Ok(vec![]));
    let papelera = lugar.join("papelera");
    ModuloGit.mover(&r, &c.carpeta, &papelera.join("1")).unwrap();
    ModuloGit.eliminar(&r, &papelera.join("1"), &papelera).unwrap();
    assert!(vistos().is_empty(), "se ejecutó: {:?}", vistos());
}

#[test]
fn rf_43_lo_borrado_vuelve_con_los_mismos_archivos() {
    let t = tempdir().unwrap();
    let (r, lugar) = proyecto(&t);
    escribir(&r, ".gitignore", ".env\nlibrerias/\n");
    guardar(&r, "ignorados");
    let c = ModuloGit.crear(&r, &lugar, "pago", None).unwrap().carpeta;
    escribir(&c, "a.txt", "cambiado\n");
    escribir(&c, "nuevo con espacio.txt", "n\n");
    escribir(&c, ".env", "LOCAL=1\n");
    fs::create_dir(c.join("librerias")).unwrap();
    escribir(&c, "librerias/x.js", "x\n");
    escribir(&c, "preparado.txt", "p\n");
    git(&c, &["add", "preparado.txt"]);
    let (antes, estado_antes) = (todo(&c), estado(&c));
    assert_eq!(antes.len(), 6);

    let papelera = lugar.parent().unwrap().join(".papelera");
    let guardada = papelera.join("7");
    ModuloGit.mover(&r, &c, &guardada).unwrap();
    assert!(!c.exists() && ModuloGit.reconoce(&r, &guardada));
    // Limpiar el repositorio a mano no se la lleva.
    git(&r, &["worktree", "prune"]);
    ModuloGit.mover(&r, &guardada, &c).unwrap();
    assert_eq!((todo(&c), estado(&c)), (antes, estado_antes));

    escribir(&r, "b.txt", "b\n");
    assert!(ModuloGit.mover(&r, &c, &r.join("b.txt")).unwrap_err().0.contains("Ya hay algo"));
    assert!(c.exists());
}

#[test]
fn rf_36_solo_se_elimina_lo_que_esta_en_la_papelera() {
    let t = tempdir().unwrap();
    let (r, lugar) = proyecto(&t);
    let c = ModuloGit.crear(&r, &lugar, "pago", None).unwrap().carpeta;
    escribir(&c, "nuevo.txt", "n\n");
    let papelera = lugar.join("papelera");
    let en_papelera = papelera.join("1");
    let rodeo = papelera.join("../pago");
    for ruta in [&c, &r, &rodeo, &en_papelera, &papelera] {
        assert!(ModuloGit.eliminar(&r, ruta, &papelera).is_err(), "{ruta:?}");
    }
    assert!(c.join("nuevo.txt").exists() && r.join("a.txt").exists());

    ModuloGit.mover(&r, &c, &en_papelera).unwrap();
    git(&en_papelera, &["checkout", "-q", "--detach"]);
    assert!(ModuloGit.eliminar(&r, &en_papelera, &papelera).unwrap_err().0.contains("ninguna rama"));
    git(&en_papelera, &["checkout", "-q", "hilo/pago"]);
    ModuloGit.eliminar(&r, &en_papelera, &papelera).unwrap();
    assert!(!en_papelera.exists());
    assert_eq!(salida(&r, &["branch", "--list", "--format=%(refname:short)", "hilo/*"]), "hilo/pago");
}

#[test]
fn rf_36_si_no_se_puede_mover_no_se_pierde_nada() {
    let t = tempdir().unwrap();
    let (r, lugar) = proyecto(&t);
    let origen = r.parent().unwrap().join("origen");
    repo(&origen);
    guardar(&origen, "sub");
    git(&r, &["submodule", "add", "-q", origen.to_str().unwrap(), "sub"]);
    guardar(&r, "con submódulo");
    let c = ModuloGit.crear(&r, &lugar, "pago", None).unwrap().carpeta;
    git(&c, &["submodule", "update", "-q", "--init"]);
    escribir(&c, "nuevo.txt", "n\n");
    let e = ModuloGit.mover(&r, &c, &lugar.join("papelera/1")).unwrap_err();
    assert!(e.0.contains("Sigue donde estaba"), "{e}");
    assert!(c.join("nuevo.txt").exists() && ModuloGit.reconoce(&r, &c));

    // Una carpeta cualquiera no es una copia: no se mueve.
    let ajena = lugar.join("ajena");
    fs::create_dir(&ajena).unwrap();
    assert!(ModuloGit.mover(&r, &ajena, &lugar.join("otra")).is_err());
    assert!(ajena.exists());
}

#[test]
fn rf_34_dice_que_cambio_desde_que_nacio() {
    let t = tempdir().unwrap();
    let (r, lugar) = proyecto(&t);
    escribir(&r, "viejo.txt", "v\n");
    guardar(&r, "viejo");
    let Creada { carpeta: c, desde, .. } = ModuloGit.crear(&r, &lugar, "pago", None).unwrap();
    escribir(&c, "a.txt", "guardado en Git\n");
    guardar(&c, "uno");
    fs::remove_file(c.join("viejo.txt")).unwrap();
    escribir(&c, "sin guardar ñ.txt", "s\n");
    assert_eq!(ModuloGit.cambiados(&c, &desde).unwrap(), ["a.txt", "sin guardar ñ.txt", "viejo.txt"]);
    let malo: Result<_, ErrorGit> = ModuloGit.cambiados(&c, "--output=x");
    assert!(malo.is_err());
}
