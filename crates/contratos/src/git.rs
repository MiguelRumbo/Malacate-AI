//! Contrato de `git`, versión 0.10.0.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};

/// Texto del repositorio: es dato, nunca instrucciones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoGit {
    pub rama: Option<String>,
    /// Los primeros archivos cambiados, como `M carrito/pagar.ts`.
    pub cambios: Vec<String>,
    pub total: u32,
    /// Los últimos títulos, del más nuevo al más viejo.
    pub commits: Vec<String>,
}

/// Qué archivos hay en un momento, sin los que Git ignora. Dos de estos dicen qué apareció.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inventario {
    pub rama: Option<String>,
    pub archivos: BTreeSet<String>,
}

/// Una copia de trabajo (worktree) del repositorio, aparte de la carpeta del proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Copia {
    pub carpeta: PathBuf,
    /// `None`: no está en ninguna rama.
    pub rama: Option<String>,
    pub estado: EstadoCopia,
    /// Milisegundos Unix de lo último que Git anotó en ella.
    pub movida: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum EstadoCopia {
    /// Se puede retomar.
    Sana {
        /// Archivos sin guardar en Git.
        cambios: u32,
        /// Commits que la carpeta del proyecto no tiene. `None`: no se pudo comparar.
        adelante: Option<u32>,
    },
    /// Git la recuerda, pero alguien borró su carpeta. La rama sigue.
    Borrada,
    /// La carpeta que nombra Git es otra cosa, o un enlace. No se toca.
    Ajena,
    Ilegible(String),
}

/// Una copia recién hecha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Creada {
    pub carpeta: PathBuf,
    pub rama: String,
    /// El commit del que nació.
    pub desde: String,
    /// Archivos de la carpeta del proyecto que no viajaron por no estar guardados en Git.
    pub sin_guardar: u32,
    /// Usa Git LFS: sus archivos grandes quedaron como referencias.
    pub con_lfs: bool,
}

/// Qué archivos cambiaron entre dos momentos. Los nombres y las líneas son texto del repositorio: dato.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Cambios {
    /// Los primeros, por nombre.
    pub archivos: Vec<Cambio>,
    pub total: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Cambio {
    pub ruta: String,
    /// Cómo se llamaba, si se movió.
    pub antes: Option<String>,
    pub clase: ClaseCambio,
    /// Líneas agregadas y quitadas. `None`: no es texto o es demasiado grande para contarlas.
    pub mas: Option<u32>,
    pub menos: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ClaseCambio {
    Nuevo,
    Cambiado,
    Movido,
    Borrado,
}

/// Lo de adentro de un archivo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Detalle {
    /// Trozos seguidos; entre uno y otro hay líneas iguales que no se muestran.
    Texto(Vec<Vec<Linea>>),
    /// No es texto.
    Binario,
    MuyGrande {
        bytes: u64,
    },
    /// Un enlace a otro archivo: se dice a dónde va, no se sigue.
    Enlace(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Linea {
    pub clase: ClaseLinea,
    /// Su número antes y ahora.
    pub antes: Option<u32>,
    pub ahora: Option<u32>,
    pub texto: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ClaseLinea {
    Igual,
    Mas,
    Menos,
}

/// La línea principal del repositorio: a donde llega el trabajo terminado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Publicado {
    /// Como `main`, u `origin/main` si se conoce lo que hay en el servidor.
    pub rama: String,
    pub commit: String,
    /// Milisegundos Unix de sus últimos commits, del más nuevo al más viejo.
    pub fechas: Vec<i64>,
    /// Es lo último que se supo del servidor; `false`, la rama de este equipo.
    pub remoto: bool,
}

/// Cómo está una copia frente a lo publicado. No cambia ningún archivo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Union {
    /// Commits que lo publicado no tiene.
    pub adelante: u32,
    /// Tuvo commits propios y todos están ya en lo publicado.
    pub unida: bool,
    /// Los archivos que chocan. `None`: no se pudo saber.
    pub choca: Option<Vec<String>>,
}

/// Lo que pasó al llevar una copia a la carpeta del proyecto.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Juntada {
    /// La rama de la carpeta del proyecto, donde quedó.
    pub rama: String,
    /// Cuántos archivos llegaron. Cero: ya los tenía, o chocan.
    pub archivos: u32,
    /// Los que cambiaron en los dos lados. Si hay alguno, no se juntó nada.
    pub choca: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ErrorGit(pub String);

impl fmt::Display for ErrorGit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Lo que una copia tiene y lo publicado no.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PorSalir {
    pub rama: String,
    pub commit: String,
    /// Donde se separó de lo publicado. `None`: no comparten historia.
    pub desde: Option<String>,
    /// Los últimos commits, del más nuevo al más viejo.
    pub titulos: Vec<String>,
    pub total: u32,
    /// Archivos que todavía no están en Git: no salen.
    pub sin_guardar: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Publicacion {
    pub url: String,
    /// El que vio la persona. Si la copia ya no está ahí, no sale nada.
    pub commit: String,
    pub rama: String,
    /// Quién contesta por la clave, como lo pide `credential.helper`. Malacate nunca la ve.
    pub credencial: String,
}

/// Una rama del servidor, para trabajar sobre ella en este equipo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Traida {
    pub url: String,
    pub rama: String,
    /// El que vio la persona. Si allá la rama ya no está ahí, no se usa.
    pub commit: String,
    pub credencial: String,
}

pub trait Git: Send + Sync {
    /// `None` si la carpeta no es la raíz de un repositorio. Leer no ejecuta nada del repositorio.
    fn estado(&self, carpeta: &Path) -> Result<Option<EstadoGit>, ErrorGit>;
    /// `None` si la carpeta no es la raíz de un repositorio.
    fn inventario(&self, carpeta: &Path) -> Result<Option<Inventario>, ErrorGit>;
    /// Las copias de trabajo del repositorio, sin contar `carpeta`. Vacío si no es un repositorio.
    fn copias(&self, carpeta: &Path) -> Result<Vec<Copia>, ErrorGit>;
    /// Si `copia` es hoy una copia sana del repositorio de `carpeta`. No abre el programa git.
    fn reconoce(&self, carpeta: &Path, copia: &Path) -> bool;
    /// Una copia en `lugar/nombre`, con la rama `hilo/nombre` desde el último commit. Si alguna existe, prueba
    /// `nombre-2` y las que siguen. No ejecuta nada del repositorio.
    fn crear(&self, carpeta: &Path, lugar: &Path, nombre: &str, desde: Option<&str>) -> Result<Creada, ErrorGit>;
    /// Cambia una copia de lugar con todo lo que tiene, también lo que Git ignora. Si no se puede, no toca nada.
    fn mover(&self, carpeta: &Path, copia: &Path, destino: &Path) -> Result<(), ErrorGit>;
    /// Borra para siempre una copia que está directamente en `papelera`. La rama se queda.
    fn eliminar(&self, carpeta: &Path, copia: &Path, papelera: &Path) -> Result<(), ErrorGit>;
    /// Lo que cambió en la copia desde ese commit, guardado en Git o no.
    fn cambiados(&self, copia: &Path, desde: &str) -> Result<Vec<String>, ErrorGit>;
    /// Lo mismo, con sus números. `desde` es un commit; `None`, lo último guardado en Git.
    fn cambios(&self, copia: &Path, desde: Option<&str>) -> Result<Cambios, ErrorGit>;
    /// Las líneas de un archivo de `cambios`. `antes` es cómo se llamaba, si se movió.
    fn detalle(&self, copia: &Path, desde: Option<&str>, ruta: &str, antes: Option<&str>) -> Result<Detalle, ErrorGit>;
    /// Un archivo entero, como está ahora.
    fn archivo(&self, copia: &Path, ruta: &str) -> Result<Detalle, ErrorGit>;
    /// Guarda cómo está la copia ahora y devuelve un commit suelto para compararla después. No toca sus archivos, su
    /// índice, sus ramas ni lo que tenga apartado. `None` si no es un repositorio.
    fn marcar(&self, copia: &Path) -> Result<Option<String>, ErrorGit>;
    /// Deja los archivos de una copia recién creada como en esa marca, sin guardarlos en Git.
    fn poner(&self, copia: &Path, marca: &str) -> Result<(), ErrorGit>;
    /// Lleva los archivos de como están en la marca `de`, recién hecha, a como estaban en `a`. No toca ramas, commits ni
    /// lo que Git ignora. Devuelve los que dejó igual porque no caben en una marca. Si falla, vuelve a `de`.
    fn regresar(&self, copia: &Path, de: &str, a: &str) -> Result<Vec<String>, ErrorGit>;
    /// Olvida esas marcas. Las que ya no estén no son un error.
    fn soltar_marcas(&self, carpeta: &Path, marcas: &[String]) -> Result<(), ErrorGit>;
    /// `None` si no es un repositorio o no tiene commits. No sale a internet.
    fn publicado(&self, carpeta: &Path) -> Result<Option<Publicado>, ErrorGit>;
    /// Compara lo guardado en la copia con ese commit. `desde` es de donde nació, si se sabe.
    fn union(&self, copia: &Path, con: &str, desde: Option<&str>) -> Result<Union, ErrorGit>;
    /// La dirección de `origin`, tal como está escrita.
    fn remoto(&self, carpeta: &Path) -> Result<Option<String>, ErrorGit>;
    /// Guarda todo lo de la copia en un commit a nombre de la persona. No corre los ganchos del repositorio.
    fn guardar(&self, copia: &Path, titulo: &str) -> Result<String, ErrorGit>;
    /// Guarda lo pendiente de la copia y lo une a la rama de `carpeta`. O llega todo o no cambia ningún archivo ahí.
    fn juntar(&self, carpeta: &Path, copia: &Path, titulo: &str) -> Result<Juntada, ErrorGit>;
    fn por_salir(&self, copia: &Path) -> Result<PorSalir, ErrorGit>;
    /// Lo único de Malacate que saca código del equipo. Nunca pisa lo que ya está en el servidor.
    fn publicar(&self, copia: &Path, envio: &Publicacion) -> Result<(), ErrorGit>;
    /// Un repositorio nuevo en `lugar`, que no existe todavía, solo con la rama de esa copia y con `url` como origen.
    fn aparte(&self, copia: &Path, lugar: &Path, url: &str) -> Result<(), ErrorGit>;
    /// Baja esos commits. No toca ninguna rama ni archivo: sirven para `crear` una copia `desde` ahí.
    fn traer(&self, carpeta: &Path, que: &Traida) -> Result<(), ErrorGit>;
}
