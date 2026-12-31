//! Habla con GitHub por medio de `gh`. Malacate no lee ni guarda su clave (RNF-02).

mod programa;
mod veredicto;

use contratos::git::{ClaseLinea, Detalle, ErrorGit, Git, Publicacion, Traida};
use contratos::github::*;
use nucleo::Base;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// De donde salen las versiones de la propia app.
const MALACATE: &str = "MiguelRumbo/Malacate-AI";
/// Un instalador en una conexión lenta.
const LIMITE_BAJADA: Duration = Duration::from_secs(10 * 60);
const TOPE_BAJADA: u64 = 200 * 1024 * 1024;
const ABIERTOS: &str = "100";
const CERRADOS: &str = "15";
const TEXTO: usize = 64 * 1024;
const COMENTARIOS: usize = 200;
/// De cuántas falladas se pregunta si llegaron a empezar: cada una es una consulta.
const POR_ARRANCAR: usize = 10;
/// Buscar contraseñas en más archivos haría esperar demasiado.
const REVISADOS: usize = 300;
const CAMPOS: &str = "number,title,author,headRefName,headRefOid,baseRefName,state,isDraft,isCrossRepository,updatedAt,mergeable,mergeStateStatus,reviewDecision,statusCheckRollup";

pub struct ModuloGitHub {
    base: Base,
    git: Arc<dyn Git>,
    /// Para las pruebas. `None`: el del PATH, que se busca cada vez por si se acaba de instalar.
    programa: Option<PathBuf>,
}

fn de_git(error: ErrorGit) -> ErrorGitHub {
    ErrorGitHub::Git(error.0)
}

/// `dueño/nombre` de una dirección de github.com. Lo demás no se entiende y no se usa.
fn nombre_de(url: &str) -> Option<String> {
    let resto = ["https://github.com/", "git@github.com:", "ssh://git@github.com/", "http://github.com/"]
        .into_iter()
        .find_map(|p| url.strip_prefix(p))?;
    let nombre = resto.trim_end_matches('/');
    let nombre = nombre.strip_suffix(".git").unwrap_or(nombre);
    let (dueno, repo) = nombre.split_once('/')?;
    let valido = |t: &str| {
        !t.is_empty() && !t.starts_with(['-', '.']) && t.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    (valido(dueno) && valido(repo)).then(|| nombre.to_string())
}

/// Nada de esto puede volverse una opción de `gh` ni un patrón.
fn version_valida(version: &str) -> bool {
    version.starts_with(|c: char| c.is_ascii_digit())
        && version.chars().all(|c| c.is_ascii_alphanumeric() || ".-+".contains(c))
}

fn archivo_valido(archivo: &str) -> bool {
    !archivo.is_empty()
        && !archivo.starts_with(['-', '.'])
        && archivo.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

/// `None`: no hay versión o no trae ese archivo. `gh` dice «release not found» también
/// cuando la cuenta no ve el repositorio: `acceso` lo distingue.
fn de_version(
    bajado: Result<Vec<u8>, ErrorGitHub>,
    acceso: impl FnOnce() -> Result<(), ErrorGitHub>,
) -> Result<Option<Vec<u8>>, ErrorGitHub> {
    match bajado {
        Ok(bytes) => Ok(Some(bytes)),
        Err(ErrorGitHub::Fallo(t)) if t.starts_with("no assets ") => Ok(None),
        Err(ErrorGitHub::Fallo(t)) if t == "release not found" => match acceso() {
            Ok(()) => Ok(None),
            Err(ErrorGitHub::NoExiste) => Err(ErrorGitHub::SinPermiso),
            Err(error) => Err(error),
        },
        Err(error) => Err(error),
    }
}

fn texto(dato: &Value) -> String {
    dato.as_str().unwrap_or_default().chars().take(TEXTO).collect()
}

/// «2026-12-24T09:05:00Z» a milisegundos Unix.
fn cuando(dato: &Value) -> i64 {
    let leer = || {
        let t = dato.as_str()?;
        let n = |desde: usize, hasta: usize| t.get(desde..hasta)?.parse::<i64>().ok();
        let (a, m, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
        // Días desde 1970, contando los años desde marzo para que febrero quede al final.
        let (a, m) = if m <= 2 { (a - 1, m + 9) } else { (a, m - 3) };
        let dias = 365 * a + a / 4 - a / 100 + a / 400 + (m * 153 + 2) / 5 + d - 719_469;
        Some(((dias * 24 + n(11, 13)?) * 60 + n(14, 16)?) * 60_000 + n(17, 19)? * 1000)
    };
    leer().unwrap_or(0)
}

fn pull_de(dato: &Value) -> Option<Pull> {
    Some(Pull {
        numero: dato["number"].as_u64()?,
        titulo: texto(&dato["title"]),
        autor: texto(&dato["author"]["login"]),
        rama: texto(&dato["headRefName"]),
        commit: texto(&dato["headRefOid"]),
        base: texto(&dato["baseRefName"]),
        estado: match dato["state"].as_str() {
            Some("MERGED") => EstadoPull::Unido,
            Some("CLOSED") => EstadoPull::Cerrado,
            _ => EstadoPull::Abierto,
        },
        ajeno: dato["isCrossRepository"] == true,
        movido: cuando(&dato["updatedAt"]),
        veredicto: veredicto::veredicto(dato, &veredicto::comprobaciones(&dato["statusCheckRollup"])),
    })
}

fn issue_de(dato: &Value) -> Option<Issue> {
    Some(Issue {
        numero: dato["number"].as_u64()?,
        titulo: texto(&dato["title"]),
        autor: texto(&dato["author"]["login"]),
        movido: cuando(&dato["updatedAt"]),
    })
}

fn lista<'a, T: 'a>(dato: &'a Value, leer: impl Fn(&'a Value) -> Option<T> + 'a) -> impl Iterator<Item = T> + 'a {
    dato.as_array().into_iter().flatten().filter_map(leer)
}

fn comentario(dato: &Value) -> Option<Comentario> {
    Some(Comentario {
        autor: texto(&dato["author"]["login"]),
        texto: texto(&dato["body"]),
        cuando: cuando(&dato["createdAt"]),
        clase: ClaseComentario::Comentario,
    })
}

/// Una revisión sin texto ni decisión solo envuelve comentarios en líneas.
fn revision(dato: &Value) -> Option<Comentario> {
    let clase = match dato["state"].as_str() {
        Some("APPROVED") => ClaseComentario::Aprobo,
        Some("CHANGES_REQUESTED") => ClaseComentario::PidioCambios,
        _ => ClaseComentario::Comentario,
    };
    let escrito = texto(&dato["body"]);
    let vale = !escrito.is_empty() || clase != ClaseComentario::Comentario;
    vale.then(|| Comentario {
        autor: texto(&dato["author"]["login"]),
        texto: escrito,
        cuando: cuando(&dato["submittedAt"]),
        clase,
    })
}

fn en_linea(dato: &Value) -> Option<Comentario> {
    let linea = dato["line"].as_u64().or_else(|| dato["original_line"].as_u64());
    Some(Comentario {
        autor: texto(&dato["user"]["login"]),
        texto: texto(&dato["body"]),
        cuando: cuando(&dato["created_at"]),
        clase: ClaseComentario::EnLinea { ruta: texto(&dato["path"]), linea: linea.and_then(|l| l.try_into().ok()) },
    })
}

impl ModuloGitHub {
    pub fn abrir(base: Base, git: Arc<dyn Git>) -> Self {
        Self { base, git, programa: None }
    }

    pub fn con_programa(base: Base, git: Arc<dyn Git>, programa: PathBuf) -> Self {
        Self { base, git, programa: Some(programa) }
    }

    fn encendido(&self) -> Result<(), ErrorGitHub> {
        let ajustes = nucleo::leer_ajustes(&self.base).map_err(|e| ErrorGitHub::Fallo(e.to_string()))?;
        if ajustes.github { Ok(()) } else { Err(ErrorGitHub::Apagado) }
    }

    fn gh(&self) -> Result<PathBuf, ErrorGitHub> {
        self.encendido()?;
        self.programa.clone().or_else(programa::buscar).ok_or(ErrorGitHub::SinPrograma)
    }

    fn nombre(&self, carpeta: &Path) -> Result<String, ErrorGitHub> {
        let url = self.git.remoto(carpeta).map_err(de_git)?;
        url.as_deref().and_then(nombre_de).ok_or(ErrorGitHub::SinRemoto)
    }

    fn json(&self, argumentos: &[&str]) -> Result<Value, ErrorGitHub> {
        programa::json(&self.gh()?, argumentos)
    }

    /// Un archivo de una versión de Malacate. `etiqueta` `None`: la última.
    fn publicado_de_malacate(&self, etiqueta: Option<&str>, archivo: &str) -> Result<Option<Vec<u8>>, ErrorGitHub> {
        let gh = self.gh()?;
        let mut orden = vec!["release", "download"];
        orden.extend(etiqueta);
        orden.extend(["--repo", MALACATE, "--pattern", archivo, "--output", "-"]);
        let bajado = programa::correr_hasta(&gh, &orden, "", LIMITE_BAJADA, TOPE_BAJADA);
        let repo = format!("repos/{MALACATE}");
        de_version(bajado, || programa::correr(&gh, &["api", &repo, "--silent"], "").map(drop))
    }

    /// Las líneas que se agregaron y tienen forma de contraseña, desde donde se separó la copia.
    fn con_secretos(&self, copia: &Path, desde: Option<&str>, cambios: &contratos::git::Cambios) -> Vec<String> {
        let tiene = |c: &&contratos::git::Cambio| {
            let detalle = self.git.detalle(copia, desde, &c.ruta, c.antes.as_deref());
            let Ok(Detalle::Texto(tramos)) = detalle else { return false };
            let nuevas: Vec<&str> =
                tramos.iter().flatten().filter(|l| l.clase == ClaseLinea::Mas).map(|l| l.texto.as_str()).collect();
            let nuevas = nuevas.join("\n");
            nucleo::tapar(&nuevas) != nuevas
        };
        cambios.archivos.iter().take(REVISADOS).filter(tiene).map(|c| c.ruta.clone()).collect()
    }

    fn abierto_de(&self, repo: &str, rama: &str) -> Result<Option<u64>, ErrorGitHub> {
        let cabeza = format!("--head={rama}");
        let orden = ["pr", "list", "--repo", repo, "--state", "open", &cabeza, "--json", "number,isCrossRepository"];
        let dato = self.json(&orden)?;
        Ok(lista(&dato, |p| (p["isCrossRepository"] != true).then(|| p["number"].as_u64())?).next())
    }
}

/// Con esto `gh` le contesta a Git con la sesión de la persona.
fn credencial(gh: &Path) -> Result<String, ErrorGitHub> {
    let programa = gh.to_str().filter(|g| !g.contains(['\'', '\n']));
    let programa = programa.ok_or_else(|| ErrorGitHub::Fallo("gh está en una carpeta con un nombre raro.".into()))?;
    Ok(format!("!'{programa}' auth git-credential"))
}

impl GitHub for ModuloGitHub {
    fn repositorio(&self, carpeta: &Path) -> Result<Repositorio, ErrorGitHub> {
        self.encendido()?;
        let nombre = self.nombre(carpeta)?;
        let campos = "nameWithOwner,visibility,defaultBranchRef,viewerPermission";
        let dato = self.json(&["repo", "view", &nombre, "--json", campos])?;
        Ok(Repositorio {
            // El de verdad: pudo cambiar de dueño o de nombre.
            nombre: nombre_de(&format!("https://github.com/{}", texto(&dato["nameWithOwner"]))).unwrap_or(nombre),
            publico: dato["visibility"] == "PUBLIC",
            principal: texto(&dato["defaultBranchRef"]["name"]),
            puede_publicar: matches!(dato["viewerPermission"].as_str(), Some("ADMIN" | "MAINTAIN" | "WRITE")),
        })
    }

    fn pulls(&self, carpeta: &Path) -> Result<Vec<Pull>, ErrorGitHub> {
        self.encendido()?;
        let repo = self.nombre(carpeta)?;
        let pedir = |estado: &str, cuantos: &str| {
            self.json(&["pr", "list", "--repo", &repo, "--state", estado, "--limit", cuantos, "--json", CAMPOS])
        };
        let (abiertos, cerrados) = (pedir("open", ABIERTOS)?, pedir("closed", CERRADOS)?);
        Ok(lista(&abiertos, pull_de).chain(lista(&cerrados, pull_de)).collect())
    }

    fn pull(&self, carpeta: &Path, numero: u64) -> Result<PullDetalle, ErrorGitHub> {
        self.encendido()?;
        let repo = self.nombre(carpeta)?;
        let campos = format!("{CAMPOS},body,comments,reviews,files,reviewRequests");
        let dato = self.json(&["pr", "view", &numero.to_string(), "--repo", &repo, "--json", &campos])?;
        let lineas = self.json(&["api", &format!("repos/{repo}/pulls/{numero}/comments?per_page=100")])?;
        let mut comentarios: Vec<Comentario> = lista(&dato["comments"], comentario)
            .chain(lista(&dato["reviews"], revision))
            .chain(lista(&lineas, en_linea))
            .collect();
        comentarios.sort_by_key(|c| c.cuando);
        // Los últimos son los que piden algo.
        let sobran = comentarios.len().saturating_sub(COMENTARIOS);
        comentarios.drain(..sobran);
        let mut pull = pull_de(&dato).ok_or(ErrorGitHub::NoExiste)?;
        let mut comprobaciones = veredicto::comprobaciones(&dato["statusCheckRollup"]);
        if pull.estado == EstadoPull::Abierto {
            for (cual, id) in veredicto::trabajos_fallados(&dato["statusCheckRollup"]).into_iter().take(POR_ARRANCAR) {
                // Sin respuesta se queda como fallo, que es lo que dice GitHub.
                let trabajo = self.json(&["api", &format!("repos/{repo}/actions/jobs/{id}")]);
                if trabajo.is_ok_and(|t| veredicto::no_arranco(&t)) {
                    comprobaciones[cual].estado = EstadoComprobacion::NoArranco;
                }
            }
            pull.veredicto = veredicto::veredicto(&dato, &comprobaciones);
        }
        let numero_de = |v: &Value| v.as_u64().and_then(|n| n.try_into().ok()).unwrap_or(0);
        Ok(PullDetalle {
            pull,
            cuerpo: texto(&dato["body"]),
            comprobaciones,
            comentarios,
            archivos: lista(&dato["files"], |f| {
                Some(ArchivoPull {
                    ruta: texto(&f["path"]),
                    mas: numero_de(&f["additions"]),
                    menos: numero_de(&f["deletions"]),
                })
            })
            .collect(),
            revisores: lista(&dato["reviewRequests"], |r| {
                Some(texto(if r["login"].is_string() { &r["login"] } else { &r["name"] }))
            })
            .collect(),
        })
    }

    fn issues(&self, carpeta: &Path) -> Result<Vec<Issue>, ErrorGitHub> {
        self.encendido()?;
        let repo = self.nombre(carpeta)?;
        let campos = "number,title,author,updatedAt";
        let dato =
            self.json(&["issue", "list", "--repo", &repo, "--state", "open", "--limit", ABIERTOS, "--json", campos])?;
        Ok(lista(&dato, issue_de).collect())
    }

    fn issue(&self, carpeta: &Path, numero: u64) -> Result<IssueDetalle, ErrorGitHub> {
        self.encendido()?;
        let repo = self.nombre(carpeta)?;
        let campos = "number,title,author,updatedAt,body,comments";
        let dato = self.json(&["issue", "view", &numero.to_string(), "--repo", &repo, "--json", campos])?;
        let mut comentarios: Vec<Comentario> = lista(&dato["comments"], comentario).collect();
        let sobran = comentarios.len().saturating_sub(COMENTARIOS);
        comentarios.drain(..sobran);
        Ok(IssueDetalle {
            issue: issue_de(&dato).ok_or(ErrorGitHub::NoExiste)?,
            cuerpo: texto(&dato["body"]),
            comentarios,
        })
    }

    fn salida(&self, copia: &Path) -> Result<Salida, ErrorGitHub> {
        self.encendido()?;
        let por_salir = self.git.por_salir(copia).map_err(de_git)?;
        let repositorio = self.repositorio(copia)?;
        let cambios = self.git.cambios(copia, por_salir.desde.as_deref()).map_err(de_git)?;
        Ok(Salida {
            pull: self.abierto_de(&repositorio.nombre, &por_salir.rama)?,
            con_secretos: self.con_secretos(copia, por_salir.desde.as_deref(), &cambios),
            repositorio,
            rama: por_salir.rama,
            commit: por_salir.commit,
            titulos: por_salir.titulos,
            total: por_salir.total,
            sin_guardar: por_salir.sin_guardar,
            cambios,
        })
    }

    fn guardar(&self, copia: &Path, titulo: &str) -> Result<(), ErrorGitHub> {
        self.encendido()?;
        if titulo.trim().is_empty() {
            return Err(ErrorGitHub::TextoVacio);
        }
        self.git.guardar(copia, titulo).map(drop).map_err(de_git)
    }

    fn publicar(&self, copia: &Path, commit: &str, nuevo: Option<NuevoPull>) -> Result<Option<u64>, ErrorGitHub> {
        let gh = self.gh()?;
        if nuevo.as_ref().is_some_and(|n| n.titulo.trim().is_empty()) {
            return Err(ErrorGitHub::TextoVacio);
        }
        let por_salir = self.git.por_salir(copia).map_err(de_git)?;
        if por_salir.sin_guardar > 0 {
            return Err(ErrorGitHub::SinGuardar);
        }
        if por_salir.commit != commit {
            return Err(ErrorGitHub::Cambio);
        }
        let repo = self.repositorio(copia)?;
        if !repo.puede_publicar {
            return Err(ErrorGitHub::SinPermiso);
        }
        let rama = por_salir.rama;
        if rama == repo.principal {
            return Err(ErrorGitHub::RamaPrincipal);
        }
        let envio = Publicacion {
            url: format!("https://github.com/{}.git", repo.nombre),
            commit: commit.into(),
            rama: rama.clone(),
            credencial: credencial(&gh)?,
        };
        self.git.publicar(copia, &envio).map_err(de_git)?;
        let ya = self.abierto_de(&repo.nombre, &rama)?;
        let Some(nuevo) = nuevo.filter(|_| ya.is_none()) else { return Ok(ya) };
        let (cabeza, base) = (format!("--head={rama}"), format!("--base={}", repo.principal));
        let titulo = format!("--title={}", nuevo.titulo.trim());
        let mut orden = vec!["pr", "create", "--repo", &repo.nombre, &cabeza, &base, &titulo, "--body-file", "-"];
        if nuevo.borrador {
            orden.push("--draft");
        }
        let dicho = programa::correr(&gh, &orden, &nuevo.cuerpo)?;
        // Contesta con la dirección: su número va al final.
        Ok(String::from_utf8_lossy(&dicho).trim().rsplit('/').next().and_then(|n| n.parse().ok()))
    }

    fn en_el_servidor(&self, carpeta: &Path, rama: &str) -> Result<Option<String>, ErrorGitHub> {
        self.encendido()?;
        let repo = self.nombre(carpeta)?;
        let letra = |b: u8| match b {
            b if b.is_ascii_alphanumeric() || b"-_./".contains(&b) => char::from(b).to_string(),
            b => format!("%{b:02X}"),
        };
        let rama: String = rama.bytes().map(letra).collect();
        match self.json(&["api", &format!("repos/{repo}/git/ref/heads/{rama}")]) {
            Ok(dato) => Ok(dato["object"]["sha"].as_str().map(String::from)),
            Err(ErrorGitHub::NoExiste) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn traer(&self, carpeta: &Path, numero: u64) -> Result<String, ErrorGitHub> {
        let gh = self.gh()?;
        let repo = self.nombre(carpeta)?;
        let dato = self.json(&["pr", "view", &numero.to_string(), "--repo", &repo, "--json", CAMPOS])?;
        let pull = pull_de(&dato).ok_or(ErrorGitHub::NoExiste)?;
        if pull.ajeno {
            return Err(ErrorGitHub::Ajeno);
        }
        let que = Traida {
            url: format!("https://github.com/{repo}.git"),
            rama: pull.rama,
            commit: pull.commit.clone(),
            credencial: credencial(&gh)?,
        };
        self.git.traer(carpeta, &que).map_err(de_git)?;
        Ok(pull.commit)
    }

    fn comentar(&self, carpeta: &Path, numero: u64, texto: &str) -> Result<(), ErrorGitHub> {
        let gh = self.gh()?;
        if texto.trim().is_empty() {
            return Err(ErrorGitHub::TextoVacio);
        }
        let repo = self.nombre(carpeta)?;
        // Para GitHub, un comentario en un pull request es uno de su issue.
        let orden = ["issue", "comment", &numero.to_string(), "--repo", &repo, "--body-file", "-"];
        programa::correr(&gh, &orden, texto.trim()).map(drop)
    }

    fn pedir_revision(&self, carpeta: &Path, numero: u64, quien: &str) -> Result<(), ErrorGitHub> {
        let gh = self.gh()?;
        let quien = quien.trim().trim_start_matches('@');
        if quien.is_empty() || !quien.chars().all(|c| c.is_ascii_alphanumeric() || "-_/".contains(c)) {
            return Err(ErrorGitHub::NoExiste);
        }
        let repo = self.nombre(carpeta)?;
        let revisor = format!("--add-reviewer={quien}");
        programa::correr(&gh, &["pr", "edit", &numero.to_string(), "--repo", &repo, &revisor], "").map(drop)
    }

    fn unir(&self, carpeta: &Path, numero: u64, commit: &str) -> Result<(), ErrorGitHub> {
        let gh = self.gh()?;
        let detalle = self.pull(carpeta, numero)?.pull;
        if detalle.commit != commit {
            return Err(ErrorGitHub::Cambio);
        }
        if !detalle.veredicto.listo {
            return Err(ErrorGitHub::Fallo("Todavía no está listo para unir.".into()));
        }
        let repo = self.nombre(carpeta)?;
        let numero = numero.to_string();
        let como = self.json(&["repo", "view", &repo, "--json", "mergeCommitAllowed,squashMergeAllowed"])?;
        let modo = match (como["mergeCommitAllowed"] == false, como["squashMergeAllowed"] == false) {
            (false, _) => "--merge",
            (true, false) => "--squash",
            (true, true) => "--rebase",
        };
        let orden = ["pr", "merge", &numero, "--repo", &repo, modo, "--match-head-commit", commit];
        programa::correr(&gh, &orden, "").map(drop)
    }

    fn ultima_version(&self) -> Result<Option<String>, ErrorGitHub> {
        let Some(bytes) = self.publicado_de_malacate(None, "latest.json")? else { return Ok(None) };
        let ilegible = |_| ErrorGitHub::Fallo("GitHub contestó algo que no se entiende.".into());
        String::from_utf8(bytes).map(Some).map_err(ilegible)
    }

    fn catalogo(&self) -> Result<Option<String>, ErrorGitHub> {
        let gh = self.gh()?;
        // En su propia rama: se actualiza sin pasar por `main` ni sacar una versión.
        let ruta = format!("repos/{MALACATE}/contents/catalogo.json?ref=catalogo");
        let bajado = programa::correr(&gh, &["api", &ruta, "-H", "Accept: application/vnd.github.raw+json"], "");
        match bajado {
            Ok(bytes) => String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| ErrorGitHub::Fallo("GitHub contestó algo que no se entiende.".into())),
            Err(ErrorGitHub::NoExiste) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn bajar_de_version(&self, version: &str, archivo: &str) -> Result<Vec<u8>, ErrorGitHub> {
        if !version_valida(version) || !archivo_valido(archivo) {
            return Err(ErrorGitHub::NoExiste);
        }
        self.publicado_de_malacate(Some(&format!("v{version}")), archivo)?.ok_or(ErrorGitHub::NoExiste)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn rf_41_solo_se_entiende_una_direccion_de_github() {
        for url in
            ["https://github.com/ana/tienda.git", "git@github.com:ana/tienda.git", "ssh://git@github.com/ana/tienda"]
        {
            assert_eq!(nombre_de(url).as_deref(), Some("ana/tienda"), "{url}");
        }
        for url in [
            "https://github.com.malo.test/ana/tienda",
            "https://ana:clave@github.com/ana/tienda",
            "https://gitlab.com/ana/tienda",
            "https://github.com/--web/tienda",
            "https://github.com/ana/tienda/../otra",
            "https://github.com/ana/tienda?x=1",
            "/tmp/tienda",
        ] {
            assert_eq!(nombre_de(url), None, "{url}");
        }
    }

    #[test]
    fn rf_85_una_version_o_un_archivo_raros_no_llegan_a_gh() {
        for version in ["0.1.1", "1.0.0-beta.2+7"] {
            assert!(version_valida(version), "{version}");
        }
        for version in ["", "-R", "v1.0.0", "1.0 0", "1/..", "1.*"] {
            assert!(!version_valida(version), "{version}");
        }
        assert!(archivo_valido("Malacate_0.1.1_x64-setup.exe"));
        for archivo in ["", "-x", ".env", "..", "a/b", "a\\b", "*", "a?", "[a]", "a b"] {
            assert!(!archivo_valido(archivo), "{archivo}");
        }
    }

    #[test]
    fn rf_85_sin_version_no_es_lo_mismo_que_sin_permiso() {
        use ErrorGitHub::*;
        let dijo = |t: &str| Err(Fallo(t.into()));
        let ve = || Ok(());
        assert_eq!(de_version(Ok(vec![1]), ve), Ok(Some(vec![1])));
        assert_eq!(de_version(dijo("no assets match the file pattern"), ve), Ok(None));
        assert_eq!(de_version(dijo("no assets to download"), ve), Ok(None));
        assert_eq!(de_version(dijo("release not found"), ve), Ok(None));
        assert_eq!(de_version(dijo("release not found"), || Err(NoExiste)), Err(SinPermiso));
        assert_eq!(de_version(dijo("release not found"), || Err(Tarde)), Err(Tarde));
        assert_eq!(de_version(Err(SinSesion), ve), Err(SinSesion));
        assert_eq!(
            de_version(dijo("error connecting to api.github.com"), ve),
            Err(Fallo("error connecting to api.github.com".into()))
        );
    }

    #[test]
    fn las_fechas_se_leen() {
        assert_eq!(cuando(&json!("1970-01-01T00:00:00Z")), 0);
        assert_eq!(cuando(&json!("2026-12-24T09:05:07Z")), 1_798_103_107_000);
        assert_eq!(cuando(&json!("2024-02-29T23:59:59Z")), 1_709_251_199_000);
        assert_eq!(cuando(&json!("ayer")), 0);
    }
}
