//! Contrato de `hilos`, versión 0.33.0.

use crate::balanceador::{Nivel, PorNivel};
use crate::git::{Cambios, ClaseLinea, Detalle, EstadoCopia, Juntada, Publicado, Union};
use crate::motores::{Consumo, Ia, Revisor, UsoAnotado};
use crate::permisos::{Modo, Respuesta, Solicitud};
use crate::reparto::{Eleccion, PorQue, Tarea};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Por qué se detuvo un turno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Motivo {
    AppCerrada,
    Detenido,
    SinCuota {
        /// Segundos Unix, si la IA lo informó.
        reinicio: Option<i64>,
    },
    SinSesion,
    Error(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Estado {
    Listo,
    Trabajando,
    EsperaPermiso,
    /// Ninguna IA permitida tiene cuota: a esa hora el hilo sigue solo. `detener` lo cancela.
    EsperaCuota {
        ia: Ia,
        /// Segundos Unix.
        hasta: i64,
        /// Desde cuándo espera, en milisegundos Unix.
        desde: i64,
    },
    /// Ya trabajan todos los hilos que se permiten a la vez. Sale solo, en orden de llegada. `detener` lo cancela.
    EsperaLugar,
    /// La cola no avanza sola hasta `continuar` o un envío nuevo.
    Interrumpido(Motivo),
}

impl Estado {
    /// Trabaja o va a seguir sin que nadie se lo pida.
    pub fn en_marcha(&self) -> bool {
        !matches!(self, Self::Listo | Self::Interrumpido(_))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Hilo {
    pub id: i64,
    pub proyecto: i64,
    /// La copia de trabajo (worktree) en que trabaja. `None`: el chat principal, en la carpeta del proyecto. En la
    /// papelera, dice a dónde volvería.
    pub copia: Option<PathBuf>,
    /// El hilo cuya IA lo pidió: es su ayudante. En Plan trabaja en la carpeta de él, y `copia` es la suya.
    pub padre: Option<i64>,
    /// El que puso la persona al abrirlo. `None`: el principal o una copia retomada.
    pub titulo: Option<String>,
    /// La que hizo su último turno.
    pub ia: Option<Ia>,
    pub situacion: Situacion,
    pub estado: Estado,
    /// Una IA terminó un turno y la persona no ha abierto el hilo desde entonces.
    pub sin_ver: bool,
    /// Su último movimiento, en milisegundos Unix. `None`: todavía no tiene ninguno.
    pub movido: Option<i64>,
    /// La última que trabajó antes de `ia`, si cambió.
    pub antes: Option<Ia>,
    /// El agente que lo hace, con sus instrucciones.
    pub agente: Option<i64>,
    /// El evento del principal con la propuesta de la que salió.
    pub propuesta: Option<i64>,
    /// Lo abrió el chat principal: al acabar entrega solo.
    pub dirigido: bool,
}

/// En qué etapa de su vida está el hilo. El principal siempre está abierto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Situacion {
    Abierto,
    /// Entregó su resumen. Escribirle lo abre otra vez.
    Terminado,
    /// Fuera de la vista, con su carpeta donde estaba. Escribirle lo abre otra vez.
    Archivado,
    /// Viene de fuera de Malacate y no tiene carpeta. Escribirle se la da y lo abre.
    Traido,
    /// Su carpeta está en la papelera.
    EnPapelera,
    /// Su carpeta se borró para siempre. Quedan la rama y la conversación.
    Vaciado,
}

/// A quién espera un hilo para empezar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Tras {
    Hilo(i64),
    /// Uno que también espera.
    Encadenado(i64),
    /// Otra parte del mismo plan, por su título. Al abrirlo pasa a ser uno de los de arriba.
    Parte(String),
}

/// Un hilo que se abre solo cuando acaben otros. Su copia nace de lo que dejaron.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Encadenado {
    pub id: i64,
    pub proyecto: i64,
    pub titulo: String,
    pub objetivo: String,
    pub tras: Vec<Tras>,
    /// El evento del principal con el plan del que salió.
    pub propuesta: Option<i64>,
    /// Lo pidió el chat principal, no la persona.
    pub dirigido: bool,
    /// `None`: empieza solo.
    pub parado: Option<Parado>,
}

/// Por qué uno encadenado no va a empezar solo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Parado {
    /// Ese hilo se detuvo sin terminar. Si lo termina, este empieza.
    SeDetuvo(i64),
    /// Ese hilo ya no está.
    SeFue(i64),
    /// Lo que dejaron los que esperaba no se puede unir: cambiaron lo mismo en estos archivos.
    Choca(Vec<String>),
    /// La persona detuvo al chat principal, que lo había pedido.
    Detenido,
    Fallo(String),
}

/// Un trabajo aparte, con su propia copia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Nuevo {
    pub titulo: String,
    /// Uno de los del proyecto. `None`: el principal.
    #[serde(default)]
    pub repositorio: Option<PathBuf>,
    /// El objetivo: es su primer mensaje.
    pub envio: Envio,
    /// Uno del proyecto, encendido. Si `envio` no dice tarea o IA, valen las suyas; empieza con el modo más estricto de los dos.
    #[serde(default)]
    pub agente: Option<i64>,
    /// Empieza cuando acaben. Vacío: ahora. Solo lo atienden `encadenar` y `abrir_propuesta`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(test, ts(optional, as = "Option<Vec<Tras>>"))]
    pub despues_de: Vec<Tras>,
    /// Un pull request de ese repositorio: la app lo trae y pone `desde`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub pull: Option<u64>,
    /// El commit del que nace la copia. `None`: el actual del repositorio. Lo pone la app, nunca la pantalla.
    #[serde(skip)]
    #[cfg_attr(test, ts(skip))]
    pub desde: Option<String>,
    /// Para comparar sin saber quién lo hizo. Lo pone la app, nunca la pantalla.
    #[serde(skip)]
    #[cfg_attr(test, ts(skip))]
    pub ciego: bool,
    /// Una regla que solo recibe este hilo, para ensayarla. Se olvida al descubrirlo. La pone la app.
    #[serde(skip)]
    #[cfg_attr(test, ts(skip))]
    pub ensaya: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Abierto {
    pub hilo: Hilo,
    /// Archivos del proyecto que no viajaron por no estar guardados en Git.
    pub sin_guardar: u32,
    /// Hay archivos grandes que quedaron como referencias.
    pub con_lfs: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Envio {
    pub texto: String,
    /// La que eligió la persona. `None`: la que toque según el reparto.
    pub ia: Option<Ia>,
    /// Solo vale para `ia`; si trabaja otra, va con el suyo. `None`: lo que la CLI use por defecto.
    pub modelo: Option<String>,
    pub esfuerzo: Option<String>,
    pub modo: Modo,
    /// Con ella deciden las reglas de reparto. `None`: sigue la que venía o la primera del proyecto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub tarea: Option<Tarea>,
    /// Cuánto pide el trabajo. `None`: lo que suele pedir su tipo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub nivel: Option<Nivel>,
    /// Las de `guardar_imagen`, en orden.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(test, ts(optional, as = "Option<Vec<i64>>"))]
    pub imagenes: Vec<i64>,
    /// La forma que debe tener la respuesta. La IA que no sepa contesta con texto.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub formato: Option<Formato>,
    /// Que lo haga el revisor que trae la CLI, aparte de la conversación de esa IA. Si no trae ese, recibe `texto`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub revisor: Option<Revisor>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Formato {
    /// Contesta con un `Dictamen`.
    Revision,
    /// Contesta con un `Recorrido`.
    Recorrido,
}

/// Los cambios de un hilo contados paso a paso, para quien no lee código. Lo escribe la IA; las capturas son de Malacate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Recorrido {
    pub resumen: String,
    pub pasos: Vec<Escala>,
    /// Cómo puede comprobarlo la persona.
    pub probar: Vec<String>,
    /// Lo que podría fallar o quedó pendiente.
    pub cuidado: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Escala {
    pub titulo: String,
    pub porque: String,
    pub archivos: Vec<Donde>,
    /// El nombre de una `Captura` del hilo.
    pub captura: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Donde {
    pub ruta: String,
    pub desde: Option<u32>,
    pub hasta: Option<u32>,
}

/// Una foto de la página que maneja la IA, tomada para comparar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Captura {
    /// Igual en el antes y en el después.
    pub nombre: String,
    pub antes: bool,
    pub imagen: i64,
}

/// El último recorrido de un hilo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Recorrida {
    pub recorrido: Recorrido,
    /// Trabajó después de contarlo: puede faltar algo.
    pub viejo: bool,
}

/// Lo que dijo una revisión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Dictamen {
    pub bien: bool,
    pub hallazgos: Vec<String>,
}

/// Mensaje guardado que todavía no recibe la IA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct EnCola {
    pub id: i64,
    pub envio: Envio,
    pub autor: Autor,
}

/// Quién escribió un mensaje.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Autor {
    #[default]
    Persona,
    /// La IA del chat principal, a un hilo.
    Principal,
    /// La app, al chat principal: ya acabaron los hilos que esperaba.
    Malacate,
    /// La app, al hilo que tiene encargado un pull request.
    GitHub,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Contenido {
    Mensaje(String),
    /// Lo que le pidió el chat principal a este hilo.
    Encargo(String),
    /// En el principal: sigue solo, porque acabaron los hilos que esperaba.
    Retoma(String),
    /// Malacate le contó qué pasó con su pull request.
    DeGitHub(String),
    /// En el principal: acabaron, pero ya siguió solo las veces que se permiten.
    SinRetomar,
    /// Las que la persona mandó con ese mensaje.
    Imagenes(Vec<i64>),
    /// Lo de antes viene de otro hilo; aquí empieza otro camino.
    Bifurcado {
        de: i64,
    },
    /// Lo de antes pasó en otra aplicación. `recortados`: los mensajes más viejos que no entraron.
    Traida {
        ia: Ia,
        carpeta: String,
        recortados: u32,
    },
    /// Contestó con la forma que se le pidió.
    Dictamen(Dictamen),
    /// Esa IA no puede ver imágenes: solo supo que había.
    ImagenesSinVer,
    Inicio {
        ia: Ia,
        modelo: Option<String>,
        esfuerzo: Option<String>,
        modo: Modo,
        /// El de `contexto` que recibió antes del mensaje.
        paquete: Option<i64>,
        /// El texto de la regla de reparto que la eligió.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        regla: Option<String>,
        /// El tipo de trabajo con que se repartió.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        tarea: Option<Tarea>,
        /// Y cuánto pedía.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(test, ts(optional))]
        nivel: Option<Nivel>,
    },
    /// El nudo: cambió la IA.
    Relevo {
        de: Ia,
        a: Ia,
        por_que: PorQue,
    },
    /// El hilo siguió solo al volver la cuota.
    Espero {
        /// Milisegundos Unix.
        desde: i64,
    },
    /// Un tramo de la respuesta. Los seguidos forman un solo texto.
    Texto(String),
    AccionInicia {
        id: String,
        que: String,
    },
    AccionTermina {
        id: String,
        bien: bool,
        salida: String,
    },
    Permiso(Solicitud),
    /// Lo que la persona contestó a las preguntas de la IA, una lista por pregunta.
    Contestado {
        solicitud: i64,
        respuestas: Vec<Vec<String>>,
    },
    PermisoResuelto {
        solicitud: i64,
        respuesta: Respuesta,
    },
    Consumo(Consumo),
    Uso(UsoAnotado),
    Contexto {
        usados: u64,
        ventana: Option<u64>,
    },
    Interrumpido(Motivo),
    /// Archivos que aparecieron durante el turno. Rutas dentro de la carpeta del hilo.
    Creados(Vec<String>),
    /// Esa IA empezará otra sesión con un paquete: lo que ocupaba la anterior ya no cuenta.
    EspacioLiberado {
        ia: Ia,
    },
    /// En el principal: lo que dejó un hilo al terminar.
    Entrega(Entrega),
    /// En el principal: partes que la IA propone. La persona decide cuáles se abren.
    Propuesta(Vec<Parte>),
    /// Ya se abrió la propuesta de ese número de evento.
    PropuestaAbierta {
        propuesta: i64,
    },
    /// La persona regresó los archivos a como estaban antes de lo último que se trabajó. Cuántos.
    Deshecho {
        archivos: u32,
    },
    /// Se arrepintió: volvieron a como estaban al deshacer.
    Rehecho,
    /// Empieza el comando que deja lista su copia.
    Prepara(String),
    /// La persona lo escribió con el turno en marcha, y la IA lo recibió sin parar.
    Agregado(String),
    Captura(Captura),
    Recorrido(Recorrido),
    /// Otro está compilando o probando: este espera. `delante`: los hilos que ocupan los turnos.
    EsperaTurno {
        comando: String,
        #[serde(default)]
        delante: Vec<i64>,
    },
    /// Le tocó. `sin_lugar`: esperó demasiado y siguió aunque no cupiera.
    TuvoTurno {
        segundos: u32,
        sin_lugar: bool,
    },
    /// Cómo acabó. `falla`: lo último que escribió, sin secretos.
    Preparada {
        falla: Option<String>,
    },
    /// Pidió un ayudante.
    Ayudante {
        hilo: i64,
        titulo: String,
        tarea: Tarea,
        por_que: String,
    },
    Fin,
}

/// Algo que se dijo en un hilo. Lo escribieron la persona o una IA: es dato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Encontrado {
    pub hilo: i64,
    pub proyecto: i64,
    pub turno: i64,
    /// `None`: lo escribió la persona.
    pub quien: Option<Ia>,
    /// Milisegundos Unix.
    pub cuando: i64,
    /// Lo que lo rodea, para reconocerlo.
    pub antes: String,
    pub hallado: String,
    pub despues: String,
}

/// Lo que se puede deshacer o rehacer ahora en un hilo.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Deshacible {
    /// El último turno que dejó cambios. `None`: no hay, o no se sabe cómo estaban los archivos.
    pub deshacer: Option<i64>,
    /// Todo lo que cambió desde antes de ese turno, también lo que cambió la persona. Es lo que regresaría.
    pub cambios: Cambios,
    /// Lo último que se deshizo, si nadie ha trabajado después.
    pub rehacer: Option<i64>,
}

/// Un hilo que la IA propone abrir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Parte {
    pub titulo: String,
    pub objetivo: String,
    pub tarea: Tarea,
    /// Lo que piensa cambiar, dentro de la carpeta del proyecto. Una carpeta vale por todo lo suyo.
    #[serde(default)]
    pub archivos: Vec<String>,
    /// Cuánto pide, según el peso que le puso la IA que la repartió.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub nivel: Option<Nivel>,
    /// Empieza cuando acaben, desde lo que dejaron.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(test, ts(optional, as = "Option<Vec<Tras>>"))]
    pub despues_de: Vec<Tras>,
}

/// Lo que pasó al abrir una propuesta. Que falle una parte no impide las demás.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Apertura {
    pub abiertos: Vec<Abierto>,
    /// Los que empezarán cuando acaben otros.
    pub esperan: Vec<Encadenado>,
    /// El título de cada una que no se abrió, y por qué.
    pub fallas: Vec<(String, ErrorHilos)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Entrega {
    pub hilo: i64,
    pub titulo: String,
    /// La última que trabajó en él.
    pub ia: Ia,
    /// Su última respuesta. Vacío: no dejó ninguna.
    pub resumen: String,
    /// Los primeros que cambiaron desde que se abrió.
    pub archivos: Vec<String>,
    /// Cuántos cambiaron. `None`: no se pudo saber.
    pub total: Option<u32>,
    pub rama: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Evento {
    /// Crece siempre; ordena la conversación.
    pub numero: i64,
    pub turno: i64,
    /// Milisegundos Unix.
    pub cuando: i64,
    pub contenido: Contenido,
}

/// Dónde trabaja un hilo, visto ahora.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Entorno {
    /// De cuál de los repositorios del proyecto es. `None`: del principal, o ya no se reconoce.
    pub repositorio: Option<PathBuf>,
    pub carpeta: PathBuf,
    /// `None`: no es un repositorio o no se pudo leer.
    pub git: Option<GitDelHilo>,
    /// La orden que instala las librerías que a su copia le faltan.
    pub instalar: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct GitDelHilo {
    /// `None`: no está en ninguna rama.
    pub rama: Option<String>,
    /// Archivos sin guardar en Git.
    pub cambios: u32,
}

/// Desde cuándo se comparan los archivos de un hilo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Periodo {
    /// Desde lo último guardado en Git.
    SinGuardar,
    /// Desde que empezó el último turno que podía cambiar archivos.
    UltimoTurno,
    /// Desde que se abrió. El chat principal no lo tiene.
    TodoElHilo,
}

/// Algo que la persona señaló y todavía no envía. No sale de este equipo hasta que lo envía al hilo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Nota {
    pub id: i64,
    pub hilo: i64,
    pub sobre: Sobre,
    pub texto: String,
    /// Milisegundos Unix.
    pub creada: i64,
}

/// Lo señalado. Menos los números, es texto del repositorio o de una página: dato, nunca instrucciones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Sobre {
    /// Una línea de los cambios. `numero` es el de ahora o, si se quitó, el de antes.
    Linea { ruta: String, clase: ClaseLinea, numero: u32, codigo: String },
    /// Un elemento de la vista previa.
    Elemento {
        pagina: String,
        selector: String,
        nombre: String,
        html: String,
        /// Cómo se veía, de `guardar_imagen`. Se manda con las notas.
        #[serde(default)]
        imagen: Option<i64>,
    },
}

/// Los trabajos del proyecto frente a lo publicado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Mapa {
    pub repositorio: PathBuf,
    /// `None`: sin repositorio o sin nada guardado en Git.
    pub publicado: Option<Publicado>,
    /// Una por cada copia que no esté en la papelera, del más viejo al más nuevo.
    pub trabajos: Vec<EnMapa>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct EnMapa {
    pub carpeta: PathBuf,
    pub rama: Option<String>,
    /// `None`: ningún hilo la atiende.
    pub hilo: Option<i64>,
    pub copia: EstadoCopia,
    /// Primer y último movimiento, en milisegundos Unix.
    pub desde: i64,
    pub hasta: i64,
    /// Quién trabajó y desde cuándo. Uno por cada cambio de IA.
    pub tramos: Vec<TramoDeIa>,
    /// `None`: no se pudo comparar.
    pub union: Option<Union>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct TramoDeIa {
    pub ia: Ia,
    /// Milisegundos Unix.
    pub desde: i64,
}

/// Un archivo que apareció mientras trabajaba una IA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Resultado {
    pub hilo: i64,
    pub ia: Ia,
    /// Dentro de la carpeta del hilo.
    pub ruta: String,
    /// Milisegundos Unix.
    pub cuando: i64,
}

/// Qué ocupa la sesión de una IA. Las partes suman `usados`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Desglose {
    pub ia: Ia,
    /// Lo informó la IA.
    pub usados: u64,
    pub ventana: Option<u64>,
    /// Estimadas. Vacío: no hay con qué, y solo se conoce el total.
    pub partes: Vec<ParteUsada>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ParteUsada {
    pub que: QueOcupa,
    pub tokens: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum QueOcupa {
    Mensajes,
    Acciones,
    /// Los paquetes: decisiones, archivos fijados y lo que se heredó de otra IA.
    Paquetes,
    /// Lo que la IA carga por su cuenta: sus instrucciones, herramientas y lo que Malacate no ve.
    Propio,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorHilos {
    NoExiste,
    TextoVacio,
    /// Pasa de `MENSAJE_MAXIMO`.
    MuyLargo,
    /// Ese nombre no puede ser de un modelo o un esfuerzo.
    ModeloInvalido,
    SinTurno,
    NadaQueContinuar,
    /// La IA ya recibió ese mensaje.
    YaEnviado,
    ModoNoDisponible,
    IaNoPermitida,
    /// Hay un turno en marcha o esperando.
    Ocupado,
    /// Esa IA no tiene nada guardado que soltar.
    NadaQueLiberar,
    /// Esa carpeta no se puede retomar, y por qué.
    CopiaInvalida(String),
    /// Git no pudo, y por qué. Nada cambió.
    Git(String),
    /// Eso no se hace con el chat principal.
    EsPrincipal,
    /// Ninguna IA ha trabajado en él.
    NadaQueEntregar,
    /// No hay cambios que contar.
    NadaQueContar,
    /// Esa conversación es de la carpeta de otro proyecto.
    DeOtroProyecto,
    /// La aplicación que la guarda no la deja leer. Por qué.
    NoSeLee(String),
    /// Hay que restaurarlo antes.
    EnPapelera,
    /// Solo se borra para siempre lo que está en la papelera.
    FueraDePapelera,
    /// Eso no se hace con un ayudante.
    EsAyudante,
    /// Ese agente no está o está apagado.
    SinAgente,
    /// Esa propuesta ya se abrió.
    YaAbierta,
    /// No está, o no se puede esperar, el hilo del que depende.
    SinAnterior,
    /// No se guardó cómo estaban los archivos en ese momento.
    SinPunto,
    /// Por qué no se puede mandar.
    ImagenInvalida(String),
    Base(String),
}

/// Bytes de un mensaje. Más no cabe en la memoria de ninguna IA y detendría la app mientras se guarda.
pub const MENSAJE_MAXIMO: usize = 512 * 1024;

/// Una conversación de fuera de Malacate, como la llama su CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Cual {
    pub ia: Ia,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DeFuera {
    pub ia: Ia,
    pub id: String,
    pub titulo: String,
    /// Donde empezó.
    pub carpeta: PathBuf,
    /// Milisegundos Unix.
    pub movida: i64,
    pub de: Duenio,
    /// Ya está en este proyecto.
    pub traida: bool,
}

/// De qué proyecto es, por las carpetas en que se trabajó. Las de otro no se ofrecen: solo se cuentan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum Duenio {
    Este,
    /// Ninguna de sus carpetas es de un proyecto.
    Nadie,
    /// También trabajó en la carpeta de estos.
    Varios(Vec<String>),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Fuera {
    /// De la más nueva a la más vieja.
    pub conversaciones: Vec<DeFuera>,
    /// Las de otros proyectos.
    pub ajenas: u32,
    /// Por qué no se pudieron leer las de esa IA. Sin motivo: su aplicación no las deja leer.
    pub sin_leer: Vec<(Ia, Option<String>)>,
}

/// Para reconocerla antes de traerla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Asomo {
    pub mensajes: u32,
    pub primero: String,
    pub ultimo: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Traidas {
    pub hilos: Vec<Hilo>,
    pub fallas: Vec<(Cual, ErrorHilos)>,
}

pub trait Hilos: Send + Sync {
    /// El chat principal del proyecto. Lo crea si falta.
    fn principal(&self, proyecto: i64) -> Result<Hilo, ErrorHilos>;
    /// El hilo que trabaja en esa copia del repositorio. Lo crea si falta.
    fn de_copia(&self, proyecto: i64, copia: &Path) -> Result<Hilo, ErrorHilos>;
    /// Crea la copia y el hilo, y le envía su objetivo.
    fn abrir(&self, proyecto: i64, nuevo: Nuevo) -> Result<Abierto, ErrorHilos>;
    /// Abre las partes de una propuesta, como las dejó la persona. Una propuesta se abre una sola vez; si no se abrió
    /// ninguna parte, se puede volver a intentar.
    fn abrir_propuesta(&self, hilo: i64, propuesta: i64, partes: Vec<Nuevo>) -> Result<Apertura, ErrorHilos>;
    /// Lo deja guardado, con su objetivo: se abre solo cuando acaben los de `despues_de`.
    fn encadenar(&self, proyecto: i64, nuevo: Nuevo) -> Result<Encadenado, ErrorHilos>;
    /// Los que esperan, en orden de creación.
    fn encadenados(&self, proyecto: i64) -> Result<Vec<Encadenado>, ErrorHilos>;
    /// Lo abre ya, sin esperar a los que faltan ni contar con los que ya no están.
    fn abrir_encadenado(&self, id: i64) -> Result<Abierto, ErrorHilos>;
    /// Ya no se abrirá. Los que lo esperaban a él quedan parados.
    fn quitar_encadenado(&self, id: i64) -> Result<(), ErrorHilos>;
    /// Quién haría esa tarea ahora, según las reglas del proyecto. No envía nada.
    fn ensayar(&self, proyecto: i64, tarea: Tarea, nivel: Option<Nivel>) -> Result<Eleccion, ErrorHilos>;
    /// Lo mejor de lo que hay en ese proyecto para esa tarea, en cada nivel. No envía nada.
    fn balance(&self, proyecto: i64, tarea: Tarea) -> Result<Vec<PorNivel>, ErrorHilos>;
    /// Abre otro hilo con la conversación hasta ese turno y los archivos como quedaron entonces. No envía nada, y el
    /// original sigue igual.
    fn bifurcar(&self, hilo: i64, turno: i64, titulo: &str) -> Result<Abierto, ErrorHilos>;
    /// Entrega su resumen al chat principal. Si ya no estaba abierto, no hace nada.
    fn terminar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Lleva lo de su copia a la carpeta del proyecto, en este equipo. No lo termina.
    fn juntar(&self, hilo: i64) -> Result<Juntada, ErrorHilos>;
    /// Le cambia el nombre. Su carpeta y su rama siguen como estaban. El chat principal no tiene nombre propio.
    fn nombrar(&self, hilo: i64, nombre: &str) -> Result<(), ErrorHilos>;
    /// Lo saca de la vista. No toca su carpeta.
    fn archivar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Mueve su carpeta a la papelera, con todo. Si no se puede, el hilo queda como estaba.
    fn borrar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Lo deja abierto, con su carpeta donde estaba.
    fn restaurar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Borra para siempre una carpeta de la papelera.
    fn vaciar(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Cuándo se usó Malacate por primera vez en ese proyecto, en milisegundos Unix.
    fn estreno(&self, proyecto: i64) -> Result<Option<i64>, ErrorHilos>;
    /// Los que se abrieron a ciegas y siguen así. No salen en `todos`, `mapa` ni `resultados`; en lugar de sus avisos
    /// va `Aviso::Comparacion`. Trabajan siempre con la IA pedida: no hay relevo, espera de cuota ni ayudantes.
    fn ciegos(&self, proyecto: i64) -> Result<Vec<Hilo>, ErrorHilos>;
    /// Deja de ser ciego y pasa a ser un hilo como los demás.
    fn descubrir(&self, hilo: i64, titulo: &str) -> Result<Hilo, ErrorHilos>;
    /// Lo que dijo la IA después de su última acción. Vacío: nada.
    fn resumen(&self, hilo: i64) -> Result<String, ErrorHilos>;
    /// El principal, si ya existe, y los demás, menos los vaciados y los ciegos, en orden de creación.
    fn todos(&self, proyecto: i64) -> Result<Vec<Hilo>, ErrorHilos>;
    /// Guarda una imagen para mandarla con un mensaje de ese proyecto. PNG, JPEG o WebP, hasta 5 MB. La que nadie manda
    /// se borra al día siguiente.
    fn guardar_imagen(&self, proyecto: i64, datos: &[u8]) -> Result<i64, ErrorHilos>;
    fn imagen(&self, id: i64) -> Result<Vec<u8>, ErrorHilos>;
    /// Guarda el mensaje antes de volver; el turno corre aparte.
    fn enviar(&self, hilo: i64, envio: Envio) -> Result<EnCola, ErrorHilos>;
    fn cola(&self, hilo: i64) -> Result<Vec<EnCola>, ErrorHilos>;
    fn retirar(&self, mensaje: i64) -> Result<(), ErrorHilos>;
    fn detener(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Con `ia`, continúa esa aunque parezca no tener cuota.
    fn continuar(&self, hilo: i64, ia: Option<Ia>) -> Result<(), ErrorHilos>;
    /// Los últimos `cuantos` anteriores a `antes_de`, del más viejo al más nuevo.
    fn historia(&self, hilo: i64, antes_de: Option<i64>, cuantos: u32) -> Result<Vec<Evento>, ErrorHilos>;
    fn entorno(&self, hilo: i64) -> Result<Entorno, ErrorHilos>;
    /// La persona lo tiene a la vista.
    fn visto(&self, hilo: i64) -> Result<(), ErrorHilos>;
    /// Le escribe como Malacate, con lo que ya llevaba puesto y sin pasar de `Auto`. `Ocupado`: no está listo.
    fn avisar_de_github(&self, hilo: i64, texto: &str) -> Result<(), ErrorHilos>;
    /// Lo que se dijo en cualquier proyecto, lo más nuevo primero y sin distinguir acentos. No busca en los hilos ciegos ni en
    /// los que están en la papelera.
    fn buscar(&self, que: &str) -> Result<Vec<Encontrado>, ErrorHilos>;
    fn deshacible(&self, hilo: i64) -> Result<Deshacible, ErrorHilos>;
    /// Regresa los archivos a como estaban antes de ese turno, que tiene que ser el de `deshacible`. No toca commits ni lo que
    /// Git ignora. Devuelve los que dejó igual por ser muy grandes.
    fn deshacer(&self, hilo: i64, turno: i64) -> Result<Vec<String>, ErrorHilos>;
    fn rehacer(&self, hilo: i64, turno: i64) -> Result<Vec<String>, ErrorHilos>;
    /// Le pide a la IA del hilo que cuente sus cambios. Solo lee. Gasta un mensaje.
    fn pedir_recorrido(&self, hilo: i64) -> Result<EnCola, ErrorHilos>;
    fn recorrido(&self, hilo: i64) -> Result<Option<Recorrida>, ErrorHilos>;
    /// La última de cada nombre, antes y después.
    fn capturas(&self, hilo: i64) -> Result<Vec<Captura>, ErrorHilos>;
    /// Las que la persona tuvo con cada IA fuera de Malacate y pueden entrar a este proyecto. Tarda: lee sus registros.
    fn de_fuera(&self, proyecto: i64) -> Result<Fuera, ErrorHilos>;
    fn asomarse(&self, proyecto: i64, cual: &Cual) -> Result<Asomo, ErrorHilos>;
    /// Cada una entra como un hilo `Traido`. La original no cambia.
    fn traer(&self, proyecto: i64, cuales: &[Cual]) -> Result<Traidas, ErrorHilos>;
    fn cambios(&self, hilo: i64, periodo: Periodo) -> Result<Cambios, ErrorHilos>;
    /// Las líneas de un archivo de `cambios`. `antes` es cómo se llamaba, si se movió.
    fn detalle(&self, hilo: i64, periodo: Periodo, ruta: &str, antes: Option<&str>) -> Result<Detalle, ErrorHilos>;
    /// Los de su carpeta, sin los que Git ignora. `None`: sin repositorio no se listan.
    fn archivos(&self, hilo: i64) -> Result<Option<Vec<String>>, ErrorHilos>;
    fn archivo(&self, hilo: i64, ruta: &str) -> Result<Detalle, ErrorHilos>;
    fn mapa(&self, proyecto: i64) -> Result<Vec<Mapa>, ErrorHilos>;
    /// Las que faltan por enviar, en orden.
    fn notas(&self, hilo: i64) -> Result<Vec<Nota>, ErrorHilos>;
    fn anotar(&self, hilo: i64, sobre: Sobre, texto: &str) -> Result<Nota, ErrorHilos>;
    fn cambiar_nota(&self, nota: i64, texto: &str) -> Result<Nota, ErrorHilos>;
    fn quitar_nota(&self, nota: i64) -> Result<(), ErrorHilos>;
    /// Todas en un solo mensaje, después del texto de `envio`, que puede ir vacío. Al quedar en la cola se quitan.
    fn enviar_notas(&self, hilo: i64, envio: Envio) -> Result<EnCola, ErrorHilos>;
    /// Los que siguen ahí, de todos los hilos del proyecto, del más nuevo al más viejo.
    fn resultados(&self, proyecto: i64) -> Result<Vec<Resultado>, ErrorHilos>;
    /// `None`: la IA no ha informado cuánto ocupa.
    fn desglose(&self, hilo: i64, ia: Ia) -> Result<Option<Desglose>, ErrorHilos>;
    /// Olvida la sesión de esa IA: su próximo mensaje abre otra con un paquete. La conversación no se borra.
    fn liberar(&self, hilo: i64, ia: Ia) -> Result<(), ErrorHilos>;
    /// Lo que se le explica de Malacate a la IA del chat principal.
    fn manual(&self, proyecto: i64) -> Result<String, ErrorHilos>;
    /// Detiene todo y espera a que no quede ningún proceso.
    fn cerrar(&self);
}
