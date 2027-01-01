use crate::{Base, ErrorBase};
use contratos::ajustes::{Ajustes, Apariencia, Fondo, Hora, Vidrio};
use rusqlite::OptionalExtension;

pub(crate) const PASOS: &[&str] = &["CREATE TABLE ajustes (clave TEXT PRIMARY KEY, valor TEXT NOT NULL)"];
const APARIENCIA: &str = "apariencia";
const FONDO: &str = "fondo";
const HORA: &str = "hora";
const VIDRIO: &str = "vidrio";
const VIDRIO_SOLO: &str = "vidrio_solo";
const HILOS: &str = "hilos_a_la_vez";
const AYUDANTES: &str = "ayudantes";
const GITHUB: &str = "github";
const COMPARAR: &str = "comparar";
const PIPELINES: &str = "pipelines";
const CAPACIDADES: &str = "capacidades";
const TERMINAL: &str = "terminal";
const AGENDA: &str = "agenda";
const NAVEGADOR: &str = "navegador";
const ESCRITORIO: &str = "escritorio";
const BUSCAR_VERSIONES: &str = "buscar_versiones";
const AVISAR: &str = "avisar";
const SEGUNDO_PLANO: &str = "segundo_plano";
const CONTAR: &str = "contar_cada_hilo";
const PESADOS: &str = "pesados_a_la_vez";
const VISTA: &str = "vista";
const HILOS_MAXIMOS: u8 = 8;
const PESADOS_MAXIMOS: u8 = 4;

fn nombre(apariencia: Apariencia) -> &'static str {
    match apariencia {
        Apariencia::Sistema => "sistema",
        Apariencia::Clara => "clara",
        Apariencia::Oscura => "oscura",
    }
}

const FONDOS: [(Fondo, &str); 6] = [
    (Fondo::Sierra, "sierra"),
    (Fondo::Tierra, "tierra"),
    (Fondo::Pradera, "pradera"),
    (Fondo::Ciudad, "ciudad"),
    (Fondo::Costa, "costa"),
    (Fondo::Ninguno, "ninguno"),
];
const HORAS: [(Hora, &str); 4] =
    [(Hora::Amanecer, "amanecer"), (Hora::Dia, "dia"), (Hora::Atardecer, "atardecer"), (Hora::Noche, "noche")];
const VIDRIOS: [(Vidrio, &str); 3] =
    [(Vidrio::Translucido, "translucido"), (Vidrio::Denso, "denso"), (Vidrio::Apagado, "apagado")];

fn escrito<T: Copy + PartialEq>(todos: &[(T, &'static str)], cual: T) -> &'static str {
    todos.iter().find(|(t, _)| *t == cual).map_or("", |(_, n)| n)
}

fn leido<T: Copy>(todos: &[(T, &'static str)], guardado: Option<&str>) -> Option<T> {
    todos.iter().find(|(_, n)| Some(*n) == guardado).map(|(t, _)| *t)
}

/// Lo que falte o no se reconozca queda en su valor inicial.
pub fn leer_ajustes(base: &Base) -> Result<Ajustes, ErrorBase> {
    base.migrar("ajustes", PASOS)?;
    let leer = |clave: &str| -> Result<Option<String>, ErrorBase> {
        base.con(|c| c.query_row("SELECT valor FROM ajustes WHERE clave = ?1", [clave], |f| f.get(0)).optional())
    };
    let guardada = leer(APARIENCIA)?;
    let todas = [Apariencia::Sistema, Apariencia::Clara, Apariencia::Oscura];
    let apariencia = todas.into_iter().find(|a| guardada.as_deref() == Some(nombre(*a))).unwrap_or_default();
    let hilos = leer(HILOS)?.and_then(|h| h.parse().ok()).filter(|h| (1..=HILOS_MAXIMOS).contains(h));
    let inicial = Ajustes::default();
    Ok(Ajustes {
        apariencia,
        fondo: match leer(FONDO)?.as_deref() {
            // Hasta la 0.4.0 eran dos: el tejido, que se retiró, y este.
            Some("liso") => Fondo::Ninguno,
            guardado => leido(&FONDOS, guardado).unwrap_or_default(),
        },
        hora: leido(&HORAS, leer(HORA)?.as_deref()),
        vidrio: leido(&VIDRIOS, leer(VIDRIO)?.as_deref()).unwrap_or_default(),
        vidrio_solo: leer(VIDRIO_SOLO)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.vidrio_solo),
        hilos_a_la_vez: hilos.unwrap_or(inicial.hilos_a_la_vez),
        ayudantes: leer(AYUDANTES)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.ayudantes),
        github: leer(GITHUB)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.github),
        vista: leer(VISTA)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.vista),
        comparar: leer(COMPARAR)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.comparar),
        pipelines: leer(PIPELINES)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.pipelines),
        capacidades: leer(CAPACIDADES)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.capacidades),
        terminal: leer(TERMINAL)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.terminal),
        agenda: leer(AGENDA)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.agenda),
        navegador: leer(NAVEGADOR)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.navegador),
        escritorio: leer(ESCRITORIO)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.escritorio),
        buscar_versiones: leer(BUSCAR_VERSIONES)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.buscar_versiones),
        avisar: leer(AVISAR)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.avisar),
        segundo_plano: leer(SEGUNDO_PLANO)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.segundo_plano),
        contar_cada_hilo: leer(CONTAR)?.and_then(|a| a.parse().ok()).unwrap_or(inicial.contar_cada_hilo),
        pesados_a_la_vez: leer(PESADOS)?
            .and_then(|a| a.parse().ok())
            .filter(|n| *n <= PESADOS_MAXIMOS)
            .unwrap_or(inicial.pesados_a_la_vez),
    })
}

pub fn guardar_ajustes(base: &Base, ajustes: &Ajustes) -> Result<(), ErrorBase> {
    base.migrar("ajustes", PASOS)?;
    let hilos = ajustes.hilos_a_la_vez.clamp(1, HILOS_MAXIMOS).to_string();
    let filas = [
        (APARIENCIA, nombre(ajustes.apariencia).to_string()),
        (FONDO, escrito(&FONDOS, ajustes.fondo).to_string()),
        (HORA, ajustes.hora.map_or("equipo", |h| escrito(&HORAS, h)).to_string()),
        (VIDRIO, escrito(&VIDRIOS, ajustes.vidrio).to_string()),
        (VIDRIO_SOLO, ajustes.vidrio_solo.to_string()),
        (HILOS, hilos),
        (AYUDANTES, ajustes.ayudantes.to_string()),
        (GITHUB, ajustes.github.to_string()),
        (VISTA, ajustes.vista.to_string()),
        (COMPARAR, ajustes.comparar.to_string()),
        (PIPELINES, ajustes.pipelines.to_string()),
        (CAPACIDADES, ajustes.capacidades.to_string()),
        (TERMINAL, ajustes.terminal.to_string()),
        (AGENDA, ajustes.agenda.to_string()),
        (NAVEGADOR, ajustes.navegador.to_string()),
        (ESCRITORIO, ajustes.escritorio.to_string()),
        (BUSCAR_VERSIONES, ajustes.buscar_versiones.to_string()),
        (AVISAR, ajustes.avisar.to_string()),
        (SEGUNDO_PLANO, ajustes.segundo_plano.to_string()),
        (CONTAR, ajustes.contar_cada_hilo.to_string()),
        (PESADOS, ajustes.pesados_a_la_vez.min(PESADOS_MAXIMOS).to_string()),
    ];
    base.con(|c| {
        let mut guardar = c.prepare("INSERT OR REPLACE INTO ajustes (clave, valor) VALUES (?1, ?2)")?;
        filas.iter().try_for_each(|fila| guardar.execute(fila.clone()).map(drop))
    })
}
