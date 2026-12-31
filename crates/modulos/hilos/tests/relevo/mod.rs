//! Cuando una IA se queda sin cuota.

use crate::comun::*;
use crate::reabrir;
use contratos::contexto::Intervencion;
use contratos::delegacion::*;
use contratos::hilos::*;
use contratos::motores::*;
use contratos::permisos::{Modo, Veredicto};
use contratos::proyectos::Relevo;
use contratos::reparto::PorQue;
use nucleo::ahora;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

const CONTINUA: &str = "Continúa donde quedaste. Revisa primero qué quedó hecho.";

fn sesion(id: &str) -> Paso {
    Paso::Emite(EventoMotor::Sesion(id.into()))
}

fn limite(segundos: i64) -> Paso {
    Paso::Emite(EventoMotor::Limite { reinicio: Some(ahora() / 1000 + segundos), detalle: "agotada".into() })
}

fn limite_sin_hora() -> Paso {
    Paso::Emite(EventoMotor::Limite { reinicio: None, detalle: "agotada".into() })
}

/// La IA que entra sin haber visto el mensaje lo recibe entero.
fn continua(pedido: &str) -> String {
    format!("{CONTINUA}\n\nLo que pidió la persona:\n{pedido}")
}

fn con_paquete(id: i64, mensaje: &str) -> String {
    format!("PAQUETE {id}\n\nMensaje actual:\n{mensaje}")
}

fn mundo(ias: Vec<Ia>) -> Mundo {
    let mundo = Mundo::nuevo();
    mundo.proyectos.ias(ias);
    mundo
}

fn dos() -> Mundo {
    mundo(vec![Ia::Claude, Ia::Codex])
}

/// Sin elegir IA: la que toque.
fn enviar(mundo: &Mundo, texto: &str) {
    mundo.hilos.enviar(mundo.hilo, Envio { ia: None, ..envio(texto) }).unwrap();
}

fn listo_con(mundo: &Mundo, claude: usize, codex: usize) {
    esperar(&format!("{claude} de Claude y {codex} de Codex"), || {
        let van = (mundo.claude.registro.mensajes().len(), mundo.codex.registro.mensajes().len());
        van == (claude, codex) && mundo.estado() == Estado::Listo
    });
}

fn en_espera(estado: &Estado) -> bool {
    matches!(estado, Estado::EsperaCuota { .. })
}

#[test]
fn rf_99_el_relevo_se_salta_a_la_que_no_puede_trabajar_ahi() {
    let mundo = dos();
    mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    mundo.codex.aqui_no.store(true, Ordering::SeqCst);
    enviar(&mundo, "sigue");
    esperar("que espere a Claude", || en_espera(&mundo.estado()));
    assert!(mundo.codex.registro.mensajes().is_empty());
    let a_ella = Envio { ia: Some(Ia::Codex), ..envio("tú") };
    assert_eq!(mundo.hilos.enviar(mundo.hilo, a_ella), Err(ErrorHilos::ModoNoDisponible));
}

#[test]
fn rf_15_otra_ia_sigue_con_lo_que_quedo() {
    let mundo = dos();
    let empieza = |id: &str, que: &str| Paso::Emite(EventoMotor::AccionInicia { id: id.into(), que: que.into() });
    let acaba = |id: &str, bien| Paso::Emite(EventoMotor::AccionTermina { id: id.into(), bien, salida: "ya".into() });
    mundo.claude.guion(vec![
        sesion("s1"),
        texto("Encontré el error."),
        empieza("1", "leer pagar.ts"),
        empieza("2", "correr pruebas"),
        acaba("2", false),
        acaba("1", true),
        empieza("3", "editar pagar.ts"),
        limite(3600),
    ]);
    mundo.codex.guion(vec![sesion("x1"), texto("Terminado."), fin()]);
    mundo.hilos.enviar(mundo.hilo, envio("arregla el pago")).unwrap();
    listo_con(&mundo, 1, 1);

    let pedido = mundo.codex.registro.recibidos.lock().unwrap()[0].clone();
    assert_eq!(pedido.mensaje, con_paquete(1, &continua("arregla el pago")));
    // El modelo elegido era de Claude.
    assert_eq!((pedido.modelo, pedido.esfuerzo, pedido.sesion_previa), (None, None, None));
    let material = mundo.contexto.armados.lock().unwrap()[0].clone();
    assert_eq!(material.objetivo.as_deref(), Some("arregla el pago"));
    // Git no contestó y el relevo siguió.
    assert_eq!(material.git, None);
    let persona = Intervencion { quien: None, dijo: "arregla el pago".into(), hizo: vec![] };
    let claude = Intervencion {
        quien: Some(Ia::Claude),
        dijo: "Encontré el error.".into(),
        hizo: ["leer pagar.ts", "Falló o se negó: correr pruebas", "Quedó sin terminar: editar pagar.ts"]
            .map(String::from)
            .into(),
    };
    assert_eq!(material.historia, [vec![persona, claude]]);

    let contenidos = mundo.contenidos();
    let nudo = contenidos
        .iter()
        .position(|c| *c == Contenido::Relevo { de: Ia::Claude, a: Ia::Codex, por_que: PorQue::SinCuota })
        .unwrap();
    assert!(matches!(contenidos[nudo - 1], Contenido::Interrumpido(Motivo::SinCuota { reinicio: Some(_) })));
    assert!(matches!(contenidos[nudo + 1], Contenido::Inicio { ia: Ia::Codex, paquete: Some(1), .. }));
    // Nadie escribió «continúa».
    assert_eq!(contenidos.iter().filter(|c| matches!(c, Contenido::Mensaje(_))).count(), 1);
    // Todo eso ya estaba en disco cuando Codex empezó.
    assert_eq!(mundo.codex.registro.en_disco.lock().unwrap()[0].len(), nudo + 2);

    // La siguiente no vuelve a Claude ni repite el paquete.
    enviar(&mundo, "gracias");
    listo_con(&mundo, 1, 2);
    assert_eq!(mundo.codex.registro.mensajes()[1], "gracias");
}

#[test]
fn rf_15_al_volver_una_ia_recibe_solo_lo_que_no_vio() {
    let mundo = dos();
    mundo.claude.guion(vec![sesion("s1"), texto("uno"), limite(3600)]);
    mundo.codex.guion(vec![sesion("x1"), texto("dos"), fin()]);
    enviar(&mundo, "empieza");
    listo_con(&mundo, 1, 1);
    let quienes = || {
        let hilo = mundo.hilos.principal(1).unwrap();
        assert!(hilo.movido.is_some());
        (hilo.antes, hilo.ia)
    };
    assert_eq!(quienes(), (Some(Ia::Claude), Some(Ia::Codex)));

    // La persona la elige aunque parezca agotada.
    mundo.hilos.enviar(mundo.hilo, envio("sigue tú")).unwrap();
    listo_con(&mundo, 2, 1);
    assert_eq!(quienes(), (Some(Ia::Codex), Some(Ia::Claude)));
    let pedido = mundo.claude.registro.recibidos.lock().unwrap()[1].clone();
    assert_eq!(pedido.mensaje, con_paquete(2, "sigue tú"));
    assert_eq!(pedido.sesion_previa.as_deref(), Some("s1"));
    let historia = mundo.contexto.armados.lock().unwrap()[1].historia.clone();
    assert_eq!(historia, [vec![Intervencion { quien: Some(Ia::Codex), dijo: "dos".into(), hizo: vec![] }]]);
    assert!(mundo.contenidos().contains(&Contenido::Relevo {
        de: Ia::Codex,
        a: Ia::Claude,
        por_que: PorQue::APeticion
    }));
}

#[test]
fn rf_15_un_mensaje_que_nadie_recibio_se_releva_entero_y_sin_secretos() {
    let mundo = dos();
    let llave = format!("sk-{}", "a1B2".repeat(10));
    mundo.claude.guion(vec![limite_sin_hora()]);
    enviar(&mundo, &format!("usa {llave} aquí"));
    listo_con(&mundo, 1, 1);
    // La IA elegida lo recibe tal cual; la que releva, no.
    assert_eq!(mundo.claude.registro.mensajes(), [format!("usa {llave} aquí")]);
    assert_eq!(mundo.codex.registro.mensajes(), ["usa [secreto tapado] aquí"]);
    assert!(mundo.contexto.armados.lock().unwrap().is_empty());
}

#[test]
fn rnf_02_un_secreto_no_queda_en_la_conversacion() {
    let mundo = Mundo::nuevo();
    let llave = format!("sk-{}", "a1B2".repeat(10));
    let salida = EventoMotor::AccionTermina { id: "1".into(), bien: true, salida: llave.clone() };
    let (a, b) = llave.split_at(9);
    mundo.claude.guion(vec![sesion("s1"), texto(&format!("La llave es {a}")), texto(b), Paso::Emite(salida), fin()]);
    mundo.enviar(&format!("usa {llave}"));
    listo_con(&mundo, 1, 0);
    assert!(mundo.contenidos().contains(&Contenido::Texto("La llave es [secreto tapado]".into())));
    for tabla in ["SELECT contenido FROM eventos", "SELECT envio FROM mensajes"] {
        let filas: Vec<String> = mundo.base.con(|c| c.prepare(tabla)?.query_map([], |f| f.get(0))?.collect()).unwrap();
        assert!(!filas.is_empty() && filas.iter().all(|f| !f.contains(&llave)), "{tabla}");
    }
}

#[test]
fn rf_18_todas_agotadas_espera_y_sigue_sola() {
    let mundo = dos();
    mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    mundo.codex.guion(vec![sesion("x1"), limite(2)]);
    enviar(&mundo, "termina");
    esperar("la espera", || en_espera(&mundo.estado()));
    assert!(matches!(mundo.estado(), Estado::EsperaCuota { ia: Ia::Codex, .. }));
    mundo.enviar("y además esto");
    assert_eq!(mundo.cola(), ["y además esto"]);

    // Vuelve la de Codex, sin que nadie toque nada.
    listo_con(&mundo, 2, 2);
    assert_eq!(mundo.codex.registro.mensajes()[1], CONTINUA);
    // Se eligió a Claude viéndola agotada.
    assert!(mundo.claude.registro.mensajes()[1].ends_with("y además esto"));
    assert!(mundo.contenidos().iter().any(|c| matches!(c, Contenido::Espero { .. })));
    // Se mide justo después de quedar listo.
    esperar("medidos", || mundo.consumo.0.lock().unwrap().len() == 4);
    assert!(mundo.consumo.0.lock().unwrap().iter().any(|m| m.espera_cuota >= 1_000));
}

#[test]
fn rf_28_la_espera_sobrevive_a_cerrar_la_app() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    enviar(&mundo, "termina");
    esperar("la espera", || en_espera(&mundo.estado()));
    mundo.enviar("después");
    let antes = mundo.estado();
    mundo.hilos.cerrar();
    assert_eq!(mundo.estado(), antes);

    let (_base, nuevo, hilos) = reabrir(&mundo);
    assert_eq!(hilos.principal(1).unwrap().estado, antes);
    assert!(nuevo.registro.mensajes().is_empty());
    mundo.cuotas.0.lock().unwrap().clear();
    esperar("sigue", || nuevo.registro.mensajes() == [CONTINUA, "después"]);
    assert_eq!(nuevo.registro.recibidos.lock().unwrap()[0].sesion_previa.as_deref(), Some("s1"));
}

#[test]
fn rf_28_detener_cancela_la_espera() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    enviar(&mundo, "termina");
    esperar("la espera", || en_espera(&mundo.estado()));
    mundo.hilos.detener(mundo.hilo).unwrap();
    assert_eq!(mundo.estado(), Estado::Interrumpido(Motivo::Detenido));
    // La persona insiste: se intenta sin esperar la hora anunciada.
    mundo.continuar(mundo.hilo, Some(Ia::Claude));
    listo_con(&mundo, 2, 0);
}

#[test]
fn rf_11_las_reglas_nuevas_valen_durante_la_espera() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    enviar(&mundo, "termina");
    esperar("la espera", || en_espera(&mundo.estado()));
    // Quitan la que se esperaba y ponen otra.
    mundo.proyectos.ias(vec![Ia::Codex]);
    listo_con(&mundo, 1, 1);
}

#[test]
fn rf_28_retirar_el_mensaje_que_espera_deja_el_hilo_listo() {
    let mundo = Mundo::nuevo();
    mundo.cuotas.0.lock().unwrap().insert(Ia::Claude, ahora() / 1000 + 3600);
    enviar(&mundo, "termina");
    esperar("la espera", || en_espera(&mundo.estado()));
    let id = mundo.hilos.cola(mundo.hilo).unwrap()[0].id;
    mundo.hilos.retirar(id).unwrap();
    listo_con(&mundo, 0, 0);
}

#[test]
fn rf_16_sin_relevo_automatico_se_detiene_y_la_persona_elige() {
    let mundo = dos();
    mundo.proyectos.relevo(Relevo { solo: false, ..Relevo::default() });
    mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    enviar(&mundo, "termina");
    esperar("se detiene", || matches!(mundo.estado(), Estado::Interrumpido(Motivo::SinCuota { reinicio: Some(_) })));
    assert!(mundo.codex.registro.mensajes().is_empty());
    mundo.continuar(mundo.hilo, Some(Ia::Codex));
    listo_con(&mundo, 1, 1);
    assert_eq!(mundo.codex.registro.mensajes(), [con_paquete(1, &continua("termina"))]);
}

#[test]
fn rf_11_continuar_con_una_ia_que_no_esta_en_la_lista() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![sesion("s1"), limite_sin_hora()]);
    enviar(&mundo, "termina");
    mundo.esperar_estado(Estado::Interrumpido(Motivo::SinCuota { reinicio: None }));
    assert_eq!(mundo.hilos.continuar(mundo.hilo, Some(Ia::Codex)), Err(ErrorHilos::IaNoPermitida));
    let envio = Envio { ia: Some(Ia::Codex), ..envio("x") };
    assert_eq!(mundo.hilos.enviar(mundo.hilo, envio), Err(ErrorHilos::IaNoPermitida));
    assert!(mundo.codex.registro.mensajes().is_empty());
}

#[test]
fn rf_22_una_decision_nueva_llega_una_sola_vez() {
    let mundo = Mundo::nuevo();
    for (i, decision) in [None, Some("Los precios llevan IVA"), None].into_iter().enumerate() {
        mundo.contexto.decisiones.lock().unwrap().extend(decision.map(String::from));
        mundo.claude.guion(vec![sesion("s1"), fin()]);
        mundo.enviar("sigue");
        listo_con(&mundo, i + 1, 0);
    }
    assert_eq!(mundo.claude.registro.mensajes(), ["sigue".to_string(), con_paquete(1, "sigue"), "sigue".into()]);
    // Solo la decisión: la IA ya conoce la conversación.
    assert!(mundo.contexto.armados.lock().unwrap()[0].historia.is_empty());
}

#[test]
fn rf_57_al_abrir_se_mide_lo_que_faltaba() {
    let mundo = Mundo::nuevo();
    mundo.enviar("uno");
    esperar("medido", || mundo.consumo.0.lock().unwrap().len() == 1);
    // Como lo dejó una versión que todavía no medía.
    mundo.base.con(|c| c.execute("UPDATE turnos SET medido = 0", [])).unwrap();
    mundo.consumo.0.lock().unwrap().clear();
    let _abierto = reabrir(&mundo);
    assert_eq!(mundo.consumo.0.lock().unwrap().len(), 1);
}

fn sin_cuota(mundo: &Mundo) -> bool {
    matches!(mundo.estado(), Estado::Interrumpido(Motivo::SinCuota { .. }))
}

#[test]
fn rf_18_la_que_no_dijo_la_hora_no_se_reintenta_mientras_se_espera_a_otra() {
    let mundo = dos();
    mundo.claude.guion(vec![sesion("s1"), limite_sin_hora()]);
    mundo.codex.guion(vec![sesion("x1"), limite(3600)]);
    enviar(&mundo, "termina");
    esperar("la espera", || en_espera(&mundo.estado()));
    thread::sleep(Duration::from_millis(2500));
    assert!(en_espera(&mundo.estado()));
    assert_eq!((mundo.claude.registro.mensajes().len(), mundo.codex.registro.mensajes().len()), (1, 1));
}

#[test]
fn rf_28_no_reintenta_sin_fin() {
    let mundo = Mundo::nuevo();
    for _ in 0..8 {
        mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    }
    enviar(&mundo, "termina");
    // Siempre dice que ya volvió, y siempre se vuelve a acabar.
    esperar("se rinde", || {
        mundo.cuotas.0.lock().unwrap().clear();
        sin_cuota(&mundo)
    });
    assert_eq!(mundo.claude.registro.mensajes().len(), 5);
    // La persona sí puede insistir. El último límite pudo anotarse después de la última limpieza.
    mundo.cuotas.0.lock().unwrap().clear();
    mundo.continuar(mundo.hilo, None);
    esperar("otra vez", || mundo.claude.registro.mensajes().len() == 6);
}

#[test]
fn rf_16_la_ia_elegida_atiende_el_mensaje_que_seguia_en_la_cola() {
    let mundo = dos();
    mundo.proyectos.relevo(Relevo { solo: false, ..Relevo::default() });
    enviar(&mundo, "uno");
    listo_con(&mundo, 1, 0);
    mundo.cuotas.0.lock().unwrap().insert(Ia::Claude, ahora() / 1000 + 3600);
    enviar(&mundo, "dos");
    esperar("se detiene", || sin_cuota(&mundo));
    mundo.continuar(mundo.hilo, Some(Ia::Codex));
    listo_con(&mundo, 1, 1);
    assert_eq!(mundo.codex.registro.mensajes(), ["dos"]);
    assert!(mundo.cola().is_empty());
}

#[test]
fn rf_28_al_reabrir_sigue_justo_lo_que_esperaba() {
    // Un mensaje nuevo tras uno que se dejó sin acabar.
    let mundo = Mundo::nuevo();
    mundo.proyectos.relevo(Relevo { esperar: false, ..Relevo::default() });
    mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    enviar(&mundo, "viejo");
    esperar("se detiene", || sin_cuota(&mundo));
    mundo.proyectos.relevo(Relevo::default());
    enviar(&mundo, "nuevo");
    esperar("la espera", || en_espera(&mundo.estado()));
    mundo.hilos.cerrar();
    let (_base, nuevo, _hilos) = reabrir(&mundo);
    mundo.cuotas.0.lock().unwrap().clear();
    esperar("sigue", || nuevo.registro.mensajes() == ["nuevo"]);

    // Un «Continuar» de la persona que tuvo que esperar.
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![sesion("s1"), Paso::Emite(EventoMotor::Error("se cayó".into()))]);
    enviar(&mundo, "termina");
    esperar("se cae", || matches!(mundo.estado(), Estado::Interrumpido(Motivo::Error(_))));
    mundo.cuotas.0.lock().unwrap().insert(Ia::Claude, ahora() / 1000 + 3600);
    mundo.continuar(mundo.hilo, None);
    esperar("la espera", || en_espera(&mundo.estado()));
    mundo.hilos.cerrar();
    let (_base, nuevo, _hilos) = reabrir(&mundo);
    mundo.cuotas.0.lock().unwrap().clear();
    esperar("continúa", || nuevo.registro.mensajes() == [CONTINUA]);
}

#[test]
fn rf_15_el_mensaje_que_atendio_otra_tambien_viaja() {
    let mundo = dos();
    mundo.claude.guion(vec![sesion("s1"), fin()]);
    enviar(&mundo, "uno");
    listo_con(&mundo, 1, 0);
    // Claude se detiene antes de recibirlo.
    mundo.claude.guion(vec![limite_sin_hora()]);
    mundo.codex.guion(vec![sesion("x1"), texto("hecho"), fin()]);
    enviar(&mundo, "dos");
    listo_con(&mundo, 2, 1);
    mundo.hilos.enviar(mundo.hilo, envio("tres")).unwrap();
    listo_con(&mundo, 3, 1);
    let historia = mundo.contexto.armados.lock().unwrap().last().unwrap().historia.concat();
    let dijeron: Vec<_> = historia.iter().filter(|i| !i.dijo.is_empty()).map(|i| (i.quien, i.dijo.as_str())).collect();
    assert_eq!(dijeron, [(None, "dos"), (Some(Ia::Codex), "hecho")]);
}

#[test]
fn rf_20_lo_que_sigue_solo_respeta_el_modo_de_hoy() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    enviar(&mundo, "termina");
    esperar("la espera", || en_espera(&mundo.estado()));
    enviar(&mundo, "y esto");
    mundo.proyectos.modo(Modo::Plan);
    mundo.cuotas.0.lock().unwrap().clear();
    listo_con(&mundo, 3, 0);
    let modos: Vec<Modo> = mundo.claude.registro.recibidos.lock().unwrap().iter().map(|p| p.modo).collect();
    assert_eq!(modos, [Modo::Auto, Modo::Plan, Modo::Plan]);
}

#[test]
fn rf_11_quitada_mientras_se_armaba_el_paquete() {
    let mundo = dos();
    let proyectos = mundo.proyectos.clone();
    *mundo.git.0.lock().unwrap() = Some(Box::new(move || proyectos.ias(vec![Ia::Claude])));
    mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    enviar(&mundo, "termina");
    esperar("lo dice", || matches!(mundo.estado(), Estado::Interrumpido(Motivo::Error(d)) if d.contains("reglas")));
    assert!(mundo.codex.registro.mensajes().is_empty());
}

#[test]
fn rnf_02_una_llave_partida_por_una_pausa_se_tapa_entera() {
    let mundo = Mundo::nuevo();
    let pausa = Llave::default();
    mundo.claude.guion(vec![
        sesion("s1"),
        texto("Mira:\n-----BEGIN PRIVATE KEY-----\nprimera\n"),
        Paso::Espera(pausa.clone()),
        texto("segunda\n-----END PRIVATE KEY-----\nlisto"),
        fin(),
    ]);
    mundo.enviar("muéstrala");
    esperar("en marcha", || mundo.abiertas() == 1);
    thread::sleep(Duration::from_millis(2800));
    pausa.abrir();
    listo_con(&mundo, 1, 0);
    assert!(mundo.contenidos().contains(&Contenido::Texto("Mira:\n[secreto tapado]\nlisto".into())));
}

#[test]
fn rnf_02_ni_el_estado_ni_un_mensaje_retirado_guardan_un_secreto() {
    let mundo = Mundo::nuevo();
    let llave = format!("sk-{}", "a1B2".repeat(10));
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Error(format!("falló con {llave}")))]);
    mundo.enviar("uno");
    esperar("se detiene", || matches!(mundo.estado(), Estado::Interrumpido(Motivo::Error(_))));
    assert_eq!(mundo.estado(), Estado::Interrumpido(Motivo::Error("falló con [secreto tapado]".into())));

    let mundo = Mundo::nuevo();
    mundo.cuotas.0.lock().unwrap().insert(Ia::Claude, ahora() / 1000 + 3600);
    enviar(&mundo, "uno");
    let id = mundo.enviar(&llave).id;
    mundo.hilos.retirar(id).unwrap();
    let guardado: String =
        mundo.base.con(|c| c.query_row("SELECT envio FROM mensajes WHERE id = ?1", [id], |f| f.get(0))).unwrap();
    assert!(!guardado.contains(&llave), "{guardado}");
    // Tampoco en los archivos de la base.
    let archivo: String = mundo.base.con(|c| Ok(c.path().unwrap().to_owned())).unwrap();
    for archivo in [archivo.clone(), format!("{archivo}-wal")] {
        let bytes = std::fs::read(&archivo).unwrap_or_default();
        assert!(!bytes.windows(llave.len()).any(|v| v == llave.as_bytes()), "{archivo}");
    }
}

#[test]
fn rf_14_detener_no_espera_a_que_digan_la_hora() {
    let mundo = Mundo::nuevo();
    mundo.cuotas.1.store(true, Ordering::SeqCst);
    mundo.claude.guion(vec![sesion("s1"), limite_sin_hora()]);
    enviar(&mundo, "termina");
    esperar("en marcha", || mundo.claude.registro.mensajes().len() == 1);
    let inicio = Instant::now();
    mundo.hilos.detener(mundo.hilo).unwrap();
    assert!(inicio.elapsed() < Duration::from_secs(3));
    assert_eq!(mundo.estado(), Estado::Interrumpido(Motivo::Detenido));
}

#[test]
fn rnf_12_un_mensaje_del_corte_anterior_conserva_su_modelo() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![sesion("s1"), Paso::Emite(EventoMotor::Error("se cayó".into()))]);
    mundo.enviar("termina");
    esperar("se cae", || matches!(mundo.estado(), Estado::Interrumpido(Motivo::Error(_))));
    mundo.base.con(|c| c.execute("UPDATE mensajes SET envio = json_remove(envio, '$.ia')", [])).unwrap();
    mundo.continuar(mundo.hilo, None);
    listo_con(&mundo, 2, 0);
    assert_eq!(mundo.claude.registro.recibidos.lock().unwrap()[1].modelo.as_deref(), Some("m1"));
}

#[test]
fn la_cola_no_vuelve_a_probar_a_la_que_se_agoto_despues() {
    let mundo = dos();
    let llave = Llave::default();
    mundo.claude.guion(vec![sesion("s1"), Paso::Espera(llave.clone()), limite(3600)]);
    mundo.enviar("uno");
    esperar("en marcha", || mundo.abiertas() == 1);
    mundo.enviar("dos");
    mundo.enviar("tres");
    llave.abrir();
    listo_con(&mundo, 1, 3);
}

#[test]
fn rf_16_continuar_tras_un_relevo_sigue_con_la_que_trabajaba() {
    let mundo = dos();
    mundo.claude.guion(vec![sesion("s1"), limite(3600)]);
    mundo.codex.guion(vec![sesion("x1"), Paso::Emite(EventoMotor::Error("se cayó".into()))]);
    mundo.enviar("termina");
    esperar("se cae", || matches!(mundo.estado(), Estado::Interrumpido(Motivo::Error(_))));
    mundo.cuotas.0.lock().unwrap().clear();
    mundo.continuar(mundo.hilo, None);
    listo_con(&mundo, 1, 2);
}

#[test]
fn rf_54_cada_ia_recibe_solo_las_lecturas_suyas() {
    let mundo = Mundo::nuevo();
    let sube = |ruta: &str| mundo.contexto.lecturas.lock().unwrap().push((Ia::Claude, ruta.into()));
    mundo.contexto.lecturas.lock().unwrap().push((Ia::Codex, "/ajeno".into()));
    for (i, ruta) in [None, Some("/marca"), None].into_iter().enumerate() {
        ruta.into_iter().for_each(sube);
        mundo.claude.guion(vec![sesion("s1"), fin()]);
        mundo.enviar("sigue");
        listo_con(&mundo, i + 1, 0);
    }
    let recibidos = mundo.claude.registro.recibidos.lock().unwrap();
    let lecturas: Vec<_> = recibidos.iter().map(|p| p.lecturas.clone()).collect();
    assert_eq!(lecturas, [vec![], vec![PathBuf::from("/marca")], vec!["/marca".into()]]);
    // Un archivo nuevo se anuncia una vez.
    let armados = mundo.contexto.armados.lock().unwrap();
    assert_eq!((armados.len(), armados[0].ia, armados[0].sabia.as_deref()), (1, Some(Ia::Claude), Some("[]")));
}

#[test]
fn rf_56_desglose_y_liberar_espacio() {
    let mundo = Mundo::nuevo();
    let (hilo, ia) = (mundo.hilo, Ia::Claude);
    assert_eq!(mundo.hilos.desglose(hilo, ia), Ok(None));
    assert_eq!(mundo.hilos.liberar(hilo, ia), Err(ErrorHilos::NadaQueLiberar));
    let mide = |usados| Paso::Emite(EventoMotor::Contexto { usados, ventana: Some(200_000) });
    mundo.claude.guion(vec![sesion("s1"), texto(&"a".repeat(400)), mide(9_000), fin()]);
    mundo.enviar("hola");
    listo_con(&mundo, 1, 0);
    let d = mundo.hilos.desglose(hilo, ia).unwrap().unwrap();
    assert_eq!((d.usados, d.ventana, d.partes.iter().map(|p| p.tokens).sum()), (9_000, Some(200_000), 9_000_u64));
    assert_eq!((d.partes[0].que, d.partes[0].tokens), (QueOcupa::Mensajes, 101));
    assert_eq!(mundo.hilos.desglose(hilo, Ia::Codex), Ok(None));

    let antes = mundo.hilos.historia(hilo, None, 100).unwrap();
    // Queda listo un instante antes de soltar el hilo.
    esperar("que suelte", || mundo.hilos.liberar(hilo, ia) != Err(ErrorHilos::Ocupado));
    assert_eq!(mundo.hilos.desglose(hilo, ia), Ok(None));
    let despues = mundo.hilos.historia(hilo, None, 100).unwrap();
    assert_eq!(despues[..antes.len()], antes[..], "la conversación no se borra");
    assert_eq!(despues.last().unwrap().contenido, Contenido::EspacioLiberado { ia });
    assert_eq!(mundo.hilos.liberar(hilo, ia), Err(ErrorHilos::NadaQueLiberar));

    // Otra sesión, con lo anterior en un paquete. El doble no lo guarda: solo se sabe el total.
    let llave = Llave::default();
    mundo.claude.guion(vec![sesion("s2"), mide(1_000), Paso::Espera(llave.clone()), fin()]);
    mundo.enviar("sigue");
    esperar("el turno", || mundo.hilos.desglose(hilo, ia).unwrap().is_some());
    assert_eq!(mundo.hilos.liberar(hilo, ia), Err(ErrorHilos::Ocupado));
    llave.abrir();
    listo_con(&mundo, 2, 0);
    assert_eq!(mundo.claude.registro.recibidos.lock().unwrap()[1].sesion_previa, None);
    assert_eq!(mundo.claude.registro.mensajes()[1], con_paquete(1, "sigue"));
    let d = mundo.hilos.desglose(hilo, ia).unwrap().unwrap();
    assert_eq!((d.usados, d.partes), (1_000, vec![]));
}

#[test]
fn rf_64_cada_archivo_dice_que_ia_lo_hizo() {
    let mundo = dos();
    *mundo.permisos.veredicto.lock().unwrap() = Veredicto::Permitir;
    std::fs::write(mundo.carpeta.path().join("viejo.txt"), "x").unwrap();
    mundo.claude.guion(vec![sesion("s1"), Paso::Pide("viejo.txt"), Paso::Pide("plan.md"), Paso::Respuestas, fin()]);
    mundo.enviar("haz el plan");
    listo_con(&mundo, 1, 0);
    mundo.codex.guion(vec![sesion("x1"), Paso::Pide("foto.png"), Paso::Respuestas, limite_sin_hora()]);
    let a_codex = Envio { ia: Some(Ia::Codex), modelo: None, esfuerzo: None, ..envio("haz la foto") };
    mundo.hilos.enviar(mundo.hilo, a_codex).unwrap();
    esperar("codex", || mundo.hilos.resultados(1).unwrap().len() == 2);
    let hechos = || {
        let todos = mundo.hilos.resultados(1).unwrap();
        todos.into_iter().map(|r| (r.ia, r.ruta)).collect::<Vec<_>>()
    };
    // Aunque el turno no haya terminado bien.
    assert_eq!(hechos(), [(Ia::Codex, "foto.png".to_string()), (Ia::Claude, "plan.md".into())]);
    std::fs::remove_file(mundo.carpeta.path().join("plan.md")).unwrap();
    assert_eq!(hechos(), [(Ia::Codex, "foto.png".to_string())]);

    let entorno = mundo.hilos.entorno(mundo.hilo).unwrap();
    assert_eq!((entorno.carpeta.as_path(), entorno.git), (mundo.carpeta.path(), None));
    assert_eq!(mundo.hilos.resultados(99), Err(ErrorHilos::NoExiste));
}

#[test]
fn rf_82_despues_de_revisar_sigue_quien_hacia_el_trabajo() {
    let mundo = dos();
    mundo.claude.guion(vec![sesion("s1"), fin()]);
    mundo.codex.guion(vec![sesion("de-paso"), texto("Falta el total."), fin()]);
    mundo.claude.guion(vec![sesion("s1"), fin()]);
    enviar(&mundo, "haz el pago");
    listo_con(&mundo, 1, 0);
    let quien = Envio { ia: Some(Ia::Codex), modelo: None, esfuerzo: None, ..envio("revisa") };
    mundo.hilos.enviar(mundo.hilo, Envio { modo: Modo::Plan, revisor: Some(Revisor::Codigo), ..quien }).unwrap();
    listo_con(&mundo, 1, 1);
    enviar(&mundo, "corrige");
    listo_con(&mundo, 2, 1);
    assert_eq!(mundo.hilos.principal(1).unwrap().ia, Some(Ia::Claude));
}

#[test]
fn rf_82_el_revisor_no_toca_la_conversacion_de_su_ia() {
    let mundo = dos();
    mundo.claude.guion(vec![sesion("s1"), texto("Hecho."), fin()]);
    mundo.claude.guion(vec![sesion("de-paso"), texto("Falta el total."), fin()]);
    mundo.claude.guion(vec![sesion("s1"), fin()]);
    enviar(&mundo, "haz el pago");
    listo_con(&mundo, 1, 0);
    let revisa = Envio { modo: Modo::Plan, revisor: Some(Revisor::Codigo), ..envio("revisa") };
    mundo.hilos.enviar(mundo.hilo, revisa).unwrap();
    listo_con(&mundo, 2, 0);
    enviar(&mundo, "corrige");
    listo_con(&mundo, 3, 0);

    let recibidos = mundo.claude.registro.recibidos.lock().unwrap();
    assert_eq!((recibidos[1].sesion_previa.clone(), recibidos[1].mensaje.as_str()), (None, "revisa"));
    assert_eq!(recibidos[1].revisor.as_ref().unwrap().cual, Revisor::Codigo);
    // Sigue su conversación, y se le cuenta lo que dijo la revisión.
    assert_eq!(recibidos[2].sesion_previa.as_deref(), Some("s1"));
    assert!(recibidos[2].mensaje.starts_with("PAQUETE") && recibidos[2].revisor.is_none());
}

/// Claude hizo una acción y se quedó sin cuota; Codex tiene un turno en marcha hasta abrir la llave.
fn relevado(mundo: &Mundo) -> Llave {
    let llave = Llave::default();
    let accion = |id: &str, que: &str| Paso::Emite(EventoMotor::AccionInicia { id: id.into(), que: que.into() });
    mundo.claude.guion(vec![
        sesion("c"),
        accion("a", "Bash: npm test"),
        Paso::Emite(EventoMotor::AccionTermina { id: "a".into(), bien: false, salida: "falló el pago".into() }),
        texto("El error está en el pago, ajeno para Codex"),
        limite(3600),
    ]);
    mundo.codex.guion(vec![sesion("x"), Paso::Espera(llave.clone()), fin()]);
    enviar(mundo, "arregla el carrito");
    esperar("Codex", || mundo.codex.registro.mensajes().len() == 1);
    llave
}

#[test]
fn rf_113_la_ia_que_entra_lee_la_conversacion_completa() {
    let mundo = dos();
    let llave = relevado(&mundo);
    assert!(mundo.contexto.armados.lock().unwrap().last().unwrap().puede_leer);
    let leer = |que| mundo.hilos.leer_conversacion(mundo.hilo, None, que).unwrap();
    let todo = leer(Pedazo::Antes(None));
    assert_eq!(
        todo.texto,
        "Turno 1\nPersona dijo: arregla el carrito\nClaude dijo: El error está en el pago, [no]\nClaude hizo:\n- Falló o se negó: Bash: npm test"
    );
    assert_eq!(todo.antes, None, "el turno en marcha es el suyo");
    assert!(leer(Pedazo::Turno(1)).texto.ends_with("Respuesta de «Bash: npm test»: falló el pago"));
    assert_eq!(leer(Pedazo::Turno(2)).texto, "");
    assert!(leer(Pedazo::Buscar("FALLO el".into())).texto.starts_with("Turno 1: …"));
    assert_eq!(leer(Pedazo::Buscar("nada de esto".into())).texto, "");
    let corta = mundo.hilos.leer_conversacion(mundo.hilo, None, Pedazo::Buscar("a".into()));
    assert!(matches!(corta, Err(ErrorDelegar::Invalido(_))));
    llave.abrir();
}

#[test]
fn rf_113_un_ayudante_solo_lee_y_solo_si_otra_ia_empezo() {
    let mundo = dos();
    let sin = contratos::ajustes::Ajustes { ayudantes: false, ..Default::default() };
    nucleo::guardar_ajustes(&mundo.base, &sin).unwrap();
    let llave = relevado(&mundo);
    let hilo = mundo.hilo;
    assert_eq!(*mundo.delegacion.pedidas.lock().unwrap(), [(hilo, Alcance::Leer)], "Claude no tenía nada que leer");
    assert_eq!(mundo.hilos.leer_conversacion(hilo, Some(99), Pedazo::Antes(None)), Err(ErrorDelegar::SinPermiso));
    llave.abrir();
}

#[test]
fn rf_113_se_lee_por_partes_y_el_principal_lee_a_sus_hilos() {
    let mundo = Mundo::nuevo();
    for n in 0..5 {
        mundo.claude.guion(vec![sesion("c"), texto(&format!("{n} {}", "largo ".repeat(3_000))), fin()]);
        mundo.enviar(&format!("mensaje {n}"));
        esperar("acabe", || mundo.cola().is_empty() && mundo.estado() == Estado::Listo);
    }
    let otro = mundo.hilos.abrir(1, crate::ayudantes::nuevo("otro")).unwrap().hilo.id;
    crate::ayudantes::quieto(&mundo, otro);
    esperar("el otro", || mundo.hilos.historia(otro, None, 9).unwrap().iter().any(|e| e.contenido == Contenido::Fin));
    let (mut antes, mut vistos) = (None, Vec::new());
    loop {
        let leido = mundo.hilos.leer_conversacion(mundo.hilo, None, Pedazo::Antes(antes)).unwrap();
        assert!(leido.texto.len() <= 41 * 1024);
        vistos.extend((0..5).rev().filter(|n| leido.texto.contains(&format!("mensaje {n}"))));
        antes = leido.antes;
        if antes.is_none() {
            break;
        }
    }
    assert_eq!(vistos, [4, 3, 2, 1, 0]);
    let suyo = mundo.hilos.leer_conversacion(mundo.hilo, Some(otro), Pedazo::Antes(None)).unwrap();
    assert!(suyo.texto.contains("Persona dijo:"));
    let ajeno = mundo.hilos.leer_conversacion(otro, Some(mundo.hilo), Pedazo::Antes(None));
    assert_eq!(ajeno, Err(ErrorDelegar::SinPermiso));
}
