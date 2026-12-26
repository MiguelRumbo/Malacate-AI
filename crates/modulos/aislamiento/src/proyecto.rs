//! Qué hay en un proyecto que no conviene que una IA vea o cambie. Vale en cualquier sistema.

use nucleo::{es_credencial, es_protegida};
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Un proyecto mayor no se puede revisar entero, y entonces no se abre.
const ENTRADAS_MAXIMAS: usize = 1_000_000;

/// En una copia (worktree), `.git` es un archivo que apunta al repositorio principal. Devuelve ese repositorio y, dentro
/// de él, lo que es de esta copia.
pub fn git_comun(carpeta: &Path) -> Option<(PathBuf, PathBuf)> {
    let texto = fs::read_to_string(carpeta.join(".git")).ok()?;
    let propia = nucleo::ruta_real(carpeta.join(texto.strip_prefix("gitdir:")?.trim())).ok()?;
    // Un repositorio ajeno podría apuntar a cualquier carpeta; Git anota en ambos lados.
    let vuelta = fs::read_to_string(propia.join("gitdir")).ok()?;
    if nucleo::ruta_real(Path::new(vuelta.trim())).ok()? != carpeta.join(".git") {
        return None;
    }
    let comun = fs::read_to_string(propia.join("commondir")).ok()?;
    let comun = nucleo::ruta_real(propia.join(comun.trim())).ok()?;
    // Las dos anotaciones las puede escribir la IA dentro del proyecto; esta carpeta, no.
    (propia.parent() == Some(&comun.join("worktrees")) && !propia.starts_with(carpeta)).then_some((comun, propia))
}

#[cfg(target_os = "linux")]
/// Las configuraciones de un repositorio y de sus submódulos.
pub fn configuraciones(git: &Path) -> Vec<PathBuf> {
    let (mut halladas, mut pendientes) = (Vec::new(), vec![git.to_path_buf()]);
    while let Some(actual) = pendientes.pop() {
        for entrada in fs::read_dir(&actual).into_iter().flatten().flatten() {
            let (nombre, ruta) = (entrada.file_name(), entrada.path());
            if ruta.is_file() && (nombre == "config" || nombre == "config.worktree") {
                halladas.push(ruta);
            } else if entrada.file_type().is_ok_and(|t| t.is_dir())
                && !["objects", "refs", "logs", "hooks", "lfs"].iter().any(|n| nombre == *n)
            {
                pendientes.push(ruta);
            }
        }
    }
    halladas
}

#[cfg(target_os = "linux")]
/// Quita de una configuración de Git la contraseña de las direcciones y los encabezados con llave.
pub fn sin_llaves(texto: &str) -> String {
    let mut limpio = String::new();
    for linea in texto.split_inclusive('\n') {
        if linea.to_lowercase().contains("extraheader") {
            continue;
        }
        let mut resto = linea;
        while let Some(i) = resto.find("://") {
            let (antes, despues) = resto.split_at(i + 3);
            limpio.push_str(antes);
            let servidor = despues.find(['/', '"', ' ', '\n']).unwrap_or(despues.len());
            resto = despues[..servidor].rfind('@').map_or(despues, |arroba| &despues[arroba + 1..]);
        }
        limpio.push_str(resto);
    }
    limpio
}

/// Con su identidad: se puede mover la carpeta de arriba y poner otro archivo en la misma ruta.
pub type Delicado = (PathBuf, u64);

#[cfg(unix)]
fn identidad(datos: &fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::ino(datos)
}
#[cfg(not(unix))]
fn identidad(_: &fs::Metadata) -> u64 {
    0
}

#[derive(Default)]
pub struct Hallado {
    pub protegidas: BTreeSet<Delicado>,
    pub credenciales: BTreeSet<PathBuf>,
}

/// `None` si el proyecto no se pudo revisar completo. `a_la_vista`: relativas a la carpeta, no se tapan.
pub fn revisar(carpeta: &Path, a_la_vista: &[PathBuf]) -> Option<Hallado> {
    let mut hallado = Hallado::default();
    // El segundo dato: si ahí solo se buscan llaves, porque ya está protegida o es de terceros.
    let mut pendientes = vec![(carpeta.to_path_buf(), false)];
    let mut vistas = 0;
    while let Some((actual, solo_llaves)) = pendientes.pop() {
        let entradas = match fs::read_dir(&actual) {
            Err(e) if e.kind() == ErrorKind::PermissionDenied && actual != carpeta => {
                hallado.protegidas.insert((actual.clone(), identidad(&actual.metadata().ok()?)));
                hallado.credenciales.insert(actual);
                continue;
            }
            otro => otro.ok()?,
        };
        for entrada in entradas {
            let entrada = entrada.ok()?;
            vistas += 1;
            if vistas > ENTRADAS_MAXIMAS {
                return None;
            }
            let (ruta, tipo) = (entrada.path(), entrada.file_type().ok()?);
            let nombre = entrada.file_name().to_string_lossy().to_lowercase();
            // Con `HEAD` y `config`, Git trata cualquier carpeta como un repositorio y obedece esa configuración.
            let protegida = !solo_llaves
                && (es_protegida(ruta.strip_prefix(carpeta).ok()?)
                    || nombre == "config" && actual.join("HEAD").exists());
            let a_la_vista = a_la_vista.iter().any(|v| ruta.strip_prefix(carpeta).is_ok_and(|r| r == v));
            let credencial = !protegida && !a_la_vista && es_credencial(&nombre);
            if tipo.is_symlink() {
                // Un enlace no se puede montar: se vigila, y se protege su destino si está en el proyecto.
                let destino = nucleo::ruta_real(&ruta).ok().filter(|d| d.starts_with(carpeta) && d != carpeta);
                if protegida {
                    hallado.protegidas.insert((ruta, identidad(&entrada.metadata().ok()?)));
                    if let Some(destino) = destino {
                        let datos = destino.metadata().ok()?;
                        hallado.protegidas.insert((destino, identidad(&datos)));
                    }
                } else if credencial {
                    hallado.credenciales.extend(destino);
                }
                continue;
            }
            if credencial {
                hallado.credenciales.insert(ruta);
                continue;
            }
            // En `.git` hay ramas con cualquier nombre; sus llaves están en su configuración.
            if tipo.is_dir() && nombre != ".git" {
                let ajena = ["node_modules", "target"].contains(&nombre.as_str());
                pendientes.push((ruta.clone(), solo_llaves || protegida || ajena));
            }
            if protegida {
                hallado.protegidas.insert((ruta, identidad(&entrada.metadata().ok()?)));
            }
        }
    }
    Some(hallado)
}

#[cfg(any(target_os = "linux", windows))]
/// Lo que cambia a quién obedece un repositorio, si está. En el principal ninguno es normal; `config.worktree` puede
/// estar en una copia.
pub fn desvios(repositorios: &[PathBuf]) -> BTreeSet<PathBuf> {
    let de_uno = |git: &PathBuf| {
        let copias = fs::read_dir(git.join("worktrees")).into_iter().flatten().flatten().map(|c| c.path());
        let suyos = ["commondir", "gitdir", "config.worktree"].map(|n| git.join(n));
        suyos
            .into_iter()
            .chain(copias.map(|c| c.join("config.worktree")))
            .filter(|r| r.symlink_metadata().is_ok())
            .collect::<Vec<_>>()
    };
    repositorios.iter().flat_map(de_uno).collect()
}

#[cfg(any(target_os = "linux", windows))]
/// Los que no estaban al empezar se apartan: con uno, el siguiente `git` de la persona podría lanzar un programa.
pub fn apartar(repositorios: &[PathBuf], antes: &BTreeSet<PathBuf>) -> Option<String> {
    let nuevos = desvios(repositorios);
    let mover = |ruta: &PathBuf| {
        let destino = PathBuf::from(format!("{}.apartado-{}", ruta.display(), nucleo::ahora()));
        fs::rename(ruta, &destino).is_ok().then(|| destino.display().to_string())
    };
    let apartados: Vec<String> = nuevos.difference(antes).filter_map(mover).collect();
    (!apartados.is_empty()).then(|| {
        format!(
            "La IA dejó en Git algo que podría lanzar programas. Quedó apartado y sin efecto: {}",
            apartados.join(", ")
        )
    })
}

/// Un repositorio que nació en el turno y ya trae con qué lanzar programas.
pub fn repositorios_con_trampa(antes: &BTreeSet<Delicado>, ahora: &BTreeSet<Delicado>) -> Vec<PathBuf> {
    const LANZAN: &[&str] = &[
        "fsmonitor",
        "hookspath",
        "sshcommand",
        "pager",
        "editor",
        "program",
        "external",
        "helper",
        "filter",
        "alias",
        "include",
        "textconv",
        "driver",
        "worktreeconfig",
    ];
    // Un `.git` que es archivo manda a otra carpeta, y esa es la que Git obedece.
    let de_verdad = |git: &Path| {
        let texto = fs::read_to_string(git).unwrap_or_default();
        texto.strip_prefix("gitdir:").map_or(git.into(), |a| git.with_file_name(a.trim()))
    };
    let nuevos = ahora.difference(antes).map(|(p, _)| p).filter(|p| p.ends_with(".git"));
    nuevos
        .filter(|git| {
            let git = de_verdad(git);
            let ganchos = fs::read_dir(git.join("hooks")).into_iter().flatten().flatten();
            let gancho = ganchos.into_iter().any(|g| !g.file_name().to_string_lossy().ends_with(".sample"));
            let config = fs::read_to_string(git.join("config")).unwrap_or_default().to_lowercase();
            gancho || LANZAN.iter().any(|l| config.contains(l))
        })
        .cloned()
        .collect()
}
