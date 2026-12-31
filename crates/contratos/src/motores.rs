//! Contrato de `motores`, versión 0.15.0.

use crate::capacidades::{Complemento, DeCuenta, Ofrecida, SkillDada};
use crate::permisos::{Accion, Modo};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Ia {
    Claude,
    Codex,
    Antigravity,
    /// Un programa con modelos de muchos proveedores, también los que corren en este equipo.
    OpenCode,
    Copilot,
}

impl Ia {
    pub const TODAS: [Self; 5] = [Self::Claude, Self::Codex, Self::Antigravity, Self::OpenCode, Self::Copilot];
}

impl fmt::Display for Ia {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Modelo {
    pub id: String,
    pub nombre: String,
    /// Vacío si la CLI no informa esfuerzos para este modelo.
    pub esfuerzos: Vec<String>,
    /// Corre en este equipo: lo que se le manda no sale a internet.
    pub local: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Ventana {
    /// Modelos que comparten el límite, si la CLI los separa.
    pub grupo: Option<String>,
    pub minutos: Option<u32>,
    /// De 0 a 100.
    pub usado: f64,
    /// Segundos Unix.
    pub reinicio: Option<i64>,
}

/// Servidor MCP que se entrega a la IA solo durante este turno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServidorAyudantes {
    pub nombre: String,
    pub programa: PathBuf,
    /// Los ve cualquier programa del equipo: aquí no va la llave.
    pub argumentos: Vec<String>,
    /// El archivo con la llave del turno. Una IA encerrada también tiene que poder leerlo.
    pub llave: Option<PathBuf>,
    /// El mismo servidor por HTTP, para la CLI que encerrada no puede abrir programas.
    pub web: Option<PorWeb>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct PorWeb {
    pub url: String,
    pub llave: String,
}

/// Sin la llave: esto llega a los registros.
impl fmt::Debug for PorWeb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PorWeb({})", self.url)
    }
}

/// El programa con que la CLI consulta a Malacate antes de cada acción (ADR 0045). Sale con 0 si procede; con cualquier
/// otra cosa, no.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filtro {
    pub programa: PathBuf,
    pub argumentos: Vec<String>,
    /// El archivo con su llave, que solo sirve para consultar.
    pub llave: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pedido {
    /// De quién es, para saber qué puede alcanzar. `None`: no es de ninguno.
    pub proyecto: Option<i64>,
    pub carpeta: PathBuf,
    pub mensaje: String,
    pub modo: Modo,
    pub modelo: Option<String>,
    pub esfuerzo: Option<String>,
    /// Id que entregó antes `EventoMotor::Sesion` de la misma IA.
    pub sesion_previa: Option<String>,
    pub ayudantes: Option<ServidorAyudantes>,
    pub filtro: Option<Filtro>,
    /// Las skills y las herramientas que le da Malacate: con sus nombres se anota lo que use.
    pub skills: Vec<SkillDada>,
    pub ofrecidas: Vec<Ofrecida>,
    /// Los conectores de su cuenta que la persona eligió. Sin filtro no se abre ninguno: nadie preguntaría.
    pub de_cuenta: Vec<DeCuenta>,
    /// Que la CLI no cargue los archivos de instrucciones del proyecto: Malacate le da lo encendido. La que no puede, los carga.
    pub sin_archivos: bool,
    /// Carpetas de fuera que puede leer, nunca cambiar.
    pub lecturas: Vec<PathBuf>,
    /// PNG, JPEG o WebP, que la persona mandó con el mensaje.
    pub imagenes: Vec<PathBuf>,
    /// Esquema JSON de la respuesta. La CLI que no lo admite contesta con texto.
    pub formato: Option<String>,
    pub revisor: Option<Revision>,
}

/// Los revisores que alguna CLI trae hechos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Revisor {
    Codigo,
    Seguridad,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub cual: Revisor,
    /// El commit desde el que se revisa. `None`: lo que no está guardado en Git.
    pub desde: Option<String>,
}

/// Tokens de un turno. Las partes no se repiten entre sí. `None` es «no informado».
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Consumo {
    pub modelo: Option<String>,
    pub entrada_nueva: Option<u64>,
    pub cache_leida: Option<u64>,
    pub cache_escrita: Option<u64>,
    pub salida: Option<u64>,
    /// Ya va dentro de `salida`.
    pub razonamiento: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ClaseDeUso {
    Skill,
    /// Junta lo de sus skills, conectores y subagentes, sin contar dos veces una misma respuesta.
    Plugin,
    /// Un servidor MCP.
    Conector,
    /// Uno que la CLI abre por dentro. Los ayudantes de Malacate son hilos.
    Subagente,
}

/// Algo que una IA usó en un turno. Una fila por cada cosa y por quién la usó.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct UsoAnotado {
    pub clase: ClaseDeUso,
    pub nombre: String,
    /// El que lo trae, si la CLI lo dice.
    pub plugin: Option<String>,
    /// El subagente que lo usó. `None`: la conversación principal.
    pub subagente: Option<String>,
    /// Cero si solo lo heredó de quien lo abrió.
    pub veces: u32,
    pub fallas: u32,
    /// De un conector: cada herramienta y cuántas veces.
    pub herramientas: Vec<(String, u32)>,
    /// Los de las respuestas en que intervino, uno por modelo. Una respuesta puede contar en varias filas. `None`: la IA
    /// no informa los de cada respuesta.
    pub tokens: Option<Vec<Consumo>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SolicitudPermiso {
    pub id: String,
    pub accion: Accion,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EventoMotor {
    /// La IA ya recibió el mensaje. El id sirve para retomar la conversación.
    Sesion(String),
    Texto(String),
    /// La IA ya tiene lo que se le agregó con `Sesion::agregar`: su id.
    Agregado(String),
    /// No lo tomó. Le toca en el turno que sigue.
    NoAgregado(String),
    /// La respuesta, en JSON y con la forma de `Pedido.formato`.
    ConFormato(String),
    /// La CLI no admite imágenes: el mensaje salió sin ellas y se lo dice a la IA.
    ImagenesSinVer,
    AccionInicia {
        id: String,
        que: String,
    },
    AccionTermina {
        id: String,
        bien: bool,
        salida: String,
    },
    /// Archivos que la CLI dice haber leído. `sola`: los cargó al empezar, sin que nadie se lo pidiera. La que no lo
    /// informa no manda nada.
    Leyo {
        rutas: Vec<PathBuf>,
        sola: bool,
    },
    /// El turno queda detenido hasta `Sesion::responder`.
    Permiso(SolicitudPermiso),
    Cuota(Vec<Ventana>),
    Contexto {
        usados: u64,
        ventana: Option<u64>,
    },
    /// Uno por modelo, justo antes de terminar.
    Consumo(Consumo),
    /// Todo lo que usó en el turno, justo antes de terminar.
    Uso(UsoAnotado),
    Limite {
        reinicio: Option<i64>,
        detalle: String,
    },
    Error(String),
    Fin,
}

impl EventoMotor {
    pub fn termina(&self) -> bool {
        matches!(self, Self::Limite { .. } | Self::Error(_) | Self::Fin)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Permitir,
    /// Solo para `Accion::Preguntar`: una lista por pregunta.
    Contestar(Vec<Vec<String>>),
    Negar {
        motivo: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorMotor {
    NoInstalado(String),
    SinSesion,
    SesionCerrada,
    /// La IA retiró la petición o ya se contestó.
    PermisoVencido,
    /// La CLI no informa este dato o no respondió.
    NoDisponible(String),
    Falla(String),
}

impl fmt::Display for ErrorMotor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoInstalado(programa) => write!(f, "No encontré «{programa}». ¿Está instalado?"),
            Self::SinSesion => write!(f, "Falta iniciar sesión en esta IA"),
            Self::SesionCerrada => write!(f, "El turno ya terminó"),
            Self::PermisoVencido => write!(f, "Ese permiso ya no está pendiente"),
            Self::NoDisponible(que) => write!(f, "No disponible: {que}"),
            Self::Falla(detalle) => write!(f, "{detalle}"),
        }
    }
}

impl std::error::Error for ErrorMotor {}

/// Una conversación que la persona tuvo con esa CLI fuera de Malacate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Previa {
    /// Como la llama su CLI.
    pub id: String,
    pub titulo: String,
    /// En qué carpetas se trabajó. La primera, donde empezó.
    pub carpetas: Vec<PathBuf>,
    /// Milisegundos Unix.
    pub movida: i64,
}

/// Un mensaje de la persona y lo que la IA dijo e hizo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Intercambio {
    /// Milisegundos Unix.
    pub cuando: i64,
    pub persona: String,
    pub modelo: Option<String>,
    pub partes: Vec<Dicha>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dicha {
    Texto(String),
    /// Qué hizo, sin lo que respondió.
    Accion(String),
}

pub trait Motor: Send + Sync {
    fn ia(&self) -> Ia;
    /// Modos en que se puede confiar con esta IA en este equipo. Vacío: no se ofrece.
    fn modos(&self) -> Vec<Modo>;
    /// Si puede trabajar en ese proyecto. El error dice por qué no.
    fn puede_en(&self, _proyecto: i64) -> Result<(), String> {
        Ok(())
    }
    /// Dice qué archivos de instrucciones carga al empezar.
    fn dice_que_carga(&self) -> bool {
        false
    }
    /// Consulta a `Pedido.filtro` antes de cada acción. Sin él no se abre en Sin freno.
    fn filtra(&self) -> bool {
        false
    }
    /// Qué quiere hacer, según lo que su CLI le mandó al filtro. `None`: nada que le toque a Malacate, como anotar sus
    /// pendientes.
    fn del_filtro(&self, dicho: &str) -> Option<Accion> {
        Some(Accion::Desconocida { que: dicho.chars().take(200).collect() })
    }
    fn version(&self) -> Result<String, ErrorMotor>;
    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor>;
    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor>;
    /// Los conectores que la persona tiene en su cuenta. Abre la CLI y los saluda, sin usar ninguno ni gastar.
    fn de_cuenta(&self) -> Result<Vec<DeCuenta>, ErrorMotor> {
        Ok(Vec::new())
    }
    /// Los complementos instalados en su cuenta. Mientras contesta, su CLI baja a este equipo los que falten. `None`: esa
    /// CLI no los dice.
    fn complementos(&self) -> Result<Option<Vec<Complemento>>, ErrorMotor> {
        Ok(None)
    }
    fn iniciar(&self, pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor>;
    /// Las que guarda su CLI, de la más nueva a la más vieja. Solo lee: no abre el proyecto ni cambia las suyas. `None`:
    /// esa CLI no las deja leer.
    fn previas(&self) -> Result<Option<Vec<Previa>>, ErrorMotor> {
        Ok(None)
    }
    /// Una de ellas, completa y en orden.
    fn previa(&self, id: &str) -> Result<(Previa, Vec<Intercambio>), ErrorMotor> {
        Err(ErrorMotor::NoDisponible(format!("{} no deja leer «{id}»", self.ia())))
    }
}

/// Un turno en marcha. Al soltarla se cierra la CLI con todo lo que abrió.
pub trait Sesion: Send {
    /// `None` si no hubo novedades en ese tiempo. Tras un evento que termina, `SesionCerrada`.
    fn siguiente(&mut self, espera: Duration) -> Result<Option<EventoMotor>, ErrorMotor>;
    fn responder(&mut self, permiso: &str, decision: Decision) -> Result<(), ErrorMotor>;
    fn interrumpir(&mut self) -> Result<(), ErrorMotor>;
    /// Un mensaje más para el turno en marcha. `true`: se le mandó, y dirá `Agregado` o `NoAgregado`. `false`: esta CLI no
    /// recibe nada a media tarea, o ahora no. Uno a la vez.
    fn agregar(&mut self, _id: &str, _texto: &str) -> Result<bool, ErrorMotor> {
        Ok(false)
    }
}
