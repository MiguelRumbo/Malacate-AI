//! Ajustes de toda la app, versión 0.17.0. Los de un proyecto están en `proyectos` y `permisos`.

use crate::motores::Ia;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Ajustes {
    pub apariencia: Apariencia,
    pub fondo: Fondo,
    /// La hora de la imagen. `None`: la del equipo.
    pub hora: Option<Hora>,
    pub vidrio: Vidrio,
    /// Apagar el vidrio y la imagen si el equipo va lento.
    pub vidrio_solo: bool,
    /// Cuántos trabajan al mismo tiempo en toda la app, de 1 a 8. Los chats principales no cuentan.
    pub hilos_a_la_vez: u8,
    /// Las IAs pueden pedir ayudantes y proponer hilos.
    pub ayudantes: bool,
    /// Leer y publicar en GitHub. Apagado, Malacate no lo usa para nada.
    pub github: bool,
    /// La vista previa de las páginas de este equipo.
    pub vista: bool,
    /// Pedir lo mismo a dos IAs y elegir sin saber cuál es cuál.
    pub comparar: bool,
    /// Correr pasos en orden, con paradas. Apagado no se inicia ninguno; los que ya van siguen.
    pub pipelines: bool,
    /// Los conectores y las skills. Apagado, ninguna IA los recibe.
    pub capacidades: bool,
    /// Que se pueda abrir una consola en la carpeta de un hilo.
    pub terminal: bool,
    /// Que empiece sola lo programado.
    pub agenda: bool,
    /// Que una IA abra y maneje páginas en su propia ventana.
    pub navegador: bool,
    /// Que una IA use la ventana de otra app que la persona elija. Viene apagado: lo que se ve ahí va a la IA.
    pub escritorio: bool,
    /// Preguntar a GitHub si hay una versión nueva de Malacate. Instalarla siempre lo decide la persona.
    pub buscar_versiones: bool,
    /// Un aviso del sistema si algo termina o falta la persona, y Malacate no está al frente.
    pub avisar: bool,
    /// Al cerrar la ventana, seguir junto al reloj sin detener a nadie.
    pub segundo_plano: bool,
    /// Que el chat principal cuente cada hilo que abrió en cuanto acaba, y no solo al final. Gasta un mensaje por hilo.
    pub contar_cada_hilo: bool,
    /// Cuántas compilaciones o pruebas corren a la vez en toda la app, de 1 a 4. `0`: sin turnos.
    pub pesados_a_la_vez: u8,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            apariencia: Apariencia::default(),
            fondo: Fondo::default(),
            hora: None,
            vidrio: Vidrio::default(),
            vidrio_solo: true,
            hilos_a_la_vez: 3,
            ayudantes: true,
            github: true,
            vista: true,
            comparar: true,
            pipelines: true,
            capacidades: true,
            terminal: true,
            agenda: true,
            navegador: true,
            escritorio: false,
            buscar_versiones: true,
            avisar: true,
            segundo_plano: true,
            contar_cada_hilo: true,
            pesados_a_la_vez: 1,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Apariencia {
    /// La del equipo.
    #[default]
    Sistema,
    Clara,
    Oscura,
}

/// La imagen que se ve detrás de todo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Fondo {
    #[default]
    Sierra,
    Tierra,
    Pradera,
    Ciudad,
    Costa,
    Ninguno,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Hora {
    Amanecer,
    Dia,
    Atardecer,
    Noche,
}

/// Qué tanto deja ver la imagen cada tarjeta.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Vidrio {
    #[default]
    Translucido,
    Denso,
    /// Superficies lisas, sin imagen.
    Apagado,
}

/// Lo que quedó de «Mandar a la nube», que se retiró (ADR 0072). Sirve para decirlo una vez.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DeLaNube {
    pub encendida: bool,
    /// Siguen en la cuenta de cada IA: Malacate no los detiene ni los borra. Primero el más nuevo, hasta 50.
    pub mandados: Vec<Mandado>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Mandado {
    pub id: i64,
    pub ia: Ia,
    pub encargo: String,
    /// Se supo dónde verlo.
    pub con_enlace: bool,
    pub cuando: i64,
}
