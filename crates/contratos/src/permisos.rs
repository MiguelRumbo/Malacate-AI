//! Contrato de `permisos`, versión 0.14.0.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Modo {
    Plan,
    Preguntar,
    Auto,
    SinFreno,
}

/// Dónde trabaja el hilo que pide la acción.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lugar {
    pub proyecto: i64,
    pub hilo: i64,
    /// La copia de trabajo.
    pub carpeta: PathBuf,
    /// Carpetas de fuera que esta IA puede leer, nunca cambiar: lo que la persona adjuntó y las
    /// copias de los otros hilos del proyecto.
    pub lecturas: Vec<PathBuf>,
}

/// Lo que una IA quiere hacer, dicho igual para todas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Accion {
    Leer {
        rutas: Vec<PathBuf>,
    },
    Escribir {
        rutas: Vec<PathBuf>,
    },
    Ejecutar {
        comando: String,
        carpeta: Option<PathBuf>,
    },
    Red {
        destino: String,
    },
    /// Una herramienta MCP, como `malacate/delegar`.
    Herramienta {
        nombre: String,
    },
    /// Una herramienta de un conector de la persona. La pregunta la hace la app, no la CLI.
    Conector {
        conector: String,
        herramienta: String,
        /// Lo que se le manda, en JSON.
        datos: String,
    },
    /// En la página que maneja la IA. La pregunta la hace la app.
    Navegar {
        paso: PasoWeb,
        /// `localhost:3000` o `ejemplo.com`.
        sitio: String,
        /// Es una página de este equipo.
        propio: bool,
        /// La dirección, el elemento o lo que se escribe, tal cual.
        que: String,
    },
    /// En la ventana de otra app que la persona prestó. La pregunta la hace la app.
    Manejar {
        paso: PasoEscritorio,
        /// «Blender: castillo.blend». Vacía al pedir una.
        ventana: String,
        /// Suena a borrar, enviar, comprar o cerrar.
        delicado: bool,
        /// Lo que va a hacer, con las palabras de la IA y lo que se manda de verdad.
        que: String,
    },
    /// Con algo que la persona prestó desde una extensión. La pregunta la hace la app.
    Extension {
        paso: PasoExtension,
        /// «Docker: tienda-web».
        donde: String,
        /// La orden o la consulta, tal cual.
        que: String,
    },
    /// No pide hacer nada: espera lo que la persona conteste.
    Preguntar {
        preguntas: Vec<Pregunta>,
    },
    /// El adaptador no supo traducirla. Nunca procede sola.
    Desconocida {
        que: String,
    },
}

/// La escribe la IA: es dato. La persona siempre puede contestar con sus palabras.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Pregunta {
    pub titulo: String,
    pub texto: String,
    pub opciones: Vec<Opcion>,
    /// Se puede elegir más de una.
    pub varias: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Opcion {
    pub nombre: String,
    pub detalle: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum PasoWeb {
    /// Leer la página o seguir un enlace del mismo sitio.
    Ver,
    Abrir,
    Pulsar,
    Escribir,
    /// Malacate escribe el usuario y la contraseña que elija la persona. La IA no los ve.
    Entrar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum PasoEscritorio {
    /// La persona elige qué ventana presta.
    Pedir,
    Ver,
    /// Mover el ratón, pulsar, arrastrar o girar la rueda.
    Raton,
    /// Escribir o pulsar teclas.
    Teclado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum PasoExtension {
    /// Qué le prestó la persona y cómo está.
    Ver,
    /// Registros o filas: su contenido le llega a la IA.
    Leer,
    /// Puede cambiar o borrar algo.
    Cambiar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Veredicto {
    Permitir,
    /// `recordable`: la persona puede permitir ese comando para siempre.
    /// `programas`: los que bastaría permitir en este hilo, como `npx tsc`. Vacío: no es una opción.
    Preguntar {
        motivo: String,
        recordable: bool,
        programas: Vec<String>,
    },
    Negar {
        motivo: String,
    },
}

/// Una acción detenida que espera a la persona.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Solicitud {
    pub id: i64,
    pub hilo: i64,
    pub accion: Accion,
    pub motivo: String,
    /// Milisegundos Unix.
    pub creada: i64,
    /// Se puede permitir para siempre.
    #[serde(default)]
    pub recordable: bool,
    /// Los programas que se pueden permitir durante este hilo.
    #[serde(default)]
    pub programas: Vec<String>,
}

/// Lo que la persona decidió de antemano para un proyecto. Vale igual para cualquier IA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Regla {
    pub id: i64,
    pub proyecto: i64,
    pub clase: ClaseRegla,
    pub texto: String,
    /// Milisegundos Unix.
    pub creada: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ClaseRegla {
    /// Pregunta si el comando o la ruta contiene ese texto. Gana sobre cualquier permiso.
    Freno,
    /// Permite ese comando exacto, en Auto y desde la carpeta del hilo.
    Permiso,
    /// Permite esa herramienta de un conector en Auto, escrita `conector/herramienta`.
    Herramienta,
    /// En Auto, una IA abre ese sitio sin preguntar. Pulsar y escribir ahí se sigue preguntando.
    Sitio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Respuesta {
    Permitida,
    Negada,
    /// El turno terminó sin respuesta. Nada se ejecutó.
    Vencida,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorPermisos {
    YaResuelta,
    Vencida,
    NoExiste,
    /// Esa acción no se puede permitir para siempre ni durante el hilo.
    NoRecordable,
    TextoVacio,
    MuyLargo,
    YaEsta,
    /// El texto parece llevar una contraseña o una llave.
    ConSecreto,
    /// Una pregunta no se permite: se contesta, y completa.
    FaltaContestar,
    Base(String),
}

pub trait Permisos: Send + Sync {
    /// La capa de Malacate, igual en todos los modos: por qué debe decidirlo la persona. `None`: que siga el modo de la
    /// IA.
    fn filtrar(&self, accion: &Accion, lugar: &Lugar) -> Option<String>;
    fn evaluar(&self, modo: Modo, accion: &Accion, lugar: &Lugar) -> Veredicto;
    fn pedir(
        &self,
        hilo: i64,
        proyecto: i64,
        accion: &Accion,
        motivo: &str,
        recordable: bool,
        programas: &[String],
    ) -> Result<Solicitud, ErrorPermisos>;
    /// `None` mientras la persona no decide. Un error nunca es un sí.
    fn respuesta(&self, id: i64) -> Result<Option<Respuesta>, ErrorPermisos>;
    fn resolver(&self, id: i64, permitir: bool) -> Result<(), ErrorPermisos>;
    /// Una lista por pregunta: lo que eligió o lo que escribió.
    fn contestar(&self, id: i64, respuestas: &[Vec<String>]) -> Result<(), ErrorPermisos>;
    /// Lo que contestó. Se entrega una vez y se borra de aquí.
    fn contestado(&self, id: i64) -> Result<Vec<Vec<String>>, ErrorPermisos>;
    /// Permite lo que se pide y guarda la regla para ese proyecto.
    fn permitir_siempre(&self, id: i64) -> Result<Regla, ErrorPermisos>;
    /// Permite lo que se pide y, en Auto, esos programas en ese hilo hasta cerrar la app. Los frenos siguen.
    fn permitir_programas(&self, id: i64) -> Result<(), ErrorPermisos>;
    fn reglas(&self, proyecto: i64) -> Result<Vec<Regla>, ErrorPermisos>;
    fn agregar_freno(&self, proyecto: i64, texto: &str) -> Result<Regla, ErrorPermisos>;
    /// Lo mismo que `permitir_siempre`, sin que nadie lo haya pedido: la persona lo eligió de una lista. Solo un comando
    /// que hoy preguntaría y se puede recordar; con uno que ya procede, `YaEsta`.
    fn permitir_comando(&self, proyecto: i64, carpeta: &Path, comando: &str) -> Result<Regla, ErrorPermisos>;
    fn quitar_regla(&self, id: i64) -> Result<(), ErrorPermisos>;
    fn pendientes(&self) -> Result<Vec<Solicitud>, ErrorPermisos>;
    /// Vence lo pendiente de un hilo, o todo con `None`.
    fn vencer(&self, hilo: Option<i64>) -> Result<(), ErrorPermisos>;
    /// Vence una sola. Si ya se respondió, no cambia nada.
    fn vencer_una(&self, id: i64) -> Result<(), ErrorPermisos>;
    /// Olvida en todos los proyectos los permisos de un conector, o solo los de esas herramientas.
    fn olvidar(&self, conector: &str, herramientas: Option<&[String]>) -> Result<(), ErrorPermisos>;
}
