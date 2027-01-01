//! Todo el SQL del módulo.

use crate::buscar::Dicho;
use crate::calificar::Turno as PorCalificar;
use crate::deshacer::Hecho;
use crate::encadenar::Pendiente;
use crate::fallos::Acabado;
use crate::turno::Salida;
use contratos::ajustes::Ajustes;
use contratos::balanceador::Nivel;
use contratos::git::Inventario;
use contratos::hilos::*;
use contratos::motores::{Ia, UsoAnotado};
use contratos::permisos::Modo;
use contratos::reparto::Tarea;
use nucleo::rusqlite::{self, Connection, OptionalExtension, Row, Transaction, params};
use nucleo::{Base, ahora, tapar};
use std::collections::{HashMap, HashSet};

const TABLAS: &str = "
CREATE TABLE hilos (id INTEGER PRIMARY KEY, proyecto INTEGER NOT NULL UNIQUE, estado TEXT NOT NULL);
CREATE TABLE mensajes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hilo INTEGER NOT NULL REFERENCES hilos (id),
    envio TEXT NOT NULL,
    situacion TEXT NOT NULL CHECK (situacion IN ('en_cola', 'enviado', 'retirado')),
    turno INTEGER
);
CREATE TABLE turnos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hilo INTEGER NOT NULL REFERENCES hilos (id),
    mensaje INTEGER NOT NULL REFERENCES mensajes (id),
    ia TEXT NOT NULL,
    recibido INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE sesiones (hilo INTEGER NOT NULL REFERENCES hilos (id), ia TEXT NOT NULL, sesion TEXT NOT NULL, PRIMARY KEY (hilo, ia));
CREATE TABLE eventos (
    numero INTEGER PRIMARY KEY AUTOINCREMENT,
    hilo INTEGER NOT NULL REFERENCES hilos (id),
    turno INTEGER NOT NULL,
    cuando INTEGER NOT NULL,
    contenido TEXT NOT NULL
);
CREATE INDEX eventos_de_un_hilo ON eventos (hilo, numero);
";

const RELEVO: &str = "
ALTER TABLE sesiones ADD COLUMN decisiones TEXT NOT NULL DEFAULT '[]';
ALTER TABLE turnos ADD COLUMN medido INTEGER NOT NULL DEFAULT 0;
ALTER TABLE hilos ADD COLUMN espera TEXT;
ALTER TABLE mensajes ADD COLUMN insiste INTEGER NOT NULL DEFAULT 0;
CREATE INDEX eventos_de_un_turno ON eventos (turno, numero);
CREATE INDEX turnos_de_un_hilo ON turnos (hilo, id);
";

/// Un proyecto pasa a tener varios hilos: SQLite no quita un UNIQUE sin rehacer la tabla. Al volver a entrar las mismas
/// filas, las que las nombran quedan como estaban.
const COPIAS: &str = "
CREATE TABLE hilos_antes AS SELECT * FROM hilos;
PRAGMA defer_foreign_keys = ON;
DROP TABLE hilos;
CREATE TABLE hilos (
    id INTEGER PRIMARY KEY,
    proyecto INTEGER NOT NULL,
    copia TEXT NOT NULL DEFAULT '',
    estado TEXT NOT NULL,
    espera TEXT,
    UNIQUE (proyecto, copia)
);
INSERT INTO hilos (id, proyecto, estado, espera) SELECT id, proyecto, estado, espera FROM hilos_antes;
DROP TABLE hilos_antes;
";

/// Los archivos que había al empezar el turno, mientras no se cierre: si la app muere, dicen cuáles aparecieron.
const INVENTARIO: &str = "ALTER TABLE turnos ADD COLUMN antes TEXT;";

/// `desde` es el commit del que nació la copia; `entregas`, el número de la última que esa sesión recibió.
const PROPIOS: &str = r#"
ALTER TABLE hilos ADD COLUMN titulo TEXT;
ALTER TABLE hilos ADD COLUMN desde TEXT;
ALTER TABLE hilos ADD COLUMN situacion TEXT NOT NULL DEFAULT '"Abierto"';
ALTER TABLE sesiones ADD COLUMN entregas INTEGER NOT NULL DEFAULT 0;
"#;

/// Un ayudante comparte la carpeta de su padre en Plan: la copia solo es única entre los demás. `propuesta` es el
/// número del evento del que salió un hilo, y `propuestas` las que ya se reclamaron.
const AYUDANTES: &str = r#"
CREATE TABLE hilos_antes AS SELECT * FROM hilos;
PRAGMA defer_foreign_keys = ON;
DROP TABLE hilos;
CREATE TABLE hilos (
    id INTEGER PRIMARY KEY,
    proyecto INTEGER NOT NULL,
    copia TEXT NOT NULL DEFAULT '',
    estado TEXT NOT NULL,
    espera TEXT,
    titulo TEXT,
    desde TEXT,
    situacion TEXT NOT NULL DEFAULT '"Abierto"',
    padre INTEGER REFERENCES hilos (id),
    propuesta INTEGER
);
INSERT INTO hilos (id, proyecto, copia, estado, espera, titulo, desde, situacion)
    SELECT id, proyecto, copia, estado, espera, titulo, desde, situacion FROM hilos_antes;
DROP TABLE hilos_antes;
CREATE UNIQUE INDEX hilos_por_copia ON hilos (proyecto, copia) WHERE padre IS NULL;
CREATE INDEX ayudantes_de_un_hilo ON hilos (padre) WHERE padre IS NOT NULL;
CREATE TABLE propuestas (evento INTEGER PRIMARY KEY);
"#;

/// `visto` es el último evento que la persona tuvo a la vista, y `punto`, el commit que guarda cómo estaban los archivos
/// antes del turno. Lo que ya había se da por visto.
const REVISAR: &str = "
ALTER TABLE hilos ADD COLUMN visto INTEGER NOT NULL DEFAULT 0;
UPDATE hilos SET visto = COALESCE((SELECT MAX(numero) FROM eventos WHERE hilo = hilos.id), 0);
ALTER TABLE turnos ADD COLUMN punto TEXT;
CREATE TABLE notas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hilo INTEGER NOT NULL REFERENCES hilos (id),
    sobre TEXT NOT NULL,
    texto TEXT NOT NULL,
    creada INTEGER NOT NULL
);
";

const AGENTES: &str = "ALTER TABLE hilos ADD COLUMN agente INTEGER;";

/// Las skills que esa sesión ya conoce.
const SKILLS: &str = "ALTER TABLE sesiones ADD COLUMN skills TEXT NOT NULL DEFAULT '';";

/// Lo aprobado de los archivos de IA que esa sesión ya recibió.
const INSTRUCCIONES: &str = "ALTER TABLE sesiones ADD COLUMN instrucciones TEXT NOT NULL DEFAULT '';";

/// Forma parte de una comparación sin resolver.
const CIEGOS: &str = "ALTER TABLE hilos ADD COLUMN ciego INTEGER NOT NULL DEFAULT 0;";

/// La regla que solo recibe ese hilo, mientras se ensaya.
const ENSAYOS: &str = "ALTER TABLE hilos ADD COLUMN ensaya TEXT;";

/// El archivo se llama como su `id`. `mensaje` es el último que la llevó.
const IMAGENES: &str = "
CREATE TABLE imagenes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    formato TEXT NOT NULL,
    creada INTEGER NOT NULL,
    mensaje INTEGER REFERENCES mensajes (id)
);
";

/// Lo hizo en una sesión de paso: no cuenta como visto por esa IA.
const APARTE: &str = "
ALTER TABLE turnos ADD COLUMN aparte INTEGER NOT NULL DEFAULT 0;
CREATE INDEX turnos_por_quien ON turnos (hilo, aparte, id DESC);
";

/// `dirigido`: lo abrió el principal. `debe`: el principal espera lo que haga. `autor`: quién escribió ese mensaje.
const DIRIGIDOS: &str = r#"
ALTER TABLE hilos ADD COLUMN dirigido INTEGER NOT NULL DEFAULT 0;
ALTER TABLE hilos ADD COLUMN debe INTEGER NOT NULL DEFAULT 0;
ALTER TABLE mensajes ADD COLUMN autor TEXT NOT NULL DEFAULT '"Persona"';
ALTER TABLE sesiones ADD COLUMN manual TEXT NOT NULL DEFAULT '';
"#;

/// Cómo estaban los archivos al deshacer ese turno, para rehacerlo. Los que se deshicieron juntos llevan la misma.
const DESHECHOS: &str = "ALTER TABLE turnos ADD COLUMN deshecho TEXT;";

/// 0: su copia no se prepara; 1: falta prepararla; 2: ya se preparó.
const PREPARAR: &str = "ALTER TABLE hilos ADD COLUMN preparar INTEGER NOT NULL DEFAULT 0;";

/// Los que se abren solos cuando acaben otros. `nuevo` es un `Nuevo`, con a quién espera. `abriendo`: ya lo tomó
/// alguien.
const ENCADENADOS: &str = "
CREATE TABLE encadenados (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proyecto INTEGER NOT NULL,
    nuevo TEXT NOT NULL,
    autor TEXT NOT NULL,
    propuesta INTEGER,
    parado TEXT,
    abriendo INTEGER NOT NULL DEFAULT 0
);
";

/// De dónde vino cada hilo traído, y toda sesión que abrió Malacate: esas no se traen, porque ya están aquí. `sesiones`
/// solo guarda la última de cada IA.
const TRAIDAS: &str = "
CREATE TABLE traidas (hilo INTEGER PRIMARY KEY REFERENCES hilos (id), ia TEXT NOT NULL, sesion TEXT NOT NULL, carpeta TEXT NOT NULL, UNIQUE (ia, sesion));
CREATE TABLE sesiones_suyas (ia TEXT NOT NULL, sesion TEXT NOT NULL, PRIMARY KEY (ia, sesion));
INSERT OR IGNORE INTO sesiones_suyas SELECT ia, sesion FROM sesiones;
CREATE TRIGGER sesion_suya AFTER INSERT ON sesiones BEGIN
    INSERT OR IGNORE INTO sesiones_suyas VALUES (NEW.ia, NEW.sesion);
END;
";

pub(crate) struct SinMedir {
    pub turno: i64,
    pub hilo: i64,
    pub proyecto: i64,
    pub envio: Option<Envio>,
    /// La persona cambió de IA, modelo o esfuerzo con este mensaje. Lo que sigue puesto, o un reintento, no es elegir.
    pub eligio: bool,
}

/// De dónde viene un hilo traído.
pub(crate) struct Vino {
    pub cual: Cual,
    pub titulo: String,
    pub carpeta: String,
    /// Va al final.
    pub nota: Contenido,
}

impl Vino {
    /// Lo que habría mandado desde aquí.
    fn envio(&self, texto: &str) -> Envio {
        Envio {
            texto: tapar(texto),
            ia: Some(self.cual.ia),
            modelo: None,
            esfuerzo: None,
            modo: Modo::Preguntar,
            tarea: None,
            nivel: None,
            imagenes: Vec::new(),
            formato: None,
            revisor: None,
        }
    }
}

/// Un intercambio de los que vienen.
pub(crate) struct Contado {
    pub cuando: i64,
    pub persona: String,
    pub contenidos: Vec<Contenido>,
}

/// Lo que una sesión ya recibió, además de la conversación.
#[derive(Clone, Default)]
pub(crate) struct Sabe {
    /// Como lo devolvió `Contexto::conoce`.
    pub proyecto: String,
    /// Número del último evento `Entrega`.
    pub entregas: i64,
    /// Las skills que se le nombraron, como las escribió `Interno::skills`.
    pub skills: String,
    /// Lo aprobado de los archivos de IA que se le dio.
    pub instrucciones: String,
    /// Lo que se le explicó de Malacate.
    pub manual: String,
}

/// Espera sin la persona: al cerrar la app se queda así y al abrirla sigue.
pub(crate) fn espera_sola(estado: &Estado) -> bool {
    matches!(estado, Estado::EsperaCuota { .. } | Estado::EsperaLugar)
}

pub(crate) fn en_marcha(estado: &Estado) -> bool {
    matches!(estado, Estado::Trabajando | Estado::EsperaPermiso) || espera_sola(estado)
}

fn json<T>(resultado: serde_json::Result<T>) -> rusqlite::Result<T> {
    resultado.map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

#[derive(Clone)]
pub(crate) struct Repositorio(Base);

impl Repositorio {
    pub fn nuevo(base: Base) -> Result<Self, ErrorHilos> {
        base.migrar(
            "hilos",
            &[
                TABLAS,
                RELEVO,
                COPIAS,
                INVENTARIO,
                PROPIOS,
                AYUDANTES,
                REVISAR,
                CIEGOS,
                AGENTES,
                SKILLS,
                ENSAYOS,
                IMAGENES,
                APARTE,
                INSTRUCCIONES,
                DIRIGIDOS,
                DESHECHOS,
                PREPARAR,
                ENCADENADOS,
                TRAIDAS,
            ],
        )
        .map_err(|e| ErrorHilos::Base(e.to_string()))?;
        Ok(Self(base))
    }

    fn con<T>(&self, f: impl FnOnce(&Transaction) -> rusqlite::Result<T>) -> Result<T, ErrorHilos> {
        self.0
            .con(|conexion| {
                let cambio = conexion.transaction()?;
                let valor = f(&cambio)?;
                cambio.commit()?;
                Ok(valor)
            })
            .map_err(|e| ErrorHilos::Base(e.to_string()))
    }

    /// El hilo de esa copia, o el principal con `""`. Lo crea si falta.
    pub fn abrir_hilo(&self, proyecto: i64, copia: &str) -> Result<Hilo, ErrorHilos> {
        self.con(|c| {
            let listo = json(serde_json::to_string(&Estado::Listo))?;
            c.execute(
                "INSERT OR IGNORE INTO hilos (proyecto, copia, estado) VALUES (?1, ?2, ?3)",
                params![proyecto, copia, listo],
            )?;
            c.query_row(
                &format!("SELECT {HILO} FROM hilos WHERE proyecto = ?1 AND copia = ?2 AND padre IS NULL"),
                params![proyecto, copia],
                leer_hilo,
            )
        })
    }

    pub fn crear_ayudante(
        &self,
        padre: &Hilo,
        copia: &str,
        titulo: &str,
        desde: Option<&str>,
    ) -> Result<i64, ErrorHilos> {
        self.con(|c| {
            let listo = json(serde_json::to_string(&Estado::Listo))?;
            c.execute(
                "INSERT INTO hilos (proyecto, padre, copia, estado, titulo, desde) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![padre.proyecto, padre.id, copia, listo, tapar(titulo), desde],
            )?;
            Ok(c.last_insert_rowid())
        })
    }

    pub fn ayudantes(&self, padre: i64) -> Result<Vec<Hilo>, ErrorHilos> {
        self.con(|c| {
            c.prepare(&format!("SELECT {HILO} FROM hilos WHERE padre = ?1 ORDER BY id"))?
                .query_map([padre], leer_hilo)?
                .collect()
        })
    }

    /// Si esa carpeta es la copia propia de un ayudante.
    pub fn de_ayudante(&self, proyecto: i64, copia: &str) -> Result<bool, ErrorHilos> {
        self.con(|c| {
            c.query_row(
                "SELECT EXISTS (SELECT 1 FROM hilos h JOIN hilos p ON p.id = h.padre
                 WHERE h.proyecto = ?1 AND h.copia = ?2 AND p.copia <> h.copia AND h.situacion <> ?3)",
                params![proyecto, copia, json(serde_json::to_string(&Situacion::Vaciado))?],
                |f| f.get(0),
            )
        })
    }

    /// Con qué se abrió su último turno.
    pub fn ultimo_inicio(&self, hilo: i64) -> Result<Option<(Ia, Option<String>, Modo)>, ErrorHilos> {
        self.inicio(hilo, "")
    }

    /// Sin los turnos en `Plan`, que no tocan archivos.
    pub fn ultimo_que_escribio(&self, hilo: i64) -> Result<Option<(Ia, Option<String>, Modo)>, ErrorHilos> {
        self.inicio(hilo, "AND json_extract(contenido, '$.dato.modo') <> 'Plan'")
    }

    fn inicio(&self, hilo: i64, ademas: &str) -> Result<Option<(Ia, Option<String>, Modo)>, ErrorHilos> {
        let contenido: Option<Evento> = self.con(|c| {
            c.query_row(
                &format!(
                    "SELECT numero, turno, cuando, contenido FROM eventos
                     WHERE hilo = ?1 AND contenido LIKE '{{\"tipo\":\"Inicio\"%' {ademas}
                     ORDER BY numero DESC LIMIT 1"
                ),
                [hilo],
                evento,
            )
            .optional()
        })?;
        Ok(contenido.and_then(|e| match e.contenido {
            Contenido::Inicio { ia, modelo, modo, .. } => Some((ia, modelo, modo)),
            _ => None,
        }))
    }

    /// Las partes propuestas en ese evento de ese hilo.
    pub fn es_propuesta(&self, hilo: i64, numero: i64) -> Result<bool, ErrorHilos> {
        self.con(|c| {
            c.query_row(
                "SELECT EXISTS (SELECT 1 FROM eventos WHERE hilo = ?1 AND numero = ?2
                 AND contenido LIKE '{\"tipo\":\"Propuesta\",%')",
                [hilo, numero],
                |f| f.get(0),
            )
        })
    }

    /// `false`: ya la había reclamado otro.
    pub fn reclamar(&self, propuesta: i64) -> Result<bool, ErrorHilos> {
        self.con(|c| Ok(c.execute("INSERT OR IGNORE INTO propuestas (evento) VALUES (?1)", [propuesta])? == 1))
    }

    pub fn soltar_propuesta(&self, propuesta: i64) -> Result<(), ErrorHilos> {
        self.con(|c| c.execute("DELETE FROM propuestas WHERE evento = ?1", [propuesta]).map(drop))
    }

    /// Con `dirigido`, además el principal espera lo que haga.
    pub fn salio_de(&self, hilo: i64, propuesta: i64, dirigido: bool) -> Result<(), ErrorHilos> {
        let cambio = "UPDATE hilos SET propuesta = ?2, dirigido = ?3, debe = ?3 WHERE id = ?1";
        self.con(|c| c.execute(cambio, params![hilo, propuesta, dirigido]).map(drop))
    }

    pub fn deber(&self, hilo: i64, debe: bool) -> Result<(), ErrorHilos> {
        self.con(|c| c.execute("UPDATE hilos SET debe = ?2 WHERE id = ?1", params![hilo, debe]).map(drop))
    }

    /// Los que el principal espera.
    pub fn deben(&self, proyecto: i64) -> Result<Vec<Hilo>, ErrorHilos> {
        self.con(|c| {
            c.prepare(&format!("SELECT {HILO} FROM hilos WHERE proyecto = ?1 AND debe ORDER BY id"))?
                .query_map([proyecto], leer_hilo)?
                .collect()
        })
    }

    pub fn saldar(&self, proyecto: i64) -> Result<(), ErrorHilos> {
        self.con(|c| c.execute("UPDATE hilos SET debe = 0 WHERE proyecto = ?1", [proyecto]).map(drop))
    }

    pub fn saldar_estos(&self, hilos: &[i64]) -> Result<(), ErrorHilos> {
        self.con(|c| hilos.iter().try_for_each(|h| c.execute("UPDATE hilos SET debe = 0 WHERE id = ?1", [h]).map(drop)))
    }

    /// Los que ya entregaron, si el principal recibió hasta la entrega de ese número.
    pub fn saldar_entregados(&self, principal: i64, hasta: i64) -> Result<(), ErrorHilos> {
        self.con(|c| {
            c.execute(
                "UPDATE hilos SET debe = 0 WHERE debe AND situacion = ?3 AND ?2 >= (
                     SELECT MAX(numero) FROM eventos WHERE hilo = ?1 AND contenido LIKE '{\"tipo\":\"Entrega\"%'
                     AND json_extract(contenido, '$.dato.hilo') = hilos.id)",
                params![principal, hasta, json(serde_json::to_string(&Situacion::Terminado))?],
            )
            .map(drop)
        })
    }

    /// Cuántas veces siguió solo desde lo último que escribió la persona.
    pub fn retomas(&self, principal: i64) -> Result<usize, ErrorHilos> {
        self.con(|c| {
            let malacate = json(serde_json::to_string(&Autor::Malacate))?;
            c.query_row(
                "SELECT COUNT(*) FROM mensajes WHERE hilo = ?1 AND autor = ?2 AND id > COALESCE(
                     (SELECT MAX(id) FROM mensajes WHERE hilo = ?1 AND autor <> ?2 AND situacion <> 'retirado'), 0)",
                params![principal, malacate],
                |f| f.get::<_, i64>(0).map(|n| n as usize),
            )
        })
    }

    pub fn autor(&self, mensaje: i64) -> Result<Autor, ErrorHilos> {
        self.con(|c| {
            let autor = c.query_row("SELECT autor FROM mensajes WHERE id = ?1", [mensaje], |f| f.get::<_, String>(0));
            Ok(autor.optional()?.map(|a| json(serde_json::from_str(&a))).transpose()?.unwrap_or_default())
        })
    }

    /// El último mensaje que recibió o va a recibir.
    pub fn ultimo_envio(&self, hilo: i64) -> Result<Option<Envio>, ErrorHilos> {
        let ultimo = "SELECT id, envio, autor FROM mensajes WHERE hilo = ?1 AND situacion <> 'retirado' ORDER BY id DESC LIMIT 1";
        self.con(|c| c.query_row(ultimo, [hilo], en_cola).optional()).map(|m| m.map(|m| m.envio))
    }

    /// Las que la app no alcanzó a cerrar. Si algún hilo suyo llegó a tener mensaje, queda abierta, aunque falten
    /// partes: repetirlas a ciegas es peor que pedirlas otra vez. Si no, se puede volver a abrir.
    pub fn recuperar_propuestas(&self) -> Result<(), ErrorHilos> {
        self.con(|c| {
            let dicha = "SELECT 1 FROM eventos e WHERE e.contenido =
                         json_object('tipo', 'PropuestaAbierta', 'dato', json_object('propuesta', p.evento))";
            let a_medias: Vec<(i64, i64, i64, bool)> = c
                .prepare(&format!(
                    "SELECT p.evento, e.hilo, e.turno, EXISTS (SELECT 1 FROM hilos h JOIN mensajes m ON m.hilo = h.id
                                                               WHERE h.propuesta = p.evento)
                     FROM propuestas p JOIN eventos e ON e.numero = p.evento WHERE NOT EXISTS ({dicha})"
                ))?
                .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)))?
                .collect::<rusqlite::Result<_>>()?;
            for (propuesta, hilo, turno, empezada) in a_medias {
                if empezada {
                    agregar(c, hilo, turno, &[Contenido::PropuestaAbierta { propuesta }], None)?;
                } else {
                    c.execute("DELETE FROM propuestas WHERE evento = ?1", [propuesta])?;
                    c.execute("DELETE FROM encadenados WHERE propuesta = ?1", [propuesta])?;
                }
            }
            Ok(())
        })
    }

    pub fn encadenar(
        &self,
        proyecto: i64,
        nuevo: &Nuevo,
        propuesta: Option<i64>,
        autor: Autor,
    ) -> Result<i64, ErrorHilos> {
        self.con(|c| {
            let (nuevo, autor) = (json(serde_json::to_string(nuevo))?, json(serde_json::to_string(&autor))?);
            c.execute(
                "INSERT INTO encadenados (proyecto, nuevo, autor, propuesta) VALUES (?1, ?2, ?3, ?4)",
                params![proyecto, nuevo, autor, propuesta],
            )?;
            Ok(c.last_insert_rowid())
        })
    }

    pub fn encadenados(&self, proyecto: i64) -> Result<Vec<Pendiente>, ErrorHilos> {
        self.con(|c| {
            c.prepare(&format!("SELECT {ENCADENADO} FROM encadenados WHERE proyecto = ?1 ORDER BY id"))?
                .query_map([proyecto], leer_encadenado)?
                .collect()
        })
    }

    pub fn encadenado(&self, id: i64) -> Result<Option<Pendiente>, ErrorHilos> {
        let suyo = format!("SELECT {ENCADENADO} FROM encadenados WHERE id = ?1");
        self.con(|c| c.query_row(&suyo, [id], leer_encadenado).optional())
    }

    /// `false`: ya lo está abriendo otro, o ya no está.
    pub fn reclamar_encadenado(&self, id: i64) -> Result<bool, ErrorHilos> {
        let tomar = "UPDATE encadenados SET abriendo = 1, parado = NULL WHERE id = ?1 AND NOT abriendo";
        self.con(|c| Ok(c.execute(tomar, [id])? == 1))
    }

    pub fn parar_encadenado(&self, id: i64, parado: &Parado) -> Result<(), ErrorHilos> {
        self.con(|c| {
            let parado = json(serde_json::to_string(parado))?;
            c.execute("UPDATE encadenados SET abriendo = 0, parado = ?2 WHERE id = ?1", params![id, parado]).map(drop)
        })
    }

    /// Ya es ese hilo: también para los que lo esperaban a él.
    pub fn encadenado_abierto(
        &self,
        id: i64,
        hilo: i64,
        propuesta: Option<i64>,
        dirigido: bool,
    ) -> Result<(), ErrorHilos> {
        self.con(|c| {
            c.execute(
                "UPDATE hilos SET propuesta = ?2, dirigido = ?3, debe = ?3 WHERE id = ?1",
                params![hilo, propuesta, dirigido],
            )?;
            c.execute("DELETE FROM encadenados WHERE id = ?1", [id])?;
            let otros: Vec<Pendiente> = c
                .prepare(&format!("SELECT {ENCADENADO} FROM encadenados"))?
                .query_map([], leer_encadenado)?
                .collect::<rusqlite::Result<_>>()?;
            for mut otro in otros {
                let suyos = &mut otro.nuevo.despues_de;
                if suyos.contains(&Tras::Encadenado(id)) {
                    suyos.iter_mut().filter(|t| **t == Tras::Encadenado(id)).for_each(|t| *t = Tras::Hilo(hilo));
                    let nuevo = json(serde_json::to_string(&otro.nuevo))?;
                    c.execute("UPDATE encadenados SET nuevo = ?2 WHERE id = ?1", params![otro.id, nuevo])?;
                }
            }
            Ok(())
        })
    }

    /// Su proyecto. `None`: ya no estaba, o se está abriendo.
    pub fn quitar_encadenado(&self, id: i64) -> Result<Option<i64>, ErrorHilos> {
        let quitar = "DELETE FROM encadenados WHERE id = ?1 AND NOT abriendo RETURNING proyecto";
        self.con(|c| c.query_row(quitar, [id], |f| f.get(0)).optional())
    }

    /// Los que la app no alcanzó a abrir se intentan otra vez. Devuelve los proyectos que tienen alguno.
    pub fn recuperar_encadenados(&self) -> Result<Vec<i64>, ErrorHilos> {
        self.con(|c| {
            c.execute("UPDATE encadenados SET abriendo = 0", [])?;
            c.prepare("SELECT DISTINCT proyecto FROM encadenados")?.query_map([], |f| f.get(0))?.collect()
        })
    }

    pub fn estreno(&self, proyecto: i64) -> Result<Option<i64>, ErrorHilos> {
        let consulta = "SELECT min(cuando) FROM eventos WHERE hilo IN (SELECT id FROM hilos WHERE proyecto = ?1)";
        self.con(|c| c.query_row(consulta, [proyecto], |f| f.get(0)))
    }

    pub fn todos(&self, proyecto: i64) -> Result<Vec<Hilo>, ErrorHilos> {
        let todos: Vec<Hilo> = self.con(|c| {
            c.prepare(&format!("SELECT {HILO} FROM hilos WHERE proyecto = ?1 ORDER BY id"))?
                .query_map([proyecto], leer_hilo)?
                .collect()
        })?;
        Ok(todos.into_iter().filter(|h| h.situacion != Situacion::Vaciado).collect())
    }

    /// El proyecto de cada uno.
    pub fn ciegos(&self) -> Result<HashMap<i64, i64>, ErrorHilos> {
        self.con(|c| {
            c.prepare("SELECT id, proyecto FROM hilos WHERE ciego")?
                .query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?
                .collect()
        })
    }

    pub fn poner_agente(&self, hilo: i64, agente: i64) -> Result<(), ErrorHilos> {
        self.con(|c| c.execute("UPDATE hilos SET agente = ?2 WHERE id = ?1", [hilo, agente]).map(drop))
    }

    pub fn cegar(&self, hilo: i64, ensaya: Option<&str>) -> Result<(), ErrorHilos> {
        self.con(|c| {
            c.execute("UPDATE hilos SET ciego = 1, ensaya = ?2 WHERE id = ?1", params![hilo, ensaya]).map(drop)
        })
    }

    pub fn ensaya(&self, hilo: i64) -> Result<Option<String>, ErrorHilos> {
        self.con(|c| c.query_row("SELECT ensaya FROM hilos WHERE id = ?1", [hilo], |f| f.get(0)))
    }

    pub fn descubrir(&self, hilo: i64, titulo: &str) -> Result<Hilo, ErrorHilos> {
        self.con(|c| {
            c.execute(
                "UPDATE hilos SET ciego = 0, ensaya = NULL, titulo = ?2 WHERE id = ?1",
                params![hilo, tapar(titulo)],
            )
        })?;
        self.hilo(hilo)
    }

    pub fn renombrar(&self, hilo: i64, nombre: &str) -> Result<Hilo, ErrorHilos> {
        self.con(|c| c.execute("UPDATE hilos SET titulo = ?2 WHERE id = ?1", params![hilo, tapar(nombre)]).map(drop))?;
        self.hilo(hilo)
    }

    pub fn sesiones_suyas(&self, ia: Ia) -> Result<HashSet<String>, ErrorHilos> {
        self.con(|c| {
            c.prepare("SELECT sesion FROM sesiones_suyas WHERE ia = ?1")?
                .query_map([json(serde_json::to_string(&ia))?], |f| f.get(0))?
                .collect()
        })
    }

    /// En qué proyecto está cada una de esa IA.
    pub fn traidas(&self, ia: Ia) -> Result<HashMap<String, i64>, ErrorHilos> {
        self.con(|c| {
            c.prepare("SELECT t.sesion, h.proyecto FROM traidas t JOIN hilos h ON h.id = t.hilo WHERE t.ia = ?1")?
                .query_map([json(serde_json::to_string(&ia))?], |f| Ok((f.get(0)?, f.get(1)?)))?
                .collect()
        })
    }

    pub fn de_donde_vino(&self, hilo: i64) -> Result<Option<String>, ErrorHilos> {
        self.con(|c| c.query_row("SELECT carpeta FROM traidas WHERE hilo = ?1", [hilo], |f| f.get(0)).optional())
    }

    pub fn olvidar_traida(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.con(|c| c.execute("DELETE FROM traidas WHERE hilo = ?1", [hilo]).map(drop))
    }

    /// Entra completa o no entra. Cada intercambio es un turno, con su hora de entonces.
    pub fn traer(&self, proyecto: i64, copia: &str, de: &Vino, turnos: &[Contado]) -> Result<Hilo, ErrorHilos> {
        let hilo = self.con(|c| {
            let texto_de_ia = json(serde_json::to_string(&de.cual.ia))?;
            c.execute(
                "INSERT INTO hilos (proyecto, copia, estado, titulo, situacion) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    proyecto,
                    copia,
                    json(serde_json::to_string(&Estado::Listo))?,
                    tapar(&de.titulo),
                    json(serde_json::to_string(&Situacion::Traido))?
                ],
            )?;
            let hilo = c.last_insert_rowid();
            c.execute(
                "INSERT INTO traidas (hilo, ia, sesion, carpeta) VALUES (?1, ?2, ?3, ?4)",
                params![hilo, texto_de_ia, de.cual.id, de.carpeta],
            )?;
            let mut anotar =
                c.prepare("INSERT INTO eventos (hilo, turno, cuando, contenido) VALUES (?1, ?2, ?3, ?4)")?;
            let (mut turno, mut cuando) = (0, 0);
            for contado in turnos {
                let envio = de.envio(&contado.persona);
                c.execute(
                    "INSERT INTO mensajes (hilo, envio, situacion) VALUES (?1, ?2, 'enviado')",
                    params![hilo, json(serde_json::to_string(&envio))?],
                )?;
                let mensaje = c.last_insert_rowid();
                c.execute(
                    "INSERT INTO turnos (hilo, mensaje, ia, recibido, medido) VALUES (?1, ?2, ?3, 1, 1)",
                    params![hilo, mensaje, texto_de_ia],
                )?;
                turno = c.last_insert_rowid();
                cuando = contado.cuando;
                c.execute("UPDATE mensajes SET turno = ?1 WHERE id = ?2", [turno, mensaje])?;
                for contenido in contado.contenidos.iter().map(tapado) {
                    anotar.execute(params![hilo, turno, cuando, json(serde_json::to_string(&contenido))?])?;
                }
            }
            anotar.execute(params![hilo, turno, cuando, json(serde_json::to_string(&de.nota))?])?;
            c.execute(
                "UPDATE hilos SET visto = (SELECT MAX(numero) FROM eventos WHERE hilo = ?1) WHERE id = ?1",
                [hilo],
            )?;
            Ok(hilo)
        })?;
        self.hilo(hilo)
    }

    /// Ya tiene dónde trabajar.
    pub fn con_carpeta(&self, hilo: i64, copia: &str, desde: &str) -> Result<(), ErrorHilos> {
        self.con(|c| {
            c.execute(
                "UPDATE hilos SET copia = ?2, desde = ?3, preparar = 1 WHERE id = ?1",
                params![hilo, copia, desde],
            )?;
            situar(c, hilo, Situacion::Abierto)
        })
    }

    /// Lo que ya está en disco pasa a ser un hilo.
    pub fn nombrar(&self, hilo: i64, titulo: &str, desde: &str) -> Result<Hilo, ErrorHilos> {
        self.con(|c| {
            c.execute("UPDATE hilos SET titulo = ?2, desde = ?3 WHERE id = ?1", params![hilo, tapar(titulo), desde])
        })?;
        self.hilo(hilo)
    }

    pub fn por_preparar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.con(|c| c.execute("UPDATE hilos SET preparar = 1 WHERE id = ?1", [hilo]))?;
        Ok(())
    }

    pub fn preparado(&self, hilo: i64) -> Result<(), ErrorHilos> {
        self.con(|c| c.execute("UPDATE hilos SET preparar = 2 WHERE id = ?1", [hilo]))?;
        Ok(())
    }

    /// `None`: su copia no se prepara. Si no, si ya se hizo.
    pub fn preparacion(&self, hilo: i64) -> Result<Option<bool>, ErrorHilos> {
        let cual: i64 = self.con(|c| c.query_row("SELECT preparar FROM hilos WHERE id = ?1", [hilo], |f| f.get(0)))?;
        Ok((cual > 0).then_some(cual == 2))
    }

    pub fn desde(&self, hilo: i64) -> Result<Option<String>, ErrorHilos> {
        self.con(|c| c.query_row("SELECT desde FROM hilos WHERE id = ?1", [hilo], |f| f.get(0)))
    }

    pub fn situar(&self, hilo: i64, situacion: Situacion) -> Result<Hilo, ErrorHilos> {
        self.con(|c| situar(c, hilo, situacion))?;
        self.hilo(hilo)
    }

    /// Deja la entrega en el principal y el hilo terminado, las dos cosas o ninguna. `None`: ya no estaba abierto.
    pub fn entregar(&self, principal: i64, entrega: Entrega) -> Result<Option<Evento>, ErrorHilos> {
        self.con(|c| {
            let abierto = c.query_row(&format!("SELECT {HILO} FROM hilos WHERE id = ?1"), [entrega.hilo], leer_hilo)?;
            if abierto.situacion != Situacion::Abierto {
                return Ok(None);
            }
            situar(c, entrega.hilo, Situacion::Terminado)?;
            let ultimo = "SELECT COALESCE(MAX(id), 0) FROM turnos WHERE hilo = ?1";
            let turno = c.query_row(ultimo, [principal], |f| f.get(0))?;
            Ok(agregar(c, principal, turno, &[Contenido::Entrega(entrega)], None)?.pop())
        })
    }

    /// Las que llegaron después de ese evento, de la más vieja a la más nueva.
    pub fn entregas(&self, hilo: i64, despues_de: i64) -> Result<Vec<Evento>, ErrorHilos> {
        self.con(|c| {
            c.prepare(
                "SELECT numero, turno, cuando, contenido FROM eventos
                 WHERE hilo = ?1 AND numero > ?2 AND contenido LIKE '{\"tipo\":\"Entrega\"%' ORDER BY numero",
            )?
            .query_map([hilo, despues_de], evento)?
            .collect()
        })
    }

    pub fn hilo(&self, id: i64) -> Result<Hilo, ErrorHilos> {
        self.con(|c| c.query_row(&format!("SELECT {HILO} FROM hilos WHERE id = ?1"), [id], leer_hilo).optional())?
            .ok_or(ErrorHilos::NoExiste)
    }

    /// Los que tenían un turno en marcha o un mensaje que no alcanzó a salir.
    pub fn a_medias(&self) -> Result<Vec<(i64, Estado)>, ErrorHilos> {
        let todos: Vec<(i64, String, bool)> = self.con(|c| {
            c.prepare(
                "SELECT id, estado, EXISTS (SELECT 1 FROM mensajes m WHERE m.hilo = hilos.id AND situacion = 'en_cola')
                 FROM hilos",
            )?
            .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))?
            .collect()
        })?;
        let a_medias = |(id, estado, cola): (i64, String, bool)| {
            let estado = serde_json::from_str(&estado).ok()?;
            (en_marcha(&estado) || cola && estado == Estado::Listo).then_some((id, estado))
        };
        Ok(todos.into_iter().filter_map(a_medias).collect())
    }

    /// Devuelve el mensaje y cómo estaba el hilo al guardarlo; lo deja abierto. `insiste`: quiere a esa IA aunque no
    /// tenga cuota.
    pub fn encolar(&self, hilo: i64, envio: &Envio, insiste: bool, autor: Autor) -> Result<(i64, Hilo), ErrorHilos> {
        self.con(|c| {
            let como = c.query_row(&format!("SELECT {HILO} FROM hilos WHERE id = ?1"), [hilo], leer_hilo)?;
            if sin_carpeta(como.situacion) {
                return Ok(Err(ErrorHilos::EnPapelera));
            }
            situar(c, hilo, Situacion::Abierto)?;
            let texto = json(serde_json::to_string(envio))?;
            c.execute(
                "INSERT INTO mensajes (hilo, envio, situacion, insiste, autor) VALUES (?1, ?2, 'en_cola', ?3, ?4)",
                params![hilo, texto, insiste, json(serde_json::to_string(&autor))?],
            )?;
            let mensaje = c.last_insert_rowid();
            for imagen in &envio.imagenes {
                c.execute(
                    "UPDATE imagenes SET mensaje = ?1 WHERE id = ?2 AND proyecto = ?3",
                    params![mensaje, imagen, como.proyecto],
                )?;
            }
            Ok(Ok((mensaje, como)))
        })?
    }

    pub fn cola(&self, hilo: i64) -> Result<Vec<EnCola>, ErrorHilos> {
        self.con(|c| {
            c.prepare("SELECT id, envio, autor FROM mensajes WHERE hilo = ?1 AND situacion = 'en_cola' ORDER BY id")?
                .query_map([hilo], en_cola)?
                .collect()
        })
    }

    /// El que sigue en la cola.
    pub fn siguiente(&self, hilo: i64) -> Result<Option<Salida>, ErrorHilos> {
        self.con(|c| {
            c.query_row(
                "SELECT id, envio, autor, insiste FROM mensajes WHERE hilo = ?1 AND situacion = 'en_cola' ORDER BY id LIMIT 1",
                [hilo],
                |f| {
                    let EnCola { id, envio, .. } = en_cola(f)?;
                    let forzada = envio.ia.filter(|_| f.get(3).unwrap_or(false));
                    Ok(Salida { en_cola: true, forzada, ..Salida::nueva(id) })
                },
            )
            .optional()
        })
    }

    /// El hilo del mensaje retirado.
    pub fn retirar(&self, mensaje: i64) -> Result<i64, ErrorHilos> {
        let retirado = self.con(|c| {
            let retirado = c
                .query_row(
                    "UPDATE mensajes SET situacion = 'retirado' WHERE id = ?1 AND situacion = 'en_cola' RETURNING hilo",
                    [mensaje],
                    |f| f.get(0),
                )
                .optional()?;
            if let Some(hilo) = retirado {
                tapar_mensaje(c, mensaje)?;
                return Ok(Ok(hilo));
            }
            let situacion: Option<String> =
                c.query_row("SELECT situacion FROM mensajes WHERE id = ?1", [mensaje], |f| f.get(0)).optional()?;
            Ok(Err(match situacion.as_deref() {
                Some("enviado") => ErrorHilos::YaEnviado,
                _ => ErrorHilos::NoExiste,
            }))
        })?;
        let _ = self.0.limpiar();
        retirado
    }

    /// El último turno: su número, el mensaje que lo abrió y si la IA lo acabó.
    pub fn ultimo_turno(&self, hilo: i64) -> Result<Option<(i64, EnCola, bool)>, ErrorHilos> {
        self.con(|c| {
            c.query_row(
                "SELECT m.id, m.envio, m.autor, t.id,
                        EXISTS (SELECT 1 FROM eventos e WHERE e.hilo = t.hilo AND e.turno = t.id AND e.contenido = ?2)
                 FROM turnos t JOIN mensajes m ON m.id = t.mensaje
                 WHERE t.hilo = ?1 ORDER BY t.id DESC LIMIT 1",
                params![hilo, json(serde_json::to_string(&Contenido::Fin))?],
                |f| Ok((f.get(3)?, en_cola(f)?, f.get(4)?)),
            )
            .optional()
        })
    }

    /// La IA que hizo el último turno. Un revisor de paso no cuenta: sigue quien hacía el trabajo.
    pub fn ultima_ia(&self, hilo: i64) -> Result<Option<Ia>, ErrorHilos> {
        self.con(|c| {
            c.query_row("SELECT ia FROM turnos WHERE hilo = ?1 ORDER BY aparte, id DESC LIMIT 1", [hilo], |f| {
                json(serde_json::from_str(&f.get::<_, String>(0)?))
            })
            .optional()
        })
    }

    /// Los últimos turnos, del más nuevo al más viejo, con lo que dice cómo acabaron.
    pub fn acabados(&self, hilo: i64, cuantos: u32) -> Result<Vec<Acabado>, ErrorHilos> {
        self.con(|c| {
            let turnos: Vec<(i64, String, bool)> = c
                .prepare("SELECT id, ia, aparte FROM turnos WHERE hilo = ?1 ORDER BY id DESC LIMIT ?2")?
                .query_map(params![hilo, cuantos], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))?
                .collect::<Result<_, _>>()?;
            let mut como = c.prepare(
                "SELECT numero, turno, cuando, contenido FROM eventos WHERE turno = ?1
                 AND json_extract(contenido, '$.tipo') IN ('Fin', 'Interrumpido', 'Dictamen', 'Deshecho', 'Rehecho')
                 ORDER BY numero",
            )?;
            turnos
                .into_iter()
                .map(|(id, ia, aparte)| {
                    let eventos =
                        como.query_map([id], evento)?.map(|e| e.map(|e| e.contenido)).collect::<Result<_, _>>()?;
                    Ok(Acabado { ia: json(serde_json::from_str(&ia))?, aparte, eventos })
                })
                .collect()
        })
    }

    /// Los últimos turnos cerrados, del más viejo al más nuevo, con lo que dice cómo quedaron.
    pub fn para_calificar(&self, hilo: i64, cuantos: u32) -> Result<Vec<PorCalificar>, ErrorHilos> {
        self.con(|c| {
            let mut turnos: Vec<PorCalificar> = c
                .prepare(
                    "SELECT id, aparte, deshecho IS NOT NULL FROM turnos WHERE hilo = ?1 ORDER BY id DESC LIMIT ?2",
                )?
                .query_map(params![hilo, cuantos], |f| {
                    let (id, aparte, deshecho) = (f.get(0)?, f.get(1)?, f.get(2)?);
                    Ok(PorCalificar { id, cuando: 0, aparte, deshecho, eventos: Vec::new() })
                })?
                .collect::<Result<_, _>>()?;
            turnos.reverse();
            let mut como = c.prepare(
                "SELECT numero, turno, cuando, contenido FROM eventos WHERE turno = ?1
                 AND json_extract(contenido, '$.tipo') IN ('Inicio', 'Consumo', 'Fin', 'Interrumpido', 'Dictamen')
                 ORDER BY numero",
            )?;
            for turno in &mut turnos {
                for uno in como.query_map([turno.id], evento)? {
                    let uno = uno?;
                    turno.cuando = uno.cuando;
                    turno.eventos.push(uno.contenido);
                }
            }
            Ok(turnos)
        })
    }

    /// Con la que se envió por última vez a este hilo, sin contar revisiones.
    pub fn ultimo_trabajo(&self, hilo: i64) -> Result<Option<(Tarea, Option<Nivel>)>, ErrorHilos> {
        self.con(|c| {
            let trabajo: Option<(String, Option<String>)> = c
                .query_row(
                    "SELECT json_extract(envio, '$.tarea'), json_extract(envio, '$.nivel') FROM mensajes WHERE hilo = ?1 AND situacion = 'enviado'
                     AND json_extract(envio, '$.tarea') IS NOT NULL AND json_extract(envio, '$.tarea') <> 'Revisar'
                     ORDER BY id DESC LIMIT 1",
                    [hilo],
                    |f| Ok((f.get(0)?, f.get(1)?)),
                )
                .optional()?;
            let Some((tarea, nivel)) = trabajo else { return Ok(None) };
            let nivel = nivel.map(|n| json(serde_json::from_value(n.into()))).transpose()?;
            Ok(Some((json(serde_json::from_value(tarea.into()))?, nivel)))
        })
    }

    pub fn guardar_antes(&self, turno: i64, antes: &Inventario) -> Result<(), ErrorHilos> {
        self.con(|c| {
            let antes = json(serde_json::to_string(&(&antes.rama, &antes.archivos)))?;
            c.execute("UPDATE turnos SET antes = ?2 WHERE id = ?1", params![turno, antes]).map(drop)
        })
    }

    /// `None`: el turno se cerró, o no se pudo saber qué había.
    pub fn antes(&self, turno: i64) -> Result<Option<Inventario>, ErrorHilos> {
        self.con(|c| {
            let antes: Option<String> = c.query_row("SELECT antes FROM turnos WHERE id = ?1", [turno], |f| f.get(0))?;
            antes.map(|a| json(serde_json::from_str(&a))).transpose()
        })
        .map(|antes| antes.map(|(rama, archivos)| Inventario { rama, archivos }))
    }

    pub fn eventos_de(&self, turno: i64) -> Result<Vec<Evento>, ErrorHilos> {
        self.con(|c| {
            c.prepare("SELECT numero, turno, cuando, contenido FROM eventos WHERE turno = ?1 ORDER BY numero")?
                .query_map([turno], evento)?
                .collect()
        })
    }

    /// Los turnos que esta IA no vio, del más nuevo al más viejo. Cuenta también el que no se recibió si otra IA
    /// siguió con su mensaje: ahí quedó escrito.
    pub fn no_vistos(&self, hilo: i64, ia: Ia, con_sesion: bool) -> Result<Vec<i64>, ErrorHilos> {
        self.con(|c| {
            c.prepare(
                "SELECT id FROM turnos t WHERE hilo = ?1
                   AND EXISTS (SELECT 1 FROM turnos u WHERE u.mensaje = t.mensaje AND u.id >= t.id AND u.recibido)
                   AND id > COALESCE(
                     (SELECT MAX(id) FROM turnos WHERE hilo = ?1 AND ia = ?2 AND recibido AND NOT aparte AND ?3), 0)
                 ORDER BY id DESC",
            )?
            .query_map(params![hilo, json(serde_json::to_string(&ia))?, con_sesion], |f| f.get(0))?
            .collect()
        })
    }

    /// Si en la conversación hay algo que esa IA no hizo, o que ya no tiene en su sesión.
    pub fn heredada(&self, hilo: i64, ia: Ia) -> Result<bool, ErrorHilos> {
        self.con(|c| {
            c.query_row(
                "SELECT EXISTS (SELECT 1 FROM turnos WHERE hilo = ?1 AND ia <> ?2)
                     OR EXISTS (SELECT 1 FROM traidas WHERE hilo = ?1)
                     OR EXISTS (SELECT 1 FROM eventos WHERE hilo = ?1 AND contenido LIKE '{\"tipo\":\"EspacioLiberado\"%')",
                params![hilo, json(serde_json::to_string(&ia))?],
                |f| f.get(0),
            )
        })
    }

    /// El primer mensaje de la conversación.
    pub fn objetivo(&self, hilo: i64) -> Result<Option<String>, ErrorHilos> {
        self.con(|c| {
            c.query_row(
                "SELECT m.id, m.envio, m.autor FROM turnos t JOIN mensajes m ON m.id = t.mensaje WHERE t.hilo = ?1 ORDER BY t.id LIMIT 1",
                [hilo],
                en_cola,
            )
            .optional()
        })
        .map(|m| m.map(|m| m.envio.texto))
    }

    /// Los turnos cerrados que falta medir, con su proyecto y lo que se envió.
    pub fn sin_medir(&self) -> Result<Vec<SinMedir>, ErrorHilos> {
        self.con(|c| {
            c.prepare(
                "SELECT t.id, t.hilo, h.proyecto, m.envio,
                        (SELECT a.envio FROM mensajes a WHERE a.hilo = t.hilo AND a.id < t.mensaje AND a.situacion = 'enviado'
                         ORDER BY a.id DESC LIMIT 1),
                        EXISTS (SELECT 1 FROM turnos o WHERE o.mensaje = t.mensaje AND o.id < t.id)
                 FROM turnos t JOIN hilos h ON h.id = t.hilo LEFT JOIN mensajes m ON m.id = t.mensaje
                 WHERE NOT t.medido ORDER BY t.id",
            )?
            .query_map([], |f| {
                let leer = |i| -> rusqlite::Result<Option<Envio>> {
                    Ok(f.get::<_, Option<String>>(i)?.and_then(|e| serde_json::from_str(&e).ok()))
                };
                let (envio, anterior, repetido) = (leer(3)?, leer(4)?, f.get::<_, bool>(5)?);
                let puesto = |e: &Option<Envio>| e.as_ref().map(|e| (e.ia, e.modelo.clone(), e.esfuerzo.clone()));
                let eligio = !repetido && puesto(&envio) != puesto(&anterior);
                Ok(SinMedir { turno: f.get(0)?, hilo: f.get(1)?, proyecto: f.get(2)?, envio, eligio })
            })?
            .collect()
        })
    }

    pub fn medido(&self, turno: i64) -> Result<(), ErrorHilos> {
        self.con(|c| c.execute("UPDATE turnos SET medido = 1 WHERE id = ?1", [turno]).map(drop))
    }

    /// La conversación guardada de esa IA y lo que ya recibió.
    pub fn sesion(&self, hilo: i64, ia: Ia) -> Result<Option<(String, Sabe)>, ErrorHilos> {
        self.con(|c| {
            let ia = json(serde_json::to_string(&ia))?;
            c.query_row(
                "SELECT sesion, decisiones, entregas, skills, instrucciones, manual FROM sesiones WHERE hilo = ?1 AND ia = ?2",
                params![hilo, ia],
                |f| {
                    let (proyecto, entregas, skills) = (f.get(1)?, f.get(2)?, f.get(3)?);
                    Ok((f.get(0)?, Sabe { proyecto, entregas, skills, instrucciones: f.get(4)?, manual: f.get(5)? }))
                },
            )
            .optional()
        })
    }

    /// Si alguna IA, o esa, llegó a recibir este mensaje, aunque no lo terminara.
    pub fn recibido(&self, mensaje: i64, ia: Option<Ia>) -> Result<bool, ErrorHilos> {
        self.con(|c| {
            let ia = ia.map(|ia| json(serde_json::to_string(&ia))).transpose()?;
            c.query_row(
                "SELECT EXISTS (SELECT 1 FROM turnos WHERE mensaje = ?1 AND recibido AND (?2 IS NULL OR ia = ?2))",
                params![mensaje, ia],
                |f| f.get(0),
            )
        })
    }

    /// La primera IA que llevó este mensaje.
    pub fn primera_ia(&self, mensaje: i64) -> Result<Option<Ia>, ErrorHilos> {
        self.con(|c| {
            c.query_row("SELECT ia FROM turnos WHERE mensaje = ?1 ORDER BY id LIMIT 1", [mensaje], |f| {
                json(serde_json::from_str(&f.get::<_, String>(0)?))
            })
            .optional()
        })
    }

    /// `None`: se pidió de la cola y ya no está ahí.
    pub fn envio(&self, mensaje: i64, en_la_cola: bool) -> Result<Option<Envio>, ErrorHilos> {
        self.con(|c| {
            c.query_row(
                "SELECT id, envio, autor FROM mensajes WHERE id = ?1 AND (NOT ?2 OR situacion = 'en_cola')",
                params![mensaje, en_la_cola],
                en_cola,
            )
            .optional()
        })
        .map(|m| m.map(|m| m.envio))
    }

    pub fn ajustes(&self) -> Result<Ajustes, ErrorHilos> {
        nucleo::leer_ajustes(&self.0).map_err(|e| ErrorHilos::Base(e.to_string()))
    }

    /// Lo que quedó sin salir por falta de cuota o de lugar.
    pub fn espera(&self, hilo: i64) -> Result<Option<Salida>, ErrorHilos> {
        self.con(|c| {
            let espera: Option<String> = c.query_row("SELECT espera FROM hilos WHERE id = ?1", [hilo], |f| f.get(0))?;
            espera.map(|e| json(serde_json::from_str(&e))).transpose()
        })
    }

    pub fn guardar_espera(&self, hilo: i64, salida: &Salida) -> Result<(), ErrorHilos> {
        self.con(|c| {
            let salida = json(serde_json::to_string(salida))?;
            c.execute("UPDATE hilos SET espera = ?1 WHERE id = ?2", params![salida, hilo]).map(drop)
        })
    }

    /// La IA recibió el mensaje en una sesión que no se vuelve a usar.
    pub fn recibio_aparte(&self, turno: i64) -> Result<(), ErrorHilos> {
        self.con(|c| c.execute("UPDATE turnos SET recibido = 1, aparte = 1 WHERE id = ?1", [turno]).map(drop))
    }

    pub fn guardar_sesion(&self, hilo: i64, turno: i64, ia: Ia, sesion: &str, sabe: &Sabe) -> Result<(), ErrorHilos> {
        self.con(|c| {
            let ia = json(serde_json::to_string(&ia))?;
            c.execute("UPDATE turnos SET recibido = 1 WHERE id = ?1", [turno])?;
            c.execute(
                "INSERT OR REPLACE INTO sesiones (hilo, ia, sesion, decisiones, entregas, skills, instrucciones, manual)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![hilo, ia, sesion, sabe.proyecto, sabe.entregas, sabe.skills, sabe.instrucciones, sabe.manual],
            )?;
            // Ya no hace falta intacto: no se vuelve a enviar.
            let mensaje = c.query_row("SELECT mensaje FROM turnos WHERE id = ?1", [turno], |f| f.get(0))?;
            tapar_mensaje(c, mensaje)
        })?;
        let _ = self.0.limpiar();
        Ok(())
    }

    /// Si dos turnos seguidos fallan sin que la IA reciba el mensaje, su conversación guardada ya no sirve.
    pub fn olvidar_sesion(&self, hilo: i64, turno: i64, ia: Ia) -> Result<bool, ErrorHilos> {
        self.con(|c| {
            let ia = json(serde_json::to_string(&ia))?;
            let olvidadas = c.execute(
                "DELETE FROM sesiones WHERE hilo = ?1 AND ia = ?3 AND 2 = (
                     SELECT COUNT(*) FROM (SELECT ia, recibido FROM turnos WHERE hilo = ?1 AND id <= ?2 ORDER BY id DESC LIMIT 2)
                     WHERE ia = ?3 AND NOT recibido)",
                params![hilo, turno, ia],
            )?;
            Ok(olvidadas > 0)
        })
    }

    /// Olvida la sesión y lo deja escrito. `None`: no había.
    pub fn soltar_sesion(&self, hilo: i64, ia: Ia) -> Result<Option<Evento>, ErrorHilos> {
        self.con(|c| {
            let texto = json(serde_json::to_string(&ia))?;
            if c.execute("DELETE FROM sesiones WHERE hilo = ?1 AND ia = ?2", params![hilo, texto])? == 0 {
                return Ok(None);
            }
            let turno = c.query_row(
                "SELECT MAX(id) FROM turnos WHERE hilo = ?1 AND ia = ?2 AND recibido",
                params![hilo, texto],
                |f| f.get(0),
            )?;
            Ok(agregar(c, hilo, turno, &[Contenido::EspacioLiberado { ia }], None)?.pop())
        })
    }

    /// Los archivos que aparecieron en los turnos del proyecto, del más nuevo al más viejo.
    pub fn creados(&self, proyecto: i64) -> Result<Vec<Resultado>, ErrorHilos> {
        self.con(|c| {
            let mut consulta = c.prepare(
                "SELECT e.hilo, t.ia, e.cuando, e.contenido
                 FROM eventos e JOIN turnos t ON t.id = e.turno JOIN hilos h ON h.id = e.hilo
                 WHERE h.proyecto = ?1 AND e.contenido LIKE '{\"tipo\":\"Creados\"%' ORDER BY e.numero DESC",
            )?;
            let mut filas = consulta.query([proyecto])?;
            let mut salida = Vec::new();
            while let Some(f) = filas.next()? {
                let ia: Ia = json(serde_json::from_str(&f.get::<_, String>(1)?))?;
                let Contenido::Creados(rutas) = json(serde_json::from_str(&f.get::<_, String>(3)?))? else { continue };
                let (hilo, cuando) = (f.get(0)?, f.get(2)?);
                salida.extend(rutas.into_iter().map(|ruta| Resultado { hilo, ia, ruta, cuando }));
            }
            Ok(salida)
        })
    }

    /// Los que esa IA recibió, del más viejo al más nuevo.
    pub fn turnos_de(&self, hilo: i64, ia: Ia) -> Result<Vec<i64>, ErrorHilos> {
        self.con(|c| {
            let ia = json(serde_json::to_string(&ia))?;
            c.prepare("SELECT id FROM turnos WHERE hilo = ?1 AND ia = ?2 AND recibido ORDER BY id")?
                .query_map(params![hilo, ia], |f| f.get(0))?
                .collect()
        })
    }

    /// Crea el turno con sus primeros eventos. `None`: el mensaje ya no estaba en la cola.
    pub fn abrir_turno(
        &self,
        hilo: i64,
        mensaje: i64,
        de_cola: bool,
        ia: Ia,
        contenidos: &[Contenido],
    ) -> Result<Option<(i64, Vec<Evento>)>, ErrorHilos> {
        self.con(|c| {
            if de_cola {
                let salio = c.execute(
                    "UPDATE mensajes SET situacion = 'enviado' WHERE id = ?1 AND situacion = 'en_cola'",
                    [mensaje],
                )?;
                if salio == 0 {
                    return Ok(None);
                }
            }
            let ia = json(serde_json::to_string(&ia))?;
            c.execute("UPDATE hilos SET espera = NULL WHERE id = ?1", [hilo])?;
            c.execute("INSERT INTO turnos (hilo, mensaje, ia) VALUES (?1, ?2, ?3)", params![hilo, mensaje, ia])?;
            let turno = c.last_insert_rowid();
            c.execute("UPDATE mensajes SET turno = ?1 WHERE id = ?2", [turno, mensaje])?;
            Ok(Some((turno, agregar(c, hilo, turno, contenidos, Some(&Estado::Trabajando))?)))
        })
    }

    /// El último, y si la IA cambió algo después.
    pub fn ultimo_recorrido(&self, hilo: i64) -> Result<Option<(Recorrido, bool)>, ErrorHilos> {
        self.con(|c| {
            let ultimo = c
                .query_row(
                    "SELECT contenido, turno FROM eventos WHERE hilo = ?1 AND contenido LIKE '{\"tipo\":\"Recorrido\"%'
                     ORDER BY numero DESC LIMIT 1",
                    [hilo],
                    |f| Ok((f.get::<_, String>(0)?, f.get::<_, i64>(1)?)),
                )
                .optional()?;
            let Some((contenido, turno)) = ultimo else { return Ok(None) };
            let Contenido::Recorrido(recorrido) = json(serde_json::from_str(&contenido))? else { return Ok(None) };
            let viejo = c.query_row(
                "SELECT EXISTS (SELECT 1 FROM eventos WHERE hilo = ?1 AND turno > ?2
                     AND contenido LIKE '{\"tipo\":\"Inicio\"%' AND json_extract(contenido, '$.dato.modo') <> 'Plan')",
                [hilo, turno],
                |f| f.get(0),
            )?;
            Ok(Some((recorrido, viejo)))
        })
    }

    /// Todas, en orden.
    pub fn capturas(&self, hilo: i64) -> Result<Vec<Captura>, ErrorHilos> {
        self.con(|c| {
            let suyas: Vec<String> = c
                .prepare(
                    "SELECT contenido FROM eventos WHERE hilo = ?1 AND contenido LIKE '{\"tipo\":\"Captura\"%'
                     ORDER BY numero",
                )?
                .query_map([hilo], |f| f.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            let leer = |t: &String| match serde_json::from_str(t) {
                Ok(Contenido::Captura(c)) => Some(c),
                _ => None,
            };
            Ok(suyas.iter().filter_map(leer).collect())
        })
    }

    /// Así no se borra con las que nadie mandó.
    pub fn imagen_de_turno(&self, imagen: i64, turno: i64) -> Result<(), ErrorHilos> {
        let suya = "UPDATE imagenes SET mensaje = (SELECT mensaje FROM turnos WHERE id = ?2) WHERE id = ?1";
        self.con(|c| c.execute(suya, [imagen, turno]).map(drop))
    }

    /// La IA tomó este mensaje de la cola sin abrir otro turno.
    pub fn agregado(
        &self,
        hilo: i64,
        turno: i64,
        mensaje: i64,
        contenido: &Contenido,
    ) -> Result<Vec<Evento>, ErrorHilos> {
        self.con(|c| {
            c.execute("UPDATE mensajes SET situacion = 'enviado', turno = ?1 WHERE id = ?2", [turno, mensaje])?;
            agregar(c, hilo, turno, std::slice::from_ref(contenido), None)
        })
    }

    pub fn guardar(
        &self,
        hilo: i64,
        turno: i64,
        contenidos: &[Contenido],
        estado: Option<&Estado>,
    ) -> Result<Vec<Evento>, ErrorHilos> {
        self.con(|c| agregar(c, hilo, turno, contenidos, estado))
    }

    pub fn turnos(&self, hilo: i64) -> Result<Vec<i64>, ErrorHilos> {
        self.con(|c| {
            c.prepare("SELECT id FROM turnos WHERE hilo = ?1 ORDER BY id")?.query_map([hilo], |f| f.get(0))?.collect()
        })
    }

    /// Los turnos que siguieron, con cómo estaban los archivos antes de cada uno, si se sabe.
    pub fn puntos_tras(&self, hilo: i64, turno: i64) -> Result<Vec<(i64, Option<String>)>, ErrorHilos> {
        self.con(|c| {
            c.prepare("SELECT id, punto FROM turnos WHERE hilo = ?1 AND id > ?2 ORDER BY id")?
                .query_map([hilo, turno], |f| Ok((f.get(0)?, f.get(1)?)))?
                .collect()
        })
    }

    /// La conversación de `de`, hasta ese turno, en `a`. No se vuelve a medir ni trae lo que solo vale en su hilo.
    pub fn copiar_historia(&self, de: i64, hasta: i64, a: i64) -> Result<(), ErrorHilos> {
        self.con(|c| {
            let turnos: Vec<(i64, i64)> = c
                .prepare("SELECT id, mensaje FROM turnos WHERE hilo = ?1 AND id <= ?2 ORDER BY id")?
                .query_map([de, hasta], |f| Ok((f.get(0)?, f.get(1)?)))?
                .collect::<Result<_, _>>()?;
            let mut mensajes: HashMap<i64, i64> = HashMap::new();
            let mut ultimo = 0;
            for (turno, mensaje) in turnos {
                let copiado = match mensajes.get(&mensaje) {
                    Some(copiado) => *copiado,
                    None => {
                        c.execute(
                            "INSERT INTO mensajes (hilo, envio, situacion, autor)
                             SELECT ?1, envio, 'enviado', autor FROM mensajes WHERE id = ?2",
                            [a, mensaje],
                        )?;
                        mensajes.insert(mensaje, c.last_insert_rowid());
                        c.last_insert_rowid()
                    }
                };
                c.execute(
                    "INSERT INTO turnos (hilo, mensaje, ia, recibido, aparte, medido) SELECT ?1, ?2, ia, recibido, aparte, 1 FROM turnos WHERE id = ?3",
                    [a, copiado, turno],
                )?;
                ultimo = c.last_insert_rowid();
                c.execute("UPDATE mensajes SET turno = ?1 WHERE id = ?2", [ultimo, copiado])?;
                let eventos: Vec<(i64, String)> = c
                    .prepare("SELECT cuando, contenido FROM eventos WHERE hilo = ?1 AND turno = ?2 ORDER BY numero")?
                    .query_map([de, turno], |f| Ok((f.get(0)?, f.get(1)?)))?
                    .collect::<Result<_, _>>()?;
                for (cuando, texto) in eventos {
                    if viaja(&json(serde_json::from_str(&texto))?) {
                        c.execute(
                            "INSERT INTO eventos (hilo, turno, cuando, contenido) VALUES (?1, ?2, ?3, ?4)",
                            params![a, ultimo, cuando, texto],
                        )?;
                    }
                }
            }
            agregar(c, a, ultimo, &[Contenido::Bifurcado { de }], None)?;
            c.execute("UPDATE hilos SET visto = (SELECT MAX(numero) FROM eventos WHERE hilo = ?1) WHERE id = ?1", [a])?;
            Ok(())
        })
    }

    /// `false`: no había nada nuevo.
    pub fn visto(&self, hilo: i64) -> Result<bool, ErrorHilos> {
        self.con(|c| {
            let antes = leer_uno(c, hilo)?.sin_ver;
            c.execute(
                "UPDATE hilos SET visto = COALESCE((SELECT MAX(numero) FROM eventos WHERE hilo = ?1), 0) WHERE id = ?1",
                [hilo],
            )?;
            Ok(antes)
        })
    }

    /// Guarda la marca del turno y devuelve las viejas del hilo, que ya no hacen falta.
    pub fn guardar_punto(&self, hilo: i64, turno: i64, punto: &str, quedan: usize) -> Result<Vec<String>, ErrorHilos> {
        self.con(|c| {
            c.execute("UPDATE turnos SET punto = ?2 WHERE id = ?1", params![turno, punto])?;
            olvidar_puntos(c, hilo, quedan)
        })
    }

    /// Las marcas del hilo, que dejan de contar.
    pub fn olvidar_puntos(&self, hilo: i64) -> Result<Vec<String>, ErrorHilos> {
        self.con(|c| olvidar_puntos(c, hilo, 0))
    }

    /// Lo que se dijo en los turnos anteriores a ese, del más nuevo al más viejo, y hasta cuál se leyó. `None`: no hay más.
    pub fn dichos(&self, antes_de: i64, turnos: u32) -> Result<(Vec<Dicho>, Option<i64>), ErrorHilos> {
        self.con(|c| {
            let desde: Option<i64> = c.query_row(
                "SELECT MIN(id) FROM (SELECT id FROM turnos WHERE id < ?1 ORDER BY id DESC LIMIT ?2)",
                params![antes_de, turnos],
                |f| f.get(0),
            )?;
            let Some(desde) = desde else { return Ok((Vec::new(), None)) };
            let mut consulta = c.prepare(
                "SELECT t.id, t.hilo, h.proyecto, t.ia, e.cuando, e.contenido
                 FROM turnos t JOIN hilos h ON h.id = t.hilo JOIN eventos e ON e.turno = t.id AND e.hilo = t.hilo
                 WHERE t.id >= ?1 AND t.id < ?2 AND h.situacion NOT IN ('\"EnPapelera\"', '\"Vaciado\"')
                   AND (e.contenido LIKE '{\"tipo\":\"Mensaje\"%' OR e.contenido LIKE '{\"tipo\":\"Encargo\"%' OR e.contenido LIKE '{\"tipo\":\"Agregado\"%'
                        OR e.contenido LIKE '{\"tipo\":\"Texto\"%')
                 ORDER BY t.id DESC, e.numero",
            )?;
            let mut filas = consulta.query(params![desde, antes_de])?;
            let mut dichos: Vec<Dicho> = Vec::new();
            while let Some(f) = filas.next()? {
                let (turno, contenido): (i64, String) = (f.get(0)?, f.get(5)?);
                let (de_ia, texto) = match json(serde_json::from_str(&contenido))? {
                    Contenido::Texto(texto) => (true, texto),
                    Contenido::Mensaje(texto) | Contenido::Agregado(texto) | Contenido::Encargo(texto) => (false, texto),
                    _ => continue,
                };
                // La respuesta llega en pedazos: una frase puede quedar entre dos.
                if let Some(ultimo) = dichos.last_mut().filter(|d| d.turno == turno && d.quien.is_some() == de_ia) {
                    ultimo.texto.push_str(&texto);
                    continue;
                }
                let ia = json(serde_json::from_str(&f.get::<_, String>(3)?))?;
                let quien = de_ia.then_some(ia);
                dichos.push(Dicho { hilo: f.get(1)?, proyecto: f.get(2)?, turno, quien, cuando: f.get(4)?, texto });
            }
            Ok((dichos, Some(desde)))
        })
    }

    /// Del último al primero.
    pub fn hechos(&self, hilo: i64) -> Result<Vec<Hecho>, ErrorHilos> {
        self.con(|c| {
            c.prepare("SELECT id, punto, deshecho FROM turnos WHERE hilo = ?1 ORDER BY id DESC")?
                .query_map([hilo], |f| Ok(Hecho { turno: f.get(0)?, punto: f.get(1)?, deshecho: f.get(2)? }))?
                .collect()
        })
    }

    /// Ese turno y los que siguieron, si no se habían deshecho ya.
    pub fn anotar_deshecho(&self, hilo: i64, desde: i64, marca: &str) -> Result<(), ErrorHilos> {
        self.con(|c| {
            let cambio = "UPDATE turnos SET deshecho = ?3 WHERE hilo = ?1 AND id >= ?2 AND deshecho IS NULL";
            c.execute(cambio, params![hilo, desde, marca]).map(drop)
        })
    }

    pub fn olvidar_deshecho(&self, hilo: i64, marca: &str) -> Result<(), ErrorHilos> {
        self.con(|c| {
            c.execute("UPDATE turnos SET deshecho = NULL WHERE hilo = ?1 AND deshecho = ?2", params![hilo, marca])
                .map(drop)
        })
    }

    /// La del último turno que podía cambiar archivos.
    pub fn punto(&self, hilo: i64) -> Result<Option<String>, ErrorHilos> {
        self.con(|c| {
            let consulta = "SELECT punto FROM turnos WHERE hilo = ?1 AND punto IS NOT NULL ORDER BY id DESC LIMIT 1";
            c.query_row(consulta, [hilo], |f| f.get(0)).optional()
        })
    }

    /// Quién empezó cada turno del hilo y cuándo, y su último movimiento.
    pub fn recorrido(&self, hilo: i64) -> Result<(Vec<TramoDeIa>, Option<i64>), ErrorHilos> {
        self.con(|c| {
            let turnos = c
                .prepare(
                    "SELECT t.ia, MIN(e.cuando) FROM turnos t JOIN eventos e ON e.turno = t.id AND e.hilo = t.hilo
                     WHERE t.hilo = ?1 GROUP BY t.id ORDER BY t.id",
                )?
                .query_map([hilo], |f| {
                    Ok(TramoDeIa { ia: json(serde_json::from_str(&f.get::<_, String>(0)?))?, desde: f.get(1)? })
                })?
                .collect::<rusqlite::Result<_>>()?;
            let ultimo = c.query_row("SELECT MAX(cuando) FROM eventos WHERE hilo = ?1", [hilo], |f| f.get(0))?;
            Ok((turnos, ultimo))
        })
    }

    pub fn notas(&self, hilo: i64) -> Result<Vec<Nota>, ErrorHilos> {
        self.con(|c| {
            c.prepare(&format!("SELECT {NOTA} FROM notas WHERE hilo = ?1 ORDER BY id"))?
                .query_map([hilo], nota)?
                .collect()
        })
    }

    pub fn anotar(&self, hilo: i64, sobre: &Sobre, texto: &str) -> Result<Nota, ErrorHilos> {
        self.con(|c| {
            c.query_row(
                &format!("INSERT INTO notas (hilo, sobre, texto, creada) VALUES (?1, ?2, ?3, ?4) RETURNING {NOTA}"),
                params![hilo, json(serde_json::to_string(sobre))?, texto, ahora()],
                nota,
            )
        })
    }

    pub fn cambiar_nota(&self, id: i64, texto: &str) -> Result<Nota, ErrorHilos> {
        self.con(|c| {
            let cambio = format!("UPDATE notas SET texto = ?2 WHERE id = ?1 RETURNING {NOTA}");
            c.query_row(&cambio, params![id, texto], nota).optional()
        })?
        .ok_or(ErrorHilos::NoExiste)
    }

    pub fn quitar_notas(&self, ids: &[i64]) -> Result<usize, ErrorHilos> {
        self.con(|c| ids.iter().map(|id| c.execute("DELETE FROM notas WHERE id = ?1", [id])).sum())
    }

    pub fn nueva_imagen(&self, proyecto: i64, formato: &str, creada: i64) -> Result<i64, ErrorHilos> {
        self.con(|c| {
            let valores = params![proyecto, formato, creada];
            c.execute("INSERT INTO imagenes (proyecto, formato, creada) VALUES (?1, ?2, ?3)", valores)?;
            Ok(c.last_insert_rowid())
        })
    }

    /// Su formato.
    pub fn imagen(&self, id: i64) -> Result<Option<String>, ErrorHilos> {
        self.con(|c| c.query_row("SELECT formato FROM imagenes WHERE id = ?1", [id], |f| f.get(0)).optional())
    }

    pub fn son_del_proyecto(&self, proyecto: i64, imagenes: &[i64]) -> Result<bool, ErrorHilos> {
        self.con(|c| {
            let mut suya = c.prepare("SELECT 1 FROM imagenes WHERE id = ?1 AND proyecto = ?2")?;
            imagenes.iter().try_fold(true, |todas, id| Ok(todas && suya.exists([*id, proyecto])?))
        })
    }

    pub fn imagenes_sin_uso(&self, antes_de: i64) -> Result<Vec<(i64, String)>, ErrorHilos> {
        self.con(|c| {
            c.prepare(
                "SELECT i.id, i.formato FROM imagenes i LEFT JOIN mensajes m ON m.id = i.mensaje
                 WHERE i.creada < ?1 AND (m.id IS NULL OR m.situacion = 'retirado')
                   AND i.id NOT IN (SELECT json_extract(sobre, '$.dato.imagen') FROM notas
                                    WHERE json_extract(sobre, '$.dato.imagen') IS NOT NULL)",
            )?
            .query_map([antes_de], |f| Ok((f.get(0)?, f.get(1)?)))?
            .collect()
        })
    }

    pub fn olvidar_imagen(&self, id: i64) -> Result<(), ErrorHilos> {
        self.con(|c| c.execute("DELETE FROM imagenes WHERE id = ?1", [id]).map(drop))
    }

    pub fn historia(&self, hilo: i64, antes_de: Option<i64>, cuantos: u32) -> Result<Vec<Evento>, ErrorHilos> {
        let mut eventos: Vec<Evento> = self.con(|c| {
            c.prepare(
                "SELECT numero, turno, cuando, contenido FROM eventos
                 WHERE hilo = ?1 AND numero < ?2 ORDER BY numero DESC LIMIT ?3",
            )?
            .query_map(params![hilo, antes_de.unwrap_or(i64::MAX), cuantos.min(500)], evento)?
            .collect()
        })?;
        eventos.reverse();
        Ok(eventos)
    }
}

/// Su carpeta no está donde el hilo trabajaba.
pub(crate) fn sin_carpeta(situacion: Situacion) -> bool {
    matches!(situacion, Situacion::EnPapelera | Situacion::Vaciado | Situacion::Traido)
}

fn situar(c: &Transaction, hilo: i64, situacion: Situacion) -> rusqlite::Result<()> {
    let situacion = json(serde_json::to_string(&situacion))?;
    c.execute("UPDATE hilos SET situacion = ?2 WHERE id = ?1", params![hilo, situacion]).map(drop)
}

const HILO: &str = "id, proyecto, copia, estado, titulo, situacion,
    (SELECT ia FROM turnos WHERE hilo = hilos.id ORDER BY aparte, id DESC LIMIT 1), padre,
    EXISTS (SELECT 1 FROM eventos WHERE hilo = hilos.id AND numero > visto AND contenido = '{\"tipo\":\"Fin\"}'),
    (SELECT cuando FROM eventos WHERE hilo = hilos.id ORDER BY numero DESC LIMIT 1),
    (SELECT t.ia FROM turnos t WHERE t.hilo = hilos.id
        AND t.ia <> (SELECT ia FROM turnos WHERE hilo = hilos.id ORDER BY aparte, id DESC LIMIT 1) ORDER BY t.id DESC LIMIT 1),
    agente, propuesta, dirigido";

const ENCADENADO: &str = "id, proyecto, nuevo, autor, propuesta, parado";

fn leer_encadenado(fila: &Row) -> rusqlite::Result<Pendiente> {
    let parado: Option<String> = fila.get(5)?;
    Ok(Pendiente {
        id: fila.get(0)?,
        proyecto: fila.get(1)?,
        nuevo: json(serde_json::from_str(&fila.get::<_, String>(2)?))?,
        autor: json(serde_json::from_str(&fila.get::<_, String>(3)?))?,
        propuesta: fila.get(4)?,
        parado: parado.map(|p| json(serde_json::from_str(&p))).transpose()?,
    })
}

const NOTA: &str = "id, hilo, sobre, texto, creada";

fn nota(fila: &Row) -> rusqlite::Result<Nota> {
    Ok(Nota {
        id: fila.get(0)?,
        hilo: fila.get(1)?,
        sobre: json(serde_json::from_str(&fila.get::<_, String>(2)?))?,
        texto: fila.get(3)?,
        creada: fila.get(4)?,
    })
}

fn leer_uno(c: &Transaction, hilo: i64) -> rusqlite::Result<Hilo> {
    c.query_row(&format!("SELECT {HILO} FROM hilos WHERE id = ?1"), [hilo], leer_hilo)
}

fn olvidar_puntos(c: &Transaction, hilo: i64, quedan: usize) -> rusqlite::Result<Vec<String>> {
    let viejos: Vec<(i64, String)> = c
        .prepare(
            "SELECT id, punto FROM turnos WHERE hilo = ?1 AND punto IS NOT NULL ORDER BY id DESC LIMIT -1 OFFSET ?2",
        )?
        .query_map(params![hilo, quedan as i64], |f| Ok((f.get(0)?, f.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut marcas = Vec::new();
    for (turno, punto) in viejos {
        let deshecho: Option<String> =
            c.query_row("SELECT deshecho FROM turnos WHERE id = ?1", [turno], |f| f.get(0))?;
        c.execute("UPDATE turnos SET punto = NULL WHERE id = ?1", [turno])?;
        if let Some(deshecho) = deshecho {
            c.execute("UPDATE turnos SET deshecho = NULL WHERE hilo = ?1 AND deshecho = ?2", params![hilo, deshecho])?;
            marcas.push(deshecho);
        }
        marcas.push(punto);
    }
    Ok(marcas)
}

fn leer_hilo(fila: &Row) -> rusqlite::Result<Hilo> {
    let copia: String = fila.get(2)?;
    let ia = |cual| fila.get::<_, Option<String>>(cual)?.map(|ia| json(serde_json::from_str(&ia))).transpose();
    Ok(Hilo {
        id: fila.get(0)?,
        proyecto: fila.get(1)?,
        copia: (!copia.is_empty()).then(|| copia.into()),
        estado: json(serde_json::from_str(&fila.get::<_, String>(3)?))?,
        padre: fila.get(7)?,
        titulo: fila.get(4)?,
        situacion: json(serde_json::from_str(&fila.get::<_, String>(5)?))?,
        ia: ia(6)?,
        sin_ver: fila.get(8)?,
        movido: fila.get(9)?,
        antes: ia(10)?,
        agente: fila.get(11)?,
        propuesta: fila.get(12)?,
        dirigido: fila.get(13)?,
    })
}

fn evento(fila: &Row) -> rusqlite::Result<Evento> {
    Ok(Evento {
        numero: fila.get(0)?,
        turno: fila.get(1)?,
        cuando: fila.get(2)?,
        contenido: json(serde_json::from_str(&fila.get::<_, String>(3)?))?,
    })
}

/// Todo lo que entra a la conversación pasa por aquí. Una solicitud de permiso se queda exacta: es lo que se aprueba.
fn tapado(contenido: &Contenido) -> Contenido {
    match contenido.clone() {
        Contenido::Mensaje(texto) => Contenido::Mensaje(tapar(&texto)),
        Contenido::Encargo(texto) => Contenido::Encargo(tapar(&texto)),
        Contenido::Agregado(texto) => Contenido::Agregado(tapar(&texto)),
        Contenido::Retoma(texto) => Contenido::Retoma(tapar(&texto)),
        Contenido::DeGitHub(texto) => Contenido::DeGitHub(tapar(&texto)),
        Contenido::Texto(texto) => Contenido::Texto(tapar(&texto)),
        Contenido::Dictamen(d) => {
            Contenido::Dictamen(Dictamen { hallazgos: d.hallazgos.iter().map(|h| tapar(h)).collect(), ..d })
        }
        Contenido::AccionInicia { id, que } => Contenido::AccionInicia { id, que: tapar(&que) },
        Contenido::AccionTermina { id, bien, salida } => Contenido::AccionTermina { id, bien, salida: tapar(&salida) },
        Contenido::Uso(u) => Contenido::Uso(UsoAnotado {
            nombre: tapar(&u.nombre),
            herramientas: u.herramientas.iter().map(|(h, veces)| (tapar(h), *veces)).collect(),
            ..u
        }),
        Contenido::Interrumpido(Motivo::Error(detalle)) => Contenido::Interrumpido(Motivo::Error(tapar(&detalle))),
        Contenido::Creados(rutas) => Contenido::Creados(rutas.iter().map(|r| tapar(r)).collect()),
        Contenido::Entrega(e) => Contenido::Entrega(Entrega {
            titulo: tapar(&e.titulo),
            resumen: tapar(&e.resumen),
            archivos: e.archivos.iter().map(|a| tapar(a)).collect(),
            rama: e.rama.as_deref().map(tapar),
            ..e
        }),
        Contenido::Inicio { ia, modelo, esfuerzo, modo, paquete, regla, tarea, nivel } => {
            Contenido::Inicio { ia, modelo, esfuerzo, modo, paquete, regla: regla.as_deref().map(tapar), tarea, nivel }
        }
        Contenido::Ayudante { hilo, titulo, tarea, por_que } => {
            Contenido::Ayudante { hilo, titulo: tapar(&titulo), tarea, por_que: tapar(&por_que) }
        }
        Contenido::Propuesta(partes) => Contenido::Propuesta(
            partes
                .into_iter()
                .map(|p| Parte {
                    titulo: tapar(&p.titulo),
                    objetivo: tapar(&p.objetivo),
                    tarea: p.tarea,
                    archivos: p.archivos.iter().map(|a| tapar(a)).collect(),
                    nivel: p.nivel,
                    despues_de: p.despues_de,
                })
                .collect(),
        ),
        otro => otro,
    }
}

pub fn estado_tapado(estado: &Estado) -> Estado {
    match estado.clone() {
        Estado::Interrumpido(Motivo::Error(detalle)) => Estado::Interrumpido(Motivo::Error(tapar(&detalle))),
        otro => otro,
    }
}

/// Para los respaldos: un mensaje que aún no se envía guarda su texto intacto, y un respaldo dura más que él.
pub fn tapar_pendientes(c: &Connection) -> rusqlite::Result<()> {
    let hay: bool =
        c.query_row("SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'mensajes')", [], |f| f.get(0))?;
    if !hay {
        return Ok(());
    }
    tapar_encadenados(c)?;
    // Los demás se taparon al llegar a la IA. Una base de antes puede no tener `recibido`: ahí se revisan todos.
    let sin_llegar = "SELECT id, envio FROM mensajes
         WHERE situacion = 'en_cola' OR id IN (SELECT mensaje FROM turnos WHERE recibido = 0)";
    let mut suyos = c.prepare(sin_llegar).or_else(|_| c.prepare("SELECT id, envio FROM mensajes"))?;
    let suyos = suyos.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?.collect::<Result<Vec<(i64, String)>, _>>()?;
    for (id, envio) in suyos {
        // De una versión anterior puede venir con otra forma: se tapa el texto tal cual viene.
        let mut dato: serde_json::Value = serde_json::from_str(&envio).unwrap_or(envio.into());
        let texto = if dato.is_string() { Some(&mut dato) } else { dato.get_mut("texto") };
        let Some((texto, tapado)) = texto.and_then(|t| t.as_str().map(tapar).map(|n| (t, n))) else { continue };
        if texto.as_str() != Some(&tapado) {
            *texto = tapado.into();
            c.execute("UPDATE mensajes SET envio = ?1 WHERE id = ?2", params![dato.to_string(), id])?;
        }
    }
    Ok(())
}

fn tapar_encadenados(c: &Connection) -> rusqlite::Result<()> {
    let hay = "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'encadenados')";
    if !c.query_row(hay, [], |f| f.get(0))? {
        return Ok(());
    }
    let todos: Vec<Pendiente> = c
        .prepare(&format!("SELECT {ENCADENADO} FROM encadenados"))?
        .query_map([], leer_encadenado)?
        .collect::<rusqlite::Result<_>>()?;
    for mut suyo in todos {
        suyo.nuevo.envio.texto = tapar(&suyo.nuevo.envio.texto);
        let nuevo = json(serde_json::to_string(&suyo.nuevo))?;
        c.execute("UPDATE encadenados SET nuevo = ?2 WHERE id = ?1", params![suyo.id, nuevo])?;
    }
    Ok(())
}

fn tapar_mensaje(c: &Transaction, id: i64) -> rusqlite::Result<()> {
    let mut envio = c.query_row("SELECT id, envio, autor FROM mensajes WHERE id = ?1", [id], en_cola)?.envio;
    envio.texto = tapar(&envio.texto);
    c.execute("UPDATE mensajes SET envio = ?1 WHERE id = ?2", params![json(serde_json::to_string(&envio))?, id])?;
    Ok(())
}

fn en_cola(fila: &Row) -> rusqlite::Result<EnCola> {
    let autor = json(serde_json::from_str(&fila.get::<_, String>(2)?))?;
    Ok(EnCola { id: fila.get(0)?, envio: json(serde_json::from_str(&fila.get::<_, String>(1)?))?, autor })
}

/// Al bifurcar. Lo que se gastó, las propuestas y los ayudantes son del hilo donde pasaron.
fn viaja(contenido: &Contenido) -> bool {
    !matches!(
        contenido,
        Contenido::Consumo(_)
            | Contenido::Uso(_)
            | Contenido::Contexto { .. }
            | Contenido::Propuesta(_)
            | Contenido::Retoma(_)
            | Contenido::SinRetomar
            | Contenido::PropuestaAbierta { .. }
            | Contenido::Ayudante { .. }
            | Contenido::EspacioLiberado { .. }
            | Contenido::Entrega(_)
    )
}

fn agregar(
    c: &Transaction,
    hilo: i64,
    turno: i64,
    contenidos: &[Contenido],
    estado: Option<&Estado>,
) -> rusqlite::Result<Vec<Evento>> {
    let mut eventos = Vec::new();
    for contenido in contenidos.iter().map(tapado) {
        let cuando = ahora();
        c.execute(
            "INSERT INTO eventos (hilo, turno, cuando, contenido) VALUES (?1, ?2, ?3, ?4)",
            params![hilo, turno, cuando, json(serde_json::to_string(&contenido))?],
        )?;
        if matches!(contenido, Contenido::Fin | Contenido::Interrumpido(_)) {
            c.execute("UPDATE turnos SET antes = NULL WHERE id = ?1", [turno])?;
        }
        eventos.push(Evento { numero: c.last_insert_rowid(), turno, cuando, contenido });
    }
    if let Some(estado) = estado {
        c.execute(
            "UPDATE hilos SET estado = ?1 WHERE id = ?2",
            params![json(serde_json::to_string(&estado_tapado(estado)))?, hilo],
        )?;
    }
    Ok(eventos)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rnf_09_diez_mil_eventos_se_leen_por_paginas() {
        const TOTAL: i64 = 10_000;
        let t = tempfile::tempdir().unwrap();
        let base = Base::abrir(&t.path().join("a.db")).unwrap();
        let repo = Repositorio::nuevo(base.clone()).unwrap();
        // Dos hilos mezclados: leer uno no recorre el otro.
        let (hilo, otro) = (repo.abrir_hilo(1, "").unwrap().id, repo.abrir_hilo(2, "").unwrap().id);
        base.con(|c| {
            c.execute(
                "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < ?3 * 2 - 1)
                 INSERT INTO eventos (hilo, turno, cuando, contenido)
                 SELECT iif(i % 2, ?1, ?2), i / 40, i, json_object('tipo', 'Texto', 'dato', hex(zeroblob(500))) FROM n",
                params![hilo, otro, TOTAL],
            )
        })
        .unwrap();

        let (mut vistos, mut desde) = (0, None);
        loop {
            let empezo = std::time::Instant::now();
            let pagina = repo.historia(hilo, desde, 200).unwrap();
            // Tarda unos milisegundos; el margen es para una máquina ocupada.
            assert!(empezo.elapsed().as_millis() < 250, "{:?}", empezo.elapsed());
            assert!(pagina.is_sorted_by_key(|e| e.numero));
            let Some(primero) = pagina.first() else { break };
            assert!(desde.is_none_or(|d| pagina.last().unwrap().numero < d));
            vistos += pagina.len() as i64;
            desde = Some(primero.numero);
        }
        assert_eq!(vistos, TOTAL);
    }

    #[test]
    fn rnf_12_abre_una_base_del_corte_2a() {
        let t = tempfile::tempdir().unwrap();
        let base = Base::abrir(&t.path().join("a.db")).unwrap();
        base.migrar("hilos", &[TABLAS, RELEVO, COPIAS, INVENTARIO, PROPIOS]).unwrap();
        base.con(|c| {
            c.execute_batch(
                r#"INSERT INTO hilos (id, proyecto, copia, estado, espera, titulo, desde, situacion) VALUES
                       (3, 1, '', '{"tipo":"Listo"}', NULL, NULL, NULL, '"Abierto"'),
                       (4, 1, '/copia', '{"tipo":"EsperaLugar"}', '{"m":1}', 'Pago', 'c0', '"Archivado"');
                   INSERT INTO mensajes (id, hilo, envio, situacion) VALUES
                       (9, 4, '{"texto":"hola","ia":null,"modelo":null,"esfuerzo":null,"modo":"Auto"}', 'enviado');
                   INSERT INTO turnos (id, hilo, mensaje, ia, recibido) VALUES (5, 4, 9, '"Claude"', 1);
                   INSERT INTO sesiones (hilo, ia, sesion, entregas) VALUES (4, '"Claude"', 's1', 7);"#,
            )
        })
        .unwrap();

        let repo = Repositorio::nuevo(base.clone()).unwrap();
        let hilo = repo.hilo(4).unwrap();
        assert_eq!((hilo.titulo.as_deref(), hilo.padre, hilo.ia), (Some("Pago"), None, Some(Ia::Claude)));
        assert_eq!((hilo.situacion, hilo.estado), (Situacion::Archivado, Estado::EsperaLugar));
        assert_eq!(
            (repo.desde(4).unwrap().as_deref(), repo.sesion(4, Ia::Claude).unwrap().unwrap().1.entregas),
            (Some("c0"), 7)
        );
        assert_eq!(repo.envio(9, false).unwrap().unwrap().tarea, None);
        // La copia sigue siendo única entre los hilos; un ayudante la comparte sin ser el que se encuentra por ella.
        assert_eq!(repo.abrir_hilo(1, "/copia").unwrap().id, 4);
        let ayudante = repo.crear_ayudante(&repo.hilo(4).unwrap(), "/copia", "mira", None).unwrap();
        assert_ne!(ayudante, 4);
        assert_eq!(repo.abrir_hilo(1, "/copia").unwrap().id, 4);
        let repetida = "INSERT INTO hilos (proyecto, copia, estado) VALUES (1, '/copia', '')";
        assert!(base.con(|c| c.execute(repetida, [])).is_err());
        let sueltas: i64 =
            base.con(|c| c.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |f| f.get(0))).unwrap();
        assert_eq!(sueltas, 0);
    }

    #[test]
    fn rnf_12_abre_una_base_con_un_solo_hilo_por_proyecto() {
        let t = tempfile::tempdir().unwrap();
        let base = Base::abrir(&t.path().join("a.db")).unwrap();
        base.migrar("hilos", &[TABLAS, RELEVO]).unwrap();
        base.con(|c| {
            c.execute_batch(
                r#"INSERT INTO hilos (id, proyecto, estado, espera) VALUES (3, 1, '{"tipo":"Listo"}', NULL),
                       (4, 2, '{"tipo":"Interrumpido","dato":{"tipo":"Detenido"}}', NULL);
                   INSERT INTO mensajes (id, hilo, envio, situacion) VALUES
                       (9, 3, '{"texto":"hola","ia":null,"modelo":null,"esfuerzo":null,"modo":"Auto"}', 'enviado');
                   INSERT INTO turnos (id, hilo, mensaje, ia, recibido) VALUES (5, 3, 9, '"Claude"', 1);
                   INSERT INTO sesiones (hilo, ia, sesion) VALUES (3, '"Claude"', 's1');
                   INSERT INTO eventos (hilo, turno, cuando, contenido) VALUES (3, 5, 1, '{"tipo":"Mensaje","dato":"hola"}');"#,
            )
        })
        .unwrap();

        let repo = Repositorio::nuevo(base.clone()).unwrap();
        assert_eq!(repo.abrir_hilo(1, "").unwrap().id, 3);
        assert_eq!(repo.hilo(4).unwrap().estado, Estado::Interrumpido(Motivo::Detenido));
        assert_eq!(repo.historia(3, None, 10).unwrap()[0].contenido, Contenido::Mensaje("hola".into()));
        let (sesion, sabe) = repo.sesion(3, Ia::Claude).unwrap().unwrap();
        assert_eq!((sesion.as_str(), sabe.entregas, sabe.manual.as_str()), ("s1", 0, ""));
        assert_eq!((repo.autor(9), repo.hilo(3).unwrap().dirigido), (Ok(Autor::Persona), false));
        assert_eq!((repo.deben(1).unwrap().len(), repo.retomas(3)), (0, Ok(0)));
        assert_eq!((repo.hilo(4).unwrap().situacion, repo.desde(4)), (Situacion::Abierto, Ok(None)));
        let copia = repo.abrir_hilo(1, "/copia").unwrap();
        assert_ne!(copia.id, 3);
        assert_eq!(repo.todos(1).unwrap().len(), 2);
        // Las filas siguen unidas a su hilo: nada quedó suelto y borrarlo sigue sin permitirse.
        let sueltas: i64 =
            base.con(|c| c.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |f| f.get(0))).unwrap();
        assert_eq!(sueltas, 0);
        assert!(base.con(|c| c.execute("DELETE FROM hilos WHERE id = 3", [])).is_err());
    }
}
