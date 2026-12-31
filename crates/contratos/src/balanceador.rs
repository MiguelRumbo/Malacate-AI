//! Contrato de `balanceador`, versión 0.1.0. Ver el ADR 0069.

use crate::motores::{Ia, Modelo};
use crate::reparto::{Empresa, Tarea};
use serde::{Deserialize, Serialize};

/// Cuánto pide un trabajo. Sale de su puntaje, o del tipo si nadie lo puntuó.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "NivelDeTrabajo"))]
pub enum Nivel {
    Ligero,
    Medio,
    Alto,
    Critico,
}

impl Nivel {
    pub const TODOS: [Self; 4] = [Self::Ligero, Self::Medio, Self::Alto, Self::Critico];

    /// Lo que suele pedir ese tipo de trabajo.
    pub fn de(tarea: Tarea) -> Self {
        match tarea {
            Tarea::Sencilla | Tarea::Documentar => Self::Ligero,
            // Quien revisa no va por debajo de quien construye.
            Tarea::Planear | Tarea::Revisar => Self::Alto,
            _ => Self::Medio,
        }
    }

    pub fn sube(self) -> Self {
        match self {
            Self::Ligero => Self::Medio,
            Self::Medio => Self::Alto,
            Self::Alto | Self::Critico => Self::Critico,
        }
    }
}

/// Cinco factores de 0 a 3; el riesgo pesa doble. El puntaje es el del balanceador de `dev-stack`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Puntos {
    pub alcance: u8,
    pub riesgo: u8,
    pub incertidumbre: u8,
    pub contexto: u8,
    /// Qué tan difícil es comprobar que quedó bien.
    pub verificacion: u8,
}

impl Puntos {
    /// De 0 a 18.
    pub fn total(&self) -> u8 {
        let de = |n: u8| n.min(3);
        de(self.alcance) + 2 * de(self.riesgo) + de(self.incertidumbre) + de(self.contexto) + de(self.verificacion)
    }

    pub fn nivel(&self) -> Nivel {
        let nivel = match self.total() {
            0..=4 => Nivel::Ligero,
            5..=8 => Nivel::Medio,
            9..=12 => Nivel::Alto,
            _ => Nivel::Critico,
        };
        // Pagos, claves o datos personales nunca van a un modelo ligero.
        if self.riesgo >= 3 { nivel.max(Nivel::Alto) } else { nivel }
    }
}

/// En qué se parecen los trabajos al medir modelos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Habilidad {
    Codigo,
    Visual,
    Busqueda,
    Revision,
    General,
}

impl Habilidad {
    pub fn de(tarea: Tarea) -> Self {
        match tarea {
            Tarea::Implementar | Tarea::Reorganizar | Tarea::Depurar | Tarea::Pruebas | Tarea::Terminal => Self::Codigo,
            Tarea::Diseno => Self::Visual,
            Tarea::Investigar => Self::Busqueda,
            Tarea::Revisar => Self::Revision,
            Tarea::Planear | Tarea::Documentar | Tarea::Sencilla | Tarea::Otra => Self::General,
        }
    }
}

/// Lo que la persona decide por proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Balance {
    /// Apagado, elige como antes: las reglas de fábrica y el orden del proyecto.
    pub encendido: bool,
    /// Familias que solo trabajan si la persona las pide, como `fable`.
    pub aparte: Vec<String>,
}

impl Default for Balance {
    fn default() -> Self {
        Self { encendido: true, aparte: vec!["fable".into()] }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peticion {
    pub tarea: Tarea,
    pub nivel: Nivel,
    /// Lo que informa cada CLI hoy. Las que no se pueden usar ya no vienen.
    pub modelos: Vec<(Ia, Vec<Modelo>)>,
    /// Lo gastado de su ventana más llena, de 0 a 100. Falta quien no informa.
    pub gastado: Vec<(Ia, u8)>,
    pub aparte: Vec<String>,
}

/// De dónde sale una nota.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Sustento {
    /// Hay una prueba de ese modelo con ese esfuerzo, en ese tipo de trabajo.
    Medido,
    /// Del mismo modelo con otro esfuerzo, o en otro tipo de trabajo.
    Estimado,
    /// De una versión anterior de la misma familia.
    Heredado,
}

/// Una combinación de IA, modelo y esfuerzo, con lo que se sabe de ella para un trabajo.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OpcionDeBalance"))]
pub struct Opcion {
    pub ia: Ia,
    pub modelo: String,
    pub nombre: String,
    pub esfuerzo: Option<String>,
    #[serde(skip)]
    #[cfg_attr(test, ts(skip))]
    pub empresa: Empresa,
    /// En puntos de Agent Arena, con lo aprendido ya sumado.
    pub nota: i32,
    /// Lo que sumó o quitó el uso propio.
    pub aprendido: i32,
    /// Más o menos cuánto puede fallar la nota.
    pub duda: i32,
    pub sustento: Sustento,
    /// Llega a lo que pide el nivel, contando la duda.
    pub alcanza: bool,
    /// Dólares de API por un trabajo típico: sirve para comparar, no es lo que se paga. `None`: no se sabe.
    pub gasto: Option<f64>,
    /// Trabajos propios que cuentan, y cuántos salieron bien.
    pub casos: u32,
    pub bien: u32,
    /// Por qué está en ese lugar, para la persona.
    pub por_que: String,
}

/// Una prueba publicada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PruebaPublicada"))]
pub struct Publicada {
    pub id: String,
    pub nombre: String,
    pub mide: String,
    pub fuente: String,
    pub autor: String,
    pub fecha: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct EstadoDelBalanceador {
    /// Cuándo se armó el catálogo que se usa.
    pub fecha: String,
    pub pruebas: Vec<Publicada>,
    pub modelos: u32,
}

/// Las mejores combinaciones para un nivel, con lo que se sabe de cada una.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "BalancePorNivel"))]
pub struct PorNivel {
    pub nivel: Nivel,
    pub opciones: Vec<Opcion>,
}

/// Una combinación en la prueba con las IAs de la persona.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "CombinacionProbada"))]
pub struct Probada {
    pub ia: Ia,
    pub modelo: String,
    pub nombre: String,
    pub esfuerzo: Option<String>,
    pub bien: u32,
    pub de: u32,
    /// Por qué no siguió: sin cuota, sin sesión o un error. Eso no cuenta como mala respuesta.
    pub fallo: Option<String>,
}

/// Qué haría la prueba. Todavía no manda nada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PlanDeAfinar {
    /// A lo más, y nunca más que el tope. Cero: no hay dos combinaciones que comparar.
    pub mensajes: u32,
    pub combinaciones: Vec<Probada>,
    /// Qué mide y qué no.
    pub aviso: String,
}

pub const AVISO_DE_AFINAR: &str = "Son preguntas cortas de leer y seguir código, con una respuesta que Malacate comprueba \
     sola. No miden diseño ni proyectos grandes: por eso cada una cuenta la mitad que un trabajo real.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Afinado {
    /// Los que se mandaron.
    pub mensajes: u32,
    /// De la mejor a la peor. Las que se fueron en la primera vuelta contestaron menos.
    pub combinaciones: Vec<Probada>,
    pub detenida: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorBalanceador {
    /// Lo que se bajó no tiene la forma de un catálogo o trae valores imposibles. Sigue el de antes.
    CatalogoInvalido(String),
    NoSePudoBajar(String),
    /// Ya hay una prueba en marcha.
    Ocupado,
    Fallo(String),
}

/// Ordena combinaciones de IA, modelo y esfuerzo. No sabe quién está sin cuota ni qué eligió la persona: eso es de `reparto`.
pub trait Balanceador: Send + Sync {
    /// De la mejor a la peor para ese trabajo. Solo las que se conocen.
    fn ordenar(&self, peticion: &Peticion) -> Vec<Opcion>;
    fn estado(&self) -> EstadoDelBalanceador;
    /// `false`: el que ya había es igual de nuevo.
    fn actualizar(&self) -> Result<bool, ErrorBalanceador>;
    /// Qué se probaría con hasta `tope` mensajes en ese proyecto. No manda ninguno.
    fn planear(&self, proyecto: i64, tope: u32) -> Result<PlanDeAfinar, ErrorBalanceador>;
    /// Manda los mensajes de `planear`: solo cuando la persona lo pide. Tarda minutos.
    fn afinar(&self, proyecto: i64, tope: u32) -> Result<Afinado, ErrorBalanceador>;
    /// Detiene la que esté en marcha.
    fn detener(&self);
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_129_el_puntaje_da_el_nivel() {
        let puntos = |alcance, riesgo, incertidumbre, contexto, verificacion| Puntos {
            alcance,
            riesgo,
            incertidumbre,
            contexto,
            verificacion,
        };
        for (cual, total, nivel) in [
            (puntos(0, 0, 0, 0, 0), 0, Nivel::Ligero),
            (puntos(1, 1, 1, 0, 0), 4, Nivel::Ligero),
            (puntos(2, 1, 1, 0, 0), 5, Nivel::Medio),
            (puntos(2, 2, 1, 1, 1), 9, Nivel::Alto),
            (puntos(3, 3, 3, 3, 3), 18, Nivel::Critico),
            // Con dinero o claves de por medio nunca baja de exigente.
            (puntos(0, 3, 0, 0, 0), 6, Nivel::Alto),
            (puntos(9, 0, 0, 0, 0), 3, Nivel::Ligero),
        ] {
            assert_eq!((cual.total(), cual.nivel()), (total, nivel), "{cual:?}");
        }
    }
}
