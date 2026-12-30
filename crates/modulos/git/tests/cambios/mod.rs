//! Qué cambió, línea por línea, y las marcas de antes de cada turno.

use super::*;
use contratos::git::{Cambio, Cambios, ClaseCambio, ClaseLinea, Detalle, Linea};

fn salida(carpeta: &Path, argumentos: &[&str]) -> String {
    let s = Command::new("git").current_dir(carpeta).args(argumentos).output().unwrap();
    String::from_utf8(s.stdout).unwrap().trim().to_string()
}

fn uno(c: &Cambios, ruta: &str) -> Cambio {
    c.archivos.iter().find(|a| a.ruta == ruta).unwrap_or_else(|| panic!("falta {ruta} en {c:?}")).clone()
}

fn lineas(d: Detalle) -> Vec<Linea> {
    match d {
        Detalle::Texto(tramos) => tramos.concat(),
        otro => panic!("{otro:?}"),
    }
}

/// `+1 texto`, `-2 texto` o ` 3 texto`.
fn en_corto(d: Detalle) -> Vec<String> {
    let corto = |l: Linea| match l.clase {
        ClaseLinea::Mas => format!("+{} {}", l.ahora.unwrap(), l.texto),
        ClaseLinea::Menos => format!("-{} {}", l.antes.unwrap(), l.texto),
        ClaseLinea::Igual => format!(" {} {}", l.ahora.unwrap(), l.texto),
    };
    lineas(d).into_iter().map(corto).collect()
}

#[test]
fn rf_40_dice_que_cambio_y_cuanto() {
    let t = tempdir().unwrap();
    let r = t.path();
    repo(r);
    escribir(r, "con espacio ñ.txt", "uno\ndos\ntres\n");
    escribir(r, "viejo.txt", "a\nb\nc\nd\ne\nf\n");
    escribir(r, "sobra.txt", "x\ny\n");
    fs::write(r.join("foto.bin"), [0, 1, 2]).unwrap();
    guardar(r, "uno");
    let desde = salida(r, &["rev-parse", "HEAD"]);
    assert_eq!(ModuloGit.cambios(r, None).unwrap(), Cambios::default());

    escribir(r, "con espacio ñ.txt", "uno\nDOS\ntres\ncuatro\n");
    git(r, &["mv", "viejo.txt", "movido.txt"]);
    fs::remove_file(r.join("sobra.txt")).unwrap();
    fs::write(r.join("foto.bin"), [0, 9]).unwrap();
    escribir(r, "suelto.txt", "sin salto final");
    escribir(r, "*.txt", "un nombre raro\n");
    escribir(r, ".gitignore", "secreto\n");
    escribir(r, "secreto", "x");

    let c = ModuloGit.cambios(r, None).unwrap();
    assert_eq!(c.total, 7, "{c:?}");
    let igual = |ruta: &str, clase, mas, menos| {
        let a = uno(&c, ruta);
        assert_eq!((a.clase, a.mas, a.menos), (clase, mas, menos), "{ruta}");
    };
    igual("con espacio ñ.txt", ClaseCambio::Cambiado, Some(2), Some(1));
    igual("movido.txt", ClaseCambio::Movido, Some(0), Some(0));
    assert_eq!(uno(&c, "movido.txt").antes.as_deref(), Some("viejo.txt"));
    igual("sobra.txt", ClaseCambio::Borrado, Some(0), Some(2));
    igual("foto.bin", ClaseCambio::Cambiado, None, None);
    igual("suelto.txt", ClaseCambio::Nuevo, Some(1), Some(0));

    let ver = |ruta: &str, antes| ModuloGit.detalle(r, None, ruta, antes).unwrap();
    assert_eq!(en_corto(ver("con espacio ñ.txt", None)), [" 1 uno", "-2 dos", "+2 DOS", " 3 tres", "+4 cuatro"]);
    assert_eq!(en_corto(ver("movido.txt", Some("viejo.txt"))), [""; 0]);
    assert_eq!(en_corto(ver("sobra.txt", None)), ["-1 x", "-2 y"]);
    assert_eq!(en_corto(ver("suelto.txt", None)), ["+1 sin salto final"]);
    // El asterisco es parte del nombre, no elige otros.
    assert_eq!(en_corto(ver("*.txt", None)), ["+1 un nombre raro"]);
    assert_eq!(ver("foto.bin", None), Detalle::Binario);

    // Guardarlo en Git lo saca de «sin guardar», no de lo que cambió desde el principio.
    guardar(r, "dos");
    assert_eq!(ModuloGit.cambios(r, None).unwrap().total, 0);
    assert_eq!(ModuloGit.cambios(r, Some(&desde)).unwrap().total, 7);
    assert_eq!(en_corto(ModuloGit.detalle(r, Some(&desde), "*.txt", None).unwrap()), ["+1 un nombre raro"]);
}

#[test]
fn rf_40_dos_trozos_llevan_sus_numeros() {
    let t = tempdir().unwrap();
    let r = t.path();
    repo(r);
    let texto = |cambia: &[usize]| {
        (1..=40)
            .map(|n| if cambia.contains(&n) { format!("cambió {n}\n") } else { format!("{n}\n") })
            .collect::<String>()
    };
    escribir(r, "a.txt", &texto(&[]));
    guardar(r, "uno");
    escribir(r, "a.txt", &texto(&[2, 30]));
    let Detalle::Texto(tramos) = ModuloGit.detalle(r, None, "a.txt", None).unwrap() else { panic!() };
    assert_eq!(tramos.len(), 2);
    let segundo = tramos[1].iter().find(|l| l.clase == ClaseLinea::Mas).unwrap();
    assert_eq!((segundo.antes, segundo.ahora, segundo.texto.as_str()), (None, Some(30), "cambió 30"));
}

#[test]
fn rf_40_sin_commits_todo_es_nuevo() {
    let t = tempdir().unwrap();
    let r = t.path();
    repo(r);
    escribir(r, "a.txt", "a\n");
    escribir(r, "b.txt", "b\n");
    git(r, &["add", "a.txt"]);
    let c = ModuloGit.cambios(r, None).unwrap();
    assert_eq!(
        c.archivos.iter().map(|a| (a.ruta.as_str(), a.clase)).collect::<Vec<_>>(),
        [("a.txt", ClaseCambio::Nuevo), ("b.txt", ClaseCambio::Nuevo)]
    );
    assert_eq!(en_corto(ModuloGit.detalle(r, None, "a.txt", None).unwrap()), ["+1 a"]);
}

#[test]
fn rf_40_un_archivo_enorme_no_se_abre() {
    let t = tempdir().unwrap();
    let r = t.path();
    repo(r);
    escribir(r, "viejo.txt", "a\n");
    guardar(r, "uno");
    let enorme = "línea\n".repeat(200_000);
    escribir(r, "viejo.txt", &enorme);
    escribir(r, "nuevo.txt", &enorme);
    let c = ModuloGit.cambios(r, None).unwrap();
    assert_eq!(uno(&c, "nuevo.txt").mas, None);
    for ruta in ["viejo.txt", "nuevo.txt"] {
        let bytes = enorme.len() as u64;
        assert_eq!(ModuloGit.detalle(r, None, ruta, None).unwrap(), Detalle::MuyGrande { bytes });
    }
    assert_eq!(ModuloGit.archivo(r, "nuevo.txt").unwrap(), Detalle::MuyGrande { bytes: enorme.len() as u64 });
}

#[test]
fn rf_40_cinco_mil_archivos_solo_nombres_y_numeros() {
    let t = tempdir().unwrap();
    let r = t.path();
    repo(r);
    for n in 0..5100 {
        escribir(r, &format!("a{n:05}"), "x\n");
    }
    let antes = std::time::Instant::now();
    let c = ModuloGit.cambios(r, None).unwrap();
    assert_eq!((c.archivos.len(), c.total), (5000, 5100));
    assert!(antes.elapsed().as_secs() < 5);
}

#[test]
fn rf_40_no_lee_fuera_de_la_copia() {
    let t = tempdir().unwrap();
    let (r, fuera) = (nucleo::ruta_real(t.path()).unwrap().join("tienda"), t.path().join("fuera.txt"));
    repo(&r);
    escribir(&r, "a.txt", "a\n");
    guardar(&r, "uno");
    fs::write(&fuera, "privado\n").unwrap();
    for ruta in ["../fuera.txt", fuera.to_str().unwrap(), ".git/config", ".GIT/config", "", "."] {
        assert!(ModuloGit.archivo(&r, ruta).is_err(), "{ruta}");
    }
    assert!(ModuloGit.detalle(&r, None, "../fuera.txt", None).is_err());
    assert!(ModuloGit.detalle(&r, None, "a.txt", Some("../fuera.txt")).is_err());
    assert!(ModuloGit.cambios(&r, Some("--output=x")).is_err());
    assert!(ModuloGit.cambios(&r, Some(&"a".repeat(40))).unwrap_err().0.contains("ya no conserva"));
}

#[cfg(unix)]
#[test]
fn rf_40_un_enlace_se_nombra_y_no_se_sigue() {
    let t = tempdir().unwrap();
    let r = nucleo::ruta_real(t.path()).unwrap().join("tienda");
    repo(&r);
    guardar(&r, "uno");
    let fuera = r.parent().unwrap().join("fuera");
    fs::create_dir(&fuera).unwrap();
    escribir(&fuera, "privado.txt", "privado\n");
    std::os::unix::fs::symlink(fuera.join("privado.txt"), r.join("enlace")).unwrap();
    std::os::unix::fs::symlink(&fuera, r.join("carpeta")).unwrap();
    let destino = fuera.join("privado.txt").display().to_string();
    assert_eq!(ModuloGit.archivo(&r, "enlace").unwrap(), Detalle::Enlace(destino.clone()));
    assert_eq!(ModuloGit.detalle(&r, None, "enlace", None).unwrap(), Detalle::Enlace(destino));
    assert!(ModuloGit.archivo(&r, "carpeta/privado.txt").is_err());
}

#[test]
fn rf_40_la_marca_no_se_nota_y_dice_que_hizo_un_turno() {
    let t = tempdir().unwrap();
    let r = t.path();
    repo(r);
    escribir(r, "a.txt", "a\n");
    escribir(r, "borrar.txt", "b\n");
    guardar(r, "uno");
    // Antes del turno la persona ya tenía cosas a medias.
    escribir(r, "a.txt", "de la persona\n");
    escribir(r, "suelto.txt", "s\n");
    escribir(r, "preparado.txt", "p\n");
    git(r, &["add", "preparado.txt"]);
    let foto = || {
        [&["status", "--porcelain=v2"][..], &["stash", "list"], &["log", "--oneline"], &["branch", "-a"]]
            .map(|orden| salida(r, orden))
    };
    let antes = (foto(), fs::read(r.join(".git/index")).unwrap());

    let marca = ModuloGit.marcar(r).unwrap().unwrap();
    assert_eq!((foto(), fs::read(r.join(".git/index")).unwrap()), antes);
    assert_eq!(ModuloGit.cambios(r, Some(&marca)).unwrap().total, 0, "nadie ha tocado nada");

    // El turno.
    escribir(r, "a.txt", "de la IA\n");
    fs::remove_file(r.join("borrar.txt")).unwrap();
    escribir(r, "de la IA.txt", "n\n");
    guardar(r, "la IA guardó en Git");
    let c = ModuloGit.cambios(r, Some(&marca)).unwrap();
    assert_eq!(
        c.archivos.iter().map(|a| (a.ruta.as_str(), a.clase)).collect::<Vec<_>>(),
        [("a.txt", ClaseCambio::Cambiado), ("borrar.txt", ClaseCambio::Borrado), ("de la IA.txt", ClaseCambio::Nuevo)]
    );
    assert_eq!(
        en_corto(ModuloGit.detalle(r, Some(&marca), "a.txt", None).unwrap()),
        ["-1 de la persona", "+1 de la IA"]
    );

    git(r, &["-c", "gc.pruneExpire=now", "gc", "-q", "--prune=now"]);
    assert_eq!(ModuloGit.cambios(r, Some(&marca)).unwrap().total, 3, "la limpieza de Git no se la lleva");
    ModuloGit.soltar_marcas(r, &[marca.clone(), marca.clone(), "nada".into()]).unwrap();
    assert_eq!(salida(r, &["for-each-ref", "refs/malacate"]), "");
}

#[test]
fn rf_40_la_marca_vale_en_una_copia_sin_commits_o_sin_git() {
    let t = tempdir().unwrap();
    let r = con_copias(t.path(), &["pago"]);
    let copia = r.parent().unwrap().join("pago");
    escribir(&copia, "nuevo.txt", "n\n");
    let marca = ModuloGit.marcar(&copia).unwrap().unwrap();
    assert_eq!(ModuloGit.cambios(&copia, Some(&marca)).unwrap().total, 0);
    let vacio = r.parent().unwrap().join("vacio");
    repo(&vacio);
    escribir(&vacio, "a.txt", "a\n");
    let marca = ModuloGit.marcar(&vacio).unwrap().unwrap();
    escribir(&vacio, "a.txt", "b\n");
    assert_eq!(ModuloGit.cambios(&vacio, Some(&marca)).unwrap().total, 1);
    assert_eq!(ModuloGit.marcar(t.path()).unwrap(), None);
}

#[test]
fn rf_81_una_copia_nueva_queda_como_en_la_marca() {
    let t = tempdir().unwrap();
    let r = con_copias(t.path(), &[]);
    let r = r.as_path();
    escribir(r, "a.txt", "guardado\n");
    escribir(r, "borrar.txt", "x\n");
    guardar(r, "dos");
    escribir(r, "a.txt", "sin guardar\n");
    escribir(r, "nuevo ñ.txt", "n\n");
    fs::remove_file(r.join("borrar.txt")).unwrap();
    let marca = ModuloGit.marcar(r).unwrap().unwrap();
    escribir(r, "a.txt", "después\n");

    let copia = ModuloGit.crear(r, &t.path().join("lugar"), "otro", None).unwrap().carpeta;
    ModuloGit.poner(&copia, &marca).unwrap();
    assert_eq!(fs::read_to_string(copia.join("a.txt")).unwrap(), "sin guardar\n");
    assert_eq!(fs::read_to_string(copia.join("nuevo ñ.txt")).unwrap(), "n\n");
    assert!(!copia.join("borrar.txt").exists());
    assert_eq!(ModuloGit.cambios(&copia, None).unwrap().total, 3, "nada quedó guardado en Git");
    assert_eq!(fs::read_to_string(r.join("a.txt")).unwrap(), "después\n");
    assert!(ModuloGit.poner(&copia, "--quiet").is_err());
}

#[test]
fn rf_107_regresar_deja_los_archivos_como_antes_del_turno() {
    let t = tempdir().unwrap();
    let r = con_copias(t.path(), &[]);
    let r = r.as_path();
    escribir(r, ".gitignore", "ignorado.txt\n");
    escribir(r, "a.txt", "guardado\n");
    escribir(r, "borrado.txt", "x\n");
    guardar(r, "dos");
    escribir(r, "a.txt", "de la persona\n");
    escribir(r, "suelto ñ.txt", "n\n");
    let antes = ModuloGit.marcar(r).unwrap().unwrap();

    escribir(r, "a.txt", "de la IA\n");
    fs::remove_file(r.join("borrado.txt")).unwrap();
    fs::remove_file(r.join("suelto ñ.txt")).unwrap();
    fs::create_dir_all(r.join("nueva/dentro")).unwrap();
    escribir(r, "nueva/dentro/b.txt", "b\n");
    escribir(r, "ignorado.txt", "sigue\n");
    fs::write(r.join("enorme.bin"), vec![0; 6 * 1024 * 1024]).unwrap();
    // Aunque la IA lo haya guardado en un commit.
    salida(r, &["add", "a.txt"]);
    salida(r, &["commit", "-qm", "de la IA"]);
    let commit = salida(r, &["rev-parse", "HEAD"]);
    let ahora = ModuloGit.marcar(r).unwrap().unwrap();

    assert_eq!(ModuloGit.regresar(r, &ahora, &antes).unwrap(), ["enorme.bin"]);
    let leer = |ruta: &str| fs::read_to_string(r.join(ruta)).unwrap().replace("\r\n", "\n");
    assert_eq!(leer("a.txt"), "de la persona\n");
    assert_eq!(leer("suelto ñ.txt"), "n\n");
    assert_eq!(leer("borrado.txt"), "x\n");
    assert_eq!(leer("ignorado.txt"), "sigue\n");
    assert!(!r.join("nueva").exists());
    assert!(r.join("enorme.bin").exists(), "lo que no cabe en una marca no se borra");
    assert_eq!(salida(r, &["rev-parse", "HEAD"]), commit);

    ModuloGit.regresar(r, &antes, &ahora).unwrap();
    assert_eq!(leer("a.txt"), "de la IA\n");
    assert_eq!(leer("nueva/dentro/b.txt"), "b\n");
    assert!(!r.join("borrado.txt").exists() && !r.join("suelto ñ.txt").exists());
    assert!(ModuloGit.regresar(r, "--quiet", &antes).is_err());
}

#[test]
fn rf_107_si_no_se_puede_regresar_queda_como_estaba() {
    let t = tempdir().unwrap();
    let r = con_copias(t.path(), &[]);
    let r = r.as_path();
    escribir(r, "a.txt", "antes\n");
    let antes = ModuloGit.marcar(r).unwrap().unwrap();
    escribir(r, "a.txt", "después\n");
    let ahora = ModuloGit.marcar(r).unwrap().unwrap();
    let inventada = "0".repeat(40);
    assert!(ModuloGit.regresar(r, &ahora, &inventada).is_err());
    assert_eq!(fs::read_to_string(r.join("a.txt")).unwrap().trim(), "después");
    assert!(ModuloGit.regresar(r, &ahora, &antes).unwrap().is_empty());
    assert_eq!(fs::read_to_string(r.join("a.txt")).unwrap().trim(), "antes");
}
