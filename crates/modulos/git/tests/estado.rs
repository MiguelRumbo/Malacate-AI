use contratos::git::{EstadoGit, Git};
use git::ModuloGit;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

/// Git sin protecciones, para preparar el repositorio y para los controles.
fn git(carpeta: &Path, argumentos: &[&str]) {
    let mut orden = Command::new("git");
    for (nombre, _) in std::env::vars_os() {
        if nombre.to_string_lossy().starts_with("GIT_") {
            orden.env_remove(nombre);
        }
    }
    let salida = orden
        .current_dir(carpeta)
        .args(["-c", "user.name=Prueba", "-c", "user.email=prueba@ejemplo.test"])
        .args(["-c", "init.defaultBranch=main", "-c", "protocol.file.allow=always"])
        .args(argumentos)
        .output()
        .unwrap();
    assert!(salida.status.success(), "git {argumentos:?}: {}", String::from_utf8_lossy(&salida.stderr));
}

fn escribir(carpeta: &Path, archivo: &str, texto: &str) {
    fs::write(carpeta.join(archivo), texto).unwrap();
}

fn guardar(carpeta: &Path, titulo: &str) {
    git(carpeta, &["add", "-A"]);
    git(carpeta, &["-c", "commit.gpgsign=false", "commit", "-q", "--allow-empty", "-m", titulo]);
}

fn repo(carpeta: &Path) {
    fs::create_dir_all(carpeta).unwrap();
    git(carpeta, &["init", "-q"]);
}

fn estado(carpeta: &Path) -> Option<EstadoGit> {
    ModuloGit.estado(carpeta).unwrap()
}

#[test]
fn cambios_rama_y_commits() {
    let t = tempdir().unwrap();
    let r = t.path();
    repo(r);
    for archivo in ["con espacio.txt", "borrado.txt", "viejo.txt"] {
        escribir(r, archivo, &format!("contenido de {archivo}\n"));
    }
    guardar(r, "primero");
    for n in 2..=6 {
        guardar(r, &format!("commit {n}"));
    }
    guardar(r, &"á".repeat(300));
    escribir(r, "con espacio.txt", "otro\n");
    fs::remove_file(r.join("borrado.txt")).unwrap();
    git(r, &["mv", "viejo.txt", "añadido después.txt"]);
    escribir(r, "nuevo.txt", "n\n");
    git(r, &["add", "nuevo.txt"]);
    escribir(r, "suelto.txt", "s\n");

    let e = estado(r).unwrap();
    assert_eq!(e.rama.as_deref(), Some("main"));
    let mut cambios = e.cambios.clone();
    cambios.sort();
    assert_eq!(cambios, ["? suelto.txt", "A nuevo.txt", "D borrado.txt", "M con espacio.txt", "R añadido después.txt"]);
    assert_eq!(e.total, 5);
    assert_eq!(
        e.commits,
        ["á".repeat(200), "commit 6".into(), "commit 5".into(), "commit 4".into(), "commit 3".into()]
    );
}

#[cfg(unix)]
#[test]
fn nombre_con_salto_de_linea() {
    let t = tempdir().unwrap();
    repo(t.path());
    escribir(t.path(), "dos\nlineas", "x");
    assert_eq!(estado(t.path()).unwrap().cambios, ["? dos\nlineas"]);
}

#[test]
fn muestra_cincuenta_y_cuenta_todos() {
    let t = tempdir().unwrap();
    repo(t.path());
    for n in 0..60 {
        escribir(t.path(), &format!("a{n}"), "x");
    }
    let e = estado(t.path()).unwrap();
    assert_eq!((e.cambios.len(), e.total), (50, 60));
}

#[test]
fn sin_commits_y_cabeza_separada() {
    let t = tempdir().unwrap();
    repo(t.path());
    let e = estado(t.path()).unwrap();
    assert_eq!((e.rama.as_deref(), e.total, e.commits.len()), (Some("main"), 0, 0));
    guardar(t.path(), "uno");
    git(t.path(), &["checkout", "-q", "--detach"]);
    let e = estado(t.path()).unwrap();
    assert_eq!((e.rama, e.commits), (None, vec!["uno".to_string()]));
}

#[test]
fn solo_la_raiz_de_un_repositorio() {
    let t = tempdir().unwrap();
    assert_eq!(estado(t.path()), None);
    repo(t.path());
    fs::create_dir(t.path().join("sub")).unwrap();
    assert_eq!(estado(&t.path().join("sub")), None);
}

#[test]
fn worktree_valido() {
    let t = tempdir().unwrap();
    let (r, w) = (t.path().join("repo"), t.path().join("copia"));
    repo(&r);
    guardar(&r, "uno");
    git(&r, &["worktree", "add", "-q", "-b", "rama", w.to_str().unwrap()]);
    escribir(&w, "x", "x");
    let e = estado(&w).unwrap();
    assert_eq!(e.rama.as_deref(), Some("rama"));
    assert_eq!((e.cambios, e.commits), (vec!["? x".to_string()], vec!["uno".to_string()]));
}

#[test]
fn git_inventado_no_trae_otro_repositorio() {
    let t = tempdir().unwrap();
    let (privado, ajeno) = (t.path().join("privado"), t.path().join("ajeno"));
    repo(&privado);
    guardar(&privado, "secreto");
    git(&privado, &["worktree", "add", "-q", "-b", "rama", t.path().join("copia").to_str().unwrap()]);
    fs::create_dir(&ajeno).unwrap();

    // Apuntando al repositorio y a la carpeta de un worktree que es de otra carpeta.
    for destino in [privado.join(".git"), privado.join(".git/worktrees/copia")] {
        escribir(&ajeno, ".git", &format!("gitdir: {}\n", destino.display()));
        assert_eq!(estado(&ajeno), None, "{destino:?}");
    }

    // Un worktree fabricado que reconoce a la carpeta pero toma el historial de otro.
    let falso = ajeno.join("falso");
    fs::create_dir(&falso).unwrap();
    escribir(&falso, "gitdir", &format!("{}\n", ajeno.join(".git").display()));
    escribir(&falso, "commondir", &format!("{}\n", privado.join(".git").display()));
    escribir(&falso, "HEAD", "ref: refs/heads/main\n");
    escribir(&ajeno, ".git", "gitdir: falso\n");
    assert_eq!(estado(&ajeno), None);

    // Una carpeta `.git` que presta el historial con `commondir`.
    fs::remove_file(ajeno.join(".git")).unwrap();
    repo(&ajeno);
    escribir(&ajeno.join(".git"), "commondir", &format!("{}\n", privado.join(".git").display()));
    assert_eq!(estado(&ajeno), None);
}

#[cfg(unix)]
#[test]
fn enlaces_no_traen_otro_repositorio() {
    use std::os::unix::fs::symlink;
    let t = tempdir().unwrap();
    let (privado, ajeno) = (t.path().join("privado"), t.path().join("ajeno"));
    repo(&privado);
    guardar(&privado, "secreto");
    fs::create_dir(&ajeno).unwrap();
    symlink(privado.join(".git"), ajeno.join(".git")).unwrap();
    assert_eq!(estado(&ajeno), None);

    fs::remove_file(ajeno.join(".git")).unwrap();
    repo(&ajeno);
    fs::remove_dir_all(ajeno.join(".git/objects")).unwrap();
    symlink(privado.join(".git/objects"), ajeno.join(".git/objects")).unwrap();
    assert_eq!(estado(&ajeno), None);

    // Por dentro también: el índice, una rama o los objetos prestados.
    let (indice, ramas, prestados) = (".git/index", ".git/refs/heads", ".git/objects/info/alternates");
    let suelto = fs::read_dir(privado.join(".git/objects")).unwrap().map(|e| e.unwrap().file_name());
    let suelto = format!(".git/objects/{}", suelto.into_iter().find(|n| n.len() == 2).unwrap().display());
    for (i, parte) in [indice, ramas, prestados, &suelto, ".git/reftable"].into_iter().enumerate() {
        let ajeno = t.path().join(format!("ajeno{i}"));
        repo(&ajeno);
        assert!(estado(&ajeno).is_some());
        let destino = ajeno.join(parte);
        let _ = fs::remove_dir_all(&destino);
        if parte == prestados {
            fs::create_dir_all(destino.parent().unwrap()).unwrap();
            fs::write(&destino, privado.join(".git/objects").to_str().unwrap()).unwrap();
        } else {
            symlink(privado.join(parte), &destino).unwrap();
        }
        assert_eq!(estado(&ajeno), None, "{parte}");
    }
}

#[test]
fn core_worktree_no_cambia_de_carpeta() {
    let t = tempdir().unwrap();
    let (r, otra) = (t.path().join("repo"), t.path().join("otra"));
    repo(&r);
    fs::create_dir(&otra).unwrap();
    escribir(&otra, "privado.txt", "x");
    escribir(&r, "propio.txt", "x");
    git(&r, &["config", "core.worktree", otra.to_str().unwrap()]);
    assert_eq!(estado(&r).unwrap().cambios, ["? propio.txt"]);
}

#[cfg(unix)]
#[test]
fn leer_no_ejecuta_nada_del_repositorio() {
    let t = tempdir().unwrap();
    let (r, testigos) = (t.path().join("repo"), t.path().join("testigos"));
    fs::create_dir(&testigos).unwrap();
    // Lo escribe otro proceso: así ningún hijo de otra prueba lo retiene abierto al ejecutarlo.
    let programa = |ruta: &Path, texto: String| {
        let hecho = Command::new("sh")
            .args(["-c", "printf '#!/bin/sh\\n%s\\n' \"$1\" > \"$0\" && chmod +x \"$0\""])
            .arg(ruta)
            .arg(texto)
            .status()
            .unwrap();
        assert!(hecho.success());
    };
    let trampa = |via: &str| format!("touch '{}'", testigos.join(via).display());

    let sub = t.path().join("origen");
    repo(&sub);
    escribir(&sub, "s.txt", "s\n");
    guardar(&sub, "sub");

    repo(&r);
    escribir(&r, ".gitattributes", "*.clean filter=a=b.c\n*.proc filter=proc\n*.inc filter=inc\n");
    let vigilados = ["a.clean", "a.proc", "a.inc"];
    for archivo in vigilados {
        escribir(&r, archivo, "x\n");
    }
    git(&r, &["submodule", "add", "-q", sub.to_str().unwrap(), "sub"]);
    guardar(&r, "uno");

    // Un commit firmado de mentira, para que `log.showSignature` tenga qué comprobar.
    let gpg = t.path().join("gpg");
    let firma = "echo '-----BEGIN PGP SIGNATURE-----'; echo x; echo '-----END PGP SIGNATURE-----'; \
                 printf '\\n[GNUPG:] SIG_CREATED \\n' >&2";
    programa(&gpg, format!("{}\n{firma}", trampa("gpg")));
    let gpg = gpg.to_str().unwrap();
    git(&r, &["-c", &format!("gpg.program={gpg}"), "commit", "-q", "--allow-empty", "-S", "-m", "firmado"]);
    fs::remove_file(testigos.join("gpg")).unwrap();

    programa(&r.join(".git/hooks/post-index-change"), trampa("hook"));
    let config = |clave: &str, valor: &str| git(&r, &["config", clave, valor]);
    config("filter.a=b.c.clean", &format!("{}; cat", trampa("clean")));
    config("filter.a=b.c.required", "true");
    escribir(&r, ".git/extra", &format!("[filter \"inc\"]\n\tclean = \"{}; cat\"\n", trampa("include")));
    config("include.path", "extra");
    config("filter.con espacio = y.punto.clean", &trampa("espacios"));
    config("gpg.program", gpg);
    config("log.showSignature", "true");
    config("diff.external", &trampa("diff"));
    config("core.pager", &trampa("pager"));
    git(&r.join("sub"), &["config", "core.fsmonitor", &format!("{}; false", trampa("submodulo"))]);
    // El submódulo trae su propio filtro, que las anulaciones del repositorio de arriba no conocen.
    escribir(&r, ".git/modules/sub/info/attributes", "s.txt filter=hijo\n");
    git(&r.join("sub"), &["config", "filter.hijo.clean", &format!("{}; cat", trampa("filtro_hijo"))]);
    config("core.fsmonitor", &format!("{}; false", trampa("fsmonitor")));

    // Reescribir lo mismo obliga a git a comparar el contenido, y para eso usa los filtros.
    let tocar = || {
        for archivo in vigilados.iter().chain(&["sub/s.txt"]) {
            let texto = fs::read(r.join(archivo)).unwrap();
            fs::write(r.join(archivo), texto).unwrap();
        }
    };

    tocar();
    git(&r, &["status"]);
    git(&r, &["log", "-1"]);
    for via in ["fsmonitor", "hook", "clean", "include", "gpg", "submodulo", "filtro_hijo"] {
        fs::remove_file(testigos.join(via)).unwrap_or_else(|_| panic!("el control no probó {via}"));
    }

    // Aparte: un filtro `process` de mentira aborta `git status` y taparía las demás vías.
    config("filter.proc.process", &format!("{}; exit 1", trampa("process")));
    tocar();
    let _ = Command::new("git").current_dir(&r).arg("status").output().unwrap();
    assert!(testigos.join("process").exists(), "el control no probó process");
    for testigo in fs::read_dir(&testigos).unwrap() {
        fs::remove_file(testigo.unwrap().path()).unwrap();
    }

    tocar();
    let e = estado(&r).unwrap();
    assert_eq!(e.commits, ["firmado", "uno"]);
    let creados: Vec<_> = fs::read_dir(&testigos).unwrap().map(|a| a.unwrap().file_name()).collect();
    assert!(creados.is_empty(), "se ejecutó: {creados:?}");
}
