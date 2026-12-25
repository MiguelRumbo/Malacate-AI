//! Los contenedores de la persona, con su programa `docker` y su sesión (ADR 0043). Nunca crea ni borra volúmenes.

mod ia;
mod programa;

use contratos::docker::*;
use contratos::extensiones::{AccesoIa, Encendida};
use nucleo::Base;
use programa::{correr, linea, lineas};
use serde::Deserialize;
use std::time::Duration;

const PASOS: &[&str] = &["CREATE TABLE docker_prestados (
    donde TEXT NOT NULL, nombre TEXT NOT NULL, acceso INTEGER NOT NULL, PRIMARY KEY (donde, nombre))"];
const CORTO: Duration = Duration::from_secs(15);
/// `docker stop` le da 10 segundos al contenedor antes de cortarlo.
const LARGO: Duration = Duration::from_secs(90);
const ORDEN: Duration = Duration::from_secs(60);
const ORDEN_LARGA: usize = 8 * 1024;
const LINEAS: u32 = 5000;

type R<T> = Result<T, ErrorDocker>;

pub struct ModuloDocker {
    base: Base,
    encendida: Encendida,
}

#[derive(Deserialize)]
struct Leido {
    id: String,
    nombre: String,
    imagen: String,
    estado: String,
    detalle: String,
    puertos: String,
    grupo: String,
}

fn numero(acceso: AccesoIa) -> i64 {
    acceso as i64
}

fn acceso(numero: i64) -> AccesoIa {
    match numero {
        1 => AccesoIa::Leer,
        2 => AccesoIa::Cambiar,
        _ => AccesoIa::Nada,
    }
}

/// Un id de verdad: nada que `docker` pueda leer como una opción.
fn es_id(texto: &str) -> bool {
    (12..=64).contains(&texto.len()) && texto.bytes().all(|b| b.is_ascii_hexdigit())
}

fn es_imagen(texto: &str) -> bool {
    let vale = |b: u8| b.is_ascii_alphanumeric() || b"._-/:@".contains(&b);
    !texto.is_empty() && texto.len() < 300 && !texto.starts_with('-') && texto.bytes().all(vale)
}

/// De otro equipo, y cuál. Los enchufes de este equipo no cuentan.
fn remoto(lugar: &str) -> Option<String> {
    let (clase, resto) = lugar.split_once("://")?;
    let sin_usuario = resto.rsplit('@').next().unwrap_or(resto);
    let equipo = if sin_usuario.starts_with('[') {
        sin_usuario.split_inclusive(']').next()?
    } else {
        sin_usuario.split([':', '/']).next()?
    };
    let de_aqui = ["unix", "npipe", "fd"].contains(&clase) || ["localhost", "127.0.0.1", "[::1]"].contains(&equipo);
    (!de_aqui).then(|| equipo.to_string())
}

impl ModuloDocker {
    pub fn abrir(base: Base, encendida: Encendida) -> Result<Self, String> {
        base.migrar("docker", PASOS).map_err(|e| e.to_string())?;
        Ok(Self { base, encendida })
    }

    fn prendida(&self) -> R<()> {
        if (self.encendida)() { Ok(()) } else { Err(ErrorDocker::Apagada) }
    }

    /// Con qué Docker se habla. Lo prestado en uno no vale en otro.
    fn donde(&self) -> R<String> {
        match std::env::var("DOCKER_HOST") {
            Ok(fijo) if !fijo.is_empty() => Ok(fijo),
            _ => linea(&["context", "show"]),
        }
    }

    fn prestados(&self, donde: &str) -> R<Vec<(String, AccesoIa)>> {
        let leer = "SELECT nombre, acceso FROM docker_prestados WHERE donde = ?1";
        let filas = self.base.con(|c| {
            let mut leer = c.prepare(leer)?;
            leer.query_map([donde], |f| Ok((f.get(0)?, acceso(f.get(1)?))))?.collect()
        });
        filas.map_err(|e| ErrorDocker::Fallo(e.to_string()))
    }

    fn hay_prestados(&self) -> bool {
        let contar = "SELECT EXISTS (SELECT 1 FROM docker_prestados)";
        self.base.con(|c| c.query_row(contar, [], |f| f.get(0))).unwrap_or(false)
    }
}

impl Docker for ModuloDocker {
    fn estado(&self) -> R<EstadoDocker> {
        self.prendida()?;
        #[derive(Deserialize)]
        struct Version {
            version: String,
            contexto: String,
        }
        const PIDE: &str = r#"{"version":{{json .Server.Version}},"contexto":{{json .Client.Context}}}"#;
        let version: Vec<Version> = match lineas(&["version", "--format", PIDE]) {
            Ok(version) => version,
            Err(ErrorDocker::SinPrograma) => return Ok(EstadoDocker::SinPrograma),
            Err(ErrorDocker::SinServicio(que) | ErrorDocker::Fallo(que)) => return Ok(EstadoDocker::SinServicio(que)),
            Err(otro) => return Err(otro),
        };
        let Some(Version { version, contexto }) = version.into_iter().next() else {
            return Ok(EstadoDocker::SinServicio(String::new()));
        };
        let lugar = match std::env::var("DOCKER_HOST") {
            Ok(fijo) if !fijo.is_empty() => fijo,
            _ => linea(&["context", "inspect", "--format", "{{.Endpoints.docker.Host}}"])?,
        };
        Ok(EstadoDocker::Listo { version, contexto, remoto: remoto(&lugar) })
    }

    fn contenedores(&self) -> R<Vec<Contenedor>> {
        self.prendida()?;
        const PIDE: &str = concat!(
            r#"{"id":{{json .ID}},"nombre":{{json .Names}},"imagen":{{json .Image}},"estado":{{json .State}},"#,
            r#""detalle":{{json .Status}},"puertos":{{json .Ports}},"#,
            r#""grupo":{{json (.Label "com.docker.compose.project")}}}"#
        );
        let leidos: Vec<Leido> = lineas(&["ps", "--all", "--no-trunc", "--format", PIDE])?;
        let prestados = self.prestados(&self.donde()?)?;
        let uno = |l: Leido| Contenedor {
            ia: prestados.iter().find(|(n, _)| *n == l.nombre).map_or(AccesoIa::Nada, |(_, a)| *a),
            marcha: match l.estado.as_str() {
                "running" => Marcha::Corriendo,
                "paused" => Marcha::Pausado,
                "restarting" => Marcha::Reiniciando,
                _ => Marcha::Detenido,
            },
            id: l.id,
            nombre: l.nombre,
            imagen: l.imagen,
            detalle: l.detalle,
            puertos: l.puertos,
            grupo: Some(l.grupo).filter(|g| !g.is_empty()),
        };
        let mut todos: Vec<_> = leidos.into_iter().map(uno).collect();
        todos.sort_by(|a, b| (&a.grupo, &a.nombre).cmp(&(&b.grupo, &b.nombre)));
        Ok(todos)
    }

    fn medidas(&self) -> R<Vec<MedidaDocker>> {
        self.prendida()?;
        #[derive(Deserialize)]
        struct Medida {
            id: String,
            cpu: String,
            memoria: String,
        }
        const PIDE: &str = r#"{"id":{{json .ID}},"cpu":{{json .CPUPerc}},"memoria":{{json .MemUsage}}}"#;
        let leidas: Vec<Medida> = lineas(&["stats", "--no-stream", "--no-trunc", "--format", PIDE])?;
        Ok(leidas.into_iter().map(|m| MedidaDocker { id: m.id, cpu: m.cpu, memoria: m.memoria }).collect())
    }

    fn mover(&self, contenedor: &str, orden: OrdenDocker) -> R<()> {
        self.prendida()?;
        if !es_id(contenedor) {
            return Err(ErrorDocker::NoExiste);
        }
        let orden = match orden {
            OrdenDocker::Encender => "start",
            OrdenDocker::Detener => "stop",
            OrdenDocker::Reiniciar => "restart",
            OrdenDocker::Pausar => "pause",
            OrdenDocker::Seguir => "unpause",
            OrdenDocker::Quitar => "rm",
        };
        correr(&[orden, contenedor], LARGO, false).map(drop)
    }

    fn registros(&self, contenedor: &str, lineas: u32) -> R<String> {
        self.prendida()?;
        if !es_id(contenedor) {
            return Err(ErrorDocker::NoExiste);
        }
        let cuantas = lineas.clamp(1, LINEAS).to_string();
        let dicho = correr(&["logs", "--tail", &cuantas, contenedor], CORTO, true)?;
        Ok(programa::limpio(&dicho.texto))
    }

    fn correr(&self, contenedor: &str, orden: &str) -> R<SalidaDocker> {
        self.prendida()?;
        if !es_id(contenedor) {
            return Err(ErrorDocker::NoExiste);
        }
        if orden.trim().is_empty() {
            return Err(ErrorDocker::OrdenVacia);
        }
        if orden.len() > ORDEN_LARGA || orden.contains('\0') {
            return Err(ErrorDocker::MuyLargo);
        }
        let dicho = programa::correr_dentro(&["exec", contenedor, "sh", "-c", orden], ORDEN)?;
        Ok(SalidaDocker { codigo: dicho.codigo, texto: programa::limpio(&dicho.texto) })
    }

    fn imagenes(&self) -> R<Vec<ImagenDocker>> {
        self.prendida()?;
        #[derive(Deserialize)]
        struct Imagen {
            id: String,
            nombre: String,
            etiqueta: String,
            tamano: String,
            creada: String,
        }
        const PIDE: &str = concat!(
            r#"{"id":{{json .ID}},"nombre":{{json .Repository}},"etiqueta":{{json .Tag}},"#,
            r#""tamano":{{json .Size}},"creada":{{json .CreatedSince}}}"#
        );
        let leidas: Vec<Imagen> = lineas(&["images", "--no-trunc", "--format", PIDE])?;
        let nombre = |i: &Imagen| {
            (i.nombre != "<none>" && i.etiqueta != "<none>").then(|| format!("{}:{}", i.nombre, i.etiqueta))
        };
        let una = |i: Imagen| ImagenDocker { nombre: nombre(&i), id: i.id, tamano: i.tamano, creada: i.creada };
        Ok(leidas.into_iter().map(una).collect())
    }

    fn quitar_imagen(&self, imagen: &str) -> R<()> {
        self.prendida()?;
        if !es_imagen(imagen) {
            return Err(ErrorDocker::NoExiste);
        }
        correr(&["rmi", imagen], LARGO, false).map(drop)
    }

    fn prestar(&self, contenedor: &str, cuanto: AccesoIa) -> R<()> {
        self.prendida()?;
        let donde = self.donde()?;
        let suyo = self.contenedores()?.into_iter().find(|c| c.id == contenedor).ok_or(ErrorDocker::NoExiste)?;
        let guardado = self.base.con(|c| {
            c.execute("DELETE FROM docker_prestados WHERE donde = ?1 AND nombre = ?2", (&donde, &suyo.nombre))?;
            if cuanto != AccesoIa::Nada {
                let guardar = "INSERT INTO docker_prestados VALUES (?1, ?2, ?3)";
                c.execute(guardar, (&donde, &suyo.nombre, numero(cuanto)))?;
            }
            Ok(())
        });
        guardado.map_err(|e| ErrorDocker::Fallo(e.to_string()))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_93_solo_pasan_nombres_que_docker_no_lee_como_opciones() {
        assert!(es_id(&"a1".repeat(32)) && es_id("a1b2c3d4e5f6"));
        for malo in ["", "web", "--all", "-f", "a1b2c3d4e5f6;ls", &"a".repeat(65)] {
            assert!(!es_id(malo), "{malo}");
        }
        assert!(es_imagen("ghcr.io/ana/web:1.2") && es_imagen("sha256:abc"));
        assert!(!es_imagen("--force") && !es_imagen("web $(ls)") && !es_imagen(""));
    }

    #[test]
    fn rf_93_se_sabe_si_docker_es_de_otro_equipo() {
        for de_aqui in [
            "unix:///var/run/docker.sock",
            "npipe:////./pipe/docker_engine",
            "tcp://localhost:2375",
            "tcp://[::1]:2375",
            "",
        ] {
            assert_eq!(remoto(de_aqui), None, "{de_aqui}");
        }
        assert_eq!(remoto("ssh://ana@servidor:22"), Some("servidor".into()));
        assert_eq!(remoto("tcp://10.0.0.4:2376"), Some("10.0.0.4".into()));
        assert_eq!(remoto("tcp://localhost@malo.com:1"), Some("malo.com".into()));
    }
}
