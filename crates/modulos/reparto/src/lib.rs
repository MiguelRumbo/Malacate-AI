//! Decide quién trabaja, con una función sin efectos.

use contratos::motores::Ia;
use contratos::reparto::*;

pub struct ModuloReparto;

impl Reparto for ModuloReparto {
    fn elegir(&self, caso: &Caso) -> Eleccion {
        if caso.permitidas.is_empty() {
            return Eleccion::SinPermitidas;
        }
        let sirven: Vec<Ia> = caso.permitidas.iter().copied().filter(|ia| caso.disponibles.contains(ia)).collect();
        if sirven.is_empty() {
            return Eleccion::SinModo;
        }
        let hasta = |ia| caso.agotadas.iter().find(|(agotada, _)| *agotada == ia).map(|(_, hasta)| *hasta);
        let sin_cuota = |ia| hasta(ia).is_some() || caso.intentadas.contains(&ia);
        let pedida = caso.pedida.filter(|ia| sirven.contains(ia));
        let (candidatas, estorbo) = candidatas(caso, &sirven, &sin_cuota);

        let Some(elegida) = candidatas.iter().find(|c| !sin_cuota(c.ia)) else {
            let quedan = sirven.iter().filter(|ia| candidatas.iter().any(|c| c.ia == **ia));
            let vuelve = quedan.filter_map(|ia| Some((hasta(*ia)?, *ia))).min_by_key(|(hasta, _)| *hasta);
            return match vuelve {
                Some((hasta, ia)) if caso.relevo.esperar => Eleccion::Espera { ia, hasta },
                _ if estorbo => Eleccion::Pregunta,
                otra => Eleccion::SinCuota { reinicio: otra.map(|(hasta, _)| hasta) },
            };
        };
        let ia = elegida.ia;
        // Con una tarea, en el primer turno no hay a quién relevar, salvo a la que pidió la persona.
        let primera = candidatas.first().map(|c| c.ia).filter(|_| caso.tarea.is_none());
        let releva = caso.actual.or(pedida).or(primera).filter(|de| *de != ia).map(|de| {
            let por_que = if pedida == Some(ia) {
                PorQue::APeticion
            } else if sin_cuota(de) {
                PorQue::SinCuota
            } else if cambia_por_fallos(caso) && sirven.contains(&de) {
                PorQue::Fallos
            } else {
                PorQue::Reglas
            };
            (de, por_que)
        });
        if matches!(releva, Some((_, PorQue::SinCuota))) && !caso.relevo.solo {
            return Eleccion::Pregunta;
        }
        let Candidata { modelo, esfuerzo, regla, .. } = elegida.clone();
        Eleccion::Trabaja { ia, modelo, esfuerzo, regla, releva }
    }
}

/// Una forma de hacer el turno. La misma IA puede salir varias veces, con distinto modelo.
#[derive(Clone)]
struct Candidata {
    ia: Ia,
    modelo: Option<String>,
    esfuerzo: Option<String>,
    regla: Option<String>,
}

fn sin_preferencia(ia: Ia) -> Candidata {
    Candidata { ia, modelo: None, esfuerzo: None, regla: None }
}

/// Cambiar de IA sin preguntar es lo que permite el relevo automático.
fn cambia_por_fallos(caso: &Caso) -> bool {
    caso.fallos >= FALLOS && caso.relevo.solo
}

/// En orden de prioridad. El `bool` dice si «otra empresa» quitó alguna.
fn candidatas(caso: &Caso, sirven: &[Ia], sin_cuota: &dyn Fn(Ia) -> bool) -> (Vec<Candidata>, bool) {
    let cambia = caso.actual.filter(|_| cambia_por_fallos(caso));
    // Si lo sencillo falló dos veces, no lo era.
    let sube = cambia.is_some() && caso.tarea == Some(Tarea::Sencilla);
    let tarea = if sube { Some(Tarea::Implementar) } else { caso.tarea };
    // La más específica; `min_by_key` se queda con la de más arriba si empatan.
    let regla = tarea.and_then(|tarea| {
        let valen = || caso.reglas.iter().filter(|r| r.encendida && r.tareas.contains(&tarea));
        // Lo que escribió la persona gana a lo aprendido, aunque sea menos específico.
        let manda_la_persona = valen().any(|r| r.origen == Origen::Persona);
        valen().filter(|r| !manda_la_persona || r.origen != Origen::Aprendida).min_by_key(|r| r.tareas.len())
    });
    // Lo que escribió la persona y lo que ya se le aprendió ganan a lo publicado.
    let de_fabrica = regla.is_none_or(|r| r.origen == Origen::Fabrica);
    let balancea = tarea.is_some() && de_fabrica && caso.sugeridas.iter().any(|s| sirven.contains(&s.ia));
    let vetada = caso.construyo.filter(|_| regla.is_some_and(|r| r.otra_empresa));
    let permitida = |c: &Candidata| vetada != Some(Empresa::de(c.ia, c.modelo.as_deref()));
    let sugerida = |s: &Sugerida| Candidata {
        ia: s.ia,
        modelo: Some(s.modelo.clone()),
        esfuerzo: s.esfuerzo.clone(),
        regla: Some(s.por_que.clone()),
    };
    let propuestas = caso.sugeridas.iter().filter(|_| balancea).map(sugerida);
    let de_la_regla = regla.into_iter().filter(|_| !balancea);
    let de_la_regla = de_la_regla.flat_map(|r| r.usa.iter().map(|p| preferida(caso, &r.texto, p)));
    let usa: Vec<Candidata> = propuestas.chain(de_la_regla).filter(|c| sirven.contains(&c.ia)).collect();

    let pedida = caso.pedida.filter(|ia| sirven.contains(ia));
    let sigue = caso.actual.filter(|ia| !caso.relevo.volver && sirven.contains(ia));
    let sigue = sigue.into_iter().flat_map(|ia| {
        let suyas = usa.iter().filter(move |c| c.ia == ia).map(|c| Candidata { regla: None, ..c.clone() });
        suyas.chain([sin_preferencia(ia)])
    });

    let mut demas: Vec<Candidata> = sirven.iter().copied().map(sin_preferencia).collect();
    if caso.tarea.is_some() && caso.actual.is_none() && caso.pedida.is_none() {
        let gastado = |ia| caso.gastado.iter().find(|(de, _)| *de == ia).map(|(_, gastado)| *gastado);
        if demas.iter().filter(|c| permitida(c) && !sin_cuota(c.ia)).all(|c| gastado(c.ia).is_some()) {
            demas.sort_by_key(|c| gastado(c.ia));
        }
    }

    let resto: Vec<Candidata> = match cambia {
        // La que falló queda al final, por si no hay otra. En lo que era sencillo basta con su modelo fuerte.
        Some(fallo) => {
            let (suyas, otras): (Vec<_>, Vec<_>) = usa.iter().cloned().partition(|c| c.ia == fallo);
            let suyas = suyas.into_iter().filter(|_| sube);
            let las_demas = demas.iter().filter(|c| c.ia != fallo).cloned();
            otras.into_iter().chain(suyas).chain(las_demas).chain(sigue).chain(demas.iter().cloned()).collect()
        }
        None => sigue.chain(usa.iter().cloned()).chain(demas).collect(),
    };
    let estorbo = !resto.iter().all(permitida);
    // Lo que pide la persona va primero y ninguna regla lo quita.
    let antes = pedida.map(sin_preferencia);
    (antes.into_iter().chain(resto.into_iter().filter(permitida)).collect(), estorbo)
}

/// La preferencia de una regla, con el modelo que la CLI informa hoy.
fn preferida(caso: &Caso, texto: &str, preferencia: &Preferencia) -> Candidata {
    let Preferencia { ia, modelo, esfuerzo } = preferencia;
    let mut candidata = Candidata { regla: Some(texto.to_string()), ..sin_preferencia(*ia) };
    let Some(familia) = modelo.as_deref().map(str::to_lowercase) else {
        candidata.esfuerzo.clone_from(esfuerzo);
        return candidata;
    };
    let lista = caso.modelos.iter().find(|(de, _)| de == ia).map_or(&[][..], |(_, lista)| lista);
    let contiene = |texto: &str| texto.to_lowercase().contains(&familia);
    let hallado = lista
        .iter()
        .find(|m| m.id.to_lowercase() == familia)
        .or_else(|| lista.iter().find(|m| contiene(&m.id) || contiene(&m.nombre)));
    if let Some(hallado) = hallado {
        candidata.modelo = Some(hallado.id.clone());
        candidata.esfuerzo = esfuerzo.clone().filter(|e| hallado.esfuerzos.contains(e));
    }
    candidata
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use Ia::*;
    use contratos::motores::Modelo;
    use contratos::proyectos::Relevo;

    fn caso() -> Caso {
        Caso {
            permitidas: vec![Claude, Codex, Antigravity],
            disponibles: vec![Antigravity, Claude, Codex],
            agotadas: vec![],
            intentadas: vec![],
            actual: Some(Claude),
            fallos: 0,
            pedida: None,
            relevo: Relevo::default(),
            tarea: None,
            construyo: None,
            reglas: vec![],
            modelos: vec![],
            gastado: vec![],
            sugeridas: vec![],
        }
    }

    fn trabaja(ia: Ia) -> Eleccion {
        Eleccion::Trabaja { ia, modelo: None, esfuerzo: None, regla: None, releva: None }
    }

    fn releva(ia: Ia, de: Ia, por_que: PorQue) -> Eleccion {
        Eleccion::Trabaja { ia, modelo: None, esfuerzo: None, regla: None, releva: Some((de, por_que)) }
    }

    #[test]
    fn tabla_de_casos() {
        let casos = [
            ("sigue la misma", caso(), trabaja(Claude)),
            ("la primera vez, la primera de la lista", Caso { actual: None, ..caso() }, trabaja(Claude)),
            (
                "RF-15: sin cuota sigue la próxima",
                Caso { agotadas: vec![(Claude, 90)], ..caso() },
                releva(Codex, Claude, PorQue::SinCuota),
            ),
            (
                "sin hora de reinicio también",
                Caso { intentadas: vec![Claude], ..caso() },
                releva(Codex, Claude, PorQue::SinCuota),
            ),
            (
                "RF-11: una IA fuera de la lista nunca entra",
                Caso { permitidas: vec![Claude], agotadas: vec![(Claude, 90)], ..caso() },
                Eleccion::Espera { ia: Claude, hasta: 90 },
            ),
            (
                "tampoco si la pide un mensaje viejo",
                Caso { permitidas: vec![Claude], pedida: Some(Codex), ..caso() },
                trabaja(Claude),
            ),
            (
                "quitar a la que trabajaba la releva",
                Caso { permitidas: vec![Codex], ..caso() },
                releva(Codex, Claude, PorQue::Reglas),
            ),
            (
                "una sin ese modo se salta",
                Caso { disponibles: vec![Claude, Antigravity], agotadas: vec![(Claude, 90)], ..caso() },
                releva(Antigravity, Claude, PorQue::SinCuota),
            ),
            (
                "RF-16: la que pide la persona",
                Caso { pedida: Some(Codex), ..caso() },
                releva(Codex, Claude, PorQue::APeticion),
            ),
            ("pedir la misma no es un relevo", Caso { pedida: Some(Claude), ..caso() }, trabaja(Claude)),
            (
                "la pedida sin cuota cede el paso",
                Caso { pedida: Some(Codex), agotadas: vec![(Codex, 90)], ..caso() },
                trabaja(Claude),
            ),
            ("no regresa sola a la primera", Caso { actual: Some(Codex), ..caso() }, trabaja(Codex)),
            (
                "salvo que el proyecto lo pida",
                Caso { actual: Some(Codex), relevo: Relevo { volver: true, ..Relevo::default() }, ..caso() },
                releva(Claude, Codex, PorQue::Reglas),
            ),
            (
                "RF-18: espera el reinicio más cercano",
                Caso { agotadas: vec![(Claude, 90), (Codex, 50), (Antigravity, 70)], ..caso() },
                Eleccion::Espera { ia: Codex, hasta: 50 },
            ),
            (
                "no espera si el proyecto no quiere",
                Caso {
                    agotadas: vec![(Claude, 90), (Codex, 50), (Antigravity, 70)],
                    relevo: Relevo { esperar: false, ..Relevo::default() },
                    ..caso()
                },
                Eleccion::SinCuota { reinicio: Some(50) },
            ),
            (
                "sin ninguna hora no hay a qué esperar",
                Caso { intentadas: vec![Claude, Codex, Antigravity], ..caso() },
                Eleccion::SinCuota { reinicio: None },
            ),
            (
                "pregunta antes de cambiar si el proyecto lo pide",
                Caso { agotadas: vec![(Claude, 90)], relevo: Relevo { solo: false, ..Relevo::default() }, ..caso() },
                Eleccion::Pregunta,
            ),
            (
                "agotada desde el primer mensaje",
                Caso { actual: None, agotadas: vec![(Claude, 90)], ..caso() },
                releva(Codex, Claude, PorQue::SinCuota),
            ),
            ("ninguna ofrece el modo", Caso { disponibles: vec![], ..caso() }, Eleccion::SinModo),
            ("proyecto sin IAs", Caso { permitidas: vec![], ..caso() }, Eleccion::SinPermitidas),
        ];
        for (nombre, caso, esperado) in casos {
            assert_eq!(ModuloReparto.elegir(&caso), esperado, "{nombre}");
        }
    }

    fn modelo(id: &str, nombre: &str, esfuerzos: &[&str]) -> Modelo {
        Modelo {
            id: id.into(),
            nombre: nombre.into(),
            esfuerzos: esfuerzos.iter().map(|e| e.to_string()).collect(),
            local: false,
        }
    }

    fn modelos() -> Vec<(Ia, Vec<Modelo>)> {
        vec![
            (
                Claude,
                vec![modelo("claude-haiku-9", "Haiku", &[]), modelo("claude-opus-9", "Opus", &["medium", "high"])],
            ),
            (Codex, vec![modelo("gpt-astra", "Astra", &["medium"]), modelo("gpt-luna", "Luna", &[])]),
            (Antigravity, vec![modelo("claude-opus", "Claude Opus", &[]), modelo("g-3", "Gemini 3 Pro", &[])]),
        ]
    }

    fn pref(ia: Ia, modelo: Option<&str>) -> Preferencia {
        Preferencia { ia, modelo: modelo.map(Into::into), esfuerzo: None }
    }

    fn regla(texto: &str, tareas: &[Tarea], usa: Vec<Preferencia>) -> Regla {
        let (texto, tareas) = (texto.into(), tareas.to_vec());
        Regla { id: 1, texto, encendida: true, tareas, usa, otra_empresa: false, origen: Origen::Persona }
    }

    /// Primer turno de una tarea, con las reglas dadas.
    fn tarea(tarea: Tarea, reglas: Vec<Regla>) -> Caso {
        Caso { actual: None, tarea: Some(tarea), reglas, modelos: modelos(), ..caso() }
    }

    fn por_regla(ia: Ia, modelo: Option<&str>, regla: &str) -> Eleccion {
        let (modelo, regla) = (modelo.map(Into::into), Some(regla.into()));
        Eleccion::Trabaja { ia, modelo, esfuerzo: None, regla, releva: None }
    }

    fn elegir(caso: &Caso) -> Eleccion {
        ModuloReparto.elegir(caso)
    }

    #[test]
    fn rf_38_cambiar_una_regla_cambia_la_siguiente_eleccion() {
        let antes = regla("a Codex", &[Tarea::Diseno], vec![pref(Codex, Some("astra"))]);
        let despues = regla("a Claude", &[Tarea::Diseno], vec![pref(Claude, Some("OPUS"))]);
        assert_eq!(elegir(&tarea(Tarea::Diseno, vec![antes])), por_regla(Codex, Some("gpt-astra"), "a Codex"));
        let nueva = por_regla(Claude, Some("claude-opus-9"), "a Claude");
        assert_eq!(elegir(&tarea(Tarea::Diseno, vec![despues])), nueva);
    }

    #[test]
    fn rf_48_la_regla_de_la_persona_gana_a_una_aprendida_mas_especifica() {
        let persona = regla("persona", &[Tarea::Depurar, Tarea::Pruebas], vec![pref(Claude, None)]);
        let aprendida =
            Regla { origen: Origen::Aprendida, ..regla("aprendida", &[Tarea::Depurar], vec![pref(Codex, None)]) };
        let caso = tarea(Tarea::Depurar, vec![aprendida.clone(), persona.clone()]);
        assert_eq!(elegir(&caso), por_regla(Claude, None, "persona"));
        // Apagada la de la persona, la aprendida vuelve a contar.
        let apagada = Regla { encendida: false, ..persona };
        let caso = tarea(Tarea::Depurar, vec![aprendida, apagada]);
        assert_eq!(elegir(&caso), por_regla(Codex, None, "aprendida"));
    }

    #[test]
    fn rf_38_gana_la_mas_especifica_y_si_empatan_la_de_arriba() {
        let ancha = regla("ancha", &[Tarea::Depurar, Tarea::Pruebas], vec![pref(Claude, None)]);
        let arriba = regla("arriba", &[Tarea::Depurar], vec![pref(Codex, None)]);
        let abajo = regla("abajo", &[Tarea::Depurar], vec![pref(Antigravity, None)]);
        let caso = tarea(Tarea::Depurar, vec![ancha, arriba, abajo]);
        assert_eq!(elegir(&caso), por_regla(Codex, None, "arriba"));
    }

    #[test]
    fn una_regla_apagada_o_un_consejo_no_eligen() {
        let apagada = Regla { encendida: false, ..regla("apagada", &[Tarea::Otra], vec![pref(Codex, None)]) };
        let consejo = regla("consejo", &[], vec![pref(Codex, None)]);
        assert_eq!(elegir(&tarea(Tarea::Otra, vec![apagada, consejo])), trabaja(Claude));
    }

    #[test]
    fn rf_11_ninguna_regla_usa_una_ia_apagada() {
        let a_codex = regla("a Codex", &[Tarea::Otra], vec![pref(Codex, None)]);
        for caso in [
            Caso { permitidas: vec![Claude], ..tarea(Tarea::Otra, vec![a_codex.clone()]) },
            Caso { disponibles: vec![Claude], ..tarea(Tarea::Otra, vec![a_codex]) },
        ] {
            assert_eq!(elegir(&caso), trabaja(Claude));
        }
    }

    #[test]
    fn lo_que_la_persona_elige_a_mano_gana() {
        let mut r = regla("a Codex", &[Tarea::Revisar], vec![pref(Codex, Some("astra")), pref(Claude, Some("opus"))]);
        r.otra_empresa = true;
        let caso = Caso { pedida: Some(Claude), construyo: Some(Empresa::Anthropic), ..tarea(Tarea::Revisar, vec![r]) };
        assert_eq!(elegir(&caso), trabaja(Claude));
    }

    #[test]
    fn la_que_venia_trabajando_sigue_con_el_modelo_de_la_regla() {
        let r = regla("código", &[Tarea::Otra], vec![pref(Claude, Some("opus")), pref(Codex, None)]);
        let sigue = Caso { actual: Some(Claude), ..tarea(Tarea::Otra, vec![r.clone()]) };
        let con_opus = Eleccion::Trabaja {
            ia: Claude,
            modelo: Some("claude-opus-9".into()),
            esfuerzo: None,
            regla: None,
            releva: None,
        };
        assert_eq!(elegir(&sigue), con_opus);

        let sin_cuota = Caso { agotadas: vec![(Claude, 90)], ..sigue };
        let relevo = Eleccion::Trabaja {
            ia: Codex,
            modelo: None,
            esfuerzo: None,
            regla: Some("código".into()),
            releva: Some((Claude, PorQue::SinCuota)),
        };
        assert_eq!(elegir(&sin_cuota), relevo);
        let pregunta = Caso { relevo: Relevo { solo: false, ..Relevo::default() }, ..sin_cuota };
        assert_eq!(elegir(&pregunta), Eleccion::Pregunta);
    }

    #[test]
    fn en_el_primer_turno_la_regla_no_releva_a_nadie() {
        let r = regla("a Claude", &[Tarea::Otra], vec![pref(Claude, None), pref(Codex, None)]);
        let caso = Caso {
            agotadas: vec![(Claude, 90)],
            relevo: Relevo { solo: false, ..Relevo::default() },
            ..tarea(Tarea::Otra, vec![r])
        };
        assert_eq!(elegir(&caso), por_regla(Codex, None, "a Claude"));
    }

    #[test]
    fn en_un_empate_va_la_que_tenga_mas_cuota() {
        let gastado = vec![(Claude, 80), (Codex, 10), (Antigravity, 10)];
        let caso = Caso { gastado, ..tarea(Tarea::Otra, vec![]) };
        assert_eq!(elegir(&caso), trabaja(Codex));
        // La que no tiene cuota no estorba aunque falte su dato.
        let agotada =
            Caso { agotadas: vec![(Claude, 90)], gastado: vec![(Codex, 50), (Antigravity, 5)], ..caso.clone() };
        assert_eq!(elegir(&agotada), trabaja(Antigravity));
        let sin_dato = Caso { gastado: vec![(Claude, 80), (Codex, 10)], ..caso.clone() };
        assert_eq!(elegir(&sin_dato), trabaja(Claude));
        let venia = Caso { actual: Some(Claude), ..caso };
        assert_eq!(elegir(&venia), trabaja(Claude));
    }

    #[test]
    fn un_modelo_que_ya_no_existe_no_detiene_el_turno() {
        let con = |modelo: &str, esfuerzo: &str| {
            let usa = vec![Preferencia { esfuerzo: Some(esfuerzo.into()), ..pref(Claude, Some(modelo)) }];
            elegir(&tarea(Tarea::Otra, vec![regla("r", &[Tarea::Otra], usa)]))
        };
        let trabaja_con = |modelo: Option<&str>, esfuerzo: Option<&str>| Eleccion::Trabaja {
            ia: Claude,
            modelo: modelo.map(Into::into),
            esfuerzo: esfuerzo.map(Into::into),
            regla: Some("r".into()),
            releva: None,
        };
        assert_eq!(con("fable", "high"), trabaja_con(None, None));
        assert_eq!(con("opus", "high"), trabaja_con(Some("claude-opus-9"), Some("high")));
        assert_eq!(con("haiku", "high"), trabaja_con(Some("claude-haiku-9"), None));

        // El id igual gana a uno que solo lo contiene, y sin familia el esfuerzo va tal cual.
        let lista = vec![(Claude, vec![modelo("opus-mini", "Mini", &[]), modelo("Opus", "Opus", &[])])];
        let exacto = regla("r", &[Tarea::Otra], vec![pref(Claude, Some("opus"))]);
        let caso = Caso { modelos: lista, ..tarea(Tarea::Otra, vec![exacto]) };
        assert_eq!(elegir(&caso), trabaja_con(Some("Opus"), None));
        let usa = vec![Preferencia { esfuerzo: Some("high".into()), ..pref(Claude, None) }];
        let caso = tarea(Tarea::Otra, vec![regla("r", &[Tarea::Otra], usa)]);
        assert_eq!(elegir(&caso), trabaja_con(None, Some("high")));
    }

    #[test]
    fn rf_38_revisa_otra_empresa() {
        let usa =
            vec![pref(Claude, Some("opus")), pref(Antigravity, Some("claude")), pref(Antigravity, Some("gemini"))];
        let r = Regla { otra_empresa: true, ..regla("otra", &[Tarea::Revisar], usa) };
        let revisar = Caso { construyo: Some(Empresa::Anthropic), ..tarea(Tarea::Revisar, vec![r.clone()]) };
        // Ni Claude ni el Claude de Antigravity: su Gemini.
        assert_eq!(elegir(&revisar), por_regla(Antigravity, Some("g-3"), "otra"));
        // Fuera de la regla también se quita a la empresa que construyó.
        let sin_agy = Caso { permitidas: vec![Claude, Codex], actual: Some(Claude), ..revisar.clone() };
        let relevo = Eleccion::Trabaja {
            ia: Codex,
            modelo: None,
            esfuerzo: None,
            regla: None,
            releva: Some((Claude, PorQue::Reglas)),
        };
        assert_eq!(elegir(&sin_agy), relevo);

        let solo_claude = Caso { permitidas: vec![Claude], ..revisar.clone() };
        assert_eq!(elegir(&solo_claude), Eleccion::Pregunta);
        let otras_agotadas = Caso { agotadas: vec![(Codex, 90), (Antigravity, 70)], ..revisar.clone() };
        assert_eq!(elegir(&otras_agotadas), Eleccion::Espera { ia: Antigravity, hasta: 70 });
        let sin_esperar = Caso { relevo: Relevo { esperar: false, ..Relevo::default() }, ..otras_agotadas };
        assert_eq!(elegir(&sin_esperar), Eleccion::Pregunta);

        let nadie = Caso { construyo: None, ..revisar };
        assert_eq!(elegir(&nadie), por_regla(Claude, Some("claude-opus-9"), "otra"));
    }

    #[test]
    fn las_reglas_de_fabrica_eligen_en_cada_tarea() {
        use Tarea::*;
        let tabla = [
            (Implementar, Claude, Some("claude-opus-9")),
            (Reorganizar, Claude, Some("claude-opus-9")),
            (Depurar, Claude, Some("claude-opus-9")),
            (Diseno, Codex, Some("gpt-astra")),
            (Revisar, Codex, None),
            (Sencilla, Codex, Some("gpt-luna")),
            (Planear, Claude, None),
            (Terminal, Claude, None),
            (Investigar, Claude, None),
            (Documentar, Claude, None),
            (Pruebas, Claude, None),
            (Otra, Claude, None),
        ];
        for (cual, ia, modelo) in tabla {
            let eleccion = elegir(&tarea(cual, de_fabrica()));
            let Eleccion::Trabaja { ia: elegida, modelo: con, regla, releva: None, .. } = eleccion else {
                panic!("{cual:?}: {eleccion:?}");
            };
            assert_eq!((elegida, con.as_deref()), (ia, modelo), "{cual:?}");
            let decide = de_fabrica().into_iter().find(|r| r.tareas.contains(&cual)).map(|r| r.texto);
            assert_eq!(regla, decide, "{cual:?}");
        }
    }

    #[test]
    fn rf_127_tras_dos_fallos_sigue_otra() {
        let codigo = || de_fabrica().into_iter().next().unwrap();
        let sencillo = || de_fabrica().into_iter().nth(3).unwrap();
        let falla =
            |tarea_, actual, fallos| Caso { actual: Some(actual), fallos, ..tarea(tarea_, vec![codigo(), sencillo()]) };
        let sigue = |ia, modelo: Option<&str>, regla: Option<Regla>, de: Option<Ia>| Eleccion::Trabaja {
            ia,
            modelo: modelo.map(Into::into),
            esfuerzo: None,
            regla: regla.map(|r| r.texto),
            releva: de.map(|de| (de, PorQue::Fallos)),
        };
        let casos = [
            ("uno no basta", falla(Tarea::Implementar, Claude, 1), sigue(Claude, Some("claude-opus-9"), None, None)),
            (
                "la siguiente de la regla",
                falla(Tarea::Implementar, Claude, 2),
                sigue(Codex, Some("gpt-astra"), Some(codigo()), Some(Claude)),
            ),
            (
                "lo sencillo sube al modelo que programa",
                falla(Tarea::Sencilla, Codex, 2),
                sigue(Claude, Some("claude-opus-9"), Some(codigo()), Some(Codex)),
            ),
            (
                "sola en el proyecto, sube de modelo",
                Caso { permitidas: vec![Codex], ..falla(Tarea::Sencilla, Codex, 2) },
                sigue(Codex, Some("gpt-astra"), Some(codigo()), None),
            ),
            (
                "fuera de la regla también hay otra",
                Caso { permitidas: vec![Claude, Antigravity], ..falla(Tarea::Implementar, Claude, 3) },
                sigue(Antigravity, None, None, Some(Claude)),
            ),
            (
                "sin tarea, la siguiente del proyecto",
                Caso { fallos: 2, ..caso() },
                sigue(Codex, None, None, Some(Claude)),
            ),
            (
                "si las otras no tienen cuota, no espera",
                Caso { agotadas: vec![(Codex, 90), (Antigravity, 90)], ..falla(Tarea::Implementar, Claude, 2) },
                sigue(Claude, Some("claude-opus-9"), None, None),
            ),
            (
                "sin relevo automático no cambia",
                Caso { relevo: Relevo { solo: false, ..Relevo::default() }, ..falla(Tarea::Implementar, Claude, 2) },
                sigue(Claude, Some("claude-opus-9"), None, None),
            ),
            (
                "la que pide la persona gana",
                Caso { pedida: Some(Claude), ..falla(Tarea::Implementar, Claude, 5) },
                sigue(Claude, None, None, None),
            ),
        ];
        for (nombre, caso, esperado) in casos {
            assert_eq!(elegir(&caso), esperado, "{nombre}");
        }
    }

    #[test]
    fn rf_130_el_balanceador_ocupa_el_lugar_de_las_reglas_de_fabrica() {
        let sugerida = |ia, modelo: &str| Sugerida {
            ia,
            modelo: modelo.into(),
            esfuerzo: Some("high".into()),
            por_que: format!("por {modelo}"),
        };
        let sugeridas =
            vec![sugerida(Codex, "gpt-6.3-astra"), sugerida(Claude, "sonnet"), sugerida(Antigravity, "gemini")];
        let con = |cual, reglas| Caso { sugeridas: sugeridas.clone(), ..tarea(cual, reglas) };
        let trabaja = |ia, modelo: &str, releva| Eleccion::Trabaja {
            ia,
            modelo: Some(modelo.into()),
            esfuerzo: Some("high".into()),
            regla: Some(format!("por {modelo}")),
            releva,
        };
        let astra = || trabaja(Codex, "gpt-6.3-astra", None);
        assert_eq!(elegir(&con(Tarea::Implementar, de_fabrica())), astra());
        // También donde no había regla.
        assert_eq!(elegir(&con(Tarea::Investigar, de_fabrica())), astra());
        // Sin cuota, la que sigue.
        let agotada = Caso { agotadas: vec![(Codex, 90)], ..con(Tarea::Implementar, de_fabrica()) };
        assert_eq!(elegir(&agotada), trabaja(Claude, "sonnet", None));
        // Quien construyó no revisa.
        let revisa = Caso { construyo: Some(Empresa::OpenAi), ..con(Tarea::Revisar, de_fabrica()) };
        assert_eq!(elegir(&revisa), trabaja(Claude, "sonnet", None));
        // Lo que escribió la persona o se le aprendió va primero.
        for origen in [Origen::Persona, Origen::Aprendida] {
            let mut suya = de_fabrica();
            suya[0].origen = origen;
            let eleccion = elegir(&con(Tarea::Implementar, suya));
            assert!(matches!(eleccion, Eleccion::Trabaja { ia: Claude, esfuerzo: None, .. }), "{eleccion:?}");
        }
        // La que ya trabaja sigue, con el modelo que toca; y la que pide la persona no se discute.
        let sigue = Caso { actual: Some(Claude), ..con(Tarea::Implementar, de_fabrica()) };
        assert!(
            matches!(elegir(&sigue), Eleccion::Trabaja { ia: Claude, modelo: Some(m), releva: None, .. } if m == "sonnet")
        );
        let pide = Caso { pedida: Some(Antigravity), ..con(Tarea::Implementar, de_fabrica()) };
        assert!(matches!(elegir(&pide), Eleccion::Trabaja { ia: Antigravity, modelo: None, .. }));
        // Sin tipo de trabajo no hay nada que balancear.
        assert!(matches!(
            elegir(&Caso { tarea: None, ..con(Tarea::Otra, vec![]) }),
            Eleccion::Trabaja { modelo: None, .. }
        ));
    }
}
