//! Contrato de `reparto`, versión 0.5.0.

use crate::motores::{Ia, Modelo};
use crate::proyectos::Relevo;
use serde::{Deserialize, Serialize};

/// Todo lo que hace falta para decidir. Las mismas entradas dan la misma respuesta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caso {
    /// Las del proyecto, en orden de preferencia.
    pub permitidas: Vec<Ia>,
    /// Las que ofrecen el modo pedido en este equipo.
    pub disponibles: Vec<Ia>,
    /// Sin cuota, y hasta qué segundo Unix.
    pub agotadas: Vec<(Ia, i64)>,
    /// Las que ya no pudieron con este mensaje.
    pub intentadas: Vec<Ia>,
    /// La que hizo el último turno.
    pub actual: Option<Ia>,
    /// Cuántas veces seguidas acabó mal el trabajo de `actual` en esta conversación.
    pub fallos: u8,
    /// La que eligió la persona.
    pub pedida: Option<Ia>,
    pub relevo: Relevo,
    /// `None`: no se sabe, y las reglas no cuentan.
    pub tarea: Option<Tarea>,
    /// La empresa del modelo que hizo el trabajo que se va a revisar.
    pub construyo: Option<Empresa>,
    /// Las del proyecto, de arriba abajo.
    pub reglas: Vec<Regla>,
    /// Lo que informa cada CLI. Sin lista, el modelo de una regla no se puede pedir.
    pub modelos: Vec<(Ia, Vec<Modelo>)>,
    /// Lo gastado de su ventana más llena, de 0 a 100. Falta quien no informa.
    pub gastado: Vec<(Ia, u8)>,
    /// Lo que propone el balanceador, de mejor a peor. Ocupa el lugar de las reglas de fábrica; vacía, deciden ellas.
    pub sugeridas: Vec<Sugerida>,
}

/// Una combinación con el id exacto de la CLI, y por qué se propone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sugerida {
    pub ia: Ia,
    pub modelo: String,
    pub esfuerzo: Option<String>,
    pub por_que: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Tarea {
    Planear,
    Implementar,
    Reorganizar,
    Depurar,
    Revisar,
    Diseno,
    Terminal,
    Investigar,
    Documentar,
    Pruebas,
    Sencilla,
    Otra,
}

/// Quién hizo el modelo, no el programa: Antigravity y Copilot también ofrecen Claude.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Empresa {
    Anthropic,
    OpenAi,
    Google,
    /// Los modelos abiertos, o uno que elige la propia CLI.
    Otra,
}

impl Empresa {
    pub fn de(ia: Ia, modelo: Option<&str>) -> Self {
        let modelo = modelo.unwrap_or_default().to_lowercase();
        let dice = |partes: &[&str]| partes.iter().any(|m| modelo.contains(m));
        match ia {
            Ia::Claude => Self::Anthropic,
            Ia::Codex => Self::OpenAi,
            _ if dice(&["claude", "opus", "sonnet", "haiku"]) => Self::Anthropic,
            // `gpt-oss` es abierto, pero lo hizo la misma empresa.
            _ if dice(&["gpt"]) => Self::OpenAi,
            Ia::Antigravity => Self::Google,
            _ if dice(&["gemini", "gemma"]) => Self::Google,
            _ => Self::Otra,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ReglaDeReparto"))]
pub struct Regla {
    /// Única en el proyecto.
    pub id: i64,
    pub texto: String,
    pub encendida: bool,
    /// Para qué tareas vale. Vacía: es un consejo que se le da a la IA principal, no elige a nadie.
    pub tareas: Vec<Tarea>,
    /// En orden. Solo cuentan las IAs del proyecto.
    pub usa: Vec<Preferencia>,
    /// Quien construyó no revisa.
    pub otra_empresa: bool,
    pub origen: Origen,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Preferencia {
    pub ia: Ia,
    /// Una familia, como `opus`: se busca en lo que informa la CLI. Si no está, va el modelo de fábrica.
    pub modelo: Option<String>,
    pub esfuerzo: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "OrigenDeRegla"))]
pub enum Origen {
    Fabrica,
    Persona,
    Aprendida,
}

/// Con las que empieza un proyecto. De dónde sale cada una: `docs/modulos/reparto.md`.
pub fn de_fabrica() -> Vec<Regla> {
    use Ia::*;
    use Tarea::*;
    let con = |ia, modelo: &str| Preferencia { ia, modelo: Some(modelo.into()), esfuerzo: None };
    let elige = |texto: &str, tareas: &[Tarea], usa: Vec<Preferencia>| (texto.to_string(), tareas.to_vec(), usa, false);
    let consejo = |texto: &str| (texto.to_string(), vec![], vec![], false);
    let revisa = Preferencia { ia: Codex, modelo: None, esfuerzo: None };
    let reglas = [
        elige(
            "El código lo escribe Claude; sin cuota, Codex",
            &[Implementar, Reorganizar, Depurar],
            vec![con(Claude, "opus"), con(Codex, "astra")],
        ),
        elige(
            "El diseño visual lo hace Codex; sin cuota, Claude",
            &[Diseno],
            vec![con(Codex, "astra"), con(Claude, "opus")],
        ),
        (
            "Revisa un modelo de otra empresa, no quien lo construyó".into(),
            vec![Revisar],
            vec![revisa, con(Claude, "opus"), con(Antigravity, "gemini")],
            true,
        ),
        elige(
            "Lo sencillo va a un modelo barato",
            &[Sencilla],
            vec![con(Codex, "luna"), con(Claude, "haiku"), con(Antigravity, "hydrogen")],
        ),
        consejo("Trabaja una sola IA. Pide ayudantes solo para partes independientes o para otra opinión."),
        consejo("Antes de pedir una revisión, corre las pruebas o compila."),
        consejo("No cambies de IA a media tarea, salvo falta de cuota o dos fallos seguidos."),
    ];
    let regla = |(i, (texto, tareas, usa, otra_empresa)): (usize, (String, Vec<Tarea>, Vec<Preferencia>, bool))| {
        Regla { id: i as i64 + 1, texto, encendida: true, tareas, usa, otra_empresa, origen: Origen::Fabrica }
    };
    reglas.into_iter().enumerate().map(regla).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum PorQue {
    SinCuota,
    APeticion,
    /// Cambió la lista del proyecto, su orden, o la otra no ofrece el modo.
    Reglas,
    /// La otra falló `FALLOS` veces seguidas.
    Fallos,
}

/// Con estos seguidos, el siguiente mensaje lo lleva otra IA.
pub const FALLOS: u8 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Eleccion {
    Trabaja {
        ia: Ia,
        /// Id exacto de la CLI. `None`: el de fábrica, o la regla pide uno que ya no existe.
        modelo: Option<String>,
        esfuerzo: Option<String>,
        /// El texto de la regla que decidió. `None`: la eligió la persona, el orden del proyecto o la cuota.
        regla: Option<String>,
        /// A quién releva y por qué. `None` si sigue la misma o es la primera.
        releva: Option<(Ia, PorQue)>,
    },
    Espera {
        ia: Ia,
        hasta: i64,
    },
    /// Hay otra con cuota, pero el proyecto pide preguntar antes de cambiar; o nadie de otra empresa puede revisar.
    Pregunta,
    /// Ninguna tiene cuota y no se puede o no se quiere esperar.
    SinCuota {
        reinicio: Option<i64>,
    },
    /// Ninguna permitida ofrece ese modo.
    SinModo,
    SinPermitidas,
}

pub trait Reparto: Send + Sync {
    fn elegir(&self, caso: &Caso) -> Eleccion;
}
