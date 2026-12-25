//! Revisa lo que la persona escribe: una carpeta de más abriría justo lo que se quiere cerrar.

use contratos::aislamiento::{ErrorAislamiento, Restricciones};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

const CUANTOS: usize = 100;
/// Donde otros programas guardan sus claves, desde la carpeta personal.
const LLAVES: &[&str] = &[
    ".ssh",
    ".aws",
    ".azure",
    ".gnupg",
    ".kube",
    ".docker",
    ".password-store",
    ".claude",
    ".claude.json",
    ".codex",
    ".gemini",
    ".mozilla",
    ".config/gcloud",
    ".config/gh",
    ".config/google-chrome",
    ".config/chromium",
    ".config/op",
    ".local/share/keyrings",
    "appdata/roaming/microsoft/credentials",
    "appdata/local/microsoft/credentials",
    "appdata/roaming/gcloud",
    "appdata/roaming/github cli",
];
/// Las pone el encierro: dejarlas pasar lo rompería, o llevaría afuera.
const DEL_ENCIERRO: &[&str] = &[
    "HOME",
    "PATH",
    "USERPROFILE",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "DBUS_SESSION_BUS_ADDRESS",
    "XDG_RUNTIME_DIR",
    "SSH_AUTH_SOCK",
    "DOCKER_HOST",
    "NODE_USE_ENV_PROXY",
    "CLAUDE_CONFIG_DIR",
    "CODEX_HOME",
];

fn mala(ruta: &Path, por_que: &str) -> ErrorAislamiento {
    ErrorAislamiento::RutaInvalida(format!("{} {por_que}", ruta.display()))
}

/// La ruta de verdad, si abrirla no abre también algo delicado.
pub fn de_fuera(ruta: &Path, escribe: bool, casa: &Path, datos: &Path) -> Result<PathBuf, ErrorAislamiento> {
    if !ruta.is_absolute() {
        return Err(mala(ruta, "no es una ruta completa"));
    }
    let real = nucleo::ruta_real(ruta).map_err(|_| mala(ruta, "no existe"))?;
    let casa = nucleo::ruta_real(casa).unwrap_or(casa.into());
    let datos = nucleo::ruta_real(datos).unwrap_or(datos.into());
    if real.parent().is_none() || casa.starts_with(&real) {
        return Err(mala(ruta, "contiene tu carpeta personal entera"));
    }
    if datos.starts_with(&real) || real.starts_with(&datos) {
        return Err(mala(ruta, "es donde Malacate guarda sus datos"));
    }
    if !real.is_dir() && !real.is_file() {
        return Err(mala(ruta, "no es una carpeta ni un archivo: podría ser la conexión con otro programa"));
    }
    if let Ok(dentro) = real.strip_prefix(&casa) {
        let dentro = PathBuf::from(dentro.to_string_lossy().replace('\\', "/").to_lowercase());
        if LLAVES.iter().map(Path::new).any(|l| dentro.starts_with(l) || l.starts_with(&dentro)) {
            return Err(mala(ruta, "es donde otros programas guardan tus claves"));
        }
        let oculta = dentro.components().next().is_some_and(|c| {
            let nombre = c.as_os_str().to_string_lossy();
            nombre.starts_with('.') || nombre == "appdata"
        });
        if escribe && oculta {
            return Err(mala(
                ruta,
                "guarda la configuración de otros programas: desde ahí se podría salir del bloqueo",
            ));
        }
    }
    let del_sistema = ["proc", "dev", "run", "sys", "var/run", "boot", "root"];
    let de_programas = ["bin", "sbin", "lib", "lib64", "usr", "etc", "opt"];
    let raiz = |nombres: &[&str]| cfg!(unix) && nombres.iter().any(|n| real.starts_with(Path::new("/").join(n)));
    if raiz(&del_sistema) && !real.starts_with(&casa) || escribe && raiz(&de_programas) {
        return Err(mala(ruta, "es del sistema"));
    }
    if real.is_file() && real.file_name().is_some_and(|n| nucleo::es_credencial(&n.to_string_lossy())) {
        return Err(mala(ruta, "parece llevar claves"));
    }
    Ok(real)
}

fn sitio(dicho: &str) -> Result<String, ErrorAislamiento> {
    let malo = || ErrorAislamiento::SitioInvalido(dicho.chars().take(200).collect());
    let limpio = dicho.trim().to_lowercase();
    let limpio = limpio.split_once("://").map_or(limpio.as_str(), |(_, resto)| resto);
    let limpio = limpio.split(['/', '?', '#']).next().unwrap_or_default();
    let limpio = limpio.strip_prefix('*').unwrap_or(limpio);
    let nombre = limpio.strip_prefix('.').unwrap_or(limpio);
    let parte_buena = |p: &str| {
        !p.is_empty()
            && p.len() <= 63
            && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            && !p.starts_with('-')
    };
    let numerica = nombre.chars().all(|c| c.is_ascii_digit() || c == '.');
    if numerica || nombre.len() > 253 || !nombre.contains('.') || !nombre.split('.').all(parte_buena) {
        return Err(malo());
    }
    Ok(limpio.into())
}

fn variable(dicha: &str) -> Result<String, ErrorAislamiento> {
    let nombre = dicha.trim();
    let bueno = nombre.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && nombre.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && nombre.len() <= 100;
    let suya = nombre.to_uppercase();
    if !bueno || nucleo::tapar(nombre) != nombre {
        // Lo de después del igual puede ser la clave: no se repite.
        let antes = nombre.split('=').next().unwrap_or_default().chars().take(40).collect();
        return Err(ErrorAislamiento::VariableInvalida(antes));
    }
    if DEL_ENCIERRO.contains(&suya.as_str()) || suya.starts_with("LD_") || suya.starts_with("DYLD_") {
        return Err(ErrorAislamiento::VariableInvalida(format!("{nombre} la pone Malacate")));
    }
    Ok(nombre.into())
}

fn del_proyecto(ruta: &Path) -> Result<PathBuf, ErrorAislamiento> {
    let normales = ruta.components().all(|c| matches!(c, Component::Normal(n) if n != OsStr::new("")));
    if normales && ruta.components().next().is_some() { Ok(ruta.into()) } else { Err(mala(ruta, "no es del proyecto")) }
}

fn sin_repetir<T: Ord + Clone>(lista: Vec<T>) -> Vec<T> {
    let mut vistas = BTreeSet::new();
    lista.into_iter().filter(|x| vistas.insert(x.clone())).take(CUANTOS).collect()
}

pub fn limpias(r: Restricciones, casa: &Path, datos: &Path) -> Result<Restricciones, ErrorAislamiento> {
    let rutas = |lista: Vec<PathBuf>, escribe| {
        lista.iter().map(|ruta| de_fuera(ruta, escribe, casa, datos)).collect::<Result<Vec<_>, _>>().map(sin_repetir)
    };
    let sitios = r.sitios.iter().filter(|s| !s.trim().is_empty()).map(|s| sitio(s)).collect::<Result<Vec<_>, _>>()?;
    let variables = r.variables.iter().filter(|v| !v.trim().is_empty()).map(|v| variable(v));
    Ok(Restricciones {
        nivel: r.nivel,
        leer: rutas(r.leer, false)?,
        escribir: rutas(r.escribir, true)?,
        sitios: sin_repetir(sitios),
        puertos: sin_repetir(r.puertos.into_iter().filter(|p| *p != 0).collect()),
        variables: sin_repetir(variables.collect::<Result<Vec<_>, _>>()?),
        a_la_vista: sin_repetir(r.a_la_vista.iter().map(|v| del_proyecto(v)).collect::<Result<Vec<_>, _>>()?),
        conectores_libres: sin_repetir(r.conectores_libres),
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::fs;

    #[test]
    fn rf_90_no_se_puede_abrir_de_mas_por_error() {
        let raiz = tempfile::tempdir().unwrap();
        let (casa, datos) = (raiz.path().join("casa"), raiz.path().join("casa/.local/share/malacate"));
        for c in [".aws", ".config/gcloud", ".local/bin", "docs", ".cache/x"] {
            fs::create_dir_all(casa.join(c)).unwrap();
        }
        fs::create_dir_all(&datos).unwrap();
        fs::write(casa.join("docs/id_rsa"), "x").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(casa.join(".aws"), casa.join("docs/inocente")).unwrap();
        let abre = |ruta: &str, escribe| de_fuera(&casa.join(ruta), escribe, &casa, &datos).is_ok();
        assert!(abre("docs", true) && abre("docs", false) && abre(".cache/x", false) && abre(".local/bin", false));
        for cerrada in
            ["", ".aws", ".config", ".config/gcloud", ".local", ".local/share/malacate", "docs/id_rsa", "nada"]
        {
            assert!(!abre(cerrada, false), "{cerrada}");
        }
        #[cfg(unix)]
        assert!(!abre("docs/inocente", false));
        assert!(!abre(".local/bin", true) && !abre(".cache/x", true));
        for cerrada in ["/", "/proc", "/dev/shm", "relativa"] {
            assert!(de_fuera(Path::new(cerrada), false, &casa, &datos).is_err(), "{cerrada}");
        }
    }

    #[test]
    fn rf_90_los_sitios_y_las_variables_se_entienden_o_se_rechazan() {
        assert_eq!(sitio(" https://API.ejemplo.com/v1?x=1 ").unwrap(), "api.ejemplo.com");
        assert_eq!(sitio("*.ejemplo.com").unwrap(), ".ejemplo.com");
        for malo in ["localhost", "127.0.0.1", "169.254.169.254", "a b.com", "*", ".", "-a.com", "a..com"] {
            assert!(sitio(malo).is_err(), "{malo}");
        }
        assert_eq!(variable(" MI_URL ").unwrap(), "MI_URL");
        for mala in ["HOME", "ld_preload", "https_proxy", "A-B", "", "CLAVE=secreto", "DOCKER_HOST"] {
            assert!(variable(mala).is_err(), "{mala}");
        }
        assert!(!format!("{:?}", variable("CLAVE=secreto")).contains("secreto"));
        assert!(del_proyecto(Path::new("a/.env")).is_ok());
        assert!(del_proyecto(Path::new("../.env")).is_err() && del_proyecto(Path::new("/a/.env")).is_err());
    }
}
