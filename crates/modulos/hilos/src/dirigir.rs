//! Lo que hace el chat principal con los hilos: abrirlos, escribirles y seguir cuando acaban. Ver el ADR 0049.

use crate::ayudantes::{delegando, en_palabras};
use crate::manual::{PARTES, RETOMAS};
use crate::repositorio::sin_carpeta;
use crate::vida::resumen;
use crate::{Interno, ModuloHilos, llano, menor};
use contratos::avisos::Aviso;
use contratos::delegacion::{ErrorDelegar, Vista, Visto};
use contratos::hilos::*;
use contratos::motores::Ia;
use contratos::permisos::Modo;
use contratos::proyectos::{AbrirHilos, Proyecto};
use nucleo::tapar;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError};

/// De lo último que respondió cada hilo, en caracteres.
const RESUMEN: usize = 1_500;

fn invalido<T>(que: &str) -> Result<T, ErrorDelegar> {
    Err(ErrorDelegar::Invalido(que.into()))
}

/// Para comparar: sin `./`, con `/` y en minúsculas, porque Windows no las distingue. `None`: sale del proyecto.
fn limpia(ruta: &str) -> Option<Vec<String>> {
    let ruta = ruta.trim().replace('\\', "/").to_lowercase();
    if ruta.starts_with('/') || ruta.contains(':') {
        return None;
    }
    let partes: Vec<String> = ruta.split('/').filter(|p| !p.is_empty() && *p != ".").map(String::from).collect();
    (!partes.iter().any(|p| p == "..")).then_some(partes)
}

/// Un comodín vale por la carpeta en que está.
fn sin_comodin(ruta: Vec<String>) -> Vec<String> {
    ruta.into_iter().take_while(|p| !p.contains(['*', '?', '['])).collect()
}

/// Si una de las dos espera a la otra, directamente o por medio de otra parte del plan.
fn en_fila(partes: &[Parte], a: usize, b: usize) -> bool {
    let espera = |de: usize, a: usize| {
        let mut por_ver = vec![de];
        let mut vistas = Vec::new();
        while let Some(n) = por_ver.pop() {
            if n == a {
                return true;
            }
            if vistas.contains(&n) {
                continue;
            }
            vistas.push(n);
            por_ver.extend(partes[n].despues_de.iter().filter_map(|t| cual(partes, t)));
        }
        false
    };
    espera(a, b) || espera(b, a)
}

/// Qué parte del plan es, si lo es.
fn cual(partes: &[Parte], tras: &Tras) -> Option<usize> {
    let Tras::Parte(titulo) = tras else { return None };
    partes.iter().position(|p| llano(&p.titulo) == llano(titulo))
}

/// Que cada una espere a otra del plan o a un hilo, y que ninguna se espere a sí misma.
fn revisar_orden(partes: &[Parte]) -> Result<(), ErrorDelegar> {
    let pedidas = || partes.iter().flat_map(|p| &p.despues_de);
    for tras in pedidas() {
        if let (Tras::Parte(titulo), None) = (tras, cual(partes, tras)) {
            return invalido(&format!("En «despues_de», «{titulo}» no es el título de otra parte de este plan"));
        }
    }
    let repetido = |n: usize| partes[..n].iter().any(|p| llano(&p.titulo) == llano(&partes[n].titulo));
    if pedidas().next().is_some() && (0..partes.len()).any(repetido) {
        return invalido("Hay dos partes con el mismo título: así no se sabe a cuál espera la otra");
    }
    let mut puestas = vec![false; partes.len()];
    let puede = |n: usize, puestas: &[bool]| {
        !puestas[n] && partes[n].despues_de.iter().filter_map(|t| cual(partes, t)).all(|otra| puestas[otra])
    };
    while let Some(n) = (0..partes.len()).find(|n| puede(*n, &puestas)) {
        puestas[n] = true;
    }
    if puestas.contains(&false) { invalido("Hay partes que se esperan entre sí. Ninguna empezaría") } else { Ok(()) }
}

/// Las dos primeras partes que piensan cambiar lo mismo a la vez, y qué.
fn chocan(partes: &[Parte]) -> Result<Option<(String, String, String)>, ErrorDelegar> {
    let mut vistas: Vec<(usize, Vec<String>)> = Vec::new();
    for (n, parte) in partes.iter().enumerate() {
        for archivo in &parte.archivos {
            let Some(ruta) = limpia(archivo).map(sin_comodin) else {
                return invalido("En «archivos» van rutas dentro del proyecto");
            };
            let misma = |v: &[String]| v.iter().zip(&ruta).all(|(a, b)| a == b);
            if let Some((otra, _)) = vistas.iter().find(|(m, v)| *m != n && misma(v) && !en_fila(partes, *m, n)) {
                return Ok(Some((partes[*otra].titulo.clone(), parte.titulo.clone(), archivo.clone())));
            }
            vistas.push((n, ruta));
        }
    }
    Ok(None)
}

impl ModuloHilos {
    pub(crate) fn repartir(&self, principal: i64, partes: Vec<Parte>) -> Result<Option<Apertura>, ErrorDelegar> {
        let interno = &self.0;
        let datos = interno.principal(principal)?;
        if partes.is_empty() || partes.iter().any(|p| p.titulo.trim().is_empty() || p.objetivo.trim().is_empty()) {
            return invalido("Cada parte lleva un título y un objetivo");
        }
        revisar_orden(&partes)?;
        for tras in partes.iter().flat_map(|p| &p.despues_de) {
            let Tras::Hilo(id) = tras else { continue };
            if !interno.repo.hilo(*id).is_ok_and(|h| h.proyecto == datos.proyecto && interno.se_dirige(&h)) {
                return invalido(&format!("En «despues_de», no hay un hilo {id} en este proyecto"));
            }
        }
        if let Some((una, otra, que)) = chocan(&partes)? {
            let que =
                format!("«{una}» y «{otra}» cambian lo mismo ({que}). Júntalas, o pon una en «despues_de» de la otra");
            return invalido(&que);
        }
        let turno = interno.repo.ultimo_turno(principal).map_err(delegando)?.map_or(0, |(turno, ..)| turno);
        let del_turno = interno.repo.eventos_de(turno).map_err(delegando)?;
        let ya: usize = del_turno
            .iter()
            .map(|e| match &e.contenido {
                Contenido::Propuesta(p) if turno != 0 => p.len(),
                _ => 0,
            })
            .sum();
        if ya + partes.len() > PARTES {
            return invalido(&format!("Son hasta {PARTES} hilos por turno, y ya van {ya}"));
        }
        let abre = interno.para_abrir(&datos)?;
        let propuesta = Contenido::Propuesta(partes.clone());
        let eventos = interno.repo.guardar(principal, turno, &[propuesta], None).map_err(delegando)?;
        let numero = eventos.last().map_or(0, |e| e.numero);
        interno.publicar(principal, eventos, None);
        let Some((modo, senal)) = abre else { return Ok(None) };
        let nuevas = partes.into_iter().map(|p| Nuevo {
            titulo: p.titulo,
            repositorio: None,
            // Lo recibe otra empresa: la IA pudo copiar un secreto que vio en el código.
            envio: Envio {
                texto: tapar(&con_archivos(p.objetivo, &p.archivos)),
                ia: None,
                modelo: None,
                esfuerzo: None,
                modo,
                tarea: Some(p.tarea),
                nivel: p.nivel,
                imagenes: Vec::new(),
                formato: None,
                revisor: None,
            },
            agente: None,
            despues_de: p.despues_de,
            pull: None,
            desde: None,
            ciego: false,
            ensaya: None,
        });
        let abiertos = self.abrir_partes(principal, numero, nuevas.collect(), Autor::Principal);
        let activos = interno.activos();
        if senal.load(Ordering::SeqCst) {
            // Crear las copias tarda: la persona detuvo el principal entretanto.
            interno.parar_dirigidos(&activos, &datos);
        }
        abiertos.map(Some).map_err(delegando)
    }
}

fn con_archivos(objetivo: String, archivos: &[String]) -> String {
    if archivos.is_empty() { objetivo } else { format!("{objetivo}\n\nArchivos que te tocan: {}", archivos.join(", ")) }
}

impl Interno {
    /// El chat principal, si puede pedir algo.
    pub(crate) fn principal(&self, hilo: i64) -> Result<Hilo, ErrorDelegar> {
        let datos = self.repo.hilo(hilo).map_err(delegando)?;
        let puede = datos.padre.is_none() && datos.copia.is_none();
        if puede && self.repo.ajustes().map_err(delegando)?.ayudantes {
            Ok(datos)
        } else {
            Err(ErrorDelegar::SinPermiso)
        }
    }

    /// Con qué modo se abren solos. `None`: se proponen.
    fn para_abrir(&self, principal: &Hilo) -> Result<Option<(Modo, Arc<AtomicBool>)>, ErrorDelegar> {
        let proyecto = self.proyecto(principal.proyecto).map_err(delegando)?;
        let Some((ia, modelo, modo)) = self.repo.ultimo_inicio(principal.id).map_err(delegando)? else {
            return Ok(None);
        };
        let modo = menor(modo, proyecto.reglas.modo);
        let solo = proyecto.reglas.hilos == AbrirHilos::Solo && modo != Modo::Plan && !self.es_chica(ia, modelo);
        if !solo {
            return Ok(None);
        }
        self.pidiendo(&self.activos(), principal.id).map(|senal| Some((modo, senal))).ok_or(ErrorDelegar::SinPermiso)
    }

    /// Un modelo de este equipo reparte mal: propone. Sin saber cuál es, se supone que lo es.
    fn es_chica(&self, ia: Ia, modelo: Option<String>) -> bool {
        if ia != Ia::OpenCode {
            return false;
        }
        let todos = self.modelos(vec![ia]).pop().map(|(_, m)| m).unwrap_or_default();
        todos.iter().find(|m| Some(&m.id) == modelo.as_ref()).is_none_or(|m| m.local)
    }

    pub(crate) fn ver_hilos(&self, principal: i64) -> Result<Vista, ErrorDelegar> {
        let proyecto = self.principal(principal)?.proyecto;
        let todos = self.repo.todos(proyecto).map_err(delegando)?.into_iter().filter(|h| self.se_dirige(h));
        let hilos = todos
            .map(|hilo| {
                let dicho = resumen(&self.repo.historia(hilo.id, None, 200).map_err(delegando)?);
                let resumen: String = dicho.chars().take(RESUMEN).collect();
                let estado = hilo.copia.as_deref().and_then(|c| self.servicios.git.estado(c).ok().flatten());
                Ok(Visto { hilo, rama: estado.and_then(|e| e.rama).as_deref().map(tapar), resumen })
            })
            .collect::<Result<_, ErrorDelegar>>()?;
        Ok(Vista { hilos, esperan: self.encadenados(proyecto).map_err(delegando)? })
    }

    pub(crate) fn se_dirige(&self, h: &Hilo) -> bool {
        let a_la_vista = matches!(h.situacion, Situacion::Abierto | Situacion::Terminado);
        h.copia.is_some() && h.padre.is_none() && a_la_vista && !self.es_ciego(h.id)
    }

    /// Un hilo del mismo proyecto, si el proyecto deja que el principal los dirija.
    fn dirigible(&self, principal: i64, cual: i64) -> Result<(Hilo, Proyecto), ErrorDelegar> {
        let datos = self.principal(principal)?;
        let proyecto = self.proyecto(datos.proyecto).map_err(delegando)?;
        if proyecto.reglas.hilos != AbrirHilos::Solo {
            return invalido("En este proyecto los hilos los dirige la persona. Dile qué harías");
        }
        self.pidiendo(&self.activos(), principal).ok_or(ErrorDelegar::SinPermiso)?;
        let hilo = self.repo.hilo(cual).ok().filter(|h| h.proyecto == datos.proyecto && self.se_dirige(h));
        hilo.map(|h| (h, proyecto)).ok_or_else(|| ErrorDelegar::Invalido("No hay un hilo con ese número".into()))
    }

    pub(crate) fn escribir_a_hilo(self: &Arc<Self>, principal: i64, a: i64, texto: &str) -> Result<(), ErrorDelegar> {
        let (hilo, proyecto) = self.dirigible(principal, a)?;
        if hilo.estado == Estado::Interrumpido(Motivo::Detenido) {
            return invalido("Ese hilo está detenido y solo la persona puede reanudarlo");
        }
        let cola = self.repo.cola(a).map_err(delegando)?;
        if cola.iter().any(|m| m.autor == Autor::Principal) {
            return invalido("Ese hilo todavía no lee tu mensaje anterior");
        }
        let del_principal = self.repo.ultimo_inicio(principal).map_err(delegando)?.map_or(Modo::Plan, |(.., m)| m);
        let anterior = self.repo.ultimo_envio(a).map_err(delegando)?;
        let suyo = anterior.as_ref().map_or(proyecto.reglas.modo, |e| e.modo);
        let modo = menor(menor(del_principal, proyecto.reglas.modo), suyo);
        // Lo que se le corrige es parte de la misma tarea.
        let envio = de_seguido(anterior, tapar(texto), modo);
        self.repo.deber(a, true).map_err(delegando)?;
        self.enviar(a, envio, Autor::Principal).map(drop).map_err(|e| {
            let _ = self.repo.deber(a, false);
            delegando(e)
        })
    }

    pub(crate) fn detener_hilo(&self, principal: i64, cual: i64) -> Result<(), ErrorDelegar> {
        let (hilo, _) = self.dirigible(principal, cual)?;
        if !hilo.dirigido {
            return invalido("Ese hilo lo abrió la persona: solo ella lo detiene");
        }
        let activos = self.activos();
        let Some(parar) = activos.get(&cual) else { return invalido("Ese hilo ya no trabaja") };
        self.repo.deber(cual, false).map_err(delegando)?;
        self.parar_ayudantes(&activos, cual);
        parar.store(true, Ordering::SeqCst);
        Ok(())
    }

    /// Pide detenerse a los que trabajan para el principal, y ya no los espera.
    pub(crate) fn parar_dirigidos(&self, activos: &crate::Activos, principal: &Hilo) -> Vec<(i64, Arc<AtomicBool>)> {
        if principal.copia.is_some() || principal.padre.is_some() {
            return Vec::new();
        }
        let mut paran = Vec::new();
        for hilo in self.repo.deben(principal.proyecto).unwrap_or_default() {
            paran.extend(self.parar_ayudantes(activos, hilo.id));
            if let Some(parar) = activos.get(&hilo.id) {
                parar.store(true, Ordering::SeqCst);
                paran.push((hilo.id, parar.clone()));
            }
        }
        let _ = self.repo.saldar(principal.proyecto);
        for e in self.encadenados(principal.proyecto).unwrap_or_default().iter().filter(|e| e.dirigido) {
            let _ = self.repo.parar_encadenado(e.id, &Parado::Detenido);
            self.anunciar(Aviso::Encadenados { proyecto: principal.proyecto });
        }
        paran
    }

    /// Ese hilo ya no trabaja: si lo dirige el principal, entrega; y si era el último que él esperaba, sigue.
    pub(crate) fn al_quedar_quieto(self: &Arc<Self>, hilo: i64) {
        if self.cerrado.load(Ordering::SeqCst) {
            return;
        }
        let Ok(datos) = self.repo.hilo(hilo) else { return };
        if datos.padre.is_some() || self.es_ciego(hilo) {
            return;
        }
        if datos.dirigido && datos.estado == Estado::Listo {
            let _ = self.terminar(hilo);
        }
        self.soltar_encadenados(datos.proyecto);
        // Un fallo aquí no pierde nada: lo entregado viaja en el siguiente mensaje.
        let _ = self.retomar(datos.proyecto);
    }

    pub(crate) fn retomar(self: &Arc<Self>, proyecto: i64) -> Result<(), ErrorHilos> {
        // Dos que acaban a la vez no lo despiertan dos veces.
        let _uno = self.retomas.lock().unwrap_or_else(PoisonError::into_inner);
        let deben = self.repo.deben(proyecto)?;
        if deben.is_empty() {
            return Ok(());
        }
        let principal = self.repo.abrir_hilo(proyecto, "")?;
        // Trabajando, se mira otra vez cuando acabe. Interrumpido, lo decide la persona.
        if principal.estado != Estado::Listo || !self.repo.cola(principal.id)?.is_empty() {
            return Ok(());
        }
        let (acabaron, siguen): (Vec<Hilo>, Vec<Hilo>) = {
            let activos = self.activos();
            let mut partes = (Vec::new(), Vec::new());
            for hilo in deben {
                if self.ocupado(&activos, &hilo)? { partes.1.push(hilo) } else { partes.0.push(hilo) }
            }
            partes
        };
        let (van_a_empezar, no_empiezan) = self.por_empezar(proyecto)?;
        let faltan: Vec<String> = siguen
            .iter()
            .filter_map(|h| h.titulo.clone())
            .chain(van_a_empezar.into_iter().map(|e| e.titulo))
            .map(|t| format!("«{}»", en_linea(&t)))
            .collect();
        if acabaron.is_empty() && !faltan.is_empty() {
            return Ok(());
        }
        // El último aviso se guarda para cuando acaben todos.
        let van = self.repo.retomas(principal.id)?;
        let ajustes = self.repo.ajustes()?;
        if !faltan.is_empty() && (!ajustes.contar_cada_hilo || van + 1 >= RETOMAS) {
            return Ok(());
        }
        let no_empiezan = if faltan.is_empty() { no_empiezan } else { Vec::new() };
        let mut lineas = Vec::new();
        let mut alguno = false;
        for hilo in &acabaron {
            let como = match self.repo.hilo(hilo.id)? {
                Hilo { situacion, .. } if sin_carpeta(situacion) => "lo borró la persona".into(),
                Hilo { situacion: Situacion::Archivado, .. } => "lo archivó la persona".into(),
                Hilo { estado: Estado::Interrumpido(motivo), .. } => {
                    alguno |= !matches!(motivo, Motivo::Detenido | Motivo::AppCerrada);
                    format!("se detuvo sin terminar: {}", en_palabras(motivo))
                }
                Hilo { situacion, .. } => {
                    alguno = true;
                    let entrego = situacion == Situacion::Terminado || self.terminar(hilo.id).is_ok();
                    if entrego { "terminó y entregó".into() } else { "terminó sin nada que entregar".into() }
                }
            };
            let titulo = en_linea(hilo.titulo.as_deref().unwrap_or_default());
            lineas.push(format!("- Hilo {} «{titulo}»: {como}", hilo.id));
        }
        for e in no_empiezan {
            let titulo = en_linea(&e.titulo);
            let por = match e.parado {
                Some(Parado::Choca(archivos)) => {
                    format!("lo que dejaron los anteriores choca en {}", archivos.join(", "))
                }
                Some(Parado::Fallo(detalle)) => detalle,
                _ => "no terminó alguno de los que esperaba".into(),
            };
            lineas.push(format!("- «{titulo}», que esperaba su turno: no empezó, {por}"));
        }
        self.repo.saldar_estos(&acabaron.iter().map(|h| h.id).collect::<Vec<_>>())?;
        let reglas = self.proyecto(proyecto)?.reglas;
        // Los detuvo la persona, o ya no quiere que siga solo.
        if !alguno || reglas.hilos != AbrirHilos::Solo || !ajustes.ayudantes {
            return Ok(());
        }
        let turno = self.repo.ultimo_turno(principal.id)?.map_or(0, |(turno, ..)| turno);
        if van >= RETOMAS {
            return self.guardar(principal.id, turno, &[Contenido::SinRetomar], None);
        }
        let (aviso, lineas) = (format!("aviso {} de {RETOMAS}", van + 1), lineas.join("\n"));
        let texto = if faltan.is_empty() {
            format!(
                "Malacate te avisa que ya no trabaja ninguno de los hilos que esperabas ({aviso}):\n{lineas}\n\n\
                 Revisa lo que entregaron con «ver_cambios». Si algo está mal o falta, mándalo con «escribir_a_hilo» o abre la parte que \
                 sigue. Si ya está, dile a la persona qué quedó hecho, qué no, y qué juntar."
            )
        } else {
            format!(
                "Malacate te avisa de los que ya acabaron ({aviso}):\n{lineas}\n\nFaltan: {}. Cuéntale a la persona en \
                 una o dos frases qué quedó de lo que acabó, y termina tu turno. La revisión a fondo es al final: \
                 Malacate te avisa cuando acaben todos.",
                faltan.join(", ")
            )
        };
        let anterior = self.repo.ultimo_envio(principal.id)?;
        let modo = anterior.as_ref().map_or(reglas.modo, |e| e.modo);
        self.enviar(principal.id, de_seguido(anterior, texto, modo), Autor::Malacate).map(drop)
    }

    pub(crate) fn avisar_de_github(self: &Arc<Self>, hilo: i64, texto: &str) -> Result<(), ErrorHilos> {
        let datos = self.repo.hilo(hilo)?;
        if datos.copia.is_none() || datos.padre.is_some() || self.es_ciego(hilo) {
            return Err(ErrorHilos::NoExiste);
        }
        if sin_carpeta(datos.situacion) {
            return Err(ErrorHilos::EnPapelera);
        }
        if datos.estado != Estado::Listo || !self.repo.cola(hilo)?.is_empty() {
            return Err(ErrorHilos::Ocupado);
        }
        let reglas = self.proyecto(datos.proyecto)?.reglas;
        let anterior = self.repo.ultimo_envio(hilo)?;
        let suyo = anterior.as_ref().map_or(reglas.modo, |e| e.modo);
        // No hay nadie delante.
        let modo = menor(menor(suyo, reglas.modo), Modo::Auto);
        self.enviar(hilo, de_seguido(anterior, tapar(texto), modo), Autor::GitHub).map(drop)
    }
}

fn en_linea(titulo: &str) -> String {
    titulo.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Con la IA, el modelo y el esfuerzo que ya llevaba.
pub(crate) fn de_seguido(anterior: Option<Envio>, texto: String, modo: Modo) -> Envio {
    let (ia, modelo, esfuerzo, tarea, nivel) =
        anterior.map_or((None, None, None, None, None), |e| (e.ia, e.modelo, e.esfuerzo, e.tarea, e.nivel));
    Envio { texto, ia, modelo, esfuerzo, modo, tarea, nivel, imagenes: Vec::new(), formato: None, revisor: None }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use contratos::reparto::Tarea;

    fn parte(titulo: &str, archivos: &[&str]) -> Parte {
        let archivos = archivos.iter().map(|a| a.to_string()).collect();
        Parte {
            titulo: titulo.into(),
            objetivo: "x".into(),
            tarea: Tarea::Otra,
            archivos,
            despues_de: vec![],
            nivel: None,
        }
    }

    #[test]
    fn rf_101_dos_partes_no_cambian_lo_mismo() {
        let choca = |a: &[&str], b: &[&str]| chocan(&[parte("a", a), parte("b", b)]).map(|c| c.is_some());
        for (a, b) in [
            ("src/pago.rs", "src/pago.rs"),
            ("src/pago.rs", "./SRC\\Pago.rs"),
            ("src", "src/pago.rs"),
            ("src/a/b.rs", "src/a/"),
            ("src/**/*.ts", "src/x/y.ts"),
            (".", "a.txt"),
        ] {
            assert_eq!(choca(&[a], &[b]), Ok(true), "{a} {b}");
        }
        assert_eq!(choca(&["src/pago.rs"], &["src/pagos.rs", "docs"]), Ok(false));
        assert_eq!(choca(&[], &["src"]), Ok(false));
        assert_eq!(choca(&["src", "src/a.rs"], &["docs"]), Ok(false));
        for fuera in ["../otro", "/etc", "C:\\x", "a/../../b"] {
            assert!(choca(&[fuera], &[]).is_err(), "{fuera}");
        }
    }
}
