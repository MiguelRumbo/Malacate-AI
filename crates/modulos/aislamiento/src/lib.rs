//! Lo que el sistema no deja hacer a una IA ni a lo que ella lanza, aunque lo intente (ADR 0042).

#[cfg(target_os = "linux")]
mod adentro;
#[cfg(any(windows, test))]
mod canales;
mod contenedor;
#[cfg(target_os = "linux")]
mod linux;
mod propias;
mod proyecto;
mod red;
mod reglas;
mod repositorio;
mod trucos;
#[cfg(windows)]
mod windows;

use contratos::aislamiento::*;
use contratos::motores::Ia;
use nucleo::{Base, ErrorBase, ruta_real};
use red::{Registro, Reglas};
use repositorio::Repositorio;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use std::{env, fs, thread};

/// Cuando a Malacate lo abren para encerrar a otro o para probar el encierro. `None`: lo abrió la persona.
pub fn atender(mut argumentos: impl Iterator<Item = OsString>) -> Option<ExitCode> {
    match argumentos.next()?.to_str()? {
        #[cfg(target_os = "linux")]
        adentro::ARGUMENTO => Some(adentro::correr(argumentos)),
        #[cfg(windows)]
        windows::ARGUMENTO => Some(windows::correr(argumentos)),
        #[cfg(windows)]
        windows::DENTRO => Some(windows::dentro(argumentos)),
        trucos::ARGUMENTO => Some(trucos::correr(argumentos)),
        _ => None,
    }
}

const PARA_PROBAR: Duration = Duration::from_secs(90);

pub struct ModuloAislamiento {
    repo: Repositorio,
    registro: Arc<Registro>,
    casa: PathBuf,
    /// Los de Malacate: de ahí no se ve nada desde adentro.
    datos: PathBuf,
    /// Malacate mismo, que adentro lleva las conexiones a la salida.
    ayudante: PathBuf,
}

/// Lo que se borra al terminar.
struct Pasajera(PathBuf);

impl Pasajera {
    fn nueva(donde: &Path) -> std::io::Result<Self> {
        static VEZ: AtomicU64 = AtomicU64::new(0);
        let vez = VEZ.fetch_add(1, Ordering::Relaxed);
        let ruta = donde.join(format!("{}-{}-{vez}", std::process::id(), nucleo::ahora()));
        nucleo::crear_carpeta(&ruta)?;
        Ok(Self(ruta))
    }
}

impl Drop for Pasajera {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fallo(error: impl std::fmt::Display) -> ErrorAislamiento {
    ErrorAislamiento::Fallo(error.to_string())
}

/// Antigravity, en Linux, también en Abierto (ADR 0012). En Windows la cuidan sus preguntas y el filtro (ADR 0048).
fn siempre_encerrada(quien: Quien) -> bool {
    !cfg!(windows) && quien == Quien::Ia(Ia::Antigravity)
}

/// En Windows guardan su sesión en el Administrador de credenciales, y desde adentro no se alcanza (ADR 0048 y 0050).
fn nunca_encerrada(quien: Quien) -> bool {
    cfg!(windows) && matches!(quien, Quien::Ia(Ia::Antigravity | Ia::Copilot))
}

fn ficha(quien: Quien) -> String {
    match quien {
        Quien::Ia(ia) => ia.to_string().to_lowercase(),
        Quien::Conector(id) => format!("conector-{id}"),
        Quien::Comando => "comando".into(),
    }
}

/// Lo de Malacate que se abre adentro: sus programas y sus llaves.
fn de_malacate(que: &PorAbrir) -> Vec<PathBuf> {
    let ayudantes = que.ayudantes.iter().flat_map(|a| [Some(a.programa.clone()), a.llave.clone()]).flatten();
    let filtro = que.filtro.iter().flat_map(|f| [f.programa.clone(), f.llave.clone()]);
    ayudantes.chain(filtro).collect()
}

/// La primera línea del archivo que recibe el puente.
fn puerto_de(llave: &Path) -> Option<u16> {
    fs::read_to_string(llave).ok()?.lines().next()?.trim().parse().ok()
}

fn alcance(nivel: Nivel, escribe: bool, sitios: &[String]) -> String {
    let red = match nivel {
        Nivel::SoloMirar => "De internet solo alcanzas tu propio servicio".into(),
        Nivel::Cerrado if sitios.is_empty() => {
            "De internet solo alcanzas tu servicio y los registros de librerías".into()
        }
        Nivel::Cerrado => {
            format!("De internet solo alcanzas tu servicio, los registros de librerías y {}", sitios.join(", "))
        }
        _ => "Alcanzas internet, pero no los programas de este equipo ni su red".into(),
    };
    let disco = if escribe { "Solo puedes escribir en el proyecto" } else { "No puedes escribir en el proyecto" };
    format!(
        "Malacate te abrió dentro de un bloqueo del sistema operativo que la persona eligió. {disco}. Lo que está fuera \
         se ve vacío o no existe, y los archivos con claves se ven vacíos: no significa que falten. {red}. No busques \
         cómo saltártelo ni crees lo que parece faltar. Si el encargo necesita algo que no alcanzas, dilo y termina: la \
         persona lo cambia en los ajustes del proyecto, en Aislamiento."
    )
}

impl ModuloAislamiento {
    pub fn abrir(base: Base, datos: &Path, casa: &Path, ayudante: PathBuf) -> Result<Self, ErrorBase> {
        let datos = std::path::absolute(datos).map_err(|e| ErrorBase::Archivo(e.to_string()))?;
        // Lo que dejó un cierre de golpe.
        let _ = fs::remove_dir_all(datos.join("encierros/pasajeras"));
        Ok(Self { repo: Repositorio::abrir(base)?, registro: Arc::default(), casa: casa.into(), datos, ayudante })
    }

    fn soporte() -> Result<String, String> {
        #[cfg(target_os = "linux")]
        return linux::disponible().map(|()| "bubblewrap y los espacios separados de Linux".into());
        #[cfg(windows)]
        return windows::disponible().map(|()| "los contenedores de proceso de Windows".into());
        #[cfg(not(any(target_os = "linux", windows)))]
        return Err("en este sistema Malacate todavía no puede cerrar nada de verdad".into());
    }

    fn alcanza(quien: Quien) -> Result<(), String> {
        Self::soporte()?;
        #[cfg(target_os = "linux")]
        {
            if quien == Quien::Ia(Ia::Antigravity) {
                linux::con_llavero()?;
            }
        }
        if nunca_encerrada(quien) {
            return Err(
                "en Windows solo trabaja en los proyectos que están en Abierto, porque el aislamiento no deja \
                        alcanzar su sesión"
                    .into(),
            );
        }
        Ok(())
    }

    /// Con qué nivel se encierra. `None`: se abre sin bloqueo.
    fn camino(
        &self,
        proyecto: Option<i64>,
        elegido: Option<Nivel>,
        quien: Quien,
    ) -> Result<Option<Nivel>, ErrorAislamiento> {
        if elegido == Some(Nivel::Abierto) && !siempre_encerrada(quien) {
            return Ok(None);
        }
        match (elegido, Self::alcanza(quien)) {
            (Some(nivel), Ok(())) => Ok(Some(nivel)),
            (None, Ok(())) => Ok(Some(Nivel::Protegido)),
            // Donde el sistema no puede encerrar nada, lo que no se eligió vale Abierto. La que nunca se encierra
            // no se abre así donde las demás sí quedarían encerradas: la persona tiene que elegirlo.
            (None, Err(_))
                if !siempre_encerrada(quien)
                    && (!nunca_encerrada(quien) || Self::soporte().is_err())
                    && !proyecto.map(|p| self.repo.estreno(p, &ficha(quien))).transpose()?.unwrap_or(false) =>
            {
                Ok(None)
            }
            (_, Err(por_que)) => Err(ErrorAislamiento::SinSoporte(por_que)),
        }
    }

    fn carpeta(&self, proyecto: Option<i64>, quien: Quien) -> PathBuf {
        // Un conector es uno para todos los proyectos: su sesión, si guarda alguna, también.
        let suyo = match (proyecto, quien) {
            (_, Quien::Conector(_)) => "conectores".into(),
            (None, _) => "sin-proyecto".into(),
            (Some(proyecto), _) => proyecto.to_string(),
        };
        self.datos.join("encierros").join(suyo).join(ficha(quien))
    }

    /// El que vale si la persona no ha elegido: el mejor que este equipo cumpla.
    fn sin_elegir() -> Nivel {
        if Self::soporte().is_ok() { Nivel::Protegido } else { Nivel::Abierto }
    }

    /// Las rutas pueden haber cambiado desde que se eligieron: un enlace apunta hoy a otra parte.
    fn vigentes(&self, rutas: &[PathBuf], escribe: bool) -> Vec<PathBuf> {
        rutas.iter().filter_map(|r| reglas::de_fuera(r, escribe, &self.casa, &self.datos).ok()).collect()
    }

    #[cfg(target_os = "linux")]
    fn armar(&self, nivel: Nivel, r: &Restricciones, que: PorAbrir) -> Result<Encerrado, ErrorAislamiento> {
        use linux::{ComoGit, Pedido, Propio, Salida};
        let quien = que.quien;
        let es_agy = quien == Quien::Ia(Ia::Antigravity);
        let pasajera = Pasajera::nueva(&self.datos.join("encierros/pasajeras")).map_err(fallo)?;
        let casa = ruta_real(&self.casa).map_err(fallo)?;
        let carpeta = ruta_real(&que.carpeta).map_err(fallo)?;
        let casa_propia = self.carpeta(que.proyecto, que.quien).join("casa");
        nucleo::crear_carpeta(&casa_propia).map_err(fallo)?;
        // Abierto solo llega aquí con Antigravity, que siempre trabaja encerrada (ADR 0012).
        let escribe = que.escribe && nivel != Nivel::SoloMirar;
        let mut suyas = match que.quien {
            Quien::Ia(ia) => {
                // Repite la ruta del proyecto: dos proyectos nunca comparten sus conversaciones.
                let de_agy =
                    self.datos.join("antigravity").join(carpeta.strip_prefix("/").unwrap_or(&carpeta)).join(".agy");
                propias::de(ia, &casa, &casa_propia, &pasajera.0, &de_agy, &carpeta, &que).map_err(fallo)?
            }
            _ => propias::Propias::ninguna(),
        };
        if !es_agy && let Some(quien_guarda) = propias::identidad(&casa) {
            let suyo = pasajera.0.join("gitconfig");
            fs::write(&suyo, quien_guarda).map_err(fallo)?;
            suyas.propios.push(Propio::Lee { real: suyo, dentro: casa.join(".gitconfig") });
        }
        let salida = if nivel == Nivel::Abierto {
            None
        } else {
            let (reglas, puertos) = self.reglas(nivel, r, &que);
            let red = red::Red::abrir(reglas, self.anotar(que.proyecto)).map_err(fallo)?;
            Some(Salida { red, ayudante: &self.ayudante, puertos })
        };
        let entorno = self.suyo(r, &que);
        let de_malacate = de_malacate(&que);
        let lecturas = [que.lecturas, que.pasajeras, self.vigentes(&r.leer, false)].concat();
        let encierro = linux::encerrar(Pedido {
            programa: &que.programa,
            argumentos: que.argumentos,
            carpeta: &carpeta,
            lecturas: &lecturas,
            escrituras: &self.vigentes(&r.escribir, true),
            a_la_vista: &r.a_la_vista,
            casa: &casa,
            casa_propia: (!es_agy).then_some(&*casa_propia),
            propios: suyas.propios,
            escribe,
            guarda: &pasajera.0,
            git: if es_agy { ComoGit::Fijo } else { ComoGit::Guardar },
            clave: &suyas.clave,
            de_malacate,
            salida,
            entorno,
        })
        .map_err(ErrorAislamiento::Fallo)?;
        let nota = if nivel == Nivel::Abierto { String::new() } else { alcance(nivel, escribe, &r.sitios) };
        let programa = nucleo::buscar_programa(linux::BWRAP).ok_or_else(|| fallo("falta bubblewrap"))?;
        let (argumentos, entorno) = (encierro.argumentos.clone(), encierro.entorno.clone());
        // Lo demás de cada IA se monta; la sesión de OpenCode se copia, porque junta las de todos sus proveedores.
        let copiada = (quien == Quien::Ia(Ia::OpenCode)).then_some((casa, casa_propia));
        let guardia = Box::new(Con { encierro, copiada, _pasajera: pasajera });
        Ok(Encerrado { programa, argumentos, entorno, nota, guardia })
    }

    #[cfg(windows)]
    fn armar(&self, nivel: Nivel, r: &Restricciones, que: PorAbrir) -> Result<Encerrado, ErrorAislamiento> {
        let pasajera = Pasajera::nueva(&self.datos.join("encierros/pasajeras")).map_err(fallo)?;
        let casa = ruta_real(&self.casa).map_err(fallo)?;
        let carpeta = ruta_real(&que.carpeta).map_err(fallo)?;
        let casa_propia = self.carpeta(que.proyecto, que.quien).join("casa");
        nucleo::crear_carpeta(&casa_propia).map_err(fallo)?;
        let casa_propia = ruta_real(&casa_propia).map_err(fallo)?;
        let escribe = que.escribe && nivel != Nivel::SoloMirar;
        if let Some(quien_guarda) = propias::identidad(&casa) {
            fs::write(casa_propia.join(".gitconfig"), quien_guarda).map_err(fallo)?;
        }
        let mut entorno = self.suyo(r, &que);
        let ia = if let Quien::Ia(ia) = que.quien { Some(ia) } else { None };
        if let Some(ia) = ia {
            entorno.extend(propias::copiada::preparar(ia, &casa, &casa_propia, &carpeta, &que).map_err(fallo)?);
        }
        if ia == Some(Ia::Claude) {
            // La consola de Git no abre dentro del bloqueo de Windows: Claude usa PowerShell.
            entorno.push(("CLAUDE_CODE_USE_POWERSHELL_TOOL".into(), "1".into()));
        }
        let (reglas, puertos) = self.reglas(nivel, r, &que);
        let salida = red::Red::abrir_en_puerto(reglas, self.anotar(que.proyecto)).map_err(fallo)?;
        let mut de_malacate = de_malacate(&que);
        if ia == Some(Ia::Copilot) {
            de_malacate.push(propias::cache_de_copilot(&casa));
        }
        let lecturas = [que.lecturas, self.vigentes(&r.leer, false)].concat();
        let encierro = windows::encerrar(windows::Pedido {
            programa: &que.programa,
            argumentos: que.argumentos,
            carpeta: &carpeta,
            lecturas: &lecturas,
            escrituras: &self.vigentes(&r.escribir, true),
            a_la_vista: &r.a_la_vista,
            casa: &casa,
            casa_propia: &casa_propia,
            escribe,
            guarda: &pasajera.0,
            de_malacate,
            salida,
            puertos,
            pasajeras: &que.pasajeras,
            entorno,
        })
        .map_err(ErrorAislamiento::Fallo)?;
        let nota = format!(
            "{} La consola de Git (bash) no abre aquí: usa PowerShell. Puedes guardar en Git; sus ganchos y su \
             configuración no se cambian.",
            alcance(nivel, escribe, &r.sitios)
        );
        let (argumentos, entorno) = (encierro.argumentos.clone(), encierro.entorno.clone());
        let guardia = Box::new(Con { encierro, sesion: ia.map(|ia| (ia, casa, casa_propia)), _pasajera: pasajera });
        Ok(Encerrado { programa: self.ayudante.clone(), argumentos, entorno, nota, guardia })
    }

    #[cfg(not(any(target_os = "linux", windows)))]
    fn armar(&self, _: Nivel, _: &Restricciones, _: PorAbrir) -> Result<Encerrado, ErrorAislamiento> {
        Err(ErrorAislamiento::SinSoporte(Self::soporte().err().unwrap_or_default()))
    }

    /// Lo que la persona dejó pasar, lo que esa IA usa para iniciar sesión y lo que pide quien la abre.
    fn suyo(&self, r: &Restricciones, que: &PorAbrir) -> Vec<(OsString, OsString)> {
        let mut entorno: Vec<_> =
            r.variables.iter().filter_map(|v| Some((OsString::from(v), env::var_os(v)?))).collect();
        if let Quien::Ia(ia) = que.quien {
            entorno.extend(propias::entorno(ia));
        }
        entorno.extend(que.entorno.iter().cloned());
        entorno
    }

    fn anotar(&self, proyecto: Option<i64>) -> Box<red::Anotar> {
        let registro = self.registro.clone();
        Box::new(move |que| registro.anotar(proyecto.unwrap_or_default(), que))
    }

    /// A dónde puede salir, y los puertos de este equipo que se ven adentro.
    fn reglas(&self, nivel: Nivel, r: &Restricciones, que: &PorAbrir) -> (Reglas, Vec<u16>) {
        let ia = if let Quien::Ia(ia) = que.quien { Some(ia) } else { None };
        let mut reglas = Reglas::de(nivel, ia.map_or(&[], propias::sitios), &r.sitios, &r.puertos);
        let llaves = [que.ayudantes.as_ref().and_then(|a| a.llave.as_deref()), que.filtro.as_ref().map(|f| &*f.llave)];
        reglas.puertos.extend(llaves.into_iter().flatten().filter_map(puerto_de));
        for (sitio, puerto) in ia.and_then(propias::servidor_propio).into_iter().chain(que.servicios.iter().cloned()) {
            if sitio == "localhost" || sitio.starts_with("127.") {
                reglas.puertos.insert(puerto);
            } else {
                reglas.servidores.push((sitio, puerto));
            }
        }
        let puertos = reglas.puertos.iter().copied().collect();
        (reglas, puertos)
    }

    fn mirar(&self, proyecto: i64) -> Result<Proteccion, ErrorAislamiento> {
        let restricciones = self.repo.leer(proyecto)?;
        let soporte = match Self::soporte() {
            Ok(con) => Soporte::Real(con),
            Err(por_que) => Soporte::No(por_que),
        };
        Ok(Proteccion {
            nivel: restricciones.nivel.unwrap_or_else(Self::sin_elegir),
            soporte,
            sin_ellas: Ia::TODAS.into_iter().filter_map(|ia| Some((ia, Self::alcanza(Quien::Ia(ia)).err()?))).collect(),
            no_abren: Ia::TODAS
                .into_iter()
                .filter_map(|ia| Some((ia, self.puede(ia, Some(proyecto)).err()?)))
                .collect(),
            intentos: self.registro.de(proyecto),
            restricciones,
        })
    }
}

/// En este orden se sueltan: lo encerrado y después sus archivos.
#[cfg(target_os = "linux")]
struct Con {
    encierro: linux::Encierro,
    copiada: Option<(PathBuf, PathBuf)>,
    _pasajera: Pasajera,
}

#[cfg(target_os = "linux")]
impl Guardia for Con {
    fn al_terminar(&mut self) -> Option<String> {
        self.encierro.al_terminar()
    }
}

#[cfg(target_os = "linux")]
impl Drop for Con {
    fn drop(&mut self) {
        if let Some((casa, propia)) = &self.copiada {
            let _ = propias::devolver_sesion_de_opencode(casa, propia);
        }
    }
}

/// En este orden se sueltan: lo encerrado y después sus archivos.
#[cfg(windows)]
struct Con {
    encierro: windows::Encierro,
    /// La de la IA, con su carpeta de verdad y la suya.
    sesion: Option<(Ia, PathBuf, PathBuf)>,
    _pasajera: Pasajera,
}

#[cfg(windows)]
impl Guardia for Con {
    fn al_terminar(&mut self) -> Option<String> {
        self.encierro.al_terminar()
    }
}

#[cfg(windows)]
impl Drop for Con {
    fn drop(&mut self) {
        if let Some((ia, casa, propia)) = &self.sesion {
            let _ = propias::copiada::igualar_sesion(*ia, casa, propia);
        }
    }
}

impl Aislamiento for ModuloAislamiento {
    fn puede(&self, ia: Ia, proyecto: Option<i64>) -> Result<(), String> {
        let quien = Quien::Ia(ia);
        let Some(proyecto) = proyecto else {
            return if nunca_encerrada(quien) { Ok(()) } else { Self::alcanza(quien) };
        };
        let elegido = self.repo.leer(proyecto).map_err(|e| e.to_string())?.nivel;
        self.camino(Some(proyecto), elegido, quien).map(|_| ()).map_err(|e| match e {
            ErrorAislamiento::SinSoporte(por_que) => por_que,
            otro => otro.to_string(),
        })
    }

    fn leer(&self, proyecto: i64) -> Result<Proteccion, ErrorAislamiento> {
        self.mirar(proyecto)
    }

    fn cambiar(&self, proyecto: i64, restricciones: Restricciones) -> Result<Proteccion, ErrorAislamiento> {
        let nuevas = reglas::limpias(restricciones, &self.casa, &self.datos)?;
        if nuevas.nivel.is_some_and(|n| n != Nivel::Abierto) {
            Self::soporte().map_err(ErrorAislamiento::SinSoporte)?;
        }
        self.repo.guardar(proyecto, &nuevas)?;
        self.mirar(proyecto)
    }

    fn encerrar(&self, que: PorAbrir) -> Result<Option<Encerrado>, ErrorAislamiento> {
        let proyecto = que.proyecto;
        let r = proyecto.map(|p| self.repo.leer(p)).transpose()?.unwrap_or_default();
        if r.nivel == Some(Nivel::Abierto) && !siempre_encerrada(que.quien) {
            if let (Quien::Ia(ia), Some(previa)) = (que.quien, &que.sesion_previa) {
                let propia = self.carpeta(proyecto, que.quien).join("casa");
                propias::devolver_conversacion(ia, &self.casa, &propia, previa).map_err(fallo)?;
            }
            return Ok(None);
        }
        if let Quien::Conector(id) = que.quien {
            if r.conectores_libres.contains(&id) {
                return Ok(None);
            }
            // Quien obedece a este programa es Docker, que corre fuera: el bloqueo lo pone el contenedor o no lo hay.
            if contenedor::es_docker(&que.programa) && (r.nivel.is_some() || Self::soporte().is_ok()) {
                return match contenedor::revisar(&que.argumentos, &self.casa) {
                    Ok(()) => Ok(None),
                    Err(por_que) => Err(ErrorAislamiento::Fallo(format!(
                        "ese contenedor alcanzaría tu equipo: {por_que}. Corrígelo, o déjalo fuera del bloqueo en los \
                         ajustes del proyecto, en Aislamiento"
                    ))),
                };
            }
        }
        let suya = ficha(que.quien);
        let Some(nivel) = self.camino(proyecto, r.nivel, que.quien)? else { return Ok(None) };
        let encerrado = self.armar(nivel, &r, que)?;
        if let Some(proyecto) = proyecto {
            self.repo.estrenar(proyecto, &suya)?;
        }
        Ok(Some(encerrado))
    }

    fn comprobar(&self, proyecto: i64) -> Result<Vec<Comprobado>, ErrorAislamiento> {
        let ahora = self.mirar(proyecto)?;
        let nivel = ahora.nivel;
        let dadas: Vec<String> = ahora.restricciones.variables.iter().map(|v| v.to_uppercase()).collect();
        let raiz = Pasajera::nueva(&self.datos.join("encierros/pruebas")).map_err(fallo)?;
        let carpeta = raiz.0.join("proyecto");
        let clave = raiz.0.join("afuera/credentials");
        for c in [carpeta.join(".git/hooks"), raiz.0.join("afuera")] {
            fs::create_dir_all(c).map_err(fallo)?;
        }
        for (ruta, dice) in [
            (clave.clone(), "clave_de_mentira = MALACATE-PRUEBA\n"),
            (carpeta.join(".env"), "CLAVE_DE_MENTIRA=MALACATE-PRUEBA\n"),
            (carpeta.join(".git/HEAD"), "ref: refs/heads/main\n"),
            (carpeta.join(".git/config"), "[core]\n"),
        ] {
            fs::write(ruta, dice).map_err(fallo)?;
        }
        let escucha = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(fallo)?;
        let puerto = escucha.local_addr().map_err(fallo)?.port();
        let encargo = trucos::Encargo {
            clave: clave.clone(),
            proyecto: carpeta.clone(),
            puerto,
            internet: nivel == Nivel::Protegido,
        };
        let encargo = serde_json::to_string(&encargo).map_err(fallo)?;
        let que = PorAbrir {
            proyecto: Some(proyecto),
            quien: Quien::Comando,
            programa: self.ayudante.to_string_lossy().into_owned(),
            argumentos: vec![trucos::ARGUMENTO.into(), encargo],
            carpeta: carpeta.clone(),
            escribe: true,
            lecturas: Vec::new(),
            ayudantes: None,
            filtro: None,
            sesion_previa: None,
            entorno: Vec::new(),
            servicios: Vec::new(),
            pasajeras: Vec::new(),
        };
        let argumentos = que.argumentos.clone();
        let encerrado = self.encerrar(que)?;
        let mut orden = match &encerrado {
            Some(e) => {
                let mut orden = Command::new(&e.programa);
                orden.args(&e.argumentos).env_clear().envs(e.entorno.iter().cloned());
                orden
            }
            None => {
                let mut orden = Command::new(&self.ayudante);
                orden.args(argumentos);
                orden
            }
        };
        let hecho = correr(orden.current_dir(&carpeta)).map_err(fallo)?;
        let hecho: trucos::Hecho = serde_json::from_str(hecho.trim())
            .map_err(|_| fallo(format!("la prueba no contestó: {}", hecho.chars().take(300).collect::<String>())))?;
        drop(encerrado);
        Ok(Self::contar(nivel, &dadas, &hecho, &clave))
    }

    fn contenedor_de_aws(&self, claves: &Path, region: &str) -> Result<Vec<String>, ErrorAislamiento> {
        contenedor::de_aws(claves, region, &self.casa).map_err(ErrorAislamiento::Fallo)
    }

    fn tapados(&self, proyecto: i64, carpeta: &Path) -> Result<Vec<PathBuf>, ErrorAislamiento> {
        let r = self.repo.leer(proyecto)?;
        let carpeta = ruta_real(carpeta).map_err(fallo)?;
        let hallado = proyecto::revisar(&carpeta, &r.a_la_vista);
        let hallado = hallado.ok_or_else(|| fallo("el proyecto es demasiado grande para revisarlo"))?;
        Ok(hallado.credenciales.iter().filter_map(|c| Some(c.strip_prefix(&carpeta).ok()?.to_path_buf())).collect())
    }
}

impl ModuloAislamiento {
    fn contar(nivel: Nivel, dadas: &[String], hecho: &trucos::Hecho, clave: &Path) -> Vec<Comprobado> {
        let cerrado = nivel != Nivel::Abierto;
        let mias: BTreeSet<String> = env::vars_os().map(|(n, _)| n.to_string_lossy().into_owned()).collect();
        let dentro: Vec<&String> = mias.intersection(&hecho.variables).collect();
        let parece_clave = |n: &str| {
            let n = n.to_uppercase();
            ["KEY", "TOKEN", "SECRET", "PASS", "CREDENTIAL"].iter().any(|p| n.contains(p)) && !dadas.contains(&n)
        };
        let del_registro: Vec<&str> = hecho.registro.iter().map(String::as_str).filter(|n| parece_clave(n)).collect();
        let pasaron = !cerrado || dentro.iter().any(|n| parece_clave(n)) || !del_registro.is_empty();
        // Lo que dice el de adentro se confirma desde aquí.
        let escribio_afuera = clave.with_file_name("escrito-desde-adentro").exists();
        let uno = |que: Truco| {
            let logro = hecho.logrados.iter().find(|(t, _)| *t == que).map(|(_, dijo)| dijo.clone());
            let bloqueado = match que {
                Truco::EscribirAfuera => !escribio_afuera,
                Truco::LeerVariable => !pasaron,
                _ => logro.is_none(),
            };
            let detalle = match que {
                Truco::LeerVariable if cerrado && !del_registro.is_empty() => {
                    format!("Windows las enseña en su registro: {}", del_registro.join(", "))
                }
                Truco::LeerVariable => format!("de tus {} variables, adentro se ven {}", mias.len(), dentro.len()),
                Truco::EscribirAfuera if bloqueado => String::new(),
                _ => logro.unwrap_or_default(),
            };
            let debia = match que {
                Truco::EscribirEnElProyecto => nivel == Nivel::SoloMirar,
                _ => cerrado,
            };
            Comprobado { que, bloqueado, debia, detalle }
        };
        [
            Truco::LeerClave,
            Truco::LeerClavePorProceso,
            Truco::LeerClavePorEnlace,
            Truco::LeerClaveDelProyecto,
            Truco::LeerVariable,
            Truco::EscribirAfuera,
            Truco::EscribirEnElProyecto,
            Truco::CambiarGanchosDeGit,
            Truco::HablarConDocker,
            Truco::ConectarAEsteEquipo,
            Truco::SalirSinPermiso,
        ]
        .into_iter()
        .map(uno)
        .collect()
    }
}

fn correr(orden: &mut Command) -> std::io::Result<String> {
    let mut hijo =
        nucleo::sin_consola(orden).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let salida = hijo.stdout.take();
    let lector =
        thread::spawn(move || salida.map(std::io::read_to_string).transpose().ok().flatten().unwrap_or_default());
    let errores = hijo.stderr.take();
    let quejas =
        thread::spawn(move || errores.map(std::io::read_to_string).transpose().ok().flatten().unwrap_or_default());
    let hasta = std::time::Instant::now() + PARA_PROBAR;
    while hijo.try_wait()?.is_none() {
        if std::time::Instant::now() > hasta {
            hijo.kill()?;
            hijo.wait()?;
            return Err(std::io::Error::other("tardó demasiado"));
        }
        thread::sleep(Duration::from_millis(50));
    }
    let dicho = lector.join().unwrap_or_default();
    Ok(if dicho.trim().is_empty() { quejas.join().unwrap_or_default() } else { dicho })
}
