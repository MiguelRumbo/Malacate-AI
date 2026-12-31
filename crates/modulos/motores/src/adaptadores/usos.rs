//! Qué usó la IA en un turno, quién lo usó y cuántos tokens llevaron las respuestas en que intervino. Igual para las tres
//! CLI: cada adaptador solo avisa lo que ve. Ver el ADR 0041.
//!
//! Un conector cuenta en la respuesta que lee lo que contestó; una skill, en todas desde que se carga hasta que empieza
//! otra o acaba el turno; un subagente, en las suyas.

use contratos::capacidades::{Ofrecida, SkillDada};
use contratos::motores::{ClaseDeUso, Consumo, EventoMotor, UsoAnotado};
use std::collections::HashMap;
use std::path::Path;

const FILAS: usize = 200;
const NOMBRE: usize = 120;
/// Como se nombra lo que Malacate da sin ser de un conector: pedir ayudantes o proponer.
const PROPIO: &str = "Malacate";

/// La conversación principal. Los subagentes van con el id de la acción que los abrió.
pub(crate) const PRINCIPAL: &str = "";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cual {
    pub clase: ClaseDeUso,
    pub nombre: String,
    pub plugin: Option<String>,
}

impl Cual {
    pub fn nuevo(clase: ClaseDeUso, nombre: &str, plugin: Option<&str>) -> Self {
        Self { clase, nombre: limpio(nombre), plugin: plugin.map(limpio) }
    }

    fn de_plugin(&self) -> Option<Self> {
        self.plugin.as_deref().map(|p| Self::nuevo(ClaseDeUso::Plugin, p, None))
    }
}

/// Los nombres los escribe quien hizo la skill o el conector.
fn limpio(nombre: &str) -> String {
    let nombre: String = nombre.chars().map(|c| if c.is_control() { ' ' } else { c }).take(NOMBRE).collect();
    nombre.trim().to_string()
}

#[derive(Default)]
struct Actor {
    /// `None`: la principal.
    subagente: Option<String>,
    /// Su propia fila y el nombre de quien lo abrió.
    fila: Option<(Cual, Option<String>)>,
    skill: Option<Cual>,
    /// Conectores que ya contestaron: los lee la siguiente respuesta.
    leera: Vec<Cual>,
    /// Lo que pidió la respuesta en marcha, con su acción: interviene desde la siguiente.
    nuevas: Vec<(String, Cual)>,
}

#[derive(Default)]
pub(crate) struct Usos {
    filas: Vec<UsoAnotado>,
    actores: HashMap<String, Actor>,
    /// De cada acción: quién la pidió y qué usó.
    acciones: HashMap<String, (Option<String>, Cual)>,
    /// La CLI informa los tokens de cada respuesta.
    informa: bool,
}

impl Usos {
    fn fila(&mut self, cual: &Cual, quien: Option<&str>) -> Option<&mut UsoAnotado> {
        let es = |u: &UsoAnotado| {
            u.clase == cual.clase
                && u.nombre == cual.nombre
                && u.plugin == cual.plugin
                && u.subagente.as_deref() == quien
        };
        let lugar = match self.filas.iter().position(es) {
            Some(lugar) => lugar,
            None if self.filas.len() >= FILAS => return None,
            None => {
                self.filas.push(UsoAnotado {
                    clase: cual.clase,
                    nombre: cual.nombre.clone(),
                    plugin: cual.plugin.clone(),
                    subagente: quien.map(String::from),
                    veces: 0,
                    fallas: 0,
                    herramientas: Vec::new(),
                    tokens: Some(Vec::new()),
                });
                self.filas.len() - 1
            }
        };
        self.filas.get_mut(lugar)
    }

    /// Uno del que no se vio cómo se abrió es un subagente sin nombre, no la principal.
    fn actor(&mut self, cual: &str) -> &mut Actor {
        let nuevo = || Actor { subagente: (cual != PRINCIPAL).then(String::new), ..Actor::default() };
        self.actores.entry(cual.into()).or_insert_with(nuevo)
    }

    /// La misma acción avisada otra vez no cuenta.
    pub fn usa(&mut self, actor: &str, accion: &str, cual: Cual, herramienta: Option<&str>) {
        if self.acciones.contains_key(accion) {
            return;
        }
        let quien = self.actor(actor).subagente.clone();
        for de in std::iter::once(cual.clone()).chain(cual.de_plugin()) {
            let Some(fila) = self.fila(&de, quien.as_deref()) else { continue };
            fila.veces += 1;
            let Some(herramienta) = herramienta.filter(|_| de.clase == ClaseDeUso::Conector).map(limpio) else {
                continue;
            };
            if let Some((_, veces)) = fila.herramientas.iter_mut().find(|(h, _)| *h == herramienta) {
                *veces += 1;
            } else if fila.herramientas.len() < FILAS {
                fila.herramientas.push((herramienta, 1));
            }
        }
        self.acciones.insert(accion.into(), (quien, cual.clone()));
        self.actor(actor).nuevas.push((accion.into(), cual));
    }

    /// Una skill que se carga leyendo su archivo: leerlo por partes es usarla una vez.
    pub fn lee_skill(&mut self, actor: &str, accion: &str, cual: Cual) {
        let quien = self.actores.get(actor).and_then(|a| a.subagente.as_deref());
        let ya = |u: &UsoAnotado| u.clase == cual.clase && u.nombre == cual.nombre && u.subagente.as_deref() == quien;
        if !self.filas.iter().any(|u| ya(u) && u.veces > u.fallas) {
            self.usa(actor, accion, cual, None);
        }
    }

    /// Lo que haga ese subagente llegará con el id de esta acción. Hereda la skill de quien lo abre.
    pub fn abre(&mut self, actor: &str, accion: &str, cual: Cual) {
        let de = self.actor(actor);
        let nuevo = Actor {
            subagente: Some(cual.nombre.clone()),
            fila: Some((cual.clone(), de.subagente.clone())),
            skill: de.skill.clone(),
            ..Actor::default()
        };
        self.actores.entry(accion.into()).or_insert(nuevo);
        self.usa(actor, accion, cual, None);
    }

    pub fn termina(&mut self, accion: &str, bien: bool) {
        if bien {
            return;
        }
        let Some((quien, cual)) = self.acciones.get(accion).cloned() else { return };
        for de in std::iter::once(cual.clone()).chain(cual.de_plugin()) {
            if let Some(fila) = self.fila(&de, quien.as_deref()) {
                fila.fallas = (fila.fallas + 1).min(fila.veces);
            }
        }
        // Un conector que falla también contesta algo que se lee; una skill que no cargó no interviene.
        if cual.clase == ClaseDeUso::Skill {
            self.actores.values_mut().for_each(|a| a.nuevas.retain(|(id, _)| id != accion));
        }
    }

    /// Lo pedido hasta aquí interviene desde la siguiente respuesta.
    pub fn asentar(&mut self, actor: &str) {
        let Some(actor) = self.actores.get_mut(actor) else { return };
        actor.leera.clear();
        for (_, cual) in actor.nuevas.drain(..) {
            match cual.clase {
                ClaseDeUso::Skill => actor.skill = Some(cual),
                ClaseDeUso::Conector if !actor.leera.contains(&cual) => actor.leera.push(cual),
                _ => {}
            }
        }
    }

    /// Una respuesta entera del modelo, con sus tokens.
    pub fn respuesta(&mut self, actor: &str, consumo: &Consumo) {
        self.informa = true;
        let de = self.actor(actor);
        let quien = de.subagente.clone();
        let propias = de.skill.iter().chain(&de.leera).map(|c| (c.clone(), quien.clone()));
        let mut intervienen: Vec<(Cual, Option<String>)> = propias.chain(de.fila.clone()).collect();
        let mut plugins: Vec<Cual> = intervienen.iter().filter_map(|(c, _)| c.de_plugin()).collect();
        plugins.sort_by(|a, b| a.nombre.cmp(&b.nombre));
        plugins.dedup();
        intervienen.extend(plugins.into_iter().map(|p| (p, quien.clone())));
        for (cual, quien) in intervienen {
            if let Some(tokens) = self.fila(&cual, quien.as_deref()).and_then(|f| f.tokens.as_mut()) {
                sumar(tokens, consumo);
            }
        }
        self.asentar(actor);
    }

    /// Lo anotado, una sola vez.
    pub fn sacar(&mut self) -> Vec<EventoMotor> {
        let informa = self.informa;
        let filas = std::mem::take(&mut self.filas).into_iter();
        filas.map(|u| EventoMotor::Uso(UsoAnotado { tokens: u.tokens.filter(|_| informa), ..u })).collect()
    }
}

/// Cada modelo una vez.
fn sumar(tokens: &mut Vec<Consumo>, nuevo: &Consumo) {
    let Some(ya) = tokens.iter_mut().find(|t| t.modelo == nuevo.modelo) else {
        return tokens.push(nuevo.clone());
    };
    for (van, mas) in [
        (&mut ya.entrada_nueva, nuevo.entrada_nueva),
        (&mut ya.cache_leida, nuevo.cache_leida),
        (&mut ya.cache_escrita, nuevo.cache_escrita),
        (&mut ya.salida, nuevo.salida),
        (&mut ya.razonamiento, nuevo.razonamiento),
    ] {
        *van = mas.map(|n| n.saturating_add(van.unwrap_or(0))).or(*van);
    }
}

/// Una herramienta del servidor de Malacate, con el conector y el nombre que conoce la persona.
pub(crate) fn de_malacate(herramienta: &str, ofrecidas: &[Ofrecida]) -> (Cual, String) {
    let suya = ofrecidas.iter().find(|o| o.clave == herramienta);
    let (conector, nombre) = suya.map_or((PROPIO, herramienta), |o| (&o.conector, &o.herramienta));
    (Cual::nuevo(ClaseDeUso::Conector, conector, None), nombre.into())
}

/// La skill de ese archivo, si es una que dio Malacate. Con `sueltas`, también cualquiera en una carpeta `skills`: así
/// las cargan las CLI que no avisan.
pub(crate) fn skill_de(ruta: &Path, dadas: &[SkillDada], sueltas: bool) -> Option<Cual> {
    if ruta.file_name()? != "SKILL.md" {
        return None;
    }
    let carpeta = ruta.parent()?;
    let real = |r: &Path| nucleo::ruta_real(r).ok();
    let es = |s: &&SkillDada| s.carpeta == carpeta || real(&s.carpeta).is_some_and(|r| Some(r) == real(carpeta));
    let suelta = || carpeta.file_name().filter(|_| sueltas && carpeta.parent().is_some_and(|p| p.ends_with("skills")));
    let nombre = match dadas.iter().find(es) {
        Some(dada) => dada.nombre.clone(),
        None => suelta()?.to_string_lossy().into_owned(),
    };
    Some(Cual::nuevo(ClaseDeUso::Skill, &nombre, None))
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;
    use ClaseDeUso::*;

    fn consumo(entrada: u64) -> Consumo {
        Consumo { modelo: Some("m".into()), entrada_nueva: Some(entrada), salida: Some(1), ..Consumo::default() }
    }

    pub(crate) fn de(eventos: Vec<EventoMotor>) -> Vec<UsoAnotado> {
        eventos.into_iter().filter_map(|e| if let EventoMotor::Uso(u) = e { Some(u) } else { None }).collect()
    }

    /// Clase, nombre, quién, veces, fallas y la entrada de sus respuestas.
    type Corta = (ClaseDeUso, String, Option<String>, u32, u32, Option<u64>);

    pub(crate) fn cortas(usos: &[UsoAnotado]) -> Vec<Corta> {
        let entrada = |u: &UsoAnotado| u.tokens.as_ref().map(|t| t.iter().filter_map(|c| c.entrada_nueva).sum());
        usos.iter().map(|u| (u.clase, u.nombre.clone(), u.subagente.clone(), u.veces, u.fallas, entrada(u))).collect()
    }

    fn corta(clase: ClaseDeUso, nombre: &str, quien: Option<&str>, veces: u32, fallas: u32, entrada: u64) -> Corta {
        (clase, nombre.into(), quien.map(String::from), veces, fallas, Some(entrada))
    }

    #[test]
    fn rf_88_cada_respuesta_cuenta_solo_donde_interviene() {
        let mut u = Usos::default();
        u.respuesta(PRINCIPAL, &consumo(1));
        // La respuesta que lo pide todavía no lo leyó.
        u.usa(PRINCIPAL, "a", Cual::nuevo(Conector, "Tienda", None), Some("buscar"));
        u.usa(PRINCIPAL, "b", Cual::nuevo(Conector, "Tienda", None), Some("buscar"));
        u.usa(PRINCIPAL, "b", Cual::nuevo(Conector, "Tienda", None), Some("buscar"));
        u.respuesta(PRINCIPAL, &consumo(10));
        // Lee las dos contestaciones: cuenta una vez. Carga una skill.
        u.usa(PRINCIPAL, "c", Cual::nuevo(Skill, "recibos", None), None);
        u.respuesta(PRINCIPAL, &consumo(100));
        u.respuesta(PRINCIPAL, &consumo(1_000));
        u.usa(PRINCIPAL, "d", Cual::nuevo(Skill, "facturas", None), None);
        u.respuesta(PRINCIPAL, &consumo(10_000));
        u.respuesta(PRINCIPAL, &consumo(100_000));
        let usos = de(u.sacar());
        assert_eq!(
            cortas(&usos),
            [
                corta(Conector, "Tienda", None, 2, 0, 100),
                corta(Skill, "recibos", None, 1, 0, 11_000),
                corta(Skill, "facturas", None, 1, 0, 100_000),
            ]
        );
        assert_eq!(usos[0].herramientas, [("buscar".to_string(), 2)]);
        assert!(u.sacar().is_empty());
    }

    #[test]
    fn rf_88_un_plugin_no_cuenta_dos_veces_la_misma_respuesta() {
        let mut u = Usos::default();
        u.usa(PRINCIPAL, "a", Cual::nuevo(Skill, "facturas", Some("tienda")), None);
        u.usa(PRINCIPAL, "b", Cual::nuevo(Conector, "caja", Some("tienda")), Some("cobrar"));
        u.respuesta(PRINCIPAL, &consumo(1));
        u.respuesta(PRINCIPAL, &consumo(10));
        let usos = cortas(&de(u.sacar()));
        assert_eq!(usos[1], corta(Plugin, "tienda", None, 2, 0, 10));
        assert_eq!((usos[0].5, usos[2].5), (Some(10), Some(10)));
    }

    #[test]
    fn rf_88_un_subagente_lleva_lo_suyo_y_hereda_la_skill() {
        let mut u = Usos::default();
        u.usa(PRINCIPAL, "s", Cual::nuevo(Skill, "recibos", None), None);
        u.respuesta(PRINCIPAL, &consumo(1));
        u.abre(PRINCIPAL, "t", Cual::nuevo(Subagente, "lector", None));
        u.respuesta("t", &consumo(10));
        u.usa("t", "x", Cual::nuevo(Conector, "Tienda", None), Some("buscar"));
        u.respuesta("t", &consumo(100));
        u.respuesta("t", &consumo(1_000));
        u.respuesta(PRINCIPAL, &consumo(10_000));
        assert_eq!(
            cortas(&de(u.sacar())),
            [
                corta(Skill, "recibos", None, 1, 0, 10_000),
                corta(Subagente, "lector", None, 1, 0, 1_110),
                corta(Skill, "recibos", Some("lector"), 0, 0, 1_110),
                corta(Conector, "Tienda", Some("lector"), 1, 0, 1_000),
            ]
        );
    }

    #[test]
    fn rf_88_lo_que_falla_se_dice_y_una_skill_que_no_cargo_no_interviene() {
        let mut u = Usos::default();
        u.usa(PRINCIPAL, "a", Cual::nuevo(Skill, "nada", None), None);
        u.usa(PRINCIPAL, "b", Cual::nuevo(Conector, "Tienda", None), Some("buscar"));
        u.termina("a", false);
        u.termina("b", false);
        u.termina("otra", false);
        u.respuesta(PRINCIPAL, &consumo(1));
        u.respuesta(PRINCIPAL, &consumo(10));
        let usos = cortas(&de(u.sacar()));
        assert_eq!(usos, [corta(Skill, "nada", None, 1, 1, 0), corta(Conector, "Tienda", None, 1, 1, 10)]);
    }

    #[test]
    fn rf_88_sin_tokens_por_respuesta_no_se_inventan() {
        let mut u = Usos::default();
        u.usa(PRINCIPAL, "a", Cual::nuevo(Skill, "recibos", None), None);
        assert_eq!(cortas(&de(u.sacar())), [(Skill, "recibos".into(), None, 1, 0, None)]);
    }

    #[test]
    fn rf_88_reconoce_una_skill_por_su_archivo() {
        let dada = SkillDada {
            nombre: "Recibos".into(),
            detalle: String::new(),
            carpeta: "/datos/skills/7".into(),
            raiz: "/datos/skills/7".into(),
        };
        let dadas = [dada];
        let nombre = |ruta: &str, sueltas| skill_de(Path::new(ruta), &dadas, sueltas).map(|c| c.nombre);
        assert_eq!(nombre("/datos/skills/7/SKILL.md", false).as_deref(), Some("Recibos"));
        assert_eq!(nombre("/p/.agents/skills/facturas/SKILL.md", true).as_deref(), Some("facturas"));
        for (ruta, sueltas) in [
            ("/p/.agents/skills/facturas/SKILL.md", false),
            ("/p/docs/SKILL.md", true),
            ("/datos/skills/7/otro.md", true),
            ("SKILL.md", true),
        ] {
            assert_eq!(nombre(ruta, sueltas), None, "{ruta}");
        }
        // Leerla por partes es usarla una vez; si la primera falló, la segunda sí cuenta.
        let mut u = Usos::default();
        let recibos = || skill_de(Path::new("/datos/skills/7/SKILL.md"), &dadas, false).unwrap();
        u.lee_skill(PRINCIPAL, "a", recibos());
        u.termina("a", false);
        u.lee_skill(PRINCIPAL, "b", recibos());
        u.lee_skill(PRINCIPAL, "c", recibos());
        assert_eq!(cortas(&de(u.sacar())), [(Skill, "Recibos".into(), None, 2, 1, None)]);
    }

    #[test]
    fn un_nombre_de_fuera_no_ensucia_ni_crece() {
        let cual = Cual::nuevo(Conector, &format!("a\n\u{1b}{}", "ñ".repeat(500)), None);
        assert!(cual.nombre.chars().count() <= NOMBRE && !cual.nombre.contains(['\n', '\u{1b}']));
        let mut u = Usos::default();
        for n in 0..FILAS * 2 {
            u.usa(PRINCIPAL, &n.to_string(), Cual::nuevo(Conector, &n.to_string(), None), Some("h"));
        }
        assert_eq!(u.sacar().len(), FILAS);
    }
}
