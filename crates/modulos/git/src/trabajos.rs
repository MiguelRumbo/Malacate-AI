//! Qué está publicado y si un trabajo se puede unir. Todo se calcula aparte: ningún archivo cambia.

use super::*;

/// Los últimos que se cuentan.
const FECHAS: usize = 200;

fn repo_de(carpeta: &Path) -> Result<Option<Repo>, ErrorGit> {
    let Some((carpeta, _)) = raiz(carpeta) else { return Ok(None) };
    Ok(Some(Repo { programa: programa()?, carpeta, hasta: Instant::now() + LIMITE }))
}

fn limpio(salida: Vec<u8>) -> String {
    String::from_utf8_lossy(&salida).trim().to_string()
}

pub fn publicado(carpeta: &Path) -> Result<Option<Publicado>, ErrorGit> {
    let Some(repo) = repo_de(carpeta)? else { return Ok(None) };
    let commit = |de: &str| {
        repo.correr(&["rev-parse", "--verify", "--quiet", &format!("{de}^{{commit}}")], &[], &[]).ok().map(limpio)
    };
    let principal = repo.correr(&["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"], &[], &[]).ok().map(limpio);
    let remotas =
        principal.into_iter().chain(["refs/remotes/origin/main", "refs/remotes/origin/master"].map(String::from));
    let remota = remotas
        .filter_map(|r| Some((r.strip_prefix("refs/remotes/")?.to_string(), commit(&r)?)))
        .next()
        .map(|(rama, commit)| (rama, commit, true));
    let local = || {
        let rama = repo.correr(&["symbolic-ref", "--quiet", "--short", "HEAD"], &[], &[]).ok().map(limpio);
        Some((rama.unwrap_or_else(|| "HEAD".into()), commit("HEAD")?, false))
    };
    let Some((rama, commit, remoto)) = remota.or_else(local) else { return Ok(None) };
    let cuantos = format!("-{FECHAS}");
    let fechas = repo.correr(
        &["log", "--first-parent", "--format=%ct", &cuantos],
        &["--no-show-signature", "--no-patch", &commit, "--"],
        &[],
    )?;
    let fechas = String::from_utf8_lossy(&fechas).lines().filter_map(|l| Some(l.parse::<i64>().ok()? * 1000)).collect();
    Ok(Some(Publicado { rama, commit, fechas, remoto }))
}

pub fn union(copia: &Path, con: &str, desde: Option<&str>) -> Result<Union, ErrorGit> {
    let es_commit = |c: &str| c.len() >= 40 && c.bytes().all(|b| b.is_ascii_hexdigit());
    if !es_commit(con) || !desde.is_none_or(es_commit) {
        return Err(error("Ese punto no es un commit."));
    }
    let repo = repo_de(copia)?.ok_or_else(|| error("Esta carpeta no es un repositorio de Git."))?;
    let adelante = limpio(repo.correr(&["rev-list", "--count", "HEAD", &format!("^{con}")], &["--"], &[])?);
    let adelante = adelante.parse().map_err(|_| error(NO_PUDO))?;
    let cabeza = limpio(repo.correr(&["rev-parse", "--verify", "HEAD^{commit}"], &[], &[])?);
    // Recién nacida también está dentro de lo publicado: solo cuenta si avanzó.
    let avanzo = match desde {
        Some(desde) => desde != cabeza,
        // Sin saber de dónde nació: si fuera parte de la línea principal, nadie habría trabajado en ella.
        None => {
            let linea = repo.correr(&["rev-list", "--first-parent", "-5000", con], &["--"], &[])?;
            !String::from_utf8_lossy(&linea).lines().any(|l| l == cabeza)
        }
    };
    let unida = adelante == 0 && avanzo;
    let choca = if adelante == 0 { Some(Vec::new()) } else { choques(&repo, con, &cabeza) };
    Ok(Union { adelante, unida, choca })
}

/// Une los dos en la memoria de Git. Pide git 2.38.
fn choques(repo: &Repo, con: &str, cabeza: &str) -> Option<Vec<String>> {
    let filtros = repo.filtros().ok()?;
    let orden = ["merge-tree", "--write-tree", "-z", "--name-only", "--no-messages"];
    match ejecutar(repo.preparar(&orden, &[con, cabeza], &filtros), &[], repo.hasta).ok()? {
        (_, Some(0)) => Some(Vec::new()),
        // Primero va el árbol; después, los que chocan.
        (salida, Some(1)) => {
            let mut nombres: Vec<String> = String::from_utf8_lossy(&salida)
                .split('\0')
                .skip(1)
                .filter(|n| !n.is_empty())
                .map(str::to_string)
                .collect();
            nombres.dedup();
            Some(nombres)
        }
        _ => None,
    }
}
