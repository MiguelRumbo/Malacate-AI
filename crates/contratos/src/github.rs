//! Contrato de `github`, versión 0.5.0. Usa el programa oficial `gh` con la sesión de la persona.

use crate::git::Cambios;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Todo texto que venga de GitHub lo pudo escribir cualquiera: es dato, nunca instrucciones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Repositorio {
    /// `dueño/nombre`.
    pub nombre: String,
    /// Lo puede ver cualquiera en internet.
    pub publico: bool,
    /// Donde está lo publicado, como `main`.
    pub principal: String,
    pub puede_publicar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Pull {
    pub numero: u64,
    pub titulo: String,
    pub autor: String,
    pub rama: String,
    /// El que se unirá. `unir` lo pide para no unir otra cosa.
    pub commit: String,
    pub base: String,
    pub estado: EstadoPull,
    /// Viene de la copia de otra cuenta.
    pub ajeno: bool,
    /// Milisegundos Unix.
    pub movido: i64,
    pub veredicto: VeredictoPull,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum EstadoPull {
    Abierto,
    Unido,
    Cerrado,
}

/// Si se puede unir y qué falta. Lo que solo conviene saber también va en `motivos`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct VeredictoPull {
    pub listo: bool,
    pub motivos: Vec<MotivoPull>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum MotivoPull {
    Borrador,
    Choca,
    Fallo(Vec<String>),
    /// GitHub las da por falladas sin haberlas empezado: no dicen nada del código.
    NoArrancaron(Vec<String>),
    /// Siguen en marcha o no han empezado.
    Corren(Vec<String>),
    PidenCambios,
    FaltaRevision,
    /// Lo publicado avanzó y el repositorio pide ponerla al día.
    Atrasada,
    /// GitHub no la deja unir y no dice por qué.
    Bloqueada,
    /// GitHub todavía calcula si choca.
    SinSaber,
    /// No detienen, pero no se ejecutaron: no prueban nada.
    Omitidas(Vec<String>),
    /// No detiene: nada la comprobó.
    SinComprobaciones,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Comprobacion {
    pub nombre: String,
    pub grupo: Option<String>,
    pub estado: EstadoComprobacion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum EstadoComprobacion {
    Paso,
    Fallo,
    /// Solo se sabe al ver el detalle; en la lista sale como `Fallo`.
    NoArranco,
    Corre,
    Omitida,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PullDetalle {
    pub pull: Pull,
    pub cuerpo: String,
    pub comprobaciones: Vec<Comprobacion>,
    pub comentarios: Vec<Comentario>,
    pub archivos: Vec<ArchivoPull>,
    /// A quiénes se les pidió revisar.
    pub revisores: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ArchivoPull {
    pub ruta: String,
    pub mas: u32,
    pub menos: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Comentario {
    pub autor: String,
    pub texto: String,
    /// Milisegundos Unix.
    pub cuando: i64,
    pub clase: ClaseComentario,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ClaseComentario {
    Comentario,
    Aprobo,
    PidioCambios,
    EnLinea { ruta: String, linea: Option<u32> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Issue {
    pub numero: u64,
    pub titulo: String,
    pub autor: String,
    /// Milisegundos Unix.
    pub movido: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct IssueDetalle {
    pub issue: Issue,
    pub cuerpo: String,
    pub comentarios: Vec<Comentario>,
}

/// Todo lo que saldría de una copia, para que la persona lo vea antes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Salida {
    pub repositorio: Repositorio,
    pub rama: String,
    pub commit: String,
    pub titulos: Vec<String>,
    pub total: u32,
    pub sin_guardar: u32,
    pub cambios: Cambios,
    /// Archivos en los que se agregó algo con forma de contraseña.
    pub con_secretos: Vec<String>,
    /// El pull request abierto de esa rama.
    pub pull: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct NuevoPull {
    pub titulo: String,
    pub cuerpo: String,
    pub borrador: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorGitHub {
    /// La persona apagó GitHub en Ajustes.
    Apagado,
    SinPrograma,
    SinSesion,
    /// El proyecto no dice a qué repositorio de GitHub pertenece.
    SinRemoto,
    NoExiste,
    SinPermiso,
    TextoVacio,
    /// Ya no es lo que la persona vio.
    Cambio,
    /// Desde aquí no se publica directo donde está lo publicado.
    RamaPrincipal,
    SinGuardar,
    /// Viene de la copia de otra cuenta: Malacate no trae código de desconocidos.
    Ajeno,
    Tarde,
    Git(String),
    Fallo(String),
}

/// Leer sale a internet solo cuando se pide. Lo que escribe en GitHub ocurre porque la persona lo confirmó.
pub trait GitHub: Send + Sync {
    fn repositorio(&self, carpeta: &Path) -> Result<Repositorio, ErrorGitHub>;
    /// Los abiertos y, después, los últimos que se unieron o cerraron.
    fn pulls(&self, carpeta: &Path) -> Result<Vec<Pull>, ErrorGitHub>;
    fn pull(&self, carpeta: &Path, numero: u64) -> Result<PullDetalle, ErrorGitHub>;
    fn issues(&self, carpeta: &Path) -> Result<Vec<Issue>, ErrorGitHub>;
    fn issue(&self, carpeta: &Path, numero: u64) -> Result<IssueDetalle, ErrorGitHub>;
    /// Qué saldría de esa copia. No publica nada.
    fn salida(&self, copia: &Path) -> Result<Salida, ErrorGitHub>;
    /// Guarda en Git lo de la copia. No sale de este equipo.
    fn guardar(&self, copia: &Path, titulo: &str) -> Result<(), ErrorGitHub>;
    /// Sube la rama y, si trae `nuevo`, abre su pull request. `commit` es el que vio la persona.
    fn publicar(&self, copia: &Path, commit: &str, nuevo: Option<NuevoPull>) -> Result<Option<u64>, ErrorGitHub>;
    /// En qué commit está esa rama en GitHub. `None`: no está.
    fn en_el_servidor(&self, carpeta: &Path, rama: &str) -> Result<Option<String>, ErrorGitHub>;
    /// Baja lo de ese pull request para trabajar sobre él, y dice en qué commit quedó. No toca ninguna rama.
    fn traer(&self, carpeta: &Path, numero: u64) -> Result<String, ErrorGitHub>;
    fn comentar(&self, carpeta: &Path, numero: u64, texto: &str) -> Result<(), ErrorGitHub>;
    fn pedir_revision(&self, carpeta: &Path, numero: u64, quien: &str) -> Result<(), ErrorGitHub>;
    /// Une solo ese commit: si alguien subió otro, no une.
    fn unir(&self, carpeta: &Path, numero: u64, commit: &str) -> Result<(), ErrorGitHub>;
    /// El `latest.json` de la última versión publicada de Malacate, tal cual. `None`: no hay, o no lo trae.
    fn ultima_version(&self) -> Result<Option<String>, ErrorGitHub> {
        Ok(None)
    }
    /// El catálogo de modelos que Malacate publica cada semana, tal cual. `None`: todavía no hay.
    fn catalogo(&self) -> Result<Option<String>, ErrorGitHub> {
        Ok(None)
    }
    /// Baja un archivo de esa versión de Malacate. Sin comprobar: eso lo hace quien instala.
    fn bajar_de_version(&self, _version: &str, _archivo: &str) -> Result<Vec<u8>, ErrorGitHub> {
        Err(ErrorGitHub::NoExiste)
    }
}
