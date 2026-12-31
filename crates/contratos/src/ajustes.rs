//! Ajustes de toda la app, versión 0.16.0. Los de un proyecto están en `proyectos` y `permisos`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Ajustes {
    pub apariencia: Apariencia,
    pub fondo: Fondo,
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
    /// Mandar trabajo a la nube de una IA. Viene apagado: saca el proyecto de este equipo.
    pub nube: bool,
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
            nube: false,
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

/// Lo que se ve detrás de la conversación.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Fondo {
    #[default]
    Tejido,
    Liso,
}
