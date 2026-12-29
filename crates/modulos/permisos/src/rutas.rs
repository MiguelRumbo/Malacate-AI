//! Resuelve rutas contra el disco y dice si se pueden tocar.

use crate::DUDOSO;
use nucleo::{es_credencial, es_protegida};
use std::fs::{self, FileType};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

pub const FUERA: &str = "Toca archivos fuera de la carpeta del hilo";
pub const CREDENCIAL: &str = "Puede leer o cambiar contraseñas o llaves guardadas";
pub const PROTEGIDA: &str = "Cambia permisos o automatismos del proyecto";
pub const RUTA_DUDOSA: &str = "No se pudo comprobar qué archivos toca";
pub const DEMASIADO: &str = "Toca demasiados archivos para comprobarlos";

pub type R<T = ()> = Result<T, &'static str>;

/// La copia de trabajo del hilo.
pub struct Carpeta {
    dada: PathBuf,
    pub real: PathBuf,
    /// Lo que se puede leer fuera de ella.
    pub lecturas: Vec<PathBuf>,
}

pub struct Ruta {
    pub real: PathBuf,
    /// Pasó por un enlace simbólico dentro de la carpeta.
    pub por_enlace: bool,
}

impl Carpeta {
    pub fn abrir(dada: &Path) -> R<Self> {
        const GENERAL: &str = "La carpeta del hilo no es la de un proyecto";
        let real = nucleo::ruta_real(dada).map_err(|_| GENERAL)?;
        let casa = std::env::home_dir().ok_or(GENERAL)?;
        let casa = nucleo::ruta_real(&casa).unwrap_or(casa);
        if !dada.is_absolute() || !real.is_dir() || casa.starts_with(&real) {
            return Err(GENERAL);
        }
        Ok(Carpeta { dada: dada.into(), real, lecturas: Vec::new() })
    }

    pub fn leer(&self, base: &Path, ruta: &Path) -> R<Ruta> {
        self.resolver(base, ruta, false)
    }

    /// Como `leer`, y también dentro de lo que la persona adjuntó. Solo para lo que nada más lee.
    pub fn leer_adjunto(&self, base: &Path, ruta: &Path) -> R<Ruta> {
        let fallo = match self.leer(base, ruta) {
            Err(FUERA) if ruta.is_absolute() => FUERA,
            otro => return otro,
        };
        // Resuelto del todo: un enlace puesto dentro no lleva a otro lado.
        let real = nucleo::ruta_real(ruta).map_err(|_| RUTA_DUDOSA)?;
        let relativa = self.lecturas.iter().find_map(|l| real.strip_prefix(l).ok()).ok_or(fallo)?;
        permitida(&nombres(relativa), false)?;
        permitida(&nombres(Path::new(ruta.file_name().unwrap_or_default())), false)?;
        Ok(Ruta { real, por_enlace: false })
    }

    pub fn escribir(&self, base: &Path, ruta: &Path) -> R<Ruta> {
        self.resolver(base, ruta, true)
    }

    fn resolver(&self, base: &Path, ruta: &Path, escribe: bool) -> R<Ruta> {
        let texto = ruta.to_str().ok_or(RUTA_DUDOSA)?;
        if texto.is_empty()
            || texto.trim() != texto
            || texto.len() > 4096
            || texto.starts_with(['~', '$'])
            || texto.starts_with("file:")
            || texto.contains(char::is_control)
        {
            return Err(RUTA_DUDOSA);
        }
        // `/`, o `C:\` en Windows. Vacía si la ruta es relativa.
        let raiz = ruta.ancestors().last().filter(|r| !r.as_os_str().is_empty() && ruta.has_root());
        let (mut real, resto) = if let Ok(r) = ruta.strip_prefix(&self.dada).or_else(|_| ruta.strip_prefix(&self.real))
        {
            (self.real.clone(), r)
        } else if let Some((raiz, r)) = raiz.and_then(|raiz| Some((raiz, ruta.strip_prefix(raiz).ok()?))) {
            (raiz.to_path_buf(), r)
        } else {
            (base.to_path_buf(), ruta)
        };
        let mut por_enlace = false;
        for parte in resto.components() {
            match parte {
                Component::CurDir => {}
                Component::ParentDir => {
                    real.pop();
                }
                Component::Normal(nombre) if cfg!(windows) && con_otro_nombre(&nombre.to_string_lossy()) => {
                    return Err(RUTA_DUDOSA);
                }
                Component::Normal(nombre) => {
                    real.push(nombre);
                    match fs::symlink_metadata(&real) {
                        Ok(m) if m.is_symlink() => {
                            por_enlace = true;
                            real = nucleo::ruta_real(&real).map_err(|_| RUTA_DUDOSA)?;
                        }
                        // `ENV~1` es otro nombre de `.env`; `HEAD~1` no es ningún archivo.
                        Ok(_) if cfg!(windows) && nombre.to_string_lossy().contains('~') => return Err(RUTA_DUDOSA),
                        Ok(_) => {}
                        Err(e) if e.kind() == ErrorKind::NotFound => {}
                        Err(_) => return Err(RUTA_DUDOSA),
                    }
                }
                _ => return Err(RUTA_DUDOSA),
            }
        }
        let relativa = real.strip_prefix(&self.real).map_err(|_| FUERA)?;
        // La ruta escrita también cuenta: `.env` puede ser un enlace a un archivo con otro nombre.
        for nombres in [nombres(resto), nombres(relativa)] {
            permitida(&nombres, escribe)?;
        }
        Ok(Ruta { real, por_enlace })
    }

    /// Los nombres que daría un comodín. Puede dar de más, nunca de menos.
    pub fn expandir(&self, base: &Path, patron: &str, presupuesto: &mut usize) -> R<Vec<String>> {
        let mut hallados = vec![String::new()];
        let partes: Vec<&str> = patron.split('/').collect();
        for (i, parte) in partes.iter().enumerate() {
            let ultima = i + 1 == partes.len();
            let fin = if ultima { "" } else { "/" };
            let (Some(a), Some(b)) = (parte.find(['*', '?', '[']), parte.rfind(['*', '?', '[', ']'])) else {
                for h in &mut hallados {
                    h.push_str(parte);
                    h.push_str(fin);
                }
                continue;
            };
            if parte.contains("**") {
                return Err(RUTA_DUDOSA);
            }
            let (prefijo, sufijo) = (&parte[..a], &parte[b + 1..]);
            let mut nuevos = vec![];
            for h in &hallados {
                let donde = self.leer(base, Path::new(if h.is_empty() { "." } else { h }))?;
                let Ok(entradas) = fs::read_dir(&donde.real) else { continue };
                for entrada in entradas {
                    *presupuesto = presupuesto.checked_sub(1).ok_or(DEMASIADO)?;
                    let entrada = entrada.map_err(|_| RUTA_DUDOSA)?;
                    let nombre = entrada.file_name().into_string().map_err(|_| RUTA_DUDOSA)?;
                    let sirve = ultima || entrada.file_type().is_ok_and(|t| !t.is_file());
                    let oculto = nombre.starts_with('.') && !prefijo.starts_with('.') && !parte.starts_with('[');
                    if sirve && !oculto && nombre.starts_with(prefijo) && nombre.ends_with(sufijo) {
                        nuevos.push(format!("{h}{nombre}{fin}"));
                    }
                }
            }
            hallados = nuevos;
        }
        Ok(hallados)
    }
}

fn nombres(ruta: &Path) -> Vec<String> {
    // En macOS y Windows `.GIT` y `.git` son la misma carpeta.
    ruta.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect()
}

/// Windows abre `.env` también como `.env.` o `.env::$DATA`: así se escaparía de la lista de llaves.
fn con_otro_nombre(nombre: &str) -> bool {
    nombre.contains(':') || (nombre.ends_with(['.', ' ']) && nombre.contains(|c| c != '.'))
}

fn permitida(nombres: &[String], escribe: bool) -> R {
    let pareja = |a: &str, b: &str| nombres.windows(2).any(|p| p[0] == a && p[1] == b);
    if escribe {
        // Una carpeta con `HEAD` y `config` es un repositorio, y su configuración ejecuta programas.
        if es_protegida(&nombres.iter().collect::<std::path::PathBuf>()) || nombres.last().is_some_and(|n| n == "head")
        {
            return Err(PROTEGIDA);
        }
    }
    // `.git/config`, también el de un submódulo, puede guardar un token en la dirección del remoto.
    let en_git_config = nombres.iter().any(|n| n == ".git") && nombres.last().is_some_and(|n| n == "config");
    if nombres.iter().any(|n| es_credencial(n)) || en_git_config || pareja(".docker", "config.json") {
        return Err(CREDENCIAL);
    }
    Ok(())
}

/// Visita todo lo que hay bajo `desde`, sin seguir enlaces. `ver` dice si entra en cada carpeta.
pub fn recorrer(desde: &Path, presupuesto: &mut usize, ver: &mut dyn FnMut(&Path, FileType) -> R<bool>) -> R {
    let mut pendientes = vec![desde.to_path_buf()];
    while let Some(carpeta) = pendientes.pop() {
        for entrada in fs::read_dir(&carpeta).map_err(|_| RUTA_DUDOSA)? {
            *presupuesto = presupuesto.checked_sub(1).ok_or(DEMASIADO)?;
            let entrada = entrada.map_err(|_| RUTA_DUDOSA)?;
            let tipo = entrada.file_type().map_err(|_| RUTA_DUDOSA)?;
            let ruta = entrada.path();
            if ver(ruta.strip_prefix(desde).map_err(|_| DUDOSO)?, tipo)? && tipo.is_dir() {
                pendientes.push(ruta);
            }
        }
    }
    Ok(())
}

/// Qué archivos de una carpeta alcanza una lectura.
#[derive(Default)]
pub struct Alcanza<'a> {
    pub ocultos: bool,
    pub sigue_enlaces: bool,
    /// Terminaciones a las que se limita. Vacío: todas.
    pub finales: Vec<&'a str>,
}

/// La dirección de un remoto puede llevar el token dentro.
fn guarda_token(config: &Path) -> bool {
    let Ok(texto) = fs::read(config) else { return true };
    let texto = String::from_utf8_lossy(&texto).to_lowercase();
    let mut partes = texto.split("://");
    let mut esquema = partes.next().unwrap_or_default();
    texto.contains("extraheader")
        || partes.any(|resto| {
            let usuario = resto.split(['/', '\n']).next().and_then(|r| r.rsplit_once('@')).map(|(u, _)| u);
            let secreto = usuario.is_some_and(|u| !esquema.ends_with("ssh") || u.contains(':'));
            esquema = resto;
            secreto
        })
}

/// Mira la configuración del repositorio de esa carpeta, también si es la copia de un hilo. Si no la encuentra, sí.
pub fn remoto_con_token(carpeta: &Path) -> bool {
    let Some(mut git) = carpeta.ancestors().map(|c| c.join(".git")).find(|g| g.exists()) else { return true };
    if git.is_file() {
        let texto = fs::read_to_string(&git).unwrap_or_default();
        let Some(suya) = texto.strip_prefix("gitdir: ") else { return true };
        git = git.with_file_name("").join(suya.trim());
        if let Ok(comun) = fs::read_to_string(git.join("commondir")) {
            git = git.join(comun.trim());
        }
    }
    guarda_token(&git.join("config"))
}

/// Falla si leer todo lo que hay bajo `desde` alcanza una credencial.
pub fn sin_credenciales(desde: &Path, que: &Alcanza, presupuesto: &mut usize) -> R {
    if !desde.is_dir() {
        return Ok(());
    }
    recorrer(desde, presupuesto, &mut |ruta, tipo| {
        let nombre = ruta.file_name().unwrap_or_default().to_string_lossy();
        if nombre.starts_with('.') && !que.ocultos {
            return Ok(false);
        }
        let incluida = tipo.is_dir() || que.finales.is_empty() || que.finales.iter().any(|f| nombre.ends_with(f));
        if incluida && es_credencial(&nombre) {
            return Err(CREDENCIAL);
        }
        if que.sigue_enlaces && tipo.is_symlink() {
            return Err(FUERA);
        }
        let completa = desde.join(ruta);
        let en_git = completa.components().any(|c| c.as_os_str() == ".git");
        if incluida && en_git && nombre == "config" && tipo.is_file() && guarda_token(&completa) {
            return Err(CREDENCIAL);
        }
        // Lo de terceros trae llaves de ejemplo, no las de la persona: ahí solo se mira la entrada.
        if tipo.is_dir() && ["node_modules", "target", ".venv"].contains(&&*nombre) {
            for entrada in fs::read_dir(&completa).map_err(|_| RUTA_DUDOSA)?.flatten() {
                let dentro = entrada.file_name().to_string_lossy().into_owned();
                let busca = que.finales.is_empty() || que.finales.iter().any(|f| dentro.ends_with(f));
                if busca && dentro.starts_with(".env") && es_credencial(&dentro) {
                    return Err(CREDENCIAL);
                }
            }
            return Ok(false);
        }
        Ok(!(en_git && nombre == "objects"))
    })
}
