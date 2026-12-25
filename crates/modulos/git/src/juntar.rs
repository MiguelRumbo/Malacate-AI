//! Llevar lo de una copia a la carpeta del proyecto, sin salir del equipo.

use super::*;
use salida::{guardar, limpio, por_salir, repo_de, sin_filtros};

const EN_USO: &str = "La carpeta del proyecto tiene cambios sin guardar en los mismos archivos que este hilo, o algo a medias en Git. Guárdalos y vuelve a intentarlo. No cambié nada ahí.";

pub fn juntar(carpeta: &Path, copia: &Path, titulo: &str) -> Result<Juntada, ErrorGit> {
    let suya = por_salir(copia)?;
    let commit = if suya.sin_guardar > 0 { guardar(copia, titulo)? } else { suya.commit };
    let repo = repo_de(carpeta, LIMITE_COPIAS)?;
    let rama = repo.correr(&["symbolic-ref", "--quiet", "--short", "HEAD"], &[], &[]).map(limpio);
    let rama = rama.map_err(|_| error("La carpeta del proyecto no está en ninguna rama."))?;
    let aqui = limpio(repo.correr(&["rev-parse", "--verify", "HEAD^{commit}"], &[], &[])?);
    let cambiados = repo.correr(
        &["diff", "--name-only", "--no-renames", "-z", "--no-ext-diff"],
        &[&format!("{aqui}...{commit}"), "--"],
        &[],
    )?;
    if repo.correr(&["merge-base", "--is-ancestor", &commit, &aqui], &[], &[]).is_ok() {
        return Ok(Juntada { rama, archivos: 0, choca: Vec::new() });
    }
    // Con el filtro apagado quedaría la referencia en lugar del archivo.
    sin_filtros(&repo_de(copia, LIMITE)?, &cambiados)?;
    let filtros = repo.filtros()?;
    let unir = ["merge-tree", "--write-tree", "-z", "--name-only", "--no-messages"];
    let (salida, codigo) = ejecutar(repo.preparar(&unir, &[&aqui, &commit], &filtros), &[], repo.hasta)?;
    let salida = String::from_utf8_lossy(&salida).into_owned();
    // Primero va el árbol; después, los que chocan.
    let mut partes = salida.split('\0').filter(|p| !p.is_empty()).map(str::to_string);
    let arbol = partes.next().ok_or_else(|| error(NO_PUDO))?;
    match codigo {
        Some(0) => {}
        Some(1) => {
            let mut choca: Vec<String> = partes.collect();
            choca.dedup();
            return Ok(Juntada { rama, archivos: 0, choca });
        }
        _ => return Err(error(NO_PUDO)),
    }
    let mensaje = format!("Juntar {}: {}", suya.rama, titulo.trim());
    let orden = ["commit-tree", "--no-gpg-sign", &arbol, "-p", &aqui, "-p", &commit, "-F", "-"];
    let nuevo = match ejecutar(repo.preparar(&orden, &[], &filtros), mensaje.as_bytes(), repo.hasta)? {
        (salida, Some(0)) => limpio(salida),
        _ => return Err(error("Git no pudo guardar. Revisa que tenga tu nombre y tu correo configurados.")),
    };
    // Avanza o no toca nada: Git se niega si pisaría un archivo sin guardar.
    let ajustes = ["-c", "submodule.recurse=false", "-c", "maintenance.auto=false", "-c", "gc.auto=0"];
    let avanzar = ["merge", "--ff-only", "--quiet", "--no-autostash", "--no-verify-signatures", &nuevo];
    let mut git = repo.preparar_con(&ajustes, &avanzar, &filtros);
    git.current_dir(&repo.carpeta);
    match ejecutar(git, &[], repo.hasta)? {
        (_, Some(0)) => {}
        _ => return Err(error(EN_USO)),
    }
    let archivos = cambiados.split(|b| *b == 0).filter(|n| !n.is_empty()).count() as u32;
    Ok(Juntada { rama, archivos, choca: Vec::new() })
}
