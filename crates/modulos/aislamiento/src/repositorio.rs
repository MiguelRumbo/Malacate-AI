//! Lo que la persona decidió para cada proyecto.

use contratos::aislamiento::{ErrorAislamiento, Restricciones};
use nucleo::rusqlite::OptionalExtension;
use nucleo::{Base, ErrorBase};

const PASOS: &[&str] = &["CREATE TABLE aislamiento (proyecto INTEGER PRIMARY KEY, restricciones TEXT NOT NULL);
    CREATE TABLE aislamiento_estrenos (proyecto INTEGER, quien TEXT, PRIMARY KEY (proyecto, quien))"];

pub struct Repositorio(Base);

fn de_base(error: ErrorBase) -> ErrorAislamiento {
    ErrorAislamiento::Base(error.to_string())
}

impl Repositorio {
    pub fn abrir(base: Base) -> Result<Self, ErrorBase> {
        base.migrar("aislamiento", PASOS)?;
        Ok(Self(base))
    }

    /// Lo que no se entienda es un error: leerlo como «sin elegir» podría abrir un proyecto cerrado.
    pub fn leer(&self, proyecto: i64) -> Result<Restricciones, ErrorAislamiento> {
        let texto: Option<String> = self
            .0
            .con(|c| {
                c.query_row("SELECT restricciones FROM aislamiento WHERE proyecto = ?1", [proyecto], |f| f.get(0))
                    .optional()
            })
            .map_err(de_base)?;
        match texto {
            Some(texto) => serde_json::from_str(&texto).map_err(|e| ErrorAislamiento::Base(e.to_string())),
            None => Ok(Restricciones::default()),
        }
    }

    pub fn guardar(&self, proyecto: i64, restricciones: &Restricciones) -> Result<(), ErrorAislamiento> {
        let texto = serde_json::to_string(restricciones).map_err(|e| ErrorAislamiento::Base(e.to_string()))?;
        self.0
            .con(|c| {
                c.execute(
                    "INSERT INTO aislamiento (proyecto, restricciones) VALUES (?1, ?2)
                     ON CONFLICT (proyecto) DO UPDATE SET restricciones = ?2",
                    (proyecto, texto),
                )
            })
            .map(drop)
            .map_err(de_base)
    }

    /// Ya trabajó encerrado aquí: si un día el equipo no puede, se avisa en vez de abrirlo sin bloqueo.
    pub fn estrenar(&self, proyecto: i64, quien: &str) -> Result<(), ErrorAislamiento> {
        self.0
            .con(|c| c.execute("INSERT OR IGNORE INTO aislamiento_estrenos VALUES (?1, ?2)", (proyecto, quien)))
            .map(drop)
            .map_err(de_base)
    }

    pub fn estreno(&self, proyecto: i64, quien: &str) -> Result<bool, ErrorAislamiento> {
        self.0
            .con(|c| {
                c.query_row(
                    "SELECT EXISTS (SELECT 1 FROM aislamiento_estrenos WHERE proyecto = ?1 AND quien = ?2)",
                    (proyecto, quien),
                    |f| f.get(0),
                )
            })
            .map_err(de_base)
    }
}
