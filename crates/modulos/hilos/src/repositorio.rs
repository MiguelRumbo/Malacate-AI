//! Todo el SQL del módulo.

use contratos::hilos::*;
use contratos::motores::Ia;
use nucleo::rusqlite::{self, OptionalExtension, Row, Transaction, params};
use nucleo::{Base, ahora};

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

pub(crate) fn ocupado(estado: &Estado) -> bool {
    matches!(estado, Estado::Trabajando | Estado::EsperaPermiso)
}

fn json<T>(resultado: serde_json::Result<T>) -> rusqlite::Result<T> {
    resultado.map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))
}

#[derive(Clone)]
pub(crate) struct Repositorio(Base);

impl Repositorio {
    pub fn nuevo(base: Base) -> Result<Self, ErrorHilos> {
        base.migrar("hilos", &[TABLAS]).map_err(|e| ErrorHilos::Base(e.to_string()))?;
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

    pub fn principal(&self, proyecto: i64) -> Result<Hilo, ErrorHilos> {
        self.con(|c| {
            let listo = json(serde_json::to_string(&Estado::Listo))?;
            c.execute("INSERT OR IGNORE INTO hilos (proyecto, estado) VALUES (?1, ?2)", params![proyecto, listo])?;
            c.query_row("SELECT id, estado FROM hilos WHERE proyecto = ?1", [proyecto], |f| {
                Ok(Hilo { id: f.get(0)?, proyecto, estado: json(serde_json::from_str(&f.get::<_, String>(1)?))? })
            })
        })
    }

    pub fn hilo(&self, id: i64) -> Result<Hilo, ErrorHilos> {
        self.con(|c| {
            c.query_row("SELECT proyecto, estado FROM hilos WHERE id = ?1", [id], |f| {
                Ok(Hilo { id, proyecto: f.get(0)?, estado: json(serde_json::from_str(&f.get::<_, String>(1)?))? })
            })
            .optional()
        })?
        .ok_or(ErrorHilos::NoExiste)
    }

    /// Los que tenían un turno en marcha o un mensaje que no alcanzó a salir.
    pub fn a_medias(&self) -> Result<Vec<i64>, ErrorHilos> {
        let todos: Vec<(i64, String, bool)> = self.con(|c| {
            c.prepare(
                "SELECT id, estado, EXISTS (SELECT 1 FROM mensajes m WHERE m.hilo = hilos.id AND situacion = 'en_cola')
                 FROM hilos",
            )?
            .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))?
            .collect()
        })?;
        let a_medias = |estado: &str, cola: bool| {
            serde_json::from_str(estado).is_ok_and(|e| ocupado(&e) || cola && e == Estado::Listo)
        };
        Ok(todos.into_iter().filter(|(_, estado, cola)| a_medias(estado, *cola)).map(|(id, ..)| id).collect())
    }

    /// Devuelve el mensaje y cómo estaba el hilo al guardarlo.
    pub fn encolar(&self, hilo: i64, envio: &Envio) -> Result<(i64, Estado), ErrorHilos> {
        self.con(|c| {
            let texto = json(serde_json::to_string(envio))?;
            c.execute(
                "INSERT INTO mensajes (hilo, envio, situacion) VALUES (?1, ?2, 'en_cola')",
                params![hilo, texto],
            )?;
            let id = c.last_insert_rowid();
            let estado = c.query_row("SELECT estado FROM hilos WHERE id = ?1", [hilo], |f| {
                json(serde_json::from_str(&f.get::<_, String>(0)?))
            })?;
            Ok((id, estado))
        })
    }

    pub fn cola(&self, hilo: i64) -> Result<Vec<EnCola>, ErrorHilos> {
        self.con(|c| {
            c.prepare("SELECT id, envio FROM mensajes WHERE hilo = ?1 AND situacion = 'en_cola' ORDER BY id")?
                .query_map([hilo], en_cola)?
                .collect()
        })
    }

    /// El hilo del mensaje retirado.
    pub fn retirar(&self, mensaje: i64) -> Result<i64, ErrorHilos> {
        self.con(|c| {
            let retirado = c
                .query_row(
                    "UPDATE mensajes SET situacion = 'retirado' WHERE id = ?1 AND situacion = 'en_cola' RETURNING hilo",
                    [mensaje],
                    |f| f.get(0),
                )
                .optional()?;
            if let Some(hilo) = retirado {
                return Ok(Ok(hilo));
            }
            let situacion: Option<String> =
                c.query_row("SELECT situacion FROM mensajes WHERE id = ?1", [mensaje], |f| f.get(0)).optional()?;
            Ok(Err(match situacion.as_deref() {
                Some("enviado") => ErrorHilos::YaEnviado,
                _ => ErrorHilos::NoExiste,
            }))
        })?
    }

    /// El último turno: su número, el mensaje que lo abrió y si la IA lo acabó.
    pub fn ultimo_turno(&self, hilo: i64) -> Result<Option<(i64, EnCola, bool)>, ErrorHilos> {
        self.con(|c| {
            c.query_row(
                "SELECT m.id, m.envio, t.id,
                        EXISTS (SELECT 1 FROM eventos e WHERE e.hilo = t.hilo AND e.turno = t.id AND e.contenido = ?2)
                 FROM turnos t JOIN mensajes m ON m.id = t.mensaje
                 WHERE t.hilo = ?1 ORDER BY t.id DESC LIMIT 1",
                params![hilo, json(serde_json::to_string(&Contenido::Fin))?],
                |f| Ok((f.get(2)?, en_cola(f)?, f.get(3)?)),
            )
            .optional()
        })
    }

    pub fn sesion(&self, hilo: i64, ia: Ia) -> Result<Option<String>, ErrorHilos> {
        self.con(|c| {
            let ia = json(serde_json::to_string(&ia))?;
            c.query_row("SELECT sesion FROM sesiones WHERE hilo = ?1 AND ia = ?2", params![hilo, ia], |f| f.get(0))
                .optional()
        })
    }

    /// Si esa IA llegó a abrir sesión con este mensaje, aunque no lo terminara.
    pub fn recibio(&self, mensaje: i64, ia: Ia) -> Result<bool, ErrorHilos> {
        self.con(|c| {
            let ia = json(serde_json::to_string(&ia))?;
            c.query_row(
                "SELECT EXISTS (SELECT 1 FROM turnos WHERE mensaje = ?1 AND ia = ?2 AND recibido)",
                params![mensaje, ia],
                |f| f.get(0),
            )
        })
    }

    pub fn guardar_sesion(&self, hilo: i64, turno: i64, ia: Ia, sesion: &str) -> Result<(), ErrorHilos> {
        self.con(|c| {
            let ia = json(serde_json::to_string(&ia))?;
            c.execute("UPDATE turnos SET recibido = 1 WHERE id = ?1", [turno])?;
            c.execute("INSERT OR REPLACE INTO sesiones VALUES (?1, ?2, ?3)", params![hilo, ia, sesion])?;
            Ok(())
        })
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
            c.execute("INSERT INTO turnos (hilo, mensaje, ia) VALUES (?1, ?2, ?3)", params![hilo, mensaje, ia])?;
            let turno = c.last_insert_rowid();
            c.execute("UPDATE mensajes SET turno = ?1 WHERE id = ?2", [turno, mensaje])?;
            Ok(Some((turno, agregar(c, hilo, turno, contenidos, Some(&Estado::Trabajando))?)))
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

    pub fn historia(&self, hilo: i64, antes_de: Option<i64>, cuantos: u32) -> Result<Vec<Evento>, ErrorHilos> {
        let mut eventos: Vec<Evento> = self.con(|c| {
            c.prepare(
                "SELECT numero, turno, cuando, contenido FROM eventos
                 WHERE hilo = ?1 AND numero < ?2 ORDER BY numero DESC LIMIT ?3",
            )?
            .query_map(params![hilo, antes_de.unwrap_or(i64::MAX), cuantos.min(500)], |f| {
                Ok(Evento {
                    numero: f.get(0)?,
                    turno: f.get(1)?,
                    cuando: f.get(2)?,
                    contenido: json(serde_json::from_str(&f.get::<_, String>(3)?))?,
                })
            })?
            .collect()
        })?;
        eventos.reverse();
        Ok(eventos)
    }
}

fn en_cola(fila: &Row) -> rusqlite::Result<EnCola> {
    Ok(EnCola { id: fila.get(0)?, envio: json(serde_json::from_str(&fila.get::<_, String>(1)?))? })
}

fn agregar(
    c: &Transaction,
    hilo: i64,
    turno: i64,
    contenidos: &[Contenido],
    estado: Option<&Estado>,
) -> rusqlite::Result<Vec<Evento>> {
    let mut eventos = Vec::new();
    for contenido in contenidos {
        let cuando = ahora();
        c.execute(
            "INSERT INTO eventos (hilo, turno, cuando, contenido) VALUES (?1, ?2, ?3, ?4)",
            params![hilo, turno, cuando, json(serde_json::to_string(contenido))?],
        )?;
        eventos.push(Evento { numero: c.last_insert_rowid(), turno, cuando, contenido: contenido.clone() });
    }
    if let Some(estado) = estado {
        c.execute("UPDATE hilos SET estado = ?1 WHERE id = ?2", params![json(serde_json::to_string(estado))?, hilo])?;
    }
    Ok(eventos)
}
