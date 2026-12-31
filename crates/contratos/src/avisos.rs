//! Lo que los módulos anuncian cuando algo ya pasó y ya se guardó. Versión 0.9.0.

use crate::cuotas::CuotaDeIa;
use crate::hilos::{Estado, Evento, Hilo};
use crate::permisos::{Respuesta, Solicitud};
use crate::proyectos::Proyecto;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Aviso {
    Proyecto(Proyecto),
    Cuota(CuotaDeIa),
    /// Uno nuevo, o cambió su situación.
    Hilo(Hilo),
    HiloEstado {
        hilo: i64,
        estado: Estado,
    },
    HiloEvento {
        hilo: i64,
        evento: Evento,
    },
    HiloCola {
        hilo: i64,
    },
    /// Uno que espera a otros se guardó, se abrió, se quitó o se quedó parado.
    Encadenados {
        proyecto: i64,
    },
    /// Cambió algo en una comparación. No dice en cuál de las dos partes.
    Comparacion {
        proyecto: i64,
    },
    /// Una corrida de un pipeline avanzó, se detuvo o espera.
    Corrida {
        proyecto: i64,
    },
    /// Empezó, se saltó o cambió algo de la agenda.
    Agenda,
    /// Ya se sabe dónde ver algo que se mandó a la nube.
    Nube {
        proyecto: i64,
    },
    /// Una IA propuso algo para la memoria del proyecto.
    Recuerdo {
        proyecto: i64,
    },
    /// Ya se contó un turno: lo aprendido pudo cambiar.
    Aprendido {
        proyecto: i64,
    },
    /// Mensajes que van de la prueba con las IAs de la persona.
    Afinando {
        van: u32,
        de: u32,
    },
    Permiso(Solicitud),
    PermisoResuelto {
        id: i64,
        respuesta: Respuesta,
    },
}
