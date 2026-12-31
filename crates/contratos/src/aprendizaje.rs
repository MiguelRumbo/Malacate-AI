//! Contrato de `aprendizaje`, versión 0.3.0.

use crate::balanceador::Nivel;
use crate::motores::Ia;
use crate::reparto::{Preferencia, Tarea};
use serde::{Deserialize, Serialize};

/// Lo que pasó en un turno, según la app. Nunca texto de la conversación, de un repo ni de una IA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hecho {
    pub turno: i64,
    pub proyecto: i64,
    pub ia: Ia,
    /// El que respondió; si no se sabe, el pedido. Una versión nueva cuenta desde cero.
    pub modelo: Option<String>,
    pub esfuerzo: Option<String>,
    pub tarea: Option<Tarea>,
    /// Lo que eligió la persona a mano. `None`: eligió Malacate.
    pub a_mano: Option<Preferencia>,
    /// El texto de la regla que lo eligió.
    pub regla: Option<String>,
    pub resultado: Final,
    /// Milisegundos Unix en que terminó.
    pub cuando: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Final {
    /// La IA terminó. No dice que el trabajo esté bien.
    Termino,
    SinCuota,
    Fallo,
    /// Lo detuvo la persona o se cerró la app: no cuenta ni a favor ni en contra.
    Detenido,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "QueAprendio"))]
pub enum Que {
    /// A esta IA le sobra cuota y en documentar empatan. Se hace solo.
    Documenta { ia: Ia },
    /// La persona elige siempre lo mismo: la pantalla lo deja puesto en los hilos nuevos. Se hace solo.
    Prefiere(Preferencia),
    /// A `cansada` se le acabó la cuota varias veces: el código empieza con `ia`. Se pregunta.
    Programa { ia: Ia, cansada: Ia },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "SituacionDeAjuste"))]
pub enum Situacion {
    /// Espera un sí. Mientras tanto no cambia nada.
    Pregunta,
    Activo,
    /// Falló tres veces seguidas y se apagó solo.
    Apagado,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Ajuste {
    pub id: i64,
    pub que: Que,
    pub situacion: Situacion,
    /// Cuántas veces se vio lo que lo justifica.
    pub casos: u32,
    /// Milisegundos Unix del último cambio de situación.
    pub desde: i64,
}

/// Tareas de código de una IA con un modelo exacto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Conteo {
    pub ia: Ia,
    pub modelo: Option<String>,
    pub casos: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Aprendido {
    pub pausa: bool,
    /// Los que preguntan, luego los activos y los apagados; en cada grupo, el más nuevo primero.
    pub ajustes: Vec<Ajuste>,
    /// Cuánto falta para poder comparar quién programa mejor. Solo el modelo más nuevo de cada IA.
    pub por_saber: Vec<Conteo>,
    /// Los que hacen falta por IA.
    pub hacen_falta: u32,
    /// Qué eligió la persona a ciegas. Es un gusto, no una prueba: no cambia nada solo.
    pub a_ciegas: Vec<Preferida>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Preferida {
    pub ia: Ia,
    /// Cuántas veces se quedó la persona con su trabajo, de `de` comparaciones.
    pub elegida: u32,
    pub de: u32,
}

/// Una comparación ya resuelta en que las dos terminaron.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparado {
    pub comparacion: i64,
    pub proyecto: i64,
    pub elegida: Ia,
    pub otra: Ia,
    /// Milisegundos Unix.
    pub cuando: i64,
}

/// Cómo quedó el trabajo de un turno, según lo que pasó después: nunca según lo que dijo la IA de sí misma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calificado {
    pub turno: i64,
    pub proyecto: i64,
    pub ia: Ia,
    pub modelo: String,
    pub esfuerzo: Option<String>,
    pub tarea: Tarea,
    pub nivel: Nivel,
    pub bien: bool,
    /// Milisegundos Unix.
    pub cuando: i64,
}

/// Una respuesta de la prueba que la persona corre con sus IAs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probado {
    pub ia: Ia,
    pub modelo: String,
    pub esfuerzo: Option<String>,
    pub tarea: Tarea,
    pub nivel: Nivel,
    pub bien: bool,
    pub cuando: i64,
}

/// Lo que ha hecho una combinación en un tipo de trabajo, en todos los proyectos sin pausa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendido {
    pub ia: Ia,
    pub modelo: String,
    pub esfuerzo: Option<String>,
    pub tarea: Tarea,
    pub nivel: Nivel,
    pub bien: u32,
    pub de: u32,
    /// Viene de la prueba y no del trabajo real.
    pub de_prueba: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorAprendizaje {
    NoExiste,
    /// Ya se había contestado o deshecho.
    YaResuelto,
    Fallo(String),
}

/// Solo cambia el reparto de un proyecto, con reglas de origen `Aprendida`. No toca permisos, IAs apagadas ni dinero.
pub trait Aprendizaje: Send + Sync {
    /// Lo mismo dos veces cuenta una. En pausa no guarda nada y no falla.
    fn observar(&self, hecho: &Hecho) -> Result<(), ErrorAprendizaje>;
    /// La misma dos veces cuenta una. En pausa no guarda nada y no falla.
    fn comparar(&self, comparado: &Comparado) -> Result<(), ErrorAprendizaje>;
    /// La última palabra de ese turno. En pausa no guarda nada y no falla.
    fn calificar(&self, calificado: &Calificado) -> Result<(), ErrorAprendizaje>;
    /// Ya no se puede decir si quedó bien o mal.
    fn olvidar_calificacion(&self, turno: i64) -> Result<(), ErrorAprendizaje>;
    fn anotar_prueba(&self, probado: &Probado) -> Result<(), ErrorAprendizaje>;
    /// Quita lo que dejaron las pruebas; lo del trabajo real queda.
    fn borrar_pruebas(&self) -> Result<(), ErrorAprendizaje>;
    fn rendido(&self) -> Result<Vec<Rendido>, ErrorAprendizaje>;
    fn aprendido(&self, proyecto: i64) -> Result<Aprendido, ErrorAprendizaje>;
    /// Con un no, no se vuelve a preguntar lo mismo.
    fn responder(&self, ajuste: i64, si: bool) -> Result<(), ErrorAprendizaje>;
    /// Vuelve la conducta anterior. Para aprenderlo otra vez solo cuenta lo que pase después.
    fn deshacer(&self, ajuste: i64) -> Result<(), ErrorAprendizaje>;
    /// En pausa tampoco se aplican sus reglas; las de la persona siguen igual.
    fn pausar(&self, proyecto: i64, pausa: bool) -> Result<(), ErrorAprendizaje>;
    /// Conteos, ajustes y sus reglas, para siempre. La pausa se conserva.
    fn borrar(&self, proyecto: i64) -> Result<(), ErrorAprendizaje>;
}
