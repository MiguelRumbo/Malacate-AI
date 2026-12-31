//! Los hilos que pide una IA y las partes que propone. Ver el ADR 0016.

use crate::repositorio::en_marcha;
use crate::turno::Salida;
use crate::vida::{ARCHIVOS, LARGO_TITULO, corto, resumen};
use crate::{Activos, Interno, ModuloHilos, menor};
use contratos::agentes::{Agente, Ficha};
use contratos::avisos::Aviso;
use contratos::capacidades::Ofrecida;
use contratos::contexto::ErrorContexto;
use contratos::delegacion::*;
use contratos::hilos::*;
use contratos::motores::Ia;
use contratos::permisos::Modo;
use contratos::proyectos::Proyecto;
use contratos::reparto::Eleccion;
use nucleo::tapar;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Trabajando o esperando a la vez, por cada padre.
const A_LA_VEZ: usize = 3;

/// En total por turno: uno tras otro también gastan cuota y disco sin que nadie lo pida.
const POR_TURNO: usize = 9;

const GUARDA: &str = "Al terminar, guarda tu trabajo con un commit en la rama de esta carpeta. No lo publiques.";

impl Ayudantes for ModuloHilos {
    fn delegar(&self, padre: i64, encargo: Encargo) -> Result<Delegado, ErrorDelegar> {
        self.0.delegar(padre, encargo)
    }

    fn estado(&self, padre: i64, ayudante: i64) -> Result<Hilo, ErrorDelegar> {
        self.0.ayudante(padre, ayudante)
    }

    fn resultado(&self, padre: i64, ayudante: i64) -> Result<Resumen, ErrorDelegar> {
        self.0.resultado(padre, ayudante)
    }

    fn agentes(&self, padre: i64) -> Vec<(String, String)> {
        let interno = &self.0;
        let todos = interno.repo.hilo(padre).ok().and_then(|h| interno.servicios.agentes.todos(h.proyecto).ok());
        let encendidos = todos.unwrap_or_default().into_iter().filter(|a| a.encendido);
        encendidos.map(|a| (a.ficha.nombre, a.ficha.instrucciones)).collect()
    }

    fn consejos(&self, padre: i64) -> Vec<String> {
        let proyecto = self.0.repo.hilo(padre).and_then(|h| self.0.proyecto(h.proyecto));
        let reglas = proyecto.map(|p| p.reglas.reparto).unwrap_or_default();
        reglas.into_iter().filter(|r| r.encendida && r.tareas.is_empty()).map(|r| r.texto).collect()
    }

    fn ofrecidas(&self, hilo: i64) -> Vec<Ofrecida> {
        self.0.ofrecidas(hilo)
    }

    fn usar(&self, hilo: i64, clave: &str, datos: &str) -> Result<Dicho, String> {
        self.0.usar(hilo, clave, datos)
    }

    fn filtrar(&self, hilo: i64, dicho: &str) -> Result<(), String> {
        self.0.filtrar(hilo, dicho)
    }

    fn recordar(&self, hilo: i64, texto: &str) -> Result<(), ErrorDelegar> {
        let interno = &self.0;
        let datos = interno.repo.hilo(hilo).map_err(delegando)?;
        if datos.padre.is_some() || interno.es_ciego(hilo) || !interno.repo.ajustes().map_err(delegando)?.ayudantes {
            return Err(ErrorDelegar::SinPermiso);
        }
        let ia = datos.ia.ok_or(ErrorDelegar::SinPermiso)?;
        interno.servicios.contexto.proponer_recuerdo(datos.proyecto, hilo, ia, texto).map_err(|e| match e {
            ErrorContexto::YaEsta => {
                ErrorDelegar::Invalido("Eso ya se guardó, ya se propuso o ya lo descartaron".into())
            }
            ErrorContexto::Secretos(_) => ErrorDelegar::Invalido("Parece llevar una contraseña o una llave".into()),
            ErrorContexto::NoCabe => ErrorDelegar::Fallo("Hay demasiadas propuestas sin responder".into()),
            otro => ErrorDelegar::Fallo(format!("{otro:?}")),
        })?;
        interno.avisos.publicar(Aviso::Recuerdo { proyecto: datos.proyecto });
        Ok(())
    }

    fn leer_conversacion(&self, hilo: i64, de: Option<i64>, que: Pedazo) -> Result<Leido, ErrorDelegar> {
        self.0.leer_conversacion(hilo, de, que)
    }

    fn abrir_hilos(&self, hilo: i64, partes: Vec<Parte>) -> Result<Option<Apertura>, ErrorDelegar> {
        self.repartir(hilo, partes)
    }

    fn ver_hilos(&self, hilo: i64) -> Result<Vista, ErrorDelegar> {
        self.0.ver_hilos(hilo)
    }

    fn ver_cambios(&self, hilo: i64, cual: i64, archivo: Option<&str>) -> Result<Revision, ErrorDelegar> {
        self.0.ver_cambios(hilo, cual, archivo)
    }

    fn escribir_a_hilo(&self, hilo: i64, a: i64, texto: &str) -> Result<(), ErrorDelegar> {
        self.0.escribir_a_hilo(hilo, a, texto)
    }

    fn detener_hilo(&self, hilo: i64, cual: i64) -> Result<(), ErrorDelegar> {
        self.0.detener_hilo(hilo, cual)
    }
}

pub(crate) fn delegando(error: ErrorHilos) -> ErrorDelegar {
    match error {
        ErrorHilos::NoExiste => ErrorDelegar::NoExiste,
        ErrorHilos::Base(causa) => ErrorDelegar::Fallo(format!("No se pudo guardar: {causa}")),
        otro => ErrorDelegar::Fallo(format!("{otro:?}")),
    }
}

pub(crate) fn en_palabras(motivo: Motivo) -> String {
    match motivo {
        Motivo::AppCerrada => "La app se cerró".into(),
        Motivo::Detenido => "Lo detuvieron".into(),
        Motivo::SinCuota { .. } => "Se quedó sin cuota".into(),
        Motivo::SinSesion => "Falta iniciar sesión en esa IA".into(),
        Motivo::Error(detalle) => detalle,
    }
}

/// Quién lo hará, con qué modelo y por qué.
fn explicada(eleccion: Eleccion, proyecto: &Proyecto, agotada: bool) -> (Option<Ia>, Option<String>, String) {
    let Eleccion::Trabaja { ia, modelo, regla, .. } = eleccion else {
        return (None, None, "Ninguna puede empezar todavía".into());
    };
    let frase = if proyecto.reglas.ias.first() == Some(&ia) {
        "Es la primera del proyecto"
    } else if agotada {
        "La primera no tiene cuota"
    } else {
        "Tiene más cuota libre"
    };
    (Some(ia), modelo, regla.unwrap_or_else(|| frase.into()))
}

impl Interno {
    /// Uno del proyecto, encendido.
    pub(crate) fn agente(&self, proyecto: i64, cual: impl Fn(&Agente) -> bool) -> Result<Agente, ErrorHilos> {
        let todos = self.servicios.agentes.todos(proyecto).map_err(|e| ErrorHilos::Base(format!("{e:?}")))?;
        todos.into_iter().find(|a| a.encendido && cual(a)).ok_or(ErrorHilos::SinAgente)
    }

    /// Lo que un agente recibe al empezar cada conversación, con la IA que sea.
    pub(crate) fn papel(&self, hilo: &Hilo) -> Option<String> {
        let Ficha { nombre, instrucciones, .. } = self.servicios.agentes.uno(hilo.agente?).ok()?.ficha;
        Some(format!("Tu papel en este trabajo es «{nombre}». Lo escribió la persona:\n{instrucciones}"))
    }

    /// La señal de su turno en marcha y si de verdad sigue: detenido o fallado ya no pide nada.
    pub(crate) fn pidiendo(&self, activos: &Activos, padre: i64) -> Option<Arc<AtomicBool>> {
        let senal = activos.get(&padre).filter(|p| !p.load(Ordering::SeqCst))?;
        let estado = self.repo.hilo(padre).ok()?.estado;
        let sigue = !self.cerrado.load(Ordering::SeqCst) && !matches!(estado, Estado::Interrumpido(_));
        sigue.then(|| senal.clone())
    }

    /// Les pide detenerse, sin esperarlos. Devuelve a quiénes.
    pub(crate) fn parar_ayudantes(&self, activos: &Activos, padre: i64) -> Vec<(i64, Arc<AtomicBool>)> {
        let ayudantes = self.repo.ayudantes(padre).unwrap_or_default();
        let en_marcha = ayudantes.into_iter().filter_map(|h| Some((h.id, activos.get(&h.id)?.clone())));
        en_marcha.inspect(|(_, parar)| parar.store(true, Ordering::SeqCst)).collect()
    }

    fn delegar(self: &Arc<Self>, padre: i64, encargo: Encargo) -> Result<Delegado, ErrorDelegar> {
        // Con este candado se cuenta y se crea: dos pedidos a la vez no pasan del tope, ni se mueve la carpeta.
        let _mudanza = self.mudanza();
        let datos = self.repo.hilo(padre).map_err(delegando)?;
        if datos.padre.is_some() || !self.repo.ajustes().map_err(delegando)?.ayudantes {
            return Err(ErrorDelegar::SinPermiso);
        }
        let agente = encargo.agente.as_deref().map(|pedido| {
            let suyo = |a: &Agente| a.ficha.nombre.to_lowercase() == pedido.trim().to_lowercase();
            self.agente(datos.proyecto, suyo)
                .map_err(|_| ErrorDelegar::Invalido("No hay un agente con ese nombre".into()))
        });
        let agente = agente.transpose()?;
        let titulo: String = encargo.titulo.trim().chars().take(LARGO_TITULO).collect();
        if titulo.is_empty() || encargo.objetivo.trim().is_empty() {
            return Err(ErrorDelegar::Invalido("Falta el título o el objetivo".into()));
        }
        let senal = {
            let activos = self.activos();
            let senal = self.pidiendo(&activos, padre).ok_or(ErrorDelegar::SinPermiso)?;
            let mut ocupados = 0;
            for ayudante in self.repo.ayudantes(padre).map_err(delegando)? {
                ocupados += usize::from(self.ocupado(&activos, &ayudante).map_err(delegando)?);
            }
            if ocupados >= A_LA_VEZ {
                return Err(ErrorDelegar::TopeAlcanzado);
            }
            senal
        };
        let turno = self.repo.ultimo_turno(padre).map_err(delegando)?.map_or(0, |(turno, ..)| turno);
        let del_turno = self.repo.eventos_de(turno).map_err(delegando)?;
        if del_turno.iter().filter(|e| matches!(e.contenido, Contenido::Ayudante { .. })).count() >= POR_TURNO {
            return Err(ErrorDelegar::Fallo(format!("Ya pediste {POR_TURNO} ayudantes en este turno. Sigue sin más")));
        }
        // Lo recibe otra empresa: la IA pudo copiar un secreto que vio en el código.
        let objetivo = tapar(&encargo.objetivo);
        let (.., del_turno) = self.repo.ultimo_inicio(padre).map_err(delegando)?.ok_or(ErrorDelegar::SinPermiso)?;
        let proyecto = self.proyecto(datos.proyecto).map_err(delegando)?;
        let del_padre = menor(del_turno, proyecto.reglas.modo);
        let del_padre = agente.as_ref().map_or(del_padre, |a| menor(a.ficha.modo, del_padre));
        let modo = if encargo.solo_lectura { Modo::Plan } else { del_padre };
        // Si el proyecto ya no la permite, lo hace la que toque.
        let fija = agente.as_ref().and_then(|a| a.ficha.ia).filter(|ia| proyecto.reglas.ias.contains(ia));
        let tarea = agente.as_ref().map_or(encargo.tarea, |a| a.ficha.tarea);
        self.comprobar(&proyecto, modo, fija).map_err(delegando)?;
        let carpeta = self.carpeta(&datos, &proyecto).map_err(|m| ErrorDelegar::Fallo(en_palabras(m)))?;

        let (copia, desde, sin_guardar, texto) = if modo == Modo::Plan {
            let compartida = datos.copia.as_ref().map(|c| c.to_string_lossy().into_owned());
            (compartida.unwrap_or_default(), None, 0, objetivo)
        } else {
            let lugar = self.servicios.copias.join(corto(&proyecto.nombre, "proyecto"));
            let creada = self.servicios.git.crear(&carpeta, &lugar, &corto(&titulo, "ayudante"), None);
            let creada = creada.map_err(|e| ErrorDelegar::Fallo(e.0))?;
            let texto = format!("{objetivo}\n\n{GUARDA}");
            (creada.carpeta.to_string_lossy().into_owned(), Some(creada.desde), creada.sin_guardar, texto)
        };
        let id = self.repo.crear_ayudante(&datos, &copia, &titulo, desde.as_deref()).map_err(delegando)?;
        if desde.is_some() && self.se_prepara(&datos).map_err(delegando)? {
            self.repo.por_preparar(id).map_err(delegando)?;
        }
        if let Some(agente) = &agente {
            self.repo.poner_agente(id, agente.id).map_err(delegando)?;
        }
        let envio = Envio {
            texto,
            ia: fija,
            modelo: None,
            esfuerzo: None,
            modo,
            tarea: Some(tarea),
            // Un agente trae su propio oficio: lo que pesaba el encargo ya no lo describe.
            nivel: encargo.nivel.filter(|_| agente.is_none()),
            imagenes: Vec::new(),
            formato: None,
            revisor: None,
        };
        let (mensaje, hilo) = self.repo.encolar(id, &envio, false, Autor::Persona).map_err(delegando)?;
        self.anunciar(Aviso::Hilo(hilo));
        self.anunciar(Aviso::HiloCola { hilo: id });

        let eleccion = self.elegir(id, &proyecto, &envio, &Salida::nueva(mensaje)).map_err(delegando)?;
        let primera = proyecto.reglas.ias.first().copied();
        let agotada = primera.is_some_and(|ia| matches!(self.servicios.cuotas.agotada(ia), Ok(Some(_))));
        let (ia, modelo, por_que) = explicada(eleccion, &proyecto, agotada);
        // Guardar antes de actuar.
        let anotado = Contenido::Ayudante { hilo: id, titulo, tarea, por_que: por_que.clone() };
        self.guardar(padre, turno, &[anotado], None).map_err(delegando)?;

        {
            let mut activos = self.activos();
            // Lo detuvieron mientras se creaba. Si en ese rato terminó bien, el ayudante sigue.
            let estado = self.repo.hilo(padre).map_err(delegando)?.estado;
            let parado = senal.load(Ordering::SeqCst) || self.cerrado.load(Ordering::SeqCst);
            if parado || !(en_marcha(&estado) || estado == Estado::Listo) {
                self.interrumpir(id, Motivo::Detenido).map_err(delegando)?;
                return Err(ErrorDelegar::Fallo("Se detuvo el hilo que lo pidió".into()));
            }
            self.lanzar(&mut activos, id, None);
        }
        let hilo = self.repo.hilo(id).map_err(delegando)?;
        Ok(Delegado { hilo, ia, modelo, por_que, sin_guardar })
    }

    fn ayudante(&self, padre: i64, ayudante: i64) -> Result<Hilo, ErrorDelegar> {
        let hilo = self.repo.hilo(ayudante).map_err(delegando)?;
        if hilo.padre == Some(padre) { Ok(hilo) } else { Err(ErrorDelegar::NoExiste) }
    }

    fn resultado(&self, padre: i64, ayudante: i64) -> Result<Resumen, ErrorDelegar> {
        let hilo = {
            let activos = self.activos();
            let hilo = self.ayudante(padre, ayudante)?;
            if self.ocupado(&activos, &hilo).map_err(delegando)? {
                return Err(ErrorDelegar::AunTrabaja);
            }
            hilo
        };
        if let Estado::Interrumpido(motivo) = hilo.estado {
            return Err(ErrorDelegar::Detenido(en_palabras(motivo)));
        }
        let mut texto = resumen(&self.repo.historia(ayudante, None, 500).map_err(delegando)?);
        let (mut archivos, mut rama) = (Vec::new(), None);
        if !self.comparte_carpeta(&hilo).map_err(delegando)?
            && let Some(copia) = &hilo.copia
        {
            if let Some(desde) = self.repo.desde(ayudante).map_err(delegando)? {
                archivos = self.servicios.git.cambiados(copia, &desde).unwrap_or_default();
                archivos.truncate(ARCHIVOS);
            }
            if let Ok(Some(estado)) = self.servicios.git.estado(copia) {
                rama = estado.rama.as_deref().map(tapar);
                if estado.total > 0 {
                    texto.push_str(&format!("\n\nQuedaron {} cambios sin commit en su carpeta.", estado.total));
                }
            }
        }
        Ok(Resumen { texto, archivos: archivos.iter().map(|a| tapar(a)).collect(), rama })
    }
}
