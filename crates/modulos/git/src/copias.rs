//! Crear, mover y quitar copias de trabajo. Ante la duda no se toca nada: aquí se puede perder trabajo.

use super::*;

/// Escribir los archivos de un repositorio grande, o borrarlos, tarda.
const LIMITE: Duration = Duration::from_secs(300);
const INTENTOS: u32 = 99;

pub fn crear(carpeta: &Path, lugar: &Path, nombre: &str, desde: Option<&str>) -> Result<Creada, ErrorGit> {
    if nombre.is_empty()
        || nombre.starts_with('-')
        || !nombre.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(error("Ese nombre no sirve para una copia."));
    }
    let (repo, comun) = abrir(carpeta)?;
    let pedido = desde.map_or(Ok("HEAD"), |d| {
        super::salida::es_commit(d).then_some(d).ok_or_else(|| error("Eso no es un commit."))
    })?;
    let desde = repo.correr(&["rev-parse", "--verify", &format!("{pedido}^{{commit}}")], &[], &[]);
    let desde = desde.map_err(|_| match pedido {
        "HEAD" => error("El proyecto todavía no tiene nada guardado en Git."),
        _ => error("Ese commit no está en este equipo."),
    })?;
    let desde = String::from_utf8(desde).map_err(|_| error("Git respondió algo que no entendí."))?.trim().to_string();
    let filtros = repo.filtros()?;
    let sin_guardar = leer_con(&repo.carpeta, super::LIMITE, false)?.map_or(0, |e| e.total);
    carpeta_propia(lugar)?;

    let hay_rama = |rama: &str| repo.correr(&["show-ref", "--verify", &format!("refs/heads/{rama}")], &[], &[]).is_ok();
    let (copia, rama) = (1..=INTENTOS)
        .map(|n| if n == 1 { nombre.to_string() } else { format!("{nombre}-{n}") })
        .map(|n| (lugar.join(&n), format!("hilo/{n}")))
        .find(|(copia, rama)| fs::symlink_metadata(copia).is_err() && !hay_rama(rama))
        .ok_or_else(|| error("Ya hay demasiadas copias con ese nombre."))?;
    let ruta = copia.to_str().ok_or_else(|| error("La ruta de la copia tiene letras que no puedo usar."))?;

    let orden = ["worktree", "add", "--quiet", "--no-track", "-b", &rama];
    if let Err(e) = repo.correr(&orden, &["--", ruta, &desde], &filtros) {
        // La anotó este intento, así que la carpeta también es suya. Sin anotar, pudo crearla alguien más.
        for (gitdir, _) in registradas(&comun).iter().filter(|(_, c)| *c == copia) {
            let _ = fs::remove_dir_all(gitdir);
            let _ = fs::remove_dir_all(&copia);
        }
        let _ = repo.correr(&["update-ref", "-d", &format!("refs/heads/{rama}"), &desde], &[], &[]);
        return Err(de_escritura(e, "Git no pudo crear la copia."));
    }
    let con_lfs =
        repo.correr(&["grep", "--quiet", "filter=lfs", &desde], &["--", ":(glob)**/.gitattributes"], &filtros).is_ok();
    Ok(Creada { carpeta: copia, rama, desde, sin_guardar, con_lfs })
}

pub fn mover(carpeta: &Path, copia: &Path, destino: &Path) -> Result<(), ErrorGit> {
    let repo = de_copia(carpeta, copia)?;
    if fs::symlink_metadata(destino).is_ok() {
        return Err(error("Ya hay algo en el lugar a donde iría la copia."));
    }
    carpeta_propia(destino.parent().ok_or_else(|| error("Ese lugar no sirve para una copia."))?)?;
    let (Some(de), Some(a)) = (copia.to_str(), destino.to_str()) else {
        return Err(error("La ruta de la copia tiene letras que no puedo usar."));
    };
    repo.correr(&["worktree", "move"], &["--", de, a], &[]).map(drop).map_err(|e| {
        de_escritura(
            e,
            "Git no pudo mover la copia. Puede tener submódulos, estar bloqueada o en otro disco. Sigue donde estaba.",
        )
    })
}

pub fn eliminar(carpeta: &Path, copia: &Path, papelera: &Path) -> Result<(), ErrorGit> {
    let repo = de_copia(carpeta, copia)?;
    // `reconoce` ya comprobó que la copia es su ruta real, sin enlaces ni `..`.
    if copia.parent() != Some(papelera) {
        return Err(error("Solo se borra para siempre lo que está en la papelera."));
    }
    let suya = Repo { programa: repo.programa.clone(), carpeta: copia.into(), hasta: repo.hasta };
    if suya.correr(&["symbolic-ref", "--quiet", "HEAD"], &[], &[]).is_err() {
        return Err(error("Esa copia no está en ninguna rama: al borrarla se podrían perder cambios guardados."));
    }
    let ruta = copia.to_str().ok_or_else(|| error("La ruta de la copia tiene letras que no puedo usar."))?;
    let filtros = repo.filtros()?;
    repo.correr(&["worktree", "remove", "--force"], &["--", ruta], &filtros)
        .map(drop)
        .map_err(|e| de_escritura(e, "Git no pudo borrar la copia."))
}

pub fn cambiados(copia: &Path, desde: &str) -> Result<Vec<String>, ErrorGit> {
    if desde.len() < 40 || !desde.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(error("Ese punto de partida no es un commit."));
    }
    let (repo, _) = abrir(copia)?;
    let filtros = repo.filtros()?;
    let mut salida = repo.correr(
        &["diff", "--name-only", "-z", "--no-ext-diff", "--no-textconv", "--ignore-submodules=all", "--no-renames"],
        &[desde, "--"],
        &filtros,
    )?;
    salida.extend(repo.correr(&["ls-files", "-z", "--others", "--exclude-standard"], &[], &filtros)?);
    let salida = String::from_utf8_lossy(&salida);
    let mut archivos: Vec<String> = salida.split('\0').filter(|a| !a.is_empty()).map(str::to_string).collect();
    archivos.sort();
    archivos.dedup();
    Ok(archivos)
}

fn abrir(carpeta: &Path) -> Result<(Repo, PathBuf), ErrorGit> {
    let (carpeta, comun) = raiz(carpeta).ok_or_else(|| error("Esta carpeta no es un repositorio de Git."))?;
    Ok((Repo { programa: programa()?, carpeta, hasta: Instant::now() + LIMITE }, comun))
}

/// El repositorio de `carpeta`, si reconoce esa copia.
fn de_copia(carpeta: &Path, copia: &Path) -> Result<Repo, ErrorGit> {
    if !ModuloGit.reconoce(carpeta, copia) {
        return Err(error("Esa carpeta no es una copia de este proyecto."));
    }
    Ok(abrir(carpeta)?.0)
}

/// Crea la carpeta si falta. Con un enlace en el camino, se escribiría en otro lugar (L-0004).
fn carpeta_propia(carpeta: &Path) -> Result<(), ErrorGit> {
    let real = |c: &Path| nucleo::ruta_real(c).is_ok_and(|r| r == c);
    let existe = carpeta.ancestors().find(|c| fs::symlink_metadata(c).is_ok());
    if !carpeta.is_absolute() || !existe.is_some_and(real) {
        return Err(error("El lugar de las copias pasa por un enlace a otra carpeta."));
    }
    fs::create_dir_all(carpeta).map_err(|_| error("No pude crear la carpeta de las copias."))?;
    if real(carpeta) { Ok(()) } else { Err(error("El lugar de las copias pasa por un enlace a otra carpeta.")) }
}

/// El aviso de lectura no explica nada cuando lo que falló fue escribir.
fn de_escritura(e: ErrorGit, mensaje: &str) -> ErrorGit {
    if e == error(NO_PUDO) { error(mensaje) } else { e }
}
