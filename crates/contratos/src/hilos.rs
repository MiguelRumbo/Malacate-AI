//! Contrato de `hilos`, versión 0.5.0.

use crate::motores::{Consumo, Ia};
use crate::permisos::{Modo, Respuesta, Solicitud};
use crate::reparto::PorQue;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Por qué se detuvo un turno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Motivo {
    AppCerrada,
    Detenido,
    SinCuota {
        /// Segundos Unix, si la IA lo informó.
        reinicio: Option<i64>,
    },
    SinSesion,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Estado {
    Listo,
    Trabajando,
    EsperaPermiso,
    /// Ninguna IA permitida tiene cuota: a esa hora el hilo sigue solo. `detener` lo cancela.
    EsperaCuota {
        ia: Ia,
        /// Segundos Unix.
        hasta: i64,
        /// Desde cuándo espera, en milisegundos Unix.
        desde: i64,
    },
    /// La cola no avanza sola hasta `continuar` o un envío nuevo.
    Interrumpido(Motivo),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Hilo {
    pub id: i64,
    pub proyecto: i64,
    /// La copia de trabajo (worktree) que retomó. `None`: el chat principal, en la carpeta del proyecto.
    pub copia: Option<PathBuf>,
    pub estado: Estado,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Envio {
    pub texto: String,
    /// La que eligió la persona. `None`: la que toque según el reparto.
    pub ia: Option<Ia>,
    /// Solo vale para `ia`; si trabaja otra, va con el suyo. `None`: lo que la CLI use por defecto.
    pub modelo: Option<String>,
    pub esfuerzo: Option<String>,
    pub modo: Modo,
}

/// Mensaje guardado que todavía no recibe la IA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct EnCola {
    pub id: i64,
    pub envio: Envio,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Contenido {
    Mensaje(String),
    Inicio {
        ia: Ia,
        modelo: Option<String>,
        esfuerzo: Option<String>,
        modo: Modo,
        /// El de `contexto` que recibió antes del mensaje.
        paquete: Option<i64>,
    },
    /// El nudo: cambió la IA.
    Relevo {
        de: Ia,
        a: Ia,
        por_que: PorQue,
    },
    /// El hilo siguió solo al volver la cuota.
    Espero {
        /// Milisegundos Unix.
        desde: i64,
    },
    /// Un tramo de la respuesta. Los seguidos forman un solo texto.
    Texto(String),
    AccionInicia {
        id: String,
        que: String,
    },
    AccionTermina {
        id: String,
        bien: bool,
        salida: String,
    },
    Permiso(Solicitud),
    PermisoResuelto {
        solicitud: i64,
        respuesta: Respuesta,
    },
    Consumo(Consumo),
    Contexto {
        usados: u64,
        ventana: Option<u64>,
    },
    Interrumpido(Motivo),
    /// Archivos que aparecieron durante el turno. Rutas dentro de la carpeta del hilo.
    Creados(Vec<String>),
    /// Esa IA empezará otra sesión con un paquete: lo que ocupaba la anterior ya no cuenta.
    EspacioLiberado {
        ia: Ia,
    },
    Fin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Evento {
    /// Crece siempre; ordena la conversación.
    pub numero: i64,
    pub turno: i64,
    /// Milisegundos Unix.
    pub cuando: i64,
    pub contenido: Contenido,
}

/// Dónde trabaja un hilo, visto ahora.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Entorno {
    pub carpeta: PathBuf,
    /// `None`: no es un repositorio o no se pudo leer.
    pub git: Option<GitDelHilo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct GitDelHilo {
    /// `None`: no está en ninguna rama.
    pub rama: Option<String>,
    /// Archivos sin guardar en Git.
    pub cambios: u32,
}

/// Un archivo que apareció mientras trabajaba una IA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Resultado {
    pub hilo: i64,
    pub ia: Ia,
    /// Dentro de la carpeta del hilo.
    pub ruta: String,
    /// Milisegundos Unix.
    pub cuando: i64,
}

/// Qué ocupa la sesión de una IA. Las partes suman `usados`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Desglose {
    pub ia: Ia,
    /// Lo informó la IA.
    pub usados: u64,
    pub ventana: Option<u64>,
    /// Estimadas. Vacío: no hay con qué, y solo se conoce el total.
    pub partes: Vec<ParteUsada>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ParteUsada {
    pub que: QueOcupa,
    pub tokens: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum QueOcupa {
    Mensajes,
    Acciones,
    /// Los paquetes: decisiones, archivos fijados y lo que se heredó de otra IA.
    Paquetes,
    /// Lo que la IA carga por su cuenta: sus instrucciones, herramientas y lo que Malacate no ve.
    Propio,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorHilos {
    NoExiste,
    TextoVacio,
    SinTurno,
    NadaQueContinuar,
    /// La IA ya recibió ese mensaje.
    YaEnviado,
    ModoNoDisponible,
    IaNoPermitida,
    /// Hay un turno en marcha o esperando.
    Ocupado,
    /// Esa IA no tiene nada guardado que soltar.
    NadaQueLiberar,
    /// Esa carpeta no se puede retomar, y por qué.
    CopiaInvalida(String),
    Base(String),
}

pub trait Hilos: Send + Sync {
    /// El chat principal del proyecto. Lo crea si falta.
    fn principal(&self, proyecto: i64) -> Result<Hilo, ErrorHilos>;
    /// El hilo que trabaja en esa copia del repositorio. Lo crea si falta.
    fn de_copia(&self, proyecto: i64, copia: &Path) -> Result<Hilo, ErrorHilos>;
    /// El principal, si ya existe, y los de copias, en orden de creación.
    fn todos(&self, proyecto: i64) -> Result<Vec<Hilo>, ErrorHilos>;
    /// Guarda el mensaje antes de volver; el turno corre aparte.
    fn enviar(&self, hilo: i64, envio: Envio) -> Result<EnCola, ErrorHilos>;
    fn cola(&self, hilo: i64) -> Result<Vec<EnCola>, ErrorHilos>;
    fn retirar(&self, mensaje: i64) -> Result<(), ErrorHilos>;
    fn detener(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Con `ia`, continúa esa aunque parezca no tener cuota.
    fn continuar(&self, hilo: i64, ia: Option<Ia>) -> Result<(), ErrorHilos>;
    /// Los últimos `cuantos` anteriores a `antes_de`, del más viejo al más nuevo.
    fn historia(&self, hilo: i64, antes_de: Option<i64>, cuantos: u32) -> Result<Vec<Evento>, ErrorHilos>;
    fn entorno(&self, hilo: i64) -> Result<Entorno, ErrorHilos>;
    /// Los que siguen ahí, de todos los hilos del proyecto, del más nuevo al más viejo.
    fn resultados(&self, proyecto: i64) -> Result<Vec<Resultado>, ErrorHilos>;
    /// `None`: la IA no ha informado cuánto ocupa.
    fn desglose(&self, hilo: i64, ia: Ia) -> Result<Option<Desglose>, ErrorHilos>;
    /// Olvida la sesión de esa IA: su próximo mensaje abre otra con un paquete. La conversación no se borra.
    fn liberar(&self, hilo: i64, ia: Ia) -> Result<(), ErrorHilos>;
    /// Detiene todo y espera a que no quede ningún proceso.
    fn cerrar(&self);
}
