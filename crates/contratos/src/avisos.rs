//! Lo que los módulos anuncian cuando algo ya pasó y ya se guardó. Versión 0.1.0.

use crate::hilos::{Estado, Evento};
use crate::permisos::{Respuesta, Solicitud};
use crate::proyectos::Proyecto;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Aviso {
    Proyecto(Proyecto),
    HiloEstado { hilo: i64, estado: Estado },
    HiloEvento { hilo: i64, evento: Evento },
    HiloCola { hilo: i64 },
    Permiso(Solicitud),
    PermisoResuelto { id: i64, respuesta: Respuesta },
}
