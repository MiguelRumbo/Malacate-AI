//! Manda un trabajo a la nube de una IA con su propia CLI, en una terminal a la vista. Ver el ADR 0035.

use contratos::avisos::Aviso;
use contratos::git::Git;
use contratos::github::{ErrorGitHub, GitHub, Salida};
use contratos::motores::Ia;
use contratos::nube::*;
use contratos::terminal::{ErrorTerminal, Orden, Tamano, Terminales};
use nucleo::rusqlite::{self, OptionalExtension, Row};
use nucleo::{Avisos, Base, ErrorBase, ahora, leer_ajustes};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

const PASOS: &[&str] = &["CREATE TABLE nube_permitidas (
    proyecto INTEGER NOT NULL,
    ia TEXT NOT NULL,
    PRIMARY KEY (proyecto, ia)
);
CREATE TABLE nube_mandados (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    hilo INTEGER NOT NULL,
    ia TEXT NOT NULL,
    encargo TEXT NOT NULL,
    rama TEXT NOT NULL,
    enlace TEXT,
    cuando INTEGER NOT NULL
)"];

const ENCARGO: usize = 20_000;
/// Las que reciben un encargo desde fuera de su propia pantalla.
const RECIBEN: [Ia; 2] = [Ia::Claude, Ia::Codex];
/// Donde cada una enseña sus sesiones. Un enlace a otra parte no se guarda.
const SITIOS: [&str; 2] = ["https://claude.ai/code/", "https://chatgpt.com/codex/"];

/// La copia de un hilo de ese proyecto. `None`: no es suyo o no tiene.
pub type Donde = dyn Fn(i64, i64) -> Option<PathBuf> + Send + Sync;
/// El programa de esa IA, con lo que va antes de sus argumentos. `None`: no está.
pub type Programa = dyn Fn(Ia) -> Option<(PathBuf, Vec<String>)> + Send + Sync;

pub struct Piezas {
    pub git: Arc<dyn Git>,
    pub github: Arc<dyn GitHub>,
    pub terminal: Arc<dyn Terminales>,
    pub donde: Box<Donde>,
    pub programa: Box<Programa>,
}

pub struct ModuloNube {
    base: Base,
    avisos: Avisos,
    piezas: Piezas,
    /// Una copia suelta por hilo, mientras la CLI la necesita.
    copias: PathBuf,
}

fn de_base(error: ErrorBase) -> ErrorNube {
    ErrorNube::Fallo(error.to_string())
}

fn de_github(error: ErrorGitHub) -> ErrorNube {
    match error {
        ErrorGitHub::Git(motivo) | ErrorGitHub::Fallo(motivo) => ErrorNube::Fallo(motivo),
        ErrorGitHub::Apagado => ErrorNube::Fallo("GitHub está apagado en Ajustes.".into()),
        ErrorGitHub::SinPrograma => ErrorNube::Fallo("Falta el programa de GitHub, gh.".into()),
        ErrorGitHub::SinSesion => ErrorNube::Fallo("Falta iniciar sesión en gh.".into()),
        ErrorGitHub::SinRemoto => ErrorNube::Fallo("Este proyecto no está en github.com.".into()),
        _ => ErrorNube::Fallo("GitHub no lo encuentra, o tardó demasiado.".into()),
    }
}

fn nombre(ia: Ia) -> String {
    serde_json::to_string(&ia).unwrap_or_default()
}

/// Lo que recibe la CLI. El encargo es un solo argumento: ninguna consola lo interpreta.
pub fn argumentos(ia: Ia, encargo: &str) -> Vec<String> {
    // Una palabra suelta podría leerse como una opción o como una sesión que ya existe.
    let suelto = encargo.starts_with('-') || !encargo.contains(char::is_whitespace);
    let encargo = if suelto { format!("Encargo: {encargo}") } else { encargo.to_string() };
    match ia {
        Ia::Codex => vec!["exec".into(), "--cloud".into(), encargo],
        _ => vec!["--cloud".into(), encargo],
    }
}

/// El primer enlace a una sesión, en lo que escribió la CLI. `None` también si todavía está a medias.
pub fn enlace(dicho: &str) -> Option<String> {
    let dicho = sin_adornos(dicho);
    SITIOS.iter().find_map(|sitio| {
        dicho.match_indices(sitio).find_map(|(i, _)| {
            let resto = &dicho[i + sitio.len()..];
            let largo = resto.find(|c: char| !(c.is_ascii_alphanumeric() || "-_/".contains(c)))?;
            (8..=200).contains(&largo).then(|| format!("{sitio}{}", &resto[..largo]))
        })
    })
}

/// Sin los códigos de color ni los enlaces escondidos de una terminal.
fn sin_adornos(texto: &str) -> String {
    let (mut limpio, mut letras) = (String::new(), texto.chars().peekable());
    while let Some(c) = letras.next() {
        if c != '\u{1b}' {
            limpio.push(c);
            continue;
        }
        match letras.next() {
            Some('[') => {
                letras.find(|c| ('@'..='~').contains(c));
            }
            Some(']') => while letras.next().is_some_and(|c| c != '\u{7}' && c != '\u{1b}') {},
            _ => {}
        }
    }
    limpio
}

fn leer(f: &Row) -> rusqlite::Result<Mandado> {
    let ia: String = f.get(2)?;
    Ok(Mandado {
        id: f.get(0)?,
        hilo: f.get(1)?,
        ia: serde_json::from_str(&ia).unwrap_or(Ia::Claude),
        encargo: f.get(3)?,
        rama: f.get(4)?,
        enlace: f.get(5)?,
        cuando: f.get(6)?,
    })
}

const COLUMNAS: &str = "id, hilo, ia, encargo, rama, enlace, cuando";

impl ModuloNube {
    pub fn abrir(base: Base, avisos: Avisos, datos: &Path, piezas: Piezas) -> Result<Self, ErrorNube> {
        base.migrar("nube", PASOS).map_err(de_base)?;
        let copias = datos.join("nube");
        // De la vez anterior: ninguna CLI las usa ya.
        let _ = std::fs::remove_dir_all(&copias);
        Ok(Self { base, avisos, piezas, copias })
    }

    fn encendida(&self) -> Result<(), ErrorNube> {
        leer_ajustes(&self.base).is_ok_and(|a| a.nube).then_some(()).ok_or(ErrorNube::Apagada)
    }

    fn permitidas(&self, proyecto: i64) -> Result<Vec<Ia>, ErrorNube> {
        let suyas: Vec<String> = self
            .base
            .con(|c| {
                c.prepare("SELECT ia FROM nube_permitidas WHERE proyecto = ?1")?
                    .query_map([proyecto], |f| f.get(0))?
                    .collect()
            })
            .map_err(de_base)?;
        Ok(RECIBEN.into_iter().filter(|ia| suyas.contains(&nombre(*ia))).collect())
    }

    /// Lo que hay en esa copia, si GitHub ya lo tiene igual.
    fn publicado(&self, copia: &Path) -> Result<Salida, ErrorNube> {
        let salida = self.piezas.github.salida(copia).map_err(de_github)?;
        let alla = self.piezas.github.en_el_servidor(copia, &salida.rama).map_err(de_github)?;
        if alla.as_deref() != Some(&salida.commit) { Err(ErrorNube::SinPublicar) } else { Ok(salida) }
    }

    fn uno(&self, id: i64) -> Result<Mandado, ErrorNube> {
        let pedido = format!("SELECT {COLUMNAS} FROM nube_mandados WHERE id = ?1");
        let hallado = self.base.con(|c| c.query_row(&pedido, [id], leer).optional()).map_err(de_base)?;
        hallado.ok_or(ErrorNube::NoExiste)
    }

    /// Lee lo que dice la CLI para encontrar dónde ver la sesión, y al terminar borra la copia suelta.
    fn seguir(&self, id: i64, proyecto: i64, hilo: i64, carpeta: PathBuf) {
        let (terminal, base, avisos) = (self.piezas.terminal.clone(), self.base.clone(), self.avisos.clone());
        thread::spawn(move || {
            let (mut desde, mut dicho, mut hallado) = (0, String::new(), false);
            while let Ok(tramo) = terminal.leer(hilo, desde) {
                desde = tramo.hasta;
                if !hallado {
                    dicho.push_str(&tramo.texto);
                }
                if tramo.fin {
                    // Pudo ser lo último que escribió.
                    dicho.push('\n');
                }
                if let Some(enlace) = (!hallado).then(|| enlace(&dicho)).flatten() {
                    let poner = "UPDATE nube_mandados SET enlace = ?2 WHERE id = ?1";
                    let _ = base.con(|c| c.execute(poner, (id, enlace)).map(drop));
                    avisos.publicar(Aviso::Nube { proyecto });
                    (hallado, dicho) = (true, String::new());
                }
                if tramo.fin {
                    break;
                }
                let sobra = dicho.len().saturating_sub(64 * 1024);
                let corte = (sobra..dicho.len()).find(|i| dicho.is_char_boundary(*i)).unwrap_or(0);
                dicho.drain(..corte);
            }
            let _ = std::fs::remove_dir_all(carpeta);
        });
    }
}

impl Nube for ModuloNube {
    fn revisar(&self, proyecto: i64, hilo: i64) -> Result<PorMandar, ErrorNube> {
        self.encendida()?;
        let copia = (self.piezas.donde)(proyecto, hilo).ok_or(ErrorNube::NoExiste)?;
        let salida = self.publicado(&copia)?;
        Ok(PorMandar {
            repositorio: salida.repositorio.nombre,
            publico: salida.repositorio.publico,
            rama: salida.rama,
            commit: salida.commit,
            sin_guardar: salida.sin_guardar,
            ias: RECIBEN.into(),
            permitidas: self.permitidas(proyecto)?,
        })
    }

    fn permitir(&self, proyecto: i64, ia: Ia, si: bool) -> Result<(), ErrorNube> {
        if si && !RECIBEN.contains(&ia) {
            return Err(ErrorNube::NoRecibe(ia));
        }
        let orden = match si {
            true => "INSERT OR IGNORE INTO nube_permitidas VALUES (?1, ?2)",
            false => "DELETE FROM nube_permitidas WHERE proyecto = ?1 AND ia = ?2",
        };
        self.base.con(|c| c.execute(orden, (proyecto, nombre(ia))).map(drop)).map_err(de_base)
    }

    fn mandar(&self, proyecto: i64, hilo: i64, que: &PorEncargar, tamano: Tamano) -> Result<Mandado, ErrorNube> {
        self.encendida()?;
        let (ia, encargo) = (que.ia, que.encargo.trim());
        if encargo.is_empty() {
            return Err(ErrorNube::TextoVacio);
        }
        if encargo.len() > ENCARGO || encargo.contains('\0') {
            return Err(ErrorNube::MuyLargo);
        }
        let copia = (self.piezas.donde)(proyecto, hilo).ok_or(ErrorNube::NoExiste)?;
        if !RECIBEN.contains(&ia) {
            return Err(ErrorNube::NoRecibe(ia));
        }
        if !self.permitidas(proyecto)?.contains(&ia) {
            return Err(ErrorNube::SinPermiso(ia));
        }
        let (programa, mut suyos) = (self.piezas.programa)(ia).ok_or(ErrorNube::NoInstalada(ia))?;
        let salida = self.publicado(&copia)?;
        if salida.commit != que.commit {
            return Err(ErrorNube::Cambio);
        }
        if self.piezas.terminal.ocupada(hilo) {
            return Err(ErrorNube::Ocupada);
        }
        let cuando = ahora();
        nucleo::crear_carpeta(&self.copias).map_err(|e| ErrorNube::Fallo(e.to_string()))?;
        // La CLI puede subir la carpeta donde corre: esta solo tiene lo que ya está en GitHub.
        let carpeta = self.copias.join(format!("{hilo}-{cuando}"));
        let url = format!("https://github.com/{}.git", salida.repositorio.nombre);
        self.piezas.git.aparte(&copia, &carpeta, &url).map_err(|e| ErrorNube::Fallo(e.0))?;
        suyos.extend(argumentos(ia, encargo));
        let orden = Orden { programa, argumentos: suyos, carpeta: carpeta.clone() };
        if let Err(error) = self.piezas.terminal.correr(hilo, tamano, orden) {
            let _ = std::fs::remove_dir_all(&carpeta);
            return Err(match error {
                ErrorTerminal::Ocupada => ErrorNube::Ocupada,
                ErrorTerminal::Apagada => ErrorNube::Fallo("La terminal está apagada en Ajustes.".into()),
                ErrorTerminal::NoAbrio(motivo) => ErrorNube::Fallo(motivo),
                otro => ErrorNube::Fallo(format!("{otro:?}")),
            });
        }
        let id = self.base.con(|c| {
            c.execute(
                "INSERT INTO nube_mandados (proyecto, hilo, ia, encargo, rama, cuando) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (proyecto, hilo, nombre(ia), nucleo::tapar(encargo), &salida.rama, cuando),
            )?;
            Ok(c.last_insert_rowid())
        });
        let id = id.map_err(de_base)?;
        self.seguir(id, proyecto, hilo, carpeta);
        self.uno(id)
    }

    fn mandados(&self, proyecto: i64) -> Result<Vec<Mandado>, ErrorNube> {
        let pedido = format!("SELECT {COLUMNAS} FROM nube_mandados WHERE proyecto = ?1 ORDER BY id DESC LIMIT 50");
        self.base.con(|c| c.prepare(&pedido)?.query_map([proyecto], leer)?.collect()).map_err(de_base)
    }

    fn olvidar(&self, id: i64) -> Result<(), ErrorNube> {
        self.base.con(|c| c.execute("DELETE FROM nube_mandados WHERE id = ?1", [id]).map(drop)).map_err(de_base)
    }

    fn ver(&self, id: i64) -> Result<(), ErrorNube> {
        let enlace = self.uno(id)?.enlace.ok_or(ErrorNube::NoExiste)?;
        nucleo::abrir_afuera(&enlace).map_err(|e| ErrorNube::Fallo(e.to_string()))
    }
}
