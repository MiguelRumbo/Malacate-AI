//! Un aviso del sistema cuando algo acaba o falta la persona, y Malacate no está al frente. Ver el ADR 0052.

use crate::taller::Taller;
use contratos::agenda::{EstadoVigia, Vigia};
use contratos::avisos::Aviso;
use contratos::hilos::{Estado, Hilo, Motivo};
use contratos::pipelines::EstadoCorrida;
use std::collections::HashSet;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

/// Lo que pasa junto sale en un solo aviso.
const JUNTOS: Duration = Duration::from_secs(2);
/// Los que se nombran; de los demás se dice cuántos.
const NOMBRADOS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Que {
    Termino,
    Pide,
    SeDetuvo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum De {
    Hilo(i64),
    Corrida(i64),
}

/// Lo que ya se dijo, para no repetirlo.
#[derive(Default)]
struct Dicho {
    sin_ver: HashSet<i64>,
    esperan: HashSet<i64>,
    vigias: HashSet<i64>,
}

impl Dicho {
    fn oir(&mut self, aviso: &Aviso) -> Option<(De, Que)> {
        match aviso {
            Aviso::Permiso(s) => Some((De::Hilo(s.hilo), Que::Pide)),
            Aviso::HiloEstado { hilo, estado: Estado::Interrumpido(motivo) }
                if !matches!(motivo, Motivo::Detenido | Motivo::AppCerrada) =>
            {
                Some((De::Hilo(*hilo), Que::SeDetuvo))
            }
            Aviso::Hilo(h) if !h.sin_ver => {
                self.sin_ver.remove(&h.id);
                None
            }
            // De los que dirige el chat principal o pidió otro hilo, avisa quien los reúne.
            Aviso::Hilo(h) if h.padre.is_none() && !h.dirigido && h.estado == Estado::Listo => {
                self.sin_ver.insert(h.id).then_some((De::Hilo(h.id), Que::Termino))
            }
            _ => None,
        }
    }

    /// Los hilos cuyo pull request empezó a necesitar a la persona.
    fn vigias(&mut self, todas: Vec<Vigia>) -> Vec<(De, Que)> {
        let ahora: HashSet<i64> = todas.iter().filter(|v| v.estado != EstadoVigia::Mirando).map(|v| v.hilo).collect();
        let nuevas = ahora.difference(&self.vigias).map(|h| (De::Hilo(*h), Que::Pide)).collect();
        self.vigias = ahora;
        nuevas
    }

    /// Las corridas que empezaron a esperar a la persona.
    fn corridas(&mut self, todas: impl Iterator<Item = (i64, bool)>) -> Vec<(De, Que)> {
        let mut nuevas = Vec::new();
        for (id, espera) in todas {
            if !espera {
                self.esperan.remove(&id);
            } else if self.esperan.insert(id) {
                nuevas.push((De::Corrida(id), Que::Pide));
            }
        }
        nuevas
    }
}

fn corridas(taller: &Taller, proyecto: i64) -> Vec<(i64, bool)> {
    let todas = taller.pipelines.corridas(proyecto).unwrap_or_default();
    todas.into_iter().map(|c| (c.id, matches!(c.estado, EstadoCorrida::Espera(_)))).collect()
}

/// Nunca lo que dijo una IA: el aviso se ve aunque la persona comparta su pantalla.
fn redactar(lista: &[(String, Que)]) -> (String, String) {
    let frase = |(nombre, que): &(String, Que)| match que {
        Que::Termino => format!("{nombre} terminó"),
        Que::Pide => format!("{nombre} te necesita"),
        Que::SeDetuvo => format!("{nombre} se detuvo"),
    };
    if let [uno] = lista {
        return (frase(uno), "Abre Malacate para verlo.".into());
    }
    let mut lineas: Vec<String> = lista.iter().take(NOMBRADOS).map(frase).collect();
    if lista.len() > NOMBRADOS {
        lineas.push(format!("y {} más", lista.len() - NOMBRADOS));
    }
    (format!("{} novedades en Malacate", lista.len()), lineas.join("\n"))
}

fn nombre(taller: &Taller, de: De) -> String {
    let proyectos = taller.proyectos.listar().unwrap_or_default();
    match de {
        De::Corrida(id) => taller.pipelines.corrida(id).map_or("Un pipeline".into(), |c| format!("«{}»", c.titulo)),
        De::Hilo(id) => {
            let suyo = |h: &Hilo| h.id == id;
            // Los de una comparación a ciegas no salen aquí: se quedan sin nombre.
            let hallado =
                proyectos.iter().find_map(|p| Some((p, taller.hilos.todos(p.id).ok()?.into_iter().find(suyo)?)));
            match hallado {
                Some((_, Hilo { titulo: Some(titulo), .. })) => format!("«{titulo}»"),
                Some((p, Hilo { copia: None, padre: None, .. })) => format!("El chat de «{}»", p.nombre),
                Some((p, _)) => format!("Un hilo de «{}»", p.nombre),
                None => "Un hilo".into(),
            }
        }
    }
}

pub fn vigilar(app: &AppHandle) {
    let app = app.clone();
    let taller = app.state::<Taller>();
    let avisos = taller.avisos.escuchar();
    let mut dicho = Dicho::default();
    for p in taller.proyectos.listar().unwrap_or_default() {
        dicho.sin_ver.extend(taller.hilos.todos(p.id).unwrap_or_default().iter().filter(|h| h.sin_ver).map(|h| h.id));
        dicho.corridas(corridas(&taller, p.id).into_iter());
    }
    dicho.vigias(taller.agenda.vigias().unwrap_or_default());
    std::thread::spawn(move || {
        while let Ok(primero) = avisos.recv() {
            let taller = app.state::<Taller>();
            let mut oir = |aviso: Aviso| match aviso {
                Aviso::Agenda => dicho.vigias(taller.agenda.vigias().unwrap_or_default()),
                Aviso::Corrida { proyecto } => dicho.corridas(corridas(&taller, proyecto).into_iter()),
                otro => dicho.oir(&otro).into_iter().collect(),
            };
            let mut nuevos = oir(primero);
            if nuevos.is_empty() {
                continue;
            }
            let hasta = Instant::now() + JUNTOS;
            while let Ok(otro) = avisos.recv_timeout(hasta.saturating_duration_since(Instant::now())) {
                nuevos.extend(oir(otro));
            }
            let mut vistos = HashSet::new();
            nuevos.retain(|n| vistos.insert(*n));
            let al_frente = app.get_webview_window("principal").is_some_and(|v| v.is_focused().unwrap_or(false));
            if al_frente || !nucleo::leer_ajustes(&taller.base).is_ok_and(|a| a.avisar) {
                continue;
            }
            let lista: Vec<_> = nuevos.into_iter().map(|(de, que)| (nombre(&taller, de), que)).collect();
            let (titulo, texto) = redactar(&lista);
            mostrar(&app, &titulo, &texto);
        }
    });
}

fn traer(app: &AppHandle) {
    if let Some(ventana) = app.get_webview_window("principal") {
        let _ = ventana.unminimize();
        let _ = ventana.set_focus();
    }
}

/// Si el sistema no lo muestra, la app lo sigue diciendo por dentro.
#[cfg(windows)]
fn mostrar(app: &AppHandle, titulo: &str, texto: &str) {
    use tauri_winrt_notification::Toast;
    // Sin instalar, Windows no conoce a Malacate y no enseñaría nada.
    let quien = if cfg!(debug_assertions) { Toast::POWERSHELL_APP_ID } else { &app.config().identifier };
    let app = app.clone();
    let _ = Toast::new(quien)
        .title(titulo)
        .text1(texto)
        .on_activated(move |_| {
            traer(&app);
            Ok(())
        })
        .show();
}

#[cfg(target_os = "linux")]
fn mostrar(app: &AppHandle, titulo: &str, texto: &str) {
    let mut aviso = notify_rust::Notification::new();
    aviso.appname("Malacate").icon("malacate").summary(titulo).body(texto).action("default", "Abrir");
    if let Ok(puesto) = aviso.show() {
        let app = app.clone();
        std::thread::spawn(move || {
            puesto.wait_for_action(|accion| {
                if accion == "default" {
                    traer(&app);
                }
            });
        });
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
fn mostrar(_: &AppHandle, _: &str, _: &str) {}

#[cfg(test)]
mod pruebas {
    use super::*;
    use contratos::hilos::Situacion;

    fn hilo(id: i64, sin_ver: bool) -> Hilo {
        Hilo {
            id,
            proyecto: 1,
            copia: None,
            padre: None,
            titulo: None,
            ia: None,
            situacion: Situacion::Abierto,
            estado: Estado::Listo,
            sin_ver,
            movido: None,
            antes: None,
            agente: None,
            propuesta: None,
            dirigido: false,
        }
    }

    #[test]
    fn rf_106_avisa_una_vez_por_cada_cosa_que_acaba_o_pide() {
        let mut dicho = Dicho::default();
        let termino = Some((De::Hilo(1), Que::Termino));
        assert_eq!(dicho.oir(&Aviso::Hilo(hilo(1, true))), termino);
        assert_eq!(dicho.oir(&Aviso::Hilo(hilo(1, true))), None, "ya se dijo");
        assert_eq!(dicho.oir(&Aviso::Hilo(hilo(1, false))), None);
        assert_eq!(dicho.oir(&Aviso::Hilo(hilo(1, true))), termino, "acabó otra vez");
        assert_eq!(dicho.oir(&Aviso::Hilo(Hilo { padre: Some(1), ..hilo(2, true) })), None);
        assert_eq!(dicho.oir(&Aviso::Hilo(Hilo { dirigido: true, ..hilo(3, true) })), None);
        let alto = |motivo| Aviso::HiloEstado { hilo: 1, estado: Estado::Interrumpido(motivo) };
        assert_eq!(dicho.oir(&alto(Motivo::Detenido)), None, "lo detuvo la persona");
        assert_eq!(dicho.oir(&alto(Motivo::SinSesion)), Some((De::Hilo(1), Que::SeDetuvo)));

        let pide = vec![(De::Corrida(7), Que::Pide)];
        assert_eq!(dicho.corridas([(7, true)].into_iter()), pide);
        assert!(dicho.corridas([(7, true)].into_iter()).is_empty());
        dicho.corridas([(7, false)].into_iter());
        assert_eq!(dicho.corridas([(7, true)].into_iter()), pide);
    }

    #[test]
    fn rf_106_lo_que_llega_junto_sale_en_un_aviso() {
        let uno = |n: &str, que| (format!("«{n}»"), que);
        assert_eq!(redactar(&[uno("Pagos", Que::Pide)]).0, "«Pagos» te necesita");
        let lista: Vec<_> = ["a", "b", "c", "d", "e"].map(|n| uno(n, Que::Termino)).into();
        let (titulo, texto) = redactar(&lista);
        assert_eq!(titulo, "5 novedades en Malacate");
        assert_eq!(texto, "«a» terminó\n«b» terminó\n«c» terminó\ny 2 más");
    }
}
