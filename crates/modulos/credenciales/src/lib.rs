//! El banco de contraseñas. En memoria solo está la llave, y solo mientras está abierto (ADR 0032).

mod cifrado;
mod dinero;

use cifrado::{Llave, Sal};
use contratos::credenciales::*;
use nucleo::{ahora, escribir_privado};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::hint::black_box;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

const ARCHIVO: &str = "credenciales.banco";
/// Sin usarse, se cierra solo.
const SIN_USO: Duration = Duration::from_secs(10 * 60);
/// Entre que la persona elige y Malacate escribe.
const ELECCION: Duration = Duration::from_secs(60);
const LETRAS_MINIMAS: usize = 12;
const DISTINTAS: usize = 5;
const LARGO: usize = 1000;

type R<T> = Result<T, ErrorCredenciales>;

/// Una credencial entera. Solo existe mientras se lee o se guarda el archivo.
#[derive(Serialize, Deserialize)]
struct Entera {
    id: String,
    sitio: String,
    usuario: String,
    nota: String,
    cambiada: i64,
    clave: String,
}

impl Drop for Entera {
    fn drop(&mut self) {
        drop(Secreto::nuevo(std::mem::take(&mut self.clave)));
    }
}

impl From<&Entera> for Credencial {
    fn from(e: &Entera) -> Self {
        Self {
            id: e.id.clone(),
            sitio: e.sitio.clone(),
            usuario: e.usuario.clone(),
            nota: e.nota.clone(),
            cambiada: e.cambiada,
        }
    }
}

struct Abierto {
    llave: Llave,
    sal: Sal,
    /// Los dos: un reloj se detiene con el equipo dormido y al otro lo puede cambiar la persona.
    usado: (Instant, SystemTime),
}

struct Eleccion {
    sitio: String,
    id: String,
    cuando: Instant,
}

#[derive(Default)]
struct Dentro {
    abierto: Option<Abierto>,
    elecciones: HashMap<i64, Eleccion>,
}

impl Dentro {
    fn cerrar(&mut self) {
        self.abierto = None;
        self.elecciones.clear();
    }
}

pub struct ModuloCredenciales {
    ruta: PathBuf,
    sin_uso: Duration,
    dentro: Arc<Mutex<Dentro>>,
}

fn borrar_bytes(mut bytes: Vec<u8>) {
    bytes.fill(0);
    black_box(&bytes);
}

fn bloquear(dentro: &Mutex<Dentro>) -> MutexGuard<'_, Dentro> {
    dentro.lock().unwrap_or_else(PoisonError::into_inner)
}

fn revisar_maestra(maestra: &Secreto) -> R<()> {
    let mut letras: Vec<char> = maestra.leer().chars().collect();
    if letras.len() < LETRAS_MINIMAS || letras.len() > LARGO {
        return Err(ErrorCredenciales::MaestraDebil);
    }
    letras.sort_unstable();
    letras.dedup();
    if letras.len() < DISTINTAS { Err(ErrorCredenciales::MaestraDebil) } else { Ok(()) }
}

impl ModuloCredenciales {
    pub fn nuevo(datos: &Path) -> Self {
        Self::con_plazo(datos, SIN_USO)
    }

    pub fn con_plazo(datos: &Path, sin_uso: Duration) -> Self {
        Self { ruta: datos.join(ARCHIVO), sin_uso, dentro: Arc::default() }
    }

    /// Con el candado puesto. Lo que no se usó a tiempo ya está cerrado.
    fn dentro(&self) -> MutexGuard<'_, Dentro> {
        let mut dentro = bloquear(&self.dentro);
        Self::vencer(&mut dentro, self.sin_uso);
        dentro
    }

    /// Cuánto falta para cerrarse. `None`: está cerrado.
    fn vencer(dentro: &mut Dentro, sin_uso: Duration) -> Option<Duration> {
        let (instante, hora) = dentro.abierto.as_ref()?.usado;
        // Si el reloj se atrasó, no se sabe cuánto pasó: se cierra.
        let paso = hora.elapsed().unwrap_or(Duration::MAX).max(instante.elapsed());
        if paso >= sin_uso {
            dentro.cerrar();
            return None;
        }
        Some(sin_uso - paso)
    }

    /// No basta con revisarlo al usarlo: la llave tiene que salir de la memoria aunque nadie vuelva.
    fn vigilar(&self) {
        let (dentro, sin_uso) = (Arc::downgrade(&self.dentro), self.sin_uso);
        thread::spawn(move || {
            loop {
                let Some(suyo) = dentro.upgrade() else { return };
                let Some(falta) = Self::vencer(&mut bloquear(&suyo), sin_uso) else { return };
                drop(suyo);
                // En partes cortas: con el equipo dormido, una espera larga no cuenta ese tiempo.
                thread::sleep(falta.min(Duration::from_secs(5)));
            }
        });
    }

    fn poner(&self, dentro: &mut Dentro, llave: Llave, sal: Sal) {
        dentro.cerrar();
        dentro.abierto = Some(Abierto { llave, sal, usado: (Instant::now(), SystemTime::now()) });
        self.vigilar();
    }

    fn archivo(&self) -> R<Vec<u8>> {
        fs::read(&self.ruta).map_err(|e| match e.kind() {
            ErrorKind::NotFound => ErrorCredenciales::SinCrear,
            _ => ErrorCredenciales::Banco(e.to_string()),
        })
    }

    fn escribir(&self, llave: &Llave, sal: &Sal, todas: &[Entera]) -> R<()> {
        let claro = serde_json::to_vec(todas).map_err(|_| ErrorCredenciales::BancoDanado)?;
        let sellado = cifrado::sellar(llave, sal, &claro);
        borrar_bytes(claro);
        escribir_privado(&self.ruta, &sellado?).map_err(|e| ErrorCredenciales::Banco(e.to_string()))
    }

    fn enteras(&self, llave: &Llave, archivo: &[u8]) -> R<Vec<Entera>> {
        let claro = cifrado::abrir(llave, archivo).ok_or(ErrorCredenciales::NoAbre)?;
        let todas = serde_json::from_slice(&claro).map_err(|_| ErrorCredenciales::BancoDanado);
        borrar_bytes(claro);
        todas
    }

    /// Lee y, si `hacer` lo pide, vuelve a guardar. Cuenta como uso.
    fn con<T>(&self, hacer: impl FnOnce(&mut Vec<Entera>) -> R<(T, bool)>) -> R<T> {
        let mut dentro = self.dentro();
        let Some(abierto) = dentro.abierto.as_mut() else {
            return Err(if self.ruta.exists() { ErrorCredenciales::BancoCerrado } else { ErrorCredenciales::SinCrear });
        };
        abierto.usado = (Instant::now(), SystemTime::now());
        let archivo = self.archivo()?;
        // Abría con esta llave hace un momento: si ahora no, alguien lo cambió por fuera.
        let mut todas = self.enteras(&abierto.llave, &archivo).map_err(|_| ErrorCredenciales::BancoDanado)?;
        let (dato, cambio) = hacer(&mut todas)?;
        if cambio {
            self.escribir(&abierto.llave, &abierto.sal, &todas)?;
        }
        Ok(dato)
    }
}

impl Credenciales for ModuloCredenciales {
    fn estado(&self) -> EstadoBanco {
        match self.dentro().abierto {
            Some(_) => EstadoBanco::Abierto,
            None if self.ruta.exists() => EstadoBanco::Cerrado,
            None => EstadoBanco::SinCrear,
        }
    }

    fn crear(&self, maestra: Secreto) -> R<()> {
        revisar_maestra(&maestra)?;
        let mut dentro = self.dentro();
        if self.ruta.exists() {
            return Err(ErrorCredenciales::YaExiste);
        }
        let sal = cifrado::sal()?;
        let llave = cifrado::llave(&maestra, &sal)?;
        self.escribir(&llave, &sal, &[])?;
        self.poner(&mut dentro, llave, sal);
        Ok(())
    }

    fn abrir(&self, maestra: Secreto) -> R<()> {
        // Con el candado puesto: dos intentos no van a la par.
        let mut dentro = self.dentro();
        let archivo = self.archivo()?;
        let sal = cifrado::sal_de(&archivo)?;
        let llave = cifrado::llave(&maestra, &sal)?;
        self.enteras(&llave, &archivo)?;
        self.poner(&mut dentro, llave, sal);
        Ok(())
    }

    fn cerrar(&self) {
        bloquear(&self.dentro).cerrar();
    }

    fn cambiar_maestra(&self, vieja: Secreto, nueva: Secreto) -> R<()> {
        revisar_maestra(&nueva)?;
        let mut dentro = self.dentro();
        let archivo = self.archivo()?;
        let todas = self.enteras(&cifrado::llave(&vieja, &cifrado::sal_de(&archivo)?)?, &archivo)?;
        let sal = cifrado::sal()?;
        let llave = cifrado::llave(&nueva, &sal)?;
        self.escribir(&llave, &sal, &todas)?;
        self.poner(&mut dentro, llave, sal);
        Ok(())
    }

    fn lista(&self) -> R<Vec<Credencial>> {
        self.con(|todas| {
            let mut lista: Vec<Credencial> = todas.iter().map(Credencial::from).collect();
            lista.sort_by(|a, b| (&a.sitio, &a.usuario).cmp(&(&b.sitio, &b.usuario)));
            Ok((lista, false))
        })
    }

    fn guardar(&self, una: PorGuardar) -> R<Credencial> {
        let PorGuardar { id, sitio, usuario, nota, clave } = una;
        if sitio.is_empty() || sitio.chars().any(|c| c.is_whitespace() || c == '/') {
            return Err(ErrorCredenciales::SitioInvalido);
        }
        if self.es_de_dinero(&sitio) {
            return Err(ErrorCredenciales::SitioDeDinero);
        }
        let largo = clave.as_ref().map_or(0, |c| c.leer().chars().count());
        if [sitio.chars().count(), usuario.chars().count(), nota.chars().count(), largo].iter().any(|n| *n > LARGO) {
            return Err(ErrorCredenciales::CampoLargo);
        }
        let clave = clave.filter(|c| !c.leer().is_empty());
        self.con(|todas| {
            let i = match &id {
                Some(id) => todas.iter().position(|e| e.id == *id).ok_or(ErrorCredenciales::NoEsta)?,
                None => {
                    let vacia = String::new;
                    let nueva = Entera {
                        id: cifrado::nombre()?,
                        sitio: sitio.clone(),
                        usuario: vacia(),
                        nota: vacia(),
                        cambiada: 0,
                        clave: vacia(),
                    };
                    todas.push(nueva);
                    todas.len() - 1
                }
            };
            let suya = &mut todas[i];
            // Mover una contraseña a otro sitio sin volver a escribirla la mandaría a donde la persona no la puso.
            if clave.is_none() && (suya.clave.is_empty() || suya.sitio != sitio) {
                return Err(ErrorCredenciales::FaltaClave);
            }
            if let Some(clave) = &clave {
                drop(Secreto::nuevo(std::mem::replace(&mut suya.clave, clave.leer().to_string())));
            }
            (suya.sitio, suya.usuario, suya.nota, suya.cambiada) = (sitio, usuario, nota, ahora());
            Ok((Credencial::from(&*suya), true))
        })
    }

    fn borrar(&self, id: &str) -> R<()> {
        self.con(|todas| {
            let antes = todas.len();
            todas.retain(|e| e.id != id);
            if todas.len() == antes { Err(ErrorCredenciales::NoEsta) } else { Ok(((), true)) }
        })
    }

    fn borrar_todo(&self) -> R<()> {
        let mut dentro = self.dentro();
        dentro.cerrar();
        match fs::remove_file(&self.ruta) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(ErrorCredenciales::Banco(e.to_string())),
            _ => Ok(()),
        }
    }

    fn es_de_dinero(&self, sitio: &str) -> bool {
        dinero::es_de_dinero(sitio)
    }

    fn elegir(&self, hilo: i64, sitio: &str, id: &str) -> R<()> {
        if self.es_de_dinero(sitio) {
            return Err(ErrorCredenciales::SitioDeDinero);
        }
        let suyo = self.con(|todas| {
            let una = todas.iter().find(|e| e.id == id).ok_or(ErrorCredenciales::NoEsta)?;
            Ok((una.sitio.clone(), false))
        })?;
        if suyo != sitio {
            return Err(ErrorCredenciales::OtroSitio);
        }
        let eleccion = Eleccion { sitio: suyo, id: id.into(), cuando: Instant::now() };
        self.dentro().elecciones.insert(hilo, eleccion);
        Ok(())
    }

    fn olvidar_eleccion(&self, hilo: i64) {
        self.dentro().elecciones.remove(&hilo);
    }

    fn tomar(&self, hilo: i64, sitio: &str) -> Option<Entrada> {
        let eleccion = self.dentro().elecciones.remove(&hilo)?;
        if eleccion.sitio != sitio || eleccion.cuando.elapsed() > ELECCION {
            return None;
        }
        let entrada = self.con(|todas| {
            // Pudo cambiar de sitio entretanto.
            let una = todas.iter().find(|e| e.id == eleccion.id && e.sitio == sitio);
            let una = una.ok_or(ErrorCredenciales::NoEsta)?;
            Ok((Entrada { usuario: una.usuario.clone(), clave: Secreto::nuevo(una.clave.clone()) }, false))
        });
        entrada.ok()
    }
}
