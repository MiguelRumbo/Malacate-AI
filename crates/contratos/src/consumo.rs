//! Contrato de `consumo`, versión 0.5.0.

use crate::motores::{ClaseDeUso, Consumo, Ia, UsoAnotado};
use crate::permisos::Modo;
use crate::reparto::Tarea;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;

/// Un turno, con números y etiquetas; nunca texto de la conversación. Horas y tiempos en milisegundos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Medicion {
    pub turno: i64,
    pub hilo: i64,
    pub proyecto: i64,
    pub ia: Ia,
    /// El que se pidió; el que respondió va en `tokens`.
    pub modelo: Option<String>,
    pub esfuerzo: Option<String>,
    pub modo: Modo,
    /// La que se dijo al pedirlo o la que delatan sus archivos; nunca la adivina un modelo. `None`: no se sabe.
    pub tarea: Option<Tarea>,
    pub inicio: i64,
    pub fin: i64,
    /// Desde `inicio` hasta la primera palabra de la respuesta.
    pub primer_texto: Option<i64>,
    /// Dentro del turno. Dos permisos a la vez cuentan una sola vez.
    pub espera_permiso: i64,
    /// Antes de `inicio`, mientras volvía la cuota.
    pub espera_cuota: i64,
    /// Uno por modelo. Vacío: la IA no informó.
    pub tokens: Vec<Consumo>,
    /// Skills, plugins, conectores y subagentes. `None`: no se anotaron; vacío: no usó ninguno.
    pub usos: Option<Vec<UsoAnotado>>,
}

impl Medicion {
    pub fn trabajo(&self) -> i64 {
        (self.fin - self.inicio - self.espera_permiso).max(0)
    }
}

/// Qué turnos cuentan. Uno pertenece entero al momento en que empezó, aunque cruce la medianoche.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Filtro {
    /// `None`: todos.
    pub proyecto: Option<i64>,
    pub hilo: Option<i64>,
    /// Milisegundos Unix: desde este, incluido, hasta antes del otro. `None`: sin límite.
    pub desde: Option<i64>,
    pub hasta: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Por {
    Ia,
    Modelo,
    Esfuerzo,
    Tarea,
    Proyecto,
    Hilo,
    /// En la hora de este equipo: `2026-12-24`.
    Dia,
    /// De `00` a `23`, en la hora de este equipo.
    Hora,
}

/// Las filas suman el total en todo, menos en `reloj` y, por modelo, en `turnos` y tiempos: un turno puede usar varios.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Informe {
    pub total: Suma,
    pub filas: Vec<Fila>,
    /// De cuándo es el precio más viejo que se usó, `2026-12-23`. `None`: ningún turno tuvo precio.
    pub precios: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Fila {
    /// La etiqueta o el número de lo que agrupa. `None`: no se sabe.
    pub clave: Option<String>,
    pub suma: Suma,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Suma {
    pub turnos: u32,
    /// De esos, cuántos son de antes de Malacate: no se sabe cuánto tardaron.
    pub anteriores: u32,
    /// De esos, en cuántos la IA no informó sus tokens: no son cero.
    pub sin_tokens: u32,
    /// Los cuatro tipos: `None` si ningún turno informó ese.
    pub entrada_nueva: Option<u64>,
    pub cache_leida: Option<u64>,
    pub cache_escrita: Option<u64>,
    /// Incluye el razonamiento.
    pub salida: Option<u64>,
    /// Milisegundos con la IA trabajando, sumando cada una aparte.
    pub trabajo: i64,
    pub espera_permiso: i64,
    pub espera_cuota: i64,
    /// Lo mismo que `trabajo` más las esperas de permiso, contando una sola vez lo simultáneo.
    pub reloj: i64,
    /// Lo que habría costado por API, en millonésimas de dólar. No es lo que se pagó.
    pub equivalente: i64,
    /// Lo que ahorró la caché, en millonésimas. Negativo: costó más escribirla.
    pub ahorro_cache: i64,
    /// Turnos con tokens que quedaron fuera del equivalente, en todo o en parte, por no tener precio.
    pub sin_precio: u32,
    /// Alguna cifra usa un supuesto: el tramo bajo del precio o una lista de referencia.
    pub estimado: bool,
}

/// Qué skills, plugins, conectores y subagentes se usaron. Las filas no suman el consumo: una respuesta puede contar en
/// una skill y en un conector a la vez, y en ninguno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct InformeDeUsos {
    pub turnos: u32,
    /// De esos, en cuántos no se anotó qué se usó: son de antes de que se midiera, o la app se cerró a la mitad.
    pub sin_anotar: u32,
    /// Dentro de cada clase, de más tokens a menos; las que no los informan, al final.
    pub filas: Vec<FilaDeUso>,
    /// Como en `Informe`.
    pub precios: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct FilaDeUso {
    pub clase: ClaseDeUso,
    pub nombre: String,
    pub plugin: Option<String>,
    pub suma: SumaDeUso,
    /// Quién y en qué proyecto. Suman la fila.
    pub partes: Vec<ParteDeUso>,
    /// De un conector, de la más usada a la menos.
    pub herramientas: Vec<(String, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ParteDeUso {
    pub proyecto: i64,
    pub hilo: i64,
    pub ia: Ia,
    /// `None`: la conversación principal del hilo.
    pub subagente: Option<String>,
    pub suma: SumaDeUso,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct SumaDeUso {
    pub veces: u32,
    pub fallas: u32,
    pub turnos: u32,
    /// De esos, en cuántos la IA no dijo los tokens de cada respuesta: no son cero.
    pub sin_tokens: u32,
    /// De esos, en cuántos no dijo todo lo que escribió: la salida queda corta.
    pub sin_salida: u32,
    /// Los de las respuestas en que intervino. `None` si ningún turno informó ese tipo.
    pub entrada_nueva: Option<u64>,
    pub cache_leida: Option<u64>,
    pub cache_escrita: Option<u64>,
    pub salida: Option<u64>,
    /// Como en `Suma`.
    pub equivalente: i64,
    pub sin_precio: u32,
    pub estimado: bool,
}

/// Lo que las CLIs anotaron de un proyecto antes de que entrara a Malacate.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Hallazgo {
    /// Una por IA que dejó algo.
    pub anteriores: Vec<Anterior>,
    /// Archivos o líneas que no se entendieron: la cuenta puede quedar corta.
    pub saltados: u32,
    /// Turnos anteriores que ya están sumados.
    pub sumados: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Anterior {
    pub ia: Ia,
    pub sesiones: u32,
    pub turnos: u32,
    /// Milisegundos Unix del primero y del último.
    pub desde: i64,
    pub hasta: i64,
    pub tokens: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ErrorConsumo(pub String);

impl fmt::Display for ErrorConsumo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub trait Consumos: Send + Sync {
    /// Anotar otra vez el mismo turno lo reemplaza: nunca cuenta doble. Un turno borrado no vuelve.
    fn anotar(&self, medicion: &Medicion) -> Result<(), ErrorConsumo>;
    /// Las de un proyecto, de la más vieja a la más nueva.
    fn mediciones(&self, proyecto: i64) -> Result<Vec<Medicion>, ErrorConsumo>;
    fn informe(&self, filtro: Filtro, por: Por) -> Result<Informe, ErrorConsumo>;
    /// Lo anterior a Malacate no cuenta: esos registros no dicen qué se usó.
    fn usos(&self, filtro: Filtro) -> Result<InformeDeUsos, ErrorConsumo>;
    /// Un turno por fila y modelo, en CSV, sin nombres ni rutas: proyectos e hilos van con su número.
    fn exportar(&self, filtro: Filtro) -> Result<String, ErrorConsumo>;
    /// En pausa, `anotar` no guarda nada y no falla: lo que pasó entonces no se recupera después.
    fn pausar(&self, proyecto: i64, pausa: bool) -> Result<(), ErrorConsumo>;
    fn en_pausa(&self, proyecto: i64) -> Result<bool, ErrorConsumo>;
    /// Qué hay de esas carpetas en los registros de las CLIs, empezado antes de `antes_de`. Lee solo números y etiquetas,
    /// y no guarda nada.
    fn buscar_anterior(&self, proyecto: i64, carpetas: &[PathBuf], antes_de: i64) -> Result<Hallazgo, ErrorConsumo>;
    /// Lo suma. Repetirlo reemplaza lo que se había sumado: nunca cuenta doble. En pausa, falla.
    fn sumar_anterior(&self, proyecto: i64, carpetas: &[PathBuf], antes_de: i64) -> Result<Hallazgo, ErrorConsumo>;
    fn quitar_anterior(&self, proyecto: i64) -> Result<(), ErrorConsumo>;
    /// Para siempre, sin tocar la conversación. `None`: lo de todos los proyectos.
    fn borrar(&self, proyecto: Option<i64>) -> Result<(), ErrorConsumo>;
}
