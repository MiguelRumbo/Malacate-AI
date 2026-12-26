//! Contrato de `docker`, versión 0.1.0. Los contenedores de la persona, con el programa oficial. Ver el ADR 0043.

use crate::extensiones::AccesoIa;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum EstadoDocker {
    SinPrograma,
    /// El programa está, pero Docker no contesta. Lo que dijo.
    SinServicio(String),
    Listo {
        version: String,
        /// `default`, `desktop-linux`…
        contexto: String,
        /// Es de otro equipo, y dónde está. Lo que se haga aquí pasa allá.
        remoto: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Marcha {
    Corriendo,
    Pausado,
    Reiniciando,
    Detenido,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Contenedor {
    pub id: String,
    pub nombre: String,
    pub imagen: String,
    pub marcha: Marcha,
    /// Como lo dice Docker: «Up 3 hours (healthy)».
    pub detalle: String,
    pub puertos: String,
    /// El proyecto de Compose al que pertenece.
    pub grupo: Option<String>,
    pub ia: AccesoIa,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MedidaDocker {
    pub id: String,
    /// Ya escritas por Docker: «0.35%» y «48MiB / 15.6GiB».
    pub cpu: String,
    pub memoria: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ImagenDocker {
    pub id: String,
    /// `None`: quedó sin nombre.
    pub nombre: Option<String>,
    pub tamano: String,
    pub creada: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum OrdenDocker {
    Encender,
    Detener,
    Reiniciar,
    Pausar,
    Seguir,
    /// Solo si está detenido. Sus volúmenes se quedan.
    Quitar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SalidaDocker {
    /// 0 si salió bien.
    pub codigo: i32,
    pub texto: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorDocker {
    Apagada,
    SinPrograma,
    SinServicio(String),
    /// Ya no está, o no se llama así.
    NoExiste,
    /// Para quitarlo primero hay que detenerlo.
    EnMarcha,
    /// Un contenedor todavía usa esa imagen.
    EnUso,
    OrdenVacia,
    MuyLargo,
    /// No acabó a tiempo. Dentro del contenedor puede seguir.
    Tarde,
    Fallo(String),
}

pub trait Docker: Send + Sync {
    fn estado(&self) -> Result<EstadoDocker, ErrorDocker>;
    /// Todos, también los detenidos.
    fn contenedores(&self) -> Result<Vec<Contenedor>, ErrorDocker>;
    /// Tarda unos dos segundos: Docker mide mientras tanto.
    fn medidas(&self) -> Result<Vec<MedidaDocker>, ErrorDocker>;
    fn mover(&self, contenedor: &str, orden: OrdenDocker) -> Result<(), ErrorDocker>;
    /// Las últimas líneas de lo que escribió.
    fn registros(&self, contenedor: &str, lineas: u32) -> Result<String, ErrorDocker>;
    /// Corre una orden dentro, con la consola `sh` del contenedor.
    fn correr(&self, contenedor: &str, orden: &str) -> Result<SalidaDocker, ErrorDocker>;
    fn imagenes(&self) -> Result<Vec<ImagenDocker>, ErrorDocker>;
    fn quitar_imagen(&self, imagen: &str) -> Result<(), ErrorDocker>;
    /// Qué puede hacer una IA con ese. Se recuerda por su nombre y por el Docker en el que está.
    fn prestar(&self, contenedor: &str, acceso: AccesoIa) -> Result<(), ErrorDocker>;
}
