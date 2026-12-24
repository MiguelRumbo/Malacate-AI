//! Contrato de `hilos`, versión 0.7.0.

use crate::motores::{Consumo, Ia};
use crate::permisos::{Modo, Respuesta, Solicitud};
use crate::reparto::{Eleccion, PorQue, Tarea};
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
    /// Ya trabajan todos los hilos que se permiten a la vez. Sale solo, en orden de llegada. `detener` lo cancela.
    EsperaLugar,
    /// La cola no avanza sola hasta `continuar` o un envío nuevo.
    Interrumpido(Motivo),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Hilo {
    pub id: i64,
    pub proyecto: i64,
    /// La copia de trabajo (worktree) en que trabaja. `None`: el chat principal, en la carpeta del proyecto. En la
    /// papelera, dice a dónde volvería.
    pub copia: Option<PathBuf>,
    /// El hilo cuya IA lo pidió: es su ayudante. En Plan trabaja en la carpeta de él, y `copia` es la suya.
    pub padre: Option<i64>,
    /// El que puso la persona al abrirlo. `None`: el principal o una copia retomada.
    pub titulo: Option<String>,
    /// La que hizo su último turno.
    pub ia: Option<Ia>,
    pub situacion: Situacion,
    pub estado: Estado,
}

/// En qué etapa de su vida está el hilo. El principal siempre está abierto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Situacion {
    Abierto,
    /// Entregó su resumen. Escribirle lo abre otra vez.
    Terminado,
    /// Fuera de la vista, con su carpeta donde estaba. Escribirle lo abre otra vez.
    Archivado,
    /// Su carpeta está en la papelera.
    EnPapelera,
    /// Su carpeta se borró para siempre. Quedan la rama y la conversación.
    Vaciado,
}

/// Un trabajo aparte, con su propia copia.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Nuevo {
    pub titulo: String,
    /// El objetivo: es su primer mensaje.
    pub envio: Envio,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Abierto {
    pub hilo: Hilo,
    /// Archivos del proyecto que no viajaron por no estar guardados en Git.
    pub sin_guardar: u32,
    /// Hay archivos grandes que quedaron como referencias.
    pub con_lfs: bool,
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
    /// Con ella deciden las reglas de reparto. `None`: sigue la que venía o la primera del proyecto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub tarea: Option<Tarea>,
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
        /// El texto de la regla de reparto que la eligió.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        regla: Option<String>,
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
    /// En el principal: lo que dejó un hilo al terminar.
    Entrega(Entrega),
    /// En el principal: partes que la IA propone. La persona decide cuáles se abren.
    Propuesta(Vec<Parte>),
    /// Ya se abrió la propuesta de ese número de evento.
    PropuestaAbierta {
        propuesta: i64,
    },
    /// Pidió un ayudante.
    Ayudante {
        hilo: i64,
        titulo: String,
        tarea: Tarea,
        por_que: String,
    },
    Fin,
}

/// Un hilo que la IA propone abrir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Parte {
    pub titulo: String,
    pub objetivo: String,
    pub tarea: Tarea,
}

/// Lo que pasó al abrir una propuesta. Que falle una parte no impide las demás.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Apertura {
    pub abiertos: Vec<Abierto>,
    /// El título de cada una que no se abrió, y por qué.
    pub fallas: Vec<(String, ErrorHilos)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Entrega {
    pub hilo: i64,
    pub titulo: String,
    /// La última que trabajó en él.
    pub ia: Ia,
    /// Su última respuesta. Vacío: no dejó ninguna.
    pub resumen: String,
    /// Los primeros que cambiaron desde que se abrió.
    pub archivos: Vec<String>,
    /// Cuántos cambiaron. `None`: no se pudo saber.
    pub total: Option<u32>,
    pub rama: Option<String>,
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
    /// Git no pudo, y por qué. Nada cambió.
    Git(String),
    /// Eso no se hace con el chat principal.
    EsPrincipal,
    /// Ninguna IA ha trabajado en él.
    NadaQueEntregar,
    /// Hay que restaurarlo antes.
    EnPapelera,
    /// Solo se borra para siempre lo que está en la papelera.
    FueraDePapelera,
    /// Eso no se hace con un ayudante.
    EsAyudante,
    /// Esa propuesta ya se abrió.
    YaAbierta,
    Base(String),
}

pub trait Hilos: Send + Sync {
    /// El chat principal del proyecto. Lo crea si falta.
    fn principal(&self, proyecto: i64) -> Result<Hilo, ErrorHilos>;
    /// El hilo que trabaja en esa copia del repositorio. Lo crea si falta.
    fn de_copia(&self, proyecto: i64, copia: &Path) -> Result<Hilo, ErrorHilos>;
    /// Crea la copia y el hilo, y le envía su objetivo.
    fn abrir(&self, proyecto: i64, nuevo: Nuevo) -> Result<Abierto, ErrorHilos>;
    /// Abre las partes de una propuesta, como las dejó la persona. Una propuesta se abre una sola vez; si no se abrió
    /// ninguna parte, se puede volver a intentar.
    fn abrir_propuesta(&self, hilo: i64, propuesta: i64, partes: Vec<Nuevo>) -> Result<Apertura, ErrorHilos>;
    /// Quién haría esa tarea ahora, según las reglas del proyecto. No envía nada.
    fn ensayar(&self, proyecto: i64, tarea: Tarea) -> Result<Eleccion, ErrorHilos>;
    /// Entrega su resumen al chat principal. Si ya no estaba abierto, no hace nada.
    fn terminar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Lo saca de la vista. No toca su carpeta.
    fn archivar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Mueve su carpeta a la papelera, con todo. Si no se puede, el hilo queda como estaba.
    fn borrar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Lo deja abierto, con su carpeta donde estaba.
    fn restaurar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Borra para siempre una carpeta de la papelera.
    fn vaciar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// El principal, si ya existe, y los demás, menos los vaciados, en orden de creación.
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
