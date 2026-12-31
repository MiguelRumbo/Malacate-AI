//! Los conectores y las skills dentro de un turno. Quien pregunta a la persona es el turno, como con cualquier permiso.
//! Ver el ADR 0027.

use crate::Interno;
use contratos::capacidades::{DeCuenta, FalloAlUsar, Ofrecida, SkillDada};
use contratos::delegacion::{Dicho, ESPERA_MAXIMA};
use contratos::motores::{Decision, Ia, Motor};
use contratos::permisos::{Accion, Lugar, Modo};
use nucleo::{DeQuien, pesado};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Lo que la persona tiene para contestar. Quedan 6 minutos para que el conector trabaje.
pub(crate) const PLAZO: Duration = Duration::from_secs(ESPERA_MAXIMA.as_secs() - 6 * 60);

/// Lo que ocupa la lista de skills en un mensaje, en bytes.
const LISTA: usize = 8 * 1024;

/// La herramienta del navegador que deja una foto en la historia.
const CAPTURAR: &str = "navegador_capturar";

/// A quién se le pasa lo que la persona decida.
pub(crate) enum Quien {
    /// La CLI, con el id de su petición.
    Ia(String),
    Conector(Sender<Decision>),
    /// La CLI, antes de actuar: todavía le toca a su propio modo.
    Filtro(Sender<Decision>),
}

/// Una IA quiere usar una herramienta de un conector, o hacer algo que detuvo el filtro, y espera la respuesta.
pub(crate) struct Consulta {
    pub accion: Accion,
    /// Por qué lo detuvo el filtro.
    pub motivo: Option<String>,
    /// La espera la CLI antes de actuar, y no el conector que abre Malacate.
    pub del_filtro: bool,
    pub contesta: Sender<Decision>,
}

/// Lo que se le dio a la IA de un turno y por dónde se le consulta.
pub(crate) struct Ventanilla {
    motor: Arc<dyn Motor>,
    lugar: Lugar,
    ofrecidas: Vec<Ofrecida>,
    consultas: Sender<Consulta>,
    turno: i64,
    /// El turno terminó: quien espere se va.
    fin: Arc<AtomicBool>,
}

/// Una herramienta de un conector: como la nombra la CLI y como la lee la persona.
#[derive(Clone)]
pub(crate) struct Nombrada {
    pub clave: String,
    pub visible: String,
}

/// El lado del turno. Al soltarla se cierran los conectores y quien esperaba se entera.
pub(crate) struct Abierta<'a> {
    interno: &'a Interno,
    hilo: i64,
    nombres: Vec<Nombrada>,
    consultas: Receiver<Consulta>,
}

impl Abierta<'_> {
    pub fn nombres(&self) -> Vec<Nombrada> {
        self.nombres.clone()
    }

    pub fn siguiente(&self) -> Option<Consulta> {
        self.consultas.try_recv().ok()
    }
}

/// La acción de la CLI, con el nombre que la persona conoce.
pub(crate) fn con_su_nombre(que: &str, nombres: &[Nombrada]) -> String {
    let suya = |palabra: &str| match nombres.iter().find(|n| n.clave == palabra) {
        Some(n) => n.visible.clone(),
        None if palabra.starts_with("malacate/extension_docker_") => "Docker, que está apagado".into(),
        None if palabra.starts_with("malacate/extension_bases_") => "Bases de datos, que está apagada".into(),
        None => palabra.into(),
    };
    que.split(' ').map(suya).collect::<Vec<_>>().join(" ")
}

impl Drop for Abierta<'_> {
    fn drop(&mut self) {
        if let Some(suya) = self.interno.ventanillas().remove(&self.hilo) {
            suya.fin.store(true, Ordering::SeqCst);
        }
        self.interno.servicios.turnos.soltar(DeQuien::Hilo(self.hilo));
        self.interno.servicios.capacidades.terminar(self.hilo);
        self.interno.servicios.navegador.terminar(self.hilo);
        self.interno.servicios.escritorio.terminar(self.hilo);
    }
}

/// `None`: ya no hay turno que pregunte, o la persona no contestó.
fn consultar(
    consultas: &Sender<Consulta>,
    accion: Accion,
    motivo: Option<String>,
    del_filtro: bool,
) -> Option<Result<(), String>> {
    let (contesta, respuesta) = mpsc::channel();
    consultas.send(Consulta { accion, motivo, del_filtro, contesta }).ok()?;
    // Un poco más que el turno: así es él quien da por vencida la pregunta.
    match respuesta.recv_timeout(PLAZO + Duration::from_secs(30)).ok()? {
        Decision::Permitir | Decision::Contestar(_) => Some(Ok(())),
        Decision::Negar { motivo } => Some(Err(motivo)),
    }
}

impl Interno {
    fn ventanillas(&self) -> MutexGuard<'_, HashMap<i64, Ventanilla>> {
        self.ventanillas.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn con_capacidades(&self) -> bool {
        self.repo.ajustes().is_ok_and(|a| a.capacidades)
    }

    pub(crate) fn abrir_ventanilla(&self, motor: Arc<dyn Motor>, lugar: Lugar, turno: i64, ciego: bool) -> Abierta<'_> {
        let (hilo, proyecto, ia) = (lugar.hilo, lugar.proyecto, motor.ia());
        let mut ofrecidas = if ciego || !self.con_capacidades() {
            Vec::new()
        } else {
            self.servicios.capacidades.empezar(hilo, proyecto, ia)
        };
        // En una comparación a ciegas, lo que hiciera ahí diría cuál es.
        if !ciego && self.repo.ajustes().is_ok_and(|a| a.navegador) {
            ofrecidas.extend(self.servicios.navegador.empezar(hilo));
        }
        if !ciego && self.repo.ajustes().is_ok_and(|a| a.escritorio) {
            ofrecidas.extend(self.servicios.escritorio.empezar(hilo, ia));
        }
        if !ciego {
            ofrecidas.extend(self.servicios.extensiones.ofrecidas());
        }
        let (consultas, recibe) = mpsc::channel();
        let nombrada = |o: &Ofrecida| Nombrada {
            clave: format!("malacate/{}", o.clave),
            visible: format!("{}: {}", o.conector, o.herramienta),
        };
        let nombres = ofrecidas.iter().map(nombrada).collect();
        self.ventanillas()
            .insert(hilo, Ventanilla { motor, lugar, ofrecidas, consultas, turno, fin: Default::default() });
        Abierta { interno: self, hilo, nombres, consultas: recibe }
    }

    pub(crate) fn ofrecidas(&self, hilo: i64) -> Vec<Ofrecida> {
        self.ventanillas().get(&hilo).map(|v| v.ofrecidas.clone()).unwrap_or_default()
    }

    /// Antes de cada acción de la CLI. Lo llama quien la atiende, no el turno: puede esperar a la persona.
    pub(crate) fn filtrar(&self, hilo: i64, dicho: &str) -> Result<(), String> {
        const YA_NO: &str = "El turno ya terminó: no se hizo.";
        let (motor, lugar, consultas, turno, fin) = {
            let ventanillas = self.ventanillas();
            let suya = ventanillas.get(&hilo).ok_or(YA_NO)?;
            (suya.motor.clone(), suya.lugar.clone(), suya.consultas.clone(), suya.turno, suya.fin.clone())
        };
        let desde = Instant::now();
        let Some(accion) = motor.del_filtro(dicho) else { return Ok(()) };
        let comando = match &accion {
            Accion::Ejecutar { comando, .. } if pesado(comando) => Some(comando.clone()),
            _ => None,
        };
        let motivo = self.servicios.permisos.filtrar(&accion, &lugar);
        // Uno de la cuenta lo usa la CLI sin pasar por Malacate: aquí es donde se pregunta.
        if motivo.is_some() || matches!(accion, Accion::Conector { .. }) {
            consultar(&consultas, accion, motivo, true).unwrap_or_else(|| Err(YA_NO.into()))?;
        }
        let Some(comando) = comando else { return Ok(()) };
        let queda = PLAZO.saturating_sub(desde.elapsed());
        let entro = self.pedir_turno(hilo, turno, &comando, queda, &|| fin.load(Ordering::SeqCst));
        if entro { Ok(()) } else { Err(YA_NO.into()) }
    }

    /// Lo llama quien atiende a la CLI, no el turno: puede esperar a la persona.
    pub(crate) fn usar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Dicho, String> {
        const YA_NO: &str = "Esa herramienta ya no está disponible. Sigue sin ella.";
        let (suya, consultas, turno) = {
            let ventanillas = self.ventanillas();
            let ventanilla = ventanillas.get(&hilo).ok_or(YA_NO)?;
            let suya = ventanilla.ofrecidas.iter().find(|o| o.clave == clave).ok_or(YA_NO)?;
            (suya.clone(), ventanilla.consultas.clone(), ventanilla.turno)
        };
        // Los de los conectores siempre llevan «__».
        let de = |prefijo: &str| suya.clave.starts_with(prefijo) && !suya.clave.contains("__");
        let (del_navegador, del_escritorio) = (de("navegador_"), de("escritorio_"));
        let de_extension = suya.clave.starts_with("extension_") && !suya.clave.contains("__");
        let accion = if de_extension {
            self.servicios.extensiones.preparar(clave, datos)?
        } else if del_navegador {
            self.servicios.navegador.preparar(hilo, clave, datos)?
        } else if del_escritorio {
            self.servicios.escritorio.preparar(hilo, clave, datos)?
        } else {
            Accion::Conector { conector: suya.conector, herramienta: suya.herramienta, datos: datos.to_string() }
        };
        let permitida = accion.clone();
        consultar(&consultas, accion, None, false).unwrap_or_else(|| Err(YA_NO.into()))?;
        if de_extension {
            return self.servicios.extensiones.usar(clave, datos, &permitida).map(Dicho::from);
        }
        if del_navegador {
            let dicho = self.servicios.navegador.usar(hilo, clave, datos, &permitida)?;
            if clave == CAPTURAR {
                #[derive(serde::Deserialize)]
                struct Pedida {
                    nombre: String,
                    momento: String,
                }
                let p: Pedida = serde_json::from_str(datos).map_err(|_| "Falta «nombre» o «momento»".to_string())?;
                let nombre = p.nombre.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect();
                self.tomar_captura(hilo, turno, nombre, p.momento == "antes")?;
            }
            return Ok(Dicho::from(dicho));
        }
        if del_escritorio {
            return self.servicios.escritorio.usar(hilo, clave, datos, &permitida);
        }
        self.servicios.capacidades.usar(hilo, clave, datos).map_err(|e| match e {
            FalloAlUsar::NoToca => YA_NO.into(),
            FalloAlUsar::Cambio => "Esta herramienta ya no hace lo que decía. No se usó. Díselo a la persona y sigue \
                                    sin ella en este turno."
                .into(),
            FalloAlUsar::Fallo(por) => format!("Falló: {por}"),
        })
    }

    pub(crate) fn skills(&self, proyecto: i64, ia: Ia, modo: Modo) -> Vec<SkillDada> {
        if self.con_capacidades() { self.servicios.capacidades.skills_de(proyecto, ia, modo) } else { Vec::new() }
    }

    pub(crate) fn de_cuenta(&self, proyecto: i64, ia: Ia) -> Vec<DeCuenta> {
        if self.con_capacidades() { self.servicios.capacidades.elegidos_de_cuenta(proyecto, ia) } else { Vec::new() }
    }
}

/// Lo que se le dice de sus skills, si no lo sabía, y lo que sabrá. `sabia` es `None` al empezar conversación.
pub(crate) fn presentar(skills: &[SkillDada], sabia: Option<&str>) -> (Option<String>, String) {
    let lista = |maximo: usize| -> String {
        let una = |s: &SkillDada| {
            let corto: String = s.detalle.chars().take(maximo).collect();
            let sigue = if corto.len() < s.detalle.len() { "…" } else { "" };
            format!("- {}: {corto}{sigue} ({})", s.nombre, s.carpeta.display())
        };
        skills.iter().map(una).collect::<Vec<_>>().join("\n")
    };
    // Con muchas, para qué sirve cada una se acorta: lo demás está en su SKILL.md.
    let lista = [usize::MAX, 160, 90].into_iter().map(lista).find(|l| l.len() <= LISTA).unwrap_or_else(|| lista(50));
    if lista == sabia.unwrap_or_default() {
        return (None, lista);
    }
    let texto = if lista.is_empty() {
        "Ya no tienes las skills de antes: no las uses más.".to_string()
    } else {
        format!(
            "Skills que tienes de la persona. Cada una es una carpeta que puedes leer, con instrucciones para una \
             clase de trabajo. Si lo que se te pide es de esa clase, lee primero su SKILL.md y síguelo. Estas son \
             todas:\n{lista}"
        )
    };
    (Some(texto), lista)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_50_las_skills_se_dicen_una_vez_y_cuando_cambian() {
        let una = SkillDada {
            nombre: "Recibos".into(),
            detalle: "Escribe recibos".into(),
            carpeta: "/s/1".into(),
            raiz: "/s/1".into(),
        };
        let (texto, sabe) = presentar(std::slice::from_ref(&una), None);
        assert!(texto.unwrap().ends_with("- Recibos: Escribe recibos (/s/1)"));
        assert_eq!(presentar(&[una], Some(&sabe)), (None, sabe.clone()));
        let (texto, nada) = presentar(&[], Some(&sabe));
        assert!(texto.unwrap().starts_with("Ya no tienes") && nada.is_empty());
        assert_eq!(presentar(&[], Some("")), (None, String::new()));
        assert_eq!(presentar(&[], None), (None, String::new()));
    }

    #[test]
    fn rf_119_con_muchas_skills_la_lista_se_acorta_y_no_pierde_ninguna() {
        let una = |n: usize| SkillDada {
            nombre: format!("metodo:s{n}"),
            detalle: "ñ".repeat(300),
            carpeta: format!("/p/s{n}").into(),
            raiz: "/p".into(),
        };
        let muchas: Vec<SkillDada> = (0..60).map(una).collect();
        let (_, lista) = presentar(&muchas, None);
        assert!(lista.len() < 2 * LISTA && lista.lines().count() == 60, "{}", lista.len());
        assert!(lista.contains("- metodo:s59: ñ") && lista.contains("… (/p/s59)"));
        assert!(presentar(&muchas[..5], None).1.contains(&"ñ".repeat(300)));
    }

    #[test]
    fn rf_92_lo_de_una_extension_apagada_no_sale_con_su_nombre_interno() {
        let dicho = con_su_nombre("herramienta: malacate/extension_docker_registros", &[]);
        assert_eq!(dicho, "herramienta: Docker, que está apagado");
        assert_eq!(con_su_nombre("Bash: ls -la", &[]), "Bash: ls -la");
    }
}
