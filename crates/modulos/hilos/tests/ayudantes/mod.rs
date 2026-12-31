//! Ayudantes, propuestas y reparto: RF-30, RF-37, RF-38 y RF-39.

use crate::comun::*;
use contratos::agentes::{Agente, Ficha, Figura};
use contratos::ajustes::Ajustes;
use contratos::avisos::Aviso;
use contratos::delegacion::*;
use contratos::git::{ClaseLinea, Detalle, Linea};
use contratos::hilos::*;
use contratos::motores::*;
use contratos::permisos::{Modo, Permisos, Veredicto};
use contratos::proyectos::{AbrirHilos, Relevo};
use contratos::reparto::{Eleccion, Empresa, PorQue, Tarea};
use hilos::{ModuloHilos, Servicios};
use nucleo::{Avisos, Base, ahora};
use std::sync::atomic::Ordering;
use std::thread;

fn encargo(titulo: &str, solo_lectura: bool) -> Encargo {
    Encargo {
        nivel: None,
        tarea: Tarea::Implementar,
        titulo: titulo.into(),
        objetivo: "haz tu parte".into(),
        agente: None,
        solo_lectura,
    }
}

pub fn sesion(id: &str) -> Paso {
    Paso::Emite(EventoMotor::Sesion(id.into()))
}

pub fn falla() -> Paso {
    Paso::Emite(EventoMotor::Error("se cayó".into()))
}

/// El chat principal con un turno en marcha hasta abrir la llave.
fn padre(mundo: &Mundo, final_: Paso) -> Llave {
    let llave = Llave::default();
    mundo.claude.guion(vec![sesion("p"), Paso::Espera(llave.clone()), final_]);
    mundo.enviar("reparte el trabajo");
    esperar("el padre", || mundo.abiertas() == 1);
    llave
}

/// Un guion que deja al que lo reciba trabajando.
pub fn ocupado(mundo: &Mundo) -> Llave {
    let llave = Llave::default();
    mundo.claude.guion(vec![sesion("a"), Paso::Espera(llave.clone()), texto("hecho"), fin()]);
    llave
}

pub fn hilo(hilos: &ModuloHilos, id: i64) -> Hilo {
    hilos.todos(1).unwrap().into_iter().find(|h| h.id == id).unwrap()
}

pub fn quieto(mundo: &Mundo, id: i64) {
    esperar("que acabe", || mundo.hilos.cola(id).unwrap().is_empty() && hilo(&mundo.hilos, id).estado == Estado::Listo);
}

pub fn pedido(mundo: &Mundo, n: usize) -> Pedido {
    mundo.claude.registro.recibidos.lock().unwrap()[n].clone()
}

pub fn pedidos(mundo: &Mundo) -> usize {
    mundo.claude.registro.mensajes().len()
}

/// Delega y espera a que la IA lo reciba.
fn delegado(mundo: &Mundo, e: Encargo) -> Delegado {
    let antes = pedidos(mundo);
    let delegado = mundo.hilos.delegar(mundo.hilo, e).unwrap();
    esperar("el ayudante", || pedidos(mundo) > antes);
    delegado
}

fn interrumpido(mundo: &Mundo, id: i64) {
    esperar("que se detenga", || matches!(hilo(&mundo.hilos, id).estado, Estado::Interrumpido(_)));
}

fn ultimo_caso(mundo: &Mundo) -> contratos::reparto::Caso {
    mundo.reparto.0.lock().unwrap().last().unwrap().clone()
}

#[test]
fn rf_37_un_ayudante_no_puede_delegar() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    let _a = ocupado(&mundo);
    let ayudante = delegado(&mundo, encargo("uno", false)).hilo;
    assert_eq!(ayudante.padre, Some(mundo.hilo));
    assert!(pedido(&mundo, 0).ayudantes.is_some() && pedido(&mundo, 1).ayudantes.is_none());
    assert_eq!(*mundo.delegacion.pedidas.lock().unwrap(), [(mundo.hilo, Alcance::Dirigir)]);
    assert_eq!(mundo.hilos.delegar(ayudante.id, encargo("nieto", true)), Err(ErrorDelegar::SinPermiso));
    assert_eq!(mundo.hilos.abrir_hilos(ayudante.id, vec![parte("a")]), Err(ErrorDelegar::SinPermiso));
}

#[test]
fn rf_37_un_hilo_propio_delega_pero_no_propone() {
    let mundo = Mundo::nuevo();
    let llave = ocupado(&mundo);
    let propio = mundo.hilos.abrir(1, nuevo("propio")).unwrap().hilo;
    esperar("en marcha", || mundo.abiertas() == 1);
    assert_eq!(*mundo.delegacion.pedidas.lock().unwrap(), [(propio.id, Alcance::Delegar)]);
    assert_eq!(mundo.hilos.abrir_hilos(propio.id, vec![parte("a")]), Err(ErrorDelegar::SinPermiso));
    llave.abrir();
}

#[test]
fn rf_37_sin_turno_en_marcha_no_delega() {
    let mundo = Mundo::nuevo();
    assert_eq!(mundo.hilos.delegar(mundo.hilo, encargo("uno", true)), Err(ErrorDelegar::SinPermiso));
    assert_eq!(mundo.hilos.delegar(99, encargo("uno", true)), Err(ErrorDelegar::NoExiste));
    let _padre = padre(&mundo, fin());
    let vacio = Encargo { objetivo: "  ".into(), ..encargo("uno", true) };
    assert!(matches!(mundo.hilos.delegar(mundo.hilo, vacio), Err(ErrorDelegar::Invalido(_))));
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 1);
}

#[test]
fn rf_37_no_tiene_mas_libertad_que_el_padre() {
    use Modo::*;
    // Turno del padre, proyecto al delegar, solo lectura, modo del ayudante.
    for (del_padre, del_proyecto, solo_lectura, esperado) in [
        (Auto, Auto, false, Auto),
        (Auto, Auto, true, Plan),
        (Preguntar, Auto, false, Preguntar),
        (Auto, Preguntar, false, Preguntar),
        (Plan, Auto, false, Plan),
        (Auto, Plan, false, Plan),
    ] {
        let mundo = Mundo::nuevo();
        mundo.claude.guion(vec![sesion("p"), Paso::Espera(Llave::default()), fin()]);
        mundo.hilos.enviar(mundo.hilo, Envio { modo: del_padre, ..envio("reparte") }).unwrap();
        esperar("el padre", || mundo.abiertas() == 1);
        mundo.proyectos.modo(del_proyecto);
        let _a = ocupado(&mundo);
        let ayudante = delegado(&mundo, encargo("uno", solo_lectura)).hilo;
        let recibido = pedido(&mundo, 1);
        assert_eq!(recibido.modo, esperado, "{del_padre:?} {del_proyecto:?} {solo_lectura}");
        // En Plan mira la carpeta del padre; si no, tiene la suya.
        assert_eq!(ayudante.copia.is_none(), esperado == Plan);
        assert_eq!(recibido.carpeta == pedido(&mundo, 0).carpeta, esperado == Plan);
    }
}

#[test]
fn rf_37_si_el_padre_baja_de_modo_el_ayudante_tambien() {
    let mundo = Mundo::nuevo();
    let acaba = padre(&mundo, fin());
    mundo.claude.guion(vec![sesion("a1"), fin()]);
    let propio = delegado(&mundo, encargo("escribe", false)).hilo;
    quieto(&mundo, propio.id);
    mundo.claude.guion(vec![sesion("a2"), fin()]);
    let mirando = delegado(&mundo, encargo("mira", true)).hilo;
    quieto(&mundo, mirando.id);
    acaba.abrir();
    mundo.esperar_estado(Estado::Listo);
    let ultimo = |mundo: &Mundo| pedido(mundo, pedidos(mundo) - 1).modo;

    // El que mira la carpeta del padre no escribe en ella ni si la persona lo pide.
    mundo.hilos.enviar(mirando.id, envio("ahora escribe")).unwrap();
    quieto(&mundo, mirando.id);
    assert_eq!(ultimo(&mundo), Modo::Plan);

    let antes = pedidos(&mundo);
    mundo.hilos.enviar(mundo.hilo, Envio { modo: Modo::Preguntar, ..envio("con cuidado") }).unwrap();
    esperar("el padre", || pedidos(&mundo) == antes + 1 && mundo.estado() == Estado::Listo);
    mundo.hilos.enviar(propio.id, envio("sigue")).unwrap();
    quieto(&mundo, propio.id);
    assert_eq!(ultimo(&mundo), Modo::Preguntar);

    // Y al continuar tras un fallo, el proyecto de ahora.
    mundo.claude.guion(vec![falla()]);
    mundo.hilos.enviar(propio.id, envio("otra vez")).unwrap();
    interrumpido(&mundo, propio.id);
    mundo.proyectos.modo(Modo::Plan);
    let antes = pedidos(&mundo);
    mundo.continuar(propio.id, None);
    quieto(&mundo, propio.id);
    assert_eq!(pedido(&mundo, antes).modo, Modo::Plan);
}

#[test]
fn rf_37_el_cuarto_se_rechaza_con_su_motivo() {
    let mundo = Mundo::nuevo();
    nucleo::guardar_ajustes(&mundo.base, &Ajustes { hilos_a_la_vez: 1, ..Ajustes::default() }).unwrap();
    let _padre = padre(&mundo, fin());
    let llaves: Vec<Llave> = (0..3).map(|_| ocupado(&mundo)).collect();
    let salen: Vec<_> = thread::scope(|s| {
        let pide: Vec<_> = (0..6).map(|_| s.spawn(|| mundo.hilos.delegar(mundo.hilo, encargo("a", true)))).collect();
        pide.into_iter().map(|p| p.join().unwrap()).collect()
    });
    assert_eq!(salen.iter().filter(|r| r.is_ok()).count(), 3, "{salen:?}");
    assert_eq!(salen.iter().filter(|r| **r == Err(ErrorDelegar::TopeAlcanzado)).count(), 3);
    // Los tres trabajan junto a su padre aunque solo haya un lugar para los hilos.
    esperar("los tres", || mundo.abiertas() == 4);
    llaves.iter().for_each(Llave::abrir);
    for d in salen.into_iter().flatten() {
        quieto(&mundo, d.hilo.id);
    }
    assert!(mundo.hilos.delegar(mundo.hilo, encargo("otro", true)).is_ok());
}

#[test]
fn rf_37_uno_tras_otro_tambien_tienen_tope() {
    let mundo = Mundo::nuevo();
    let llave = padre(&mundo, fin());
    for _ in 0..9 {
        quieto(&mundo, delegado(&mundo, encargo("otro", true)).hilo.id);
    }
    let de_mas = mundo.hilos.delegar(mundo.hilo, encargo("otro", true));
    assert!(matches!(de_mas, Err(ErrorDelegar::Fallo(m)) if m.contains("en este turno")));
    llave.abrir();
}

#[test]
fn rf_37_el_encargo_sale_sin_secretos_y_no_se_hace_pasar_por_la_persona() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    mundo.proyectos.ias(vec![Ia::Claude, Ia::Codex]);
    let limite = EventoMotor::Limite { reinicio: Some(ahora() / 1000 + 3600), detalle: "límite".into() };
    mundo.claude.guion(vec![sesion("a"), Paso::Emite(limite)]);
    let secreto = format!("usa ghp_{}", "a1B2".repeat(9));
    let hijo = delegado(&mundo, Encargo { objetivo: secreto.clone(), ..encargo("uno", true) }).hilo;
    assert!(pedido(&mundo, 1).mensaje.starts_with("usa ") && !pedido(&mundo, 1).mensaje.contains(&secreto));
    quieto(&mundo, hijo.id);
    let relevo = mundo.codex.registro.mensajes().pop().unwrap();
    assert!(relevo.contains("Lo que pidió la IA que te llamó:") && !relevo.contains(&secreto), "{relevo}");
}

#[test]
fn rf_37_dos_nunca_escriben_en_la_misma_copia() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    let (_a, _b) = (ocupado(&mundo), ocupado(&mundo));
    let uno = delegado(&mundo, encargo("igual", false)).hilo;
    let otro = delegado(&mundo, encargo("igual", false)).hilo;
    assert!(uno.copia.is_some() && uno.copia != otro.copia);
    // Nacen de la carpeta de quien los pidió, y se les pide guardar su trabajo.
    assert_eq!(*mundo.git.2.lock().unwrap(), [mundo.carpeta.path(), mundo.carpeta.path()]);
    assert!(pedido(&mundo, 1).mensaje.contains("commit"));
    assert_eq!(mundo.hilos.de_copia(1, &uno.copia.unwrap()), Err(ErrorHilos::EsAyudante));
}

#[test]
fn rf_37_el_ayudante_de_un_hilo_propio_parte_de_su_copia() {
    let mundo = Mundo::nuevo();
    let llave = ocupado(&mundo);
    let propio = mundo.hilos.abrir(1, nuevo("propio")).unwrap().hilo;
    esperar("en marcha", || mundo.abiertas() == 1);
    let (_a, _b) = (ocupado(&mundo), ocupado(&mundo));
    let ayudante = mundo.hilos.delegar(propio.id, encargo("parte", false)).unwrap();
    assert_eq!(ayudante.sin_guardar, 2);
    assert_eq!(mundo.git.2.lock().unwrap()[1], propio.copia.clone().unwrap());
    let mirando = mundo.hilos.delegar(propio.id, encargo("mira", true)).unwrap();
    assert_eq!((mirando.hilo.copia.clone(), mirando.sin_guardar), (propio.copia.clone(), 0));
    // La copia compartida sigue siendo del padre.
    assert_eq!(mundo.hilos.de_copia(1, &propio.copia.unwrap()).unwrap().id, propio.id);
    llave.abrir();
}

#[test]
fn rf_37_solo_ve_a_sus_ayudantes() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    let acaba = ocupado(&mundo);
    let d = delegado(&mundo, encargo("uno", false));
    let (id, copia) = (d.hilo.id, d.hilo.copia.unwrap());
    assert_eq!(mundo.hilos.estado(mundo.hilo, id).unwrap().id, id);
    for (quien, a_quien) in [(id, id), (id, mundo.hilo), (99, id), (mundo.hilo, mundo.hilo), (mundo.hilo, 99)] {
        assert_eq!(mundo.hilos.estado(quien, a_quien), Err(ErrorDelegar::NoExiste));
        assert_eq!(mundo.hilos.resultado(quien, a_quien), Err(ErrorDelegar::NoExiste));
    }
    assert_eq!(mundo.hilos.resultado(mundo.hilo, id), Err(ErrorDelegar::AunTrabaja));
    std::fs::write(copia.join("nuevo.rs"), "x").unwrap();
    let sucio = contratos::git::EstadoGit { rama: Some("hilo/uno".into()), total: 1, ..Default::default() };
    *mundo.git.3.lock().unwrap() = Some(sucio);
    acaba.abrir();
    quieto(&mundo, id);
    let resumen = mundo.hilos.resultado(mundo.hilo, id).unwrap();
    assert!(resumen.texto.starts_with("hecho") && resumen.texto.contains("sin commit"), "{}", resumen.texto);
    assert_eq!((resumen.archivos, resumen.rama.as_deref()), (vec!["nuevo.rs".to_string()], Some("hilo/uno")));

    mundo.claude.guion(vec![falla()]);
    mundo.hilos.enviar(id, envio("más")).unwrap();
    interrumpido(&mundo, id);
    assert!(matches!(mundo.hilos.resultado(mundo.hilo, id), Err(ErrorDelegar::Detenido(m)) if m.contains("se cayó")));
}

#[test]
fn rf_37_el_padre_lo_anota_y_la_lista_lo_muestra() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    let _a = ocupado(&mundo);
    let d = delegado(&mundo, encargo("uno", true));
    let anotado = Contenido::Ayudante {
        hilo: d.hilo.id,
        titulo: "uno".into(),
        tarea: Tarea::Implementar,
        por_que: d.por_que.clone(),
    };
    assert!(mundo.contenidos().contains(&anotado));
    assert_eq!((d.ia, d.por_que.as_str()), (Some(Ia::Claude), "El código lo escribe Claude; sin cuota, Codex"));
    assert_eq!(d.modelo.as_deref(), Some("opus"));
    let en_lista = hilo(&mundo.hilos, d.hilo.id);
    assert_eq!((en_lista.padre, en_lista.titulo.as_deref()), (Some(mundo.hilo), Some("uno")));
    assert_eq!(mundo.hilos.principal(1).unwrap().id, mundo.hilo);
}

#[test]
fn rf_37_consejos_son_las_reglas_que_no_eligen() {
    let mundo = Mundo::nuevo();
    assert_eq!(mundo.hilos.consejos(mundo.hilo).len(), 3);
    mundo.proyectos.0.lock().unwrap().reglas.reparto.iter_mut().for_each(|r| r.encendida = false);
    assert!(mundo.hilos.consejos(mundo.hilo).is_empty() && mundo.hilos.consejos(99).is_empty());
}

#[test]
fn una_cli_que_no_informa_sus_modelos_no_se_pregunta_en_cada_turno() {
    let mundo = Mundo::nuevo();
    mundo.claude.registro.sin_modelos.store(true, Ordering::SeqCst);
    let con_tarea = Envio { modelo: None, esfuerzo: None, tarea: Some(Tarea::Implementar), ..envio("implementa") };
    for turno in 1..=3 {
        mundo.hilos.enviar(mundo.hilo, con_tarea.clone()).unwrap();
        esperar("el turno", || pedidos(&mundo) == turno && mundo.estado() == Estado::Listo);
    }
    assert_eq!(mundo.claude.registro.modelos.load(Ordering::SeqCst), 1);
}

#[test]
fn rf_38_el_turno_reparte_con_datos_reales() {
    let mundo = Mundo::nuevo();
    let propio = Envio { modelo: None, esfuerzo: None, tarea: Some(Tarea::Implementar), ..envio("implementa") };
    mundo.hilos.enviar(mundo.hilo, propio.clone()).unwrap();
    esperar("uno", || pedidos(&mundo) == 1 && mundo.estado() == Estado::Listo);
    mundo.hilos.enviar(mundo.hilo, propio).unwrap();
    esperar("dos", || pedidos(&mundo) == 2 && mundo.estado() == Estado::Listo);
    let caso = ultimo_caso(&mundo);
    assert_eq!((caso.tarea, caso.gastado.as_slice()), (Some(Tarea::Implementar), &[(Ia::Claude, 70)][..]));
    assert_eq!((caso.reglas.len(), caso.construyo), (7, None));
    assert_eq!(caso.modelos[0].0, Ia::Claude);
    // La lista de modelos se pregunta una sola vez.
    assert_eq!(mundo.claude.registro.modelos.load(Ordering::SeqCst), 1);
    assert_eq!(pedido(&mundo, 0).modelo.as_deref(), Some("opus"));
    let regla = Some("El código lo escribe Claude; sin cuota, Codex".to_string());
    assert!(mundo.contenidos().iter().any(|c| matches!(c, Contenido::Inicio { regla: r, .. } if *r == regla)));

    // Lo que elige la persona gana.
    mundo.hilos.enviar(mundo.hilo, Envio { tarea: Some(Tarea::Implementar), ..envio("con m1") }).unwrap();
    esperar("tres", || pedidos(&mundo) == 3 && mundo.estado() == Estado::Listo);
    assert_eq!(pedido(&mundo, 2).modelo.as_deref(), Some("m1"));
}

#[test]
fn rf_38_un_reintento_no_pide_ia_por_su_cuenta_ni_vuelve_a_la_primera() {
    let mundo = Mundo::nuevo();
    mundo.proyectos.ias(vec![Ia::Codex, Ia::Claude]);
    mundo.proyectos.relevo(Relevo { volver: true, ..Relevo::default() });
    mundo.claude.guion(vec![sesion("s1"), falla()]);
    let pide = Envio { modelo: None, esfuerzo: None, tarea: Some(Tarea::Implementar), ..envio("implementa") };
    mundo.hilos.enviar(mundo.hilo, pide).unwrap();
    esperar("falla", || matches!(mundo.estado(), Estado::Interrumpido(_)));
    // La persona la eligió de verdad: la IA aún no lo tenía.
    assert_eq!((ultimo_caso(&mundo).pedida, ultimo_caso(&mundo).relevo.volver), (Some(Ia::Claude), true));
    mundo.continuar(mundo.hilo, None);
    esperar("sigue", || pedidos(&mundo) == 2 && mundo.estado() == Estado::Listo);
    let caso = ultimo_caso(&mundo);
    assert_eq!((caso.pedida, caso.actual, caso.relevo.volver), (None, Some(Ia::Claude), false));
    // Sigue la misma, con el modelo de su regla.
    assert_eq!(pedido(&mundo, 1).modelo.as_deref(), Some("opus"));
}

#[test]
fn rf_38_tras_un_limite_en_el_primer_turno_queda_el_nudo() {
    let mundo = Mundo::nuevo();
    mundo.proyectos.ias(vec![Ia::Claude, Ia::Codex]);
    let limite = EventoMotor::Limite { reinicio: Some(ahora() / 1000 + 3600), detalle: "límite".into() };
    mundo.claude.guion(vec![sesion("s1"), Paso::Emite(limite)]);
    let pide = Envio { ia: None, tarea: Some(Tarea::Implementar), ..envio("implementa") };
    mundo.hilos.enviar(mundo.hilo, pide).unwrap();
    esperar("releva", || mundo.codex.registro.mensajes().len() == 1 && mundo.estado() == Estado::Listo);
    assert_eq!(ultimo_caso(&mundo).actual, Some(Ia::Claude));
    let nudo = Contenido::Relevo { de: Ia::Claude, a: Ia::Codex, por_que: PorQue::SinCuota };
    assert!(mundo.contenidos().contains(&nudo));
}

#[test]
fn rf_38_revisar_dice_quien_construyo() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    let _a = ocupado(&mundo);
    delegado(&mundo, Encargo { tarea: Tarea::Revisar, ..encargo("revisa", true) });
    let casos = mundo.reparto.0.lock().unwrap().clone();
    let revisa: Vec<_> = casos.iter().filter(|c| c.tarea == Some(Tarea::Revisar)).collect();
    assert!(!revisa.is_empty() && revisa.iter().all(|c| c.construyo == Some(Empresa::Anthropic)));
}

#[test]
fn rf_38_ensayar_no_envia_nada() {
    let mundo = Mundo::nuevo();
    let eleccion = mundo.hilos.ensayar(1, Tarea::Diseno, None).unwrap();
    assert!(matches!(eleccion, Eleccion::Trabaja { ia: Ia::Claude, regla: Some(_), .. }), "{eleccion:?}");
    assert_eq!(mundo.hilos.ensayar(99, Tarea::Diseno, None), Err(ErrorHilos::NoExiste));
    assert!(mundo.contenidos().is_empty() && mundo.cola().is_empty() && pedidos(&mundo) == 0);
}

#[test]
fn rf_39_detenerlo_no_deja_procesos() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    let _a = ocupado(&mundo);
    let id = delegado(&mundo, encargo("uno", false)).hilo.id;
    esperar("los dos", || mundo.abiertas() == 2);
    mundo.hilos.detener(id).unwrap();
    assert_eq!(mundo.abiertas(), 1);
    assert_eq!(hilo(&mundo.hilos, id).estado, Estado::Interrumpido(Motivo::Detenido));
    assert_eq!(mundo.estado(), Estado::Trabajando);
}

#[test]
fn rf_39_cambiar_su_ia_deja_un_nudo() {
    let mundo = Mundo::nuevo();
    mundo.proyectos.ias(vec![Ia::Claude, Ia::Codex]);
    let _padre = padre(&mundo, fin());
    let _a = ocupado(&mundo);
    let id = delegado(&mundo, encargo("uno", false)).hilo.id;
    mundo.hilos.detener(id).unwrap();
    mundo.continuar(id, Some(Ia::Codex));
    quieto(&mundo, id);
    let eventos = mundo.hilos.historia(id, None, 100).unwrap();
    let nudo = Contenido::Relevo { de: Ia::Claude, a: Ia::Codex, por_que: PorQue::APeticion };
    assert!(eventos.iter().any(|e| e.contenido == nudo), "{eventos:?}");
}

#[test]
fn detener_al_padre_detiene_a_sus_ayudantes() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    let (_a, _b) = (ocupado(&mundo), ocupado(&mundo));
    let uno = delegado(&mundo, encargo("uno", false)).hilo.id;
    let dos = delegado(&mundo, encargo("dos", true)).hilo.id;
    mundo.hilos.detener(mundo.hilo).unwrap();
    assert_eq!(mundo.abiertas(), 0);
    for id in [uno, dos] {
        assert_eq!(hilo(&mundo.hilos, id).estado, Estado::Interrumpido(Motivo::Detenido));
    }
}

#[test]
fn detener_al_padre_tambien_cuando_falla_y_no_cuando_termina_bien() {
    for (final_, sigue) in [(falla(), false), (Paso::Panico, false), (fin(), true)] {
        let mundo = Mundo::nuevo();
        let acaba = padre(&mundo, final_);
        let a = ocupado(&mundo);
        let id = delegado(&mundo, encargo("uno", false)).hilo.id;
        acaba.abrir();
        if sigue {
            mundo.esperar_estado(Estado::Listo);
            assert_eq!(hilo(&mundo.hilos, id).estado, Estado::Trabajando);
            // Con el padre quieto, detenerlo también detiene a los que siguen.
            mundo.hilos.detener(mundo.hilo).unwrap();
            assert_eq!(hilo(&mundo.hilos, id).estado, Estado::Interrumpido(Motivo::Detenido));
            assert_eq!(mundo.hilos.detener(mundo.hilo), Err(ErrorHilos::SinTurno));
        } else {
            interrumpido(&mundo, id);
        }
        esperar("sin procesos", || mundo.abiertas() == 0);
        a.abrir();
    }
}

#[test]
fn rf_37_no_se_borra_ni_archiva_un_padre_con_ayudantes_trabajando() {
    let mundo = Mundo::nuevo();
    mundo.claude.guion(vec![sesion("p"), texto("ok"), fin()]);
    let propio = mundo.hilos.abrir(1, nuevo("propio")).unwrap().hilo;
    quieto(&mundo, propio.id);
    let sigue = Llave::default();
    mundo.claude.guion(vec![sesion("p2"), Paso::Espera(sigue.clone()), fin()]);
    mundo.hilos.enviar(propio.id, envio("reparte")).unwrap();
    esperar("el padre", || mundo.abiertas() == 1);
    let acaba = ocupado(&mundo);
    let escribe = mundo.hilos.delegar(propio.id, encargo("escribe", false)).unwrap().hilo;
    esperar("el ayudante", || mundo.abiertas() == 2);
    sigue.abrir();
    quieto(&mundo, propio.id);

    assert_eq!(mundo.hilos.archivar(propio.id), Err(ErrorHilos::Ocupado));
    assert_eq!(mundo.hilos.borrar(propio.id), Err(ErrorHilos::Ocupado));
    assert_eq!(mundo.hilos.terminar(escribe.id), Err(ErrorHilos::EsAyudante));
    acaba.abrir();
    quieto(&mundo, escribe.id);
    assert_eq!(mundo.hilos.terminar(escribe.id), Err(ErrorHilos::EsAyudante));
    mundo.hilos.borrar(escribe.id).unwrap();
    mundo.hilos.restaurar(escribe.id).unwrap();
    mundo.hilos.borrar(propio.id).unwrap();
}

#[test]
fn rf_37_nadie_mueve_la_carpeta_compartida() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    mundo.claude.guion(vec![sesion("a"), fin()]);
    let mira = delegado(&mundo, encargo("mira", true)).hilo;
    quieto(&mundo, mira.id);
    assert_eq!(mundo.hilos.borrar(mira.id), Err(ErrorHilos::EsAyudante));
    assert_eq!(mundo.hilos.terminar(mira.id), Err(ErrorHilos::EsAyudante));
    mundo.hilos.archivar(mira.id).unwrap();
    assert_eq!(mundo.hilos.vaciar(mira.id), Err(ErrorHilos::FueraDePapelera));
}

#[test]
fn la_llave_se_cierra_por_cada_via_de_salida() {
    let cerrada = |mundo: &Mundo| {
        esperar("la llave", || mundo.delegacion.abiertas.lock().unwrap().is_empty());
        assert_eq!(mundo.delegacion.pedidas.lock().unwrap().len(), 1);
    };
    for ultimo in [fin(), falla(), Paso::Panico] {
        let mundo = Mundo::nuevo();
        let acaba = padre(&mundo, ultimo);
        assert_eq!(mundo.delegacion.abiertas.lock().unwrap().len(), 1);
        acaba.abrir();
        cerrada(&mundo);
    }
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    mundo.hilos.detener(mundo.hilo).unwrap();
    cerrada(&mundo);
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    mundo.hilos.cerrar();
    cerrada(&mundo);
    let mundo = Mundo::nuevo();
    mundo.claude.falla_al_iniciar(ErrorMotor::SinSesion);
    mundo.enviar("hola");
    esperar("falla", || mundo.estado() == Estado::Interrumpido(Motivo::SinSesion));
    cerrada(&mundo);
}

#[test]
fn rnf_06_apagado_no_arranca_nada() {
    let mundo = Mundo::nuevo();
    nucleo::guardar_ajustes(&mundo.base, &Ajustes { ayudantes: false, ..Ajustes::default() }).unwrap();
    let acaba = padre(&mundo, fin());
    assert!(pedido(&mundo, 0).ayudantes.is_none() && mundo.delegacion.pedidas.lock().unwrap().is_empty());
    assert_eq!(mundo.hilos.delegar(mundo.hilo, encargo("uno", true)), Err(ErrorDelegar::SinPermiso));
    assert_eq!(mundo.hilos.abrir_hilos(mundo.hilo, vec![parte("a")]), Err(ErrorDelegar::SinPermiso));
    acaba.abrir();
    mundo.esperar_estado(Estado::Listo);
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 1);
}

#[test]
fn rnf_06_sin_llave_el_turno_sigue() {
    let mundo = Mundo::nuevo();
    mundo.delegacion.apagada.store(true, Ordering::SeqCst);
    mundo.enviar("hola");
    esperar("acaba", || pedidos(&mundo) == 1 && mundo.estado() == Estado::Listo);
    assert!(pedido(&mundo, 0).ayudantes.is_none());
}

#[test]
fn el_permiso_de_un_ayudante_queda_pendiente_con_su_hilo() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    mundo.claude.guion(vec![sesion("a"), Paso::Pide("x.txt"), Paso::Respuestas, fin()]);
    let id = delegado(&mundo, encargo("uno", false)).hilo.id;
    esperar("pregunta", || hilo(&mundo.hilos, id).estado == Estado::EsperaPermiso);
    let pendientes = mundo.permisos.pendientes().unwrap();
    assert_eq!(pendientes.iter().map(|s| s.hilo).collect::<Vec<_>>(), [id]);
    mundo.resolver(1, true);
    quieto(&mundo, id);
}

pub fn parte(titulo: &str) -> Parte {
    Parte {
        titulo: titulo.into(),
        objetivo: "haz esto".into(),
        tarea: Tarea::Implementar,
        archivos: vec![],
        nivel: None,
        despues_de: vec![],
    }
}

pub fn nuevo(titulo: &str) -> Nuevo {
    Nuevo {
        agente: None,
        ciego: false,
        ensaya: None,
        despues_de: Vec::new(),
        pull: None,
        desde: None,
        repositorio: None,
        titulo: titulo.into(),
        envio: envio("haz esto"),
    }
}

/// Deja una propuesta en el principal y dice su número.
fn propuesta(mundo: &Mundo) -> i64 {
    *mundo.permisos.veredicto.lock().unwrap() = Veredicto::Permitir;
    mundo.hilos.abrir_hilos(mundo.hilo, vec![parte("uno"), parte("dos")]).unwrap();
    let eventos = mundo.hilos.historia(mundo.hilo, None, 100).unwrap();
    eventos.iter().rfind(|e| matches!(e.contenido, Contenido::Propuesta(_))).unwrap().numero
}

fn abiertas(hilos: &ModuloHilos, principal: i64) -> usize {
    let eventos = hilos.historia(principal, None, 100).unwrap();
    eventos.iter().filter(|e| matches!(e.contenido, Contenido::PropuestaAbierta { .. })).count()
}

#[test]
fn rf_30_proponer_no_abre_nada() {
    let mundo = Mundo::nuevo();
    propuesta(&mundo);
    assert_eq!(mundo.contenidos(), [Contenido::Propuesta(vec![parte("uno"), parte("dos")])]);
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 1);
    assert!(pedidos(&mundo) == 0 && !mundo.carpeta.path().join("Malacate").exists());
    assert!(matches!(mundo.hilos.abrir_hilos(mundo.hilo, vec![]), Err(ErrorDelegar::Invalido(_))));
    assert!(matches!(mundo.hilos.abrir_hilos(mundo.hilo, vec![parte(" ")]), Err(ErrorDelegar::Invalido(_))));
}

#[test]
fn rf_30_una_propuesta_se_abre_una_sola_vez() {
    let mundo = Mundo::nuevo();
    let numero = propuesta(&mundo);
    let abrir = |hilos: &ModuloHilos| hilos.abrir_propuesta(mundo.hilo, numero, vec![nuevo("uno"), nuevo("dos")]);
    let salen: Vec<_> = thread::scope(|s| {
        let dos: Vec<_> = (0..2).map(|_| s.spawn(|| abrir(&mundo.hilos))).collect();
        dos.into_iter().map(|p| p.join().unwrap()).collect()
    });
    let abiertos: Vec<usize> = salen.iter().flatten().map(|a| a.abiertos.len()).collect();
    assert_eq!(abiertos, [2], "{salen:?}");
    assert!(salen.iter().any(|r| r == &Err(ErrorHilos::YaAbierta)));
    assert_eq!((mundo.hilos.todos(1).unwrap().len(), abiertas(&mundo.hilos, mundo.hilo)), (3, 1));
    for h in mundo.hilos.todos(1).unwrap().into_iter().skip(1) {
        quieto(&mundo, h.id);
    }

    let (_, hilos) = reabrir(&mundo);
    assert_eq!(abrir(&hilos), Err(ErrorHilos::YaAbierta));
    assert_eq!((hilos.todos(1).unwrap().len(), abiertas(&hilos, mundo.hilo)), (3, 1));
}

#[test]
fn rf_30_si_no_se_abre_ninguna_se_puede_reintentar() {
    let mundo = Mundo::nuevo();
    let numero = propuesta(&mundo);
    let abrir = |partes| mundo.hilos.abrir_propuesta(mundo.hilo, numero, partes);
    assert_eq!(abrir(vec![]), Err(ErrorHilos::TextoVacio));
    let mala = abrir(vec![nuevo(" ")]).unwrap();
    assert_eq!((mala.abiertos.len(), mala.fallas), (0, vec![(" ".to_string(), ErrorHilos::TextoVacio)]));
    let mixta = abrir(vec![nuevo(" "), nuevo("bien")]).unwrap();
    assert_eq!((mixta.abiertos.len(), mixta.fallas.len()), (1, 1));
    assert_eq!(abrir(vec![nuevo("bien")]), Err(ErrorHilos::YaAbierta));
    // Solo una propuesta de ese hilo se abre.
    let otra = mundo.hilos.abrir_propuesta(mundo.hilo, numero + 100, vec![nuevo("x")]);
    assert_eq!(otra, Err(ErrorHilos::NoExiste));
    let ajeno = mixta.abiertos[0].hilo.id;
    assert_eq!(mundo.hilos.abrir_propuesta(ajeno, numero, vec![nuevo("x")]), Err(ErrorHilos::NoExiste));
}

#[test]
fn rf_30_cerrada_a_medias_ni_se_bloquea_ni_se_repite() {
    let mundo = Mundo::nuevo();
    let sin_abrir = propuesta(&mundo);
    let empezada = propuesta(&mundo);
    let abrir = |hilos: &ModuloHilos, n| hilos.abrir_propuesta(mundo.hilo, n, vec![nuevo("uno")]);
    abrir(&mundo.hilos, empezada).unwrap();
    quieto(&mundo, mundo.hilos.todos(1).unwrap()[1].id);
    // La app muere con las dos reclamadas y sin haber dicho cómo acabaron.
    mundo
        .base
        .con(|c| {
            c.execute("INSERT INTO propuestas (evento) VALUES (?1)", [sin_abrir])?;
            c.execute("DELETE FROM eventos WHERE contenido LIKE '%PropuestaAbierta%'", [])
        })
        .unwrap();
    let (_, hilos) = reabrir(&mundo);
    // La que ya tiene un hilo queda abierta y se dice; la que no, se puede abrir.
    assert_eq!(abiertas(&hilos, mundo.hilo), 1);
    assert_eq!(abrir(&hilos, empezada), Err(ErrorHilos::YaAbierta));
    assert_eq!(abrir(&hilos, sin_abrir).unwrap().abiertos.len(), 1);
}

fn reabrir(mundo: &Mundo) -> (Base, ModuloHilos) {
    let archivo = mundo.carpeta.path().join("copia.db");
    mundo.base.con(|c| c.execute("VACUUM INTO ?1", [archivo.to_str().unwrap()])).unwrap();
    let base = Base::abrir(&archivo).unwrap();
    let servicios = Servicios { motores: vec![motor(Ia::Claude, &base)], ..mundo.servicios.clone() };
    let hilos = ModuloHilos::abrir(base.clone(), Avisos::default(), servicios).unwrap();
    (base, hilos)
}

#[test]
fn rf_37_al_reabrir_un_ayudante_a_medias_queda_interrumpido() {
    let mundo = Mundo::nuevo();
    let _padre = padre(&mundo, fin());
    let _a = ocupado(&mundo);
    let id = delegado(&mundo, encargo("uno", false)).hilo.id;
    let (_, hilos) = reabrir(&mundo);
    assert_eq!(hilo(&hilos, id).estado, Estado::Interrumpido(Motivo::AppCerrada));
    assert_eq!(hilo(&hilos, id).padre, Some(mundo.hilo));
}

#[test]
fn rf_52_un_recuerdo_queda_propuesto_con_su_ia_y_su_hilo() {
    let mundo = Mundo::nuevo();
    let avisos = mundo.avisos.escuchar();
    assert_eq!(mundo.hilos.recordar(mundo.hilo, "antes de trabajar"), Err(ErrorDelegar::SinPermiso));
    let _padre = padre(&mundo, fin());
    mundo.hilos.recordar(mundo.hilo, "Montos en centavos").unwrap();
    let propuestos = mundo.contexto.propuestos.lock().unwrap().clone();
    assert_eq!(propuestos, [(mundo.hilo, Ia::Claude, "Montos en centavos".into())]);
    assert!(avisos.try_iter().any(|a| a == Aviso::Recuerdo { proyecto: 1 }));
    let otra_vez = mundo.hilos.recordar(mundo.hilo, "Montos en centavos");
    assert!(matches!(otra_vez, Err(ErrorDelegar::Invalido(_))));
}

/// «Revisor», solo lectura. Con otra tarea que la que pide el encargo, para ver cuál vale.
fn agente(ia: Option<Ia>) -> Agente {
    let ficha = Ficha {
        nombre: "Revisor".into(),
        figura: Figura::Hexagono,
        instrucciones: "Busca errores graves.".into(),
        tarea: Tarea::Revisar,
        modo: Modo::Plan,
        ia,
    };
    Agente { id: 5, proyecto: 1, ficha, encendido: true }
}

#[test]
fn rf_51_el_mismo_agente_trabaja_con_las_tres() {
    let mundo = Mundo::nuevo();
    mundo.proyectos.0.lock().unwrap().reglas.ias = vec![Ia::Claude, Ia::Codex];
    *mundo.agentes.0.lock().unwrap() = vec![agente(None)];
    let recibido = |ia: Ia| {
        let nuevo = Nuevo { agente: Some(5), envio: Envio { ia: Some(ia), ..envio("mira el pago") }, ..nuevo("Pago") };
        let hilo = mundo.hilos.abrir(1, nuevo).unwrap().hilo;
        assert_eq!(hilo.agente, Some(5));
        quieto(&mundo, hilo.id);
        let motor = if ia == Ia::Claude { &mundo.claude } else { &mundo.codex };
        motor.registro.recibidos.lock().unwrap()[0].clone()
    };
    for ia in [Ia::Claude, Ia::Codex] {
        let pedido = recibido(ia);
        let papel = "Tu papel en este trabajo es «Revisor». Lo escribió la persona:\nBusca errores graves.\n\n";
        assert!(pedido.mensaje.starts_with(papel) && pedido.mensaje.ends_with("mira el pago"), "{}", pedido.mensaje);
        assert_eq!(pedido.modo, Modo::Plan);
    }
    // Apagado no se puede pedir, y pedirlo no deja nada a medias.
    let antes = mundo.hilos.todos(1).unwrap().len();
    mundo.agentes.0.lock().unwrap()[0].encendido = false;
    assert_eq!(mundo.hilos.abrir(1, Nuevo { agente: Some(5), ..nuevo("Otro") }).unwrap_err(), ErrorHilos::SinAgente);
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), antes);
    assert!(mundo.hilos.agentes(mundo.hilo).is_empty());
}

#[test]
fn rf_51_no_puede_mas_que_quien_lo_pide() {
    let mundo = Mundo::nuevo();
    let mut suelto = agente(Some(Ia::Codex));
    suelto.ficha.modo = Modo::SinFreno;
    let cuidadoso = Agente { id: 6, ..agente(None) };
    *mundo.agentes.0.lock().unwrap() = vec![suelto, cuidadoso];
    mundo.agentes.0.lock().unwrap()[1].ficha.nombre = "Cuidadoso".into();
    let _padre = padre(&mundo, fin());
    let _a = ocupado(&mundo);
    // Codex ya no está en el proyecto: lo hace la que toque, en el modo de quien lo pidió.
    let pide = |nombre: &str| Encargo { agente: Some(nombre.into()), ..encargo("revisa", false) };
    let hecho = delegado(&mundo, pide(" revisor "));
    assert_eq!((hecho.hilo.agente, pedido(&mundo, 1).modo), (Some(5), Modo::Auto));
    assert!(pedido(&mundo, 1).mensaje.contains("Busca errores graves."));
    assert_eq!(ultimo_caso(&mundo).tarea, Some(Tarea::Revisar));
    let _b = ocupado(&mundo);
    delegado(&mundo, pide("Cuidadoso"));
    assert_eq!(pedido(&mundo, 2).modo, Modo::Plan);
    assert!(matches!(mundo.hilos.delegar(mundo.hilo, pide("Nadie")), Err(ErrorDelegar::Invalido(_))));
}

pub fn con_archivos(titulo: &str, archivo: &str) -> Parte {
    Parte { archivos: vec![archivo.into()], ..parte(titulo) }
}

/// El proyecto deja que el chat principal abra hilos, y ya trabaja hasta que se abra la llave.
pub fn dirige(mundo: &Mundo) -> Llave {
    mundo.proyectos.hilos(AbrirHilos::Solo);
    padre(mundo, fin())
}

/// Que el principal cuente solo cuando acaben todos.
pub fn al_final(mundo: &Mundo) {
    let ajustes = contratos::ajustes::Ajustes { contar_cada_hilo: false, ..Default::default() };
    nucleo::guardar_ajustes(&mundo.base, &ajustes).unwrap();
}

pub fn retomas(mundo: &Mundo) -> usize {
    mundo.contenidos().iter().filter(|c| matches!(c, Contenido::Retoma(_))).count()
}

fn entregas(mundo: &Mundo) -> usize {
    mundo.contenidos().iter().filter(|c| matches!(c, Contenido::Entrega(_))).count()
}

#[test]
fn rf_100_cada_ia_sabe_de_malacate_una_vez() {
    let mundo = Mundo::nuevo();
    let manual = |n: usize| mundo.claude.registro.manuales.lock().unwrap()[n].clone();
    for _ in 0..2 {
        mundo.claude.guion(vec![sesion("p"), fin()]);
        mundo.enviar("hola");
        quieto(&mundo, mundo.hilo);
    }
    let propuesto = manual(0).unwrap();
    assert!(propuesto.contains("chat principal") && propuesto.contains("queda como propuesta"));
    assert_eq!(manual(1), None);
    assert!(mundo.hilos.manual(1).unwrap().contains("queda como propuesta"));
    // Cambió el ajuste: se le vuelve a explicar en la misma conversación.
    mundo.proyectos.hilos(AbrirHilos::Solo);
    mundo.proyectos.0.lock().unwrap().reglas.manual = " Todo en español. ".into();
    mundo.claude.guion(vec![sesion("p"), fin()]);
    mundo.enviar("otra");
    quieto(&mundo, mundo.hilo);
    assert!(manual(2).unwrap().contains("se abren al pedirlos"));
    assert!(pedido(&mundo, 2).sesion_previa.is_some());
    // En un hilo se le explica solo su parte.
    let hilo = mundo.hilos.abrir(1, nuevo("propio")).unwrap().hilo;
    quieto(&mundo, hilo.id);
    assert!(manual(2).unwrap().ends_with("\nTodo en español.") && manual(3).unwrap().ends_with("\nTodo en español."));
    assert!(manual(3).unwrap().contains("Este es un hilo") && !manual(3).unwrap().contains("abrir_hilos"));
}

#[test]
fn rf_101_el_principal_abre_y_sigue_una_sola_vez() {
    let mundo = Mundo::nuevo();
    let principal = dirige(&mundo);
    let (a, b) = (ocupado(&mundo), ocupado(&mundo));
    let partes = vec![con_archivos("uno", "src/a.rs"), con_archivos("dos", "src/b.rs")];
    let hecho = mundo.hilos.abrir_hilos(mundo.hilo, partes).unwrap().unwrap();
    assert_eq!((hecho.abiertos.len(), hecho.fallas.len()), (2, 0));
    let suyos: Vec<Hilo> = hecho.abiertos.iter().map(|x| hilo(&mundo.hilos, x.hilo.id)).collect();
    assert!(suyos.iter().all(|h| h.dirigido && h.propuesta.is_some() && h.propuesta == suyos[0].propuesta));
    assert_ne!(suyos[0].copia, suyos[1].copia);
    esperar("los dos", || mundo.abiertas() == 3);
    let dicho = pedido(&mundo, 1).mensaje;
    assert!(dicho.contains("haz esto") && dicho.contains("Archivos que te tocan: src/"), "{dicho}");
    let primero = &mundo.hilos.historia(suyos[0].id, None, 9).unwrap()[0].contenido;
    assert!(matches!(primero, Contenido::Encargo(_)), "{primero:?}");

    principal.abrir();
    quieto(&mundo, mundo.hilo);
    a.abrir();
    esperar("una entrega", || entregas(&mundo) == 1);
    assert_eq!(retomas(&mundo), 0, "falta uno");
    b.abrir();
    esperar("que siga", || retomas(&mundo) == 1);
    quieto(&mundo, mundo.hilo);
    let aviso = pedido(&mundo, 3).mensaje;
    assert!(aviso.contains("PAQUETE") || aviso.contains("Malacate te avisa"), "{aviso}");
    assert_eq!((retomas(&mundo), entregas(&mundo), pedidos(&mundo)), (1, 2, 4));
    assert!(suyos.iter().all(|h| hilo(&mundo.hilos, h.id).situacion == Situacion::Terminado));
}

#[test]
fn rf_101_topes_y_archivos_repetidos() {
    let mundo = Mundo::nuevo();
    let _principal = dirige(&mundo);
    let pide = |partes| mundo.hilos.abrir_hilos(mundo.hilo, partes);
    let chocan = pide(vec![con_archivos("uno", "src"), con_archivos("dos", "src/b.rs")]);
    assert!(matches!(&chocan, Err(ErrorDelegar::Invalido(m)) if m.contains("«uno» y «dos»")), "{chocan:?}");
    assert!(matches!(pide((0..6).map(|n| parte(&n.to_string())).collect()), Err(ErrorDelegar::Invalido(_))));
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 1);
    let _ocupados: Vec<Llave> = (0..3).map(|_| ocupado(&mundo)).collect();
    pide((0..3).map(|n| parte(&n.to_string())).collect()).unwrap().unwrap();
    // El tope es por turno, no por llamada.
    let pasa = pide((3..6).map(|n| parte(&n.to_string())).collect());
    assert!(matches!(&pasa, Err(ErrorDelegar::Invalido(m)) if m.contains("ya van 3")), "{pasa:?}");
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 4);
}

#[test]
fn rf_101_en_plan_o_con_permiso_solo_propone() {
    let mundo = Mundo::nuevo();
    let principal = padre(&mundo, fin());
    assert_eq!(mundo.hilos.abrir_hilos(mundo.hilo, vec![parte("uno")]), Ok(None));
    principal.abrir();
    quieto(&mundo, mundo.hilo);
    mundo.proyectos.hilos(AbrirHilos::Solo);
    mundo.proyectos.modo(Modo::Plan);
    let _principal = padre(&mundo, fin());
    assert_eq!(mundo.hilos.abrir_hilos(mundo.hilo, vec![parte("uno")]), Ok(None));
    assert_eq!(mundo.hilos.todos(1).unwrap().len(), 1);
    let propuestas = mundo.contenidos().iter().filter(|c| matches!(c, Contenido::Propuesta(_))).count();
    assert_eq!(propuestas, 2);
}

#[test]
fn rf_102_sigue_solo_hasta_cinco_veces_por_mensaje() {
    let mundo = Mundo::nuevo();
    let principal = dirige(&mundo);
    let hecho = mundo.hilos.abrir_hilos(mundo.hilo, vec![parte("uno")]).unwrap().unwrap();
    let suyo = hecho.abiertos[0].hilo.id;
    quieto(&mundo, suyo);
    for van in 1..=5 {
        let llave = Llave::default();
        mundo.claude.guion(vec![sesion("p"), Paso::Espera(llave.clone()), fin()]);
        if van == 1 {
            principal.abrir();
        }
        esperar("que siga", || retomas(&mundo) == van && mundo.abiertas() == 1);
        // En cada vuelta le pide algo más.
        mundo.hilos.escribir_a_hilo(mundo.hilo, suyo, "corrige").unwrap();
        quieto(&mundo, suyo);
        esperar("que entregue", || entregas(&mundo) == van + 1);
        llave.abrir();
    }
    esperar("que lo diga", || mundo.contenidos().contains(&Contenido::SinRetomar));
    assert_eq!((retomas(&mundo), mundo.estado()), (5, Estado::Listo));
    // Un mensaje de la persona empieza la cuenta otra vez.
    let _principal = padre(&mundo, fin());
    assert_eq!(mundo.hilos.escribir_a_hilo(mundo.hilo, suyo, "otra"), Ok(()));
}

#[test]
fn rf_103_detener_el_principal_detiene_lo_que_abrio() {
    let mundo = Mundo::nuevo();
    let _principal = dirige(&mundo);
    let (_a, _b) = (ocupado(&mundo), ocupado(&mundo));
    let hecho = mundo.hilos.abrir_hilos(mundo.hilo, vec![parte("uno"), parte("dos")]).unwrap().unwrap();
    esperar("los dos", || mundo.abiertas() == 3);
    mundo.hilos.detener(mundo.hilo).unwrap();
    for a in &hecho.abiertos {
        assert_eq!(hilo(&mundo.hilos, a.hilo.id).estado, Estado::Interrumpido(Motivo::Detenido));
    }
    thread::sleep(std::time::Duration::from_millis(100));
    assert_eq!((retomas(&mundo), entregas(&mundo), mundo.abiertas()), (0, 0, 0));
}

#[test]
fn rf_103_el_principal_solo_manda_en_lo_que_le_toca() {
    let mundo = Mundo::nuevo();
    let de_la_persona = mundo.hilos.abrir(1, nuevo("propio")).unwrap().hilo.id;
    quieto(&mundo, de_la_persona);
    let _principal = padre(&mundo, fin());
    let escribe = |a| mundo.hilos.escribir_a_hilo(mundo.hilo, a, "sigue");
    // Con permiso, los mira pero no los dirige.
    assert!(matches!(escribe(de_la_persona), Err(ErrorDelegar::Invalido(_))));
    assert_eq!(mundo.hilos.ver_hilos(mundo.hilo).unwrap().hilos.len(), 1);
    mundo.proyectos.hilos(AbrirHilos::Solo);
    for malo in [mundo.hilo, 99] {
        assert!(matches!(escribe(malo), Err(ErrorDelegar::Invalido(_))));
    }
    // Desde un hilo no se dirige a nadie.
    assert_eq!(mundo.hilos.escribir_a_hilo(de_la_persona, de_la_persona, "x"), Err(ErrorDelegar::SinPermiso));
    assert_eq!(mundo.hilos.ver_hilos(de_la_persona), Err(ErrorDelegar::SinPermiso));
    let _suyo = ocupado(&mundo);
    escribe(de_la_persona).unwrap();
    esperar("que lo reciba", || mundo.abiertas() == 2);
    let historia = mundo.hilos.historia(de_la_persona, None, 99).unwrap();
    assert!(historia.iter().any(|e| e.contenido == Contenido::Encargo("sigue".into())));
    // Le habla, pero no detiene lo que abrió la persona.
    assert!(matches!(mundo.hilos.detener_hilo(mundo.hilo, de_la_persona), Err(ErrorDelegar::Invalido(_))));
    mundo.hilos.detener(de_la_persona).unwrap();
    assert!(matches!(escribe(de_la_persona), Err(ErrorDelegar::Invalido(m)) if m.contains("detenido")));
}

#[test]
fn rf_103_lee_los_cambios_de_un_hilo_sin_credenciales() {
    let mundo = Mundo::nuevo();
    let suyo = mundo.hilos.abrir(1, nuevo("propio")).unwrap().hilo.id;
    quieto(&mundo, suyo);
    let secreto = format!("sk-{}", "a1B2".repeat(11));
    let texto = |t: &str| {
        let linea = Linea { clase: ClaseLinea::Mas, antes: None, ahora: Some(7), texto: t.into() };
        Detalle::Texto(vec![vec![linea]])
    };
    let poner = |hay: Vec<(&str, Detalle, bool)>| {
        *mundo.git.6.lock().unwrap() = hay.into_iter().map(|(r, d, s)| (r.to_string(), d, s)).collect();
    };
    let ver = |archivo: Option<&str>| mundo.hilos.ver_cambios(mundo.hilo, suyo, archivo);
    poner(vec![
        ("GUIA.md", texto(&format!("clave {secreto}")), true),
        ("conf/.env.local", texto("INTERNA"), false),
        (".aws/config", texto("INTERNA"), false),
        (".docker/config.json", texto("INTERNA"), false),
        ("foto.png", Detalle::Binario, false),
    ]);
    // Mirar no pide que el principal pueda dirigirlos.
    let r = ver(None).unwrap();
    assert_eq!(
        (r.total, r.archivos.iter().map(|a| a.sin_guardar).collect::<Vec<_>>()),
        (5, vec![true, false, false, false, false])
    );
    assert!(matches!(&r.archivos[0].muestra, Muestra::Texto { texto, cortado: false } if texto.starts_with("clave ")));
    assert!(r.archivos[1..].iter().all(|a| matches!(a.muestra, Muestra::Omitido(_))));
    let dicho = format!("{r:?}");
    assert!(!dicho.contains(&secreto) && !dicho.contains("INTERNA"), "{dicho}");
    assert!(!format!("{:?}", ver(Some("conf\\.env.local")).unwrap()).contains("INTERNA"));
    for malo in ["../GUIA.md", "README.md", "/etc/passwd"] {
        assert!(matches!(ver(Some(malo)), Err(ErrorDelegar::Invalido(_))), "{malo}");
    }

    // Lo que no cabe se nombra y se puede pedir; lo enorme se corta y se dice.
    poner(vec![
        ("a", texto(&"á".repeat(30_000)), false),
        ("b", texto(&"b".repeat(30_000)), false),
        ("c", texto("c"), false),
    ]);
    let muestras: Vec<_> = ver(None).unwrap().archivos.into_iter().map(|a| a.muestra).collect();
    assert!(matches!(&muestras[0], Muestra::Texto { cortado: false, .. }));
    assert_eq!(muestras[1], Muestra::NoCupo);
    assert!(matches!(&muestras[2], Muestra::Texto { cortado: false, .. }));
    assert!(matches!(
        &ver(Some("b")).unwrap().archivos[..],
        [Revisado { muestra: Muestra::Texto { cortado: false, .. }, .. }]
    ));
    poner(vec![("a", texto(&"á".repeat(90_000)), false)]);
    assert!(
        matches!(&ver(None).unwrap().archivos[0].muestra, Muestra::Texto { texto, cortado: true } if texto.chars().count() == 40_000)
    );

    // Ni desde un hilo, ni de uno que no está.
    assert_eq!(mundo.hilos.ver_cambios(suyo, suyo, None), Err(ErrorDelegar::SinPermiso));
    for malo in [mundo.hilo, 99] {
        assert!(matches!(mundo.hilos.ver_cambios(mundo.hilo, malo, None), Err(ErrorDelegar::Invalido(_))));
    }
}

#[test]
fn rf_103_un_encargo_no_lleva_secretos_ni_mas_libertad() {
    let mundo = Mundo::nuevo();
    mundo.proyectos.modo(Modo::Preguntar);
    let _principal = dirige(&mundo);
    let secreto = format!("sk-{}", "a1B2".repeat(11));
    let mala = Parte { objetivo: format!("usa {secreto}"), ..parte("uno") };
    let suyo = mundo.hilos.abrir_hilos(mundo.hilo, vec![mala]).unwrap().unwrap().abiertos[0].hilo.id;
    quieto(&mundo, suyo);
    // Aunque el proyecto se abra después, el hilo sigue como empezó.
    mundo.proyectos.modo(Modo::SinFreno);
    mundo.hilos.escribir_a_hilo(mundo.hilo, suyo, &format!("y {secreto}")).unwrap();
    esperar("el segundo", || pedidos(&mundo) == 3);
    for n in 1..3 {
        assert!(!pedido(&mundo, n).mensaje.contains(&secreto));
        assert_eq!(pedido(&mundo, n).modo, Modo::Preguntar);
    }
    assert!(!format!("{:?}", mundo.contenidos()).contains(&secreto));
}

#[test]
fn rf_102_cerrar_a_la_mitad_no_repite_nada() {
    let mundo = Mundo::nuevo();
    let principal = dirige(&mundo);
    let suyo = mundo.hilos.abrir_hilos(mundo.hilo, vec![parte("uno")]).unwrap().unwrap().abiertos[0].hilo.id;
    quieto(&mundo, suyo);
    principal.abrir();
    esperar("que siga", || retomas(&mundo) == 1);
    quieto(&mundo, mundo.hilo);
    let antes = mundo.hilos.todos(1).unwrap().len();
    let (_, hilos) = reabrir(&mundo);
    // Otro hilo que acaba no la despierta por lo que ya se avisó.
    let otro = hilos.abrir(1, nuevo("aparte")).unwrap().hilo.id;
    esperar("que acabe", || hilo(&hilos, otro).estado == Estado::Listo && hilos.cola(otro).unwrap().is_empty());
    thread::sleep(std::time::Duration::from_millis(100));
    let cuantas = |c: fn(&Contenido) -> bool| {
        hilos.historia(mundo.hilo, None, 500).unwrap().iter().filter(|e| c(&e.contenido)).count()
    };
    assert_eq!(cuantas(|c| matches!(c, Contenido::Retoma(_))), 1);
    assert_eq!(cuantas(|c| matches!(c, Contenido::Entrega(_))), 1);
    assert_eq!(hilos.todos(1).unwrap().len(), antes + 1);
    assert!(!hilo(&hilos, otro).dirigido, "lo que abre la persona no entrega solo");
}

#[test]
fn rf_101_cada_hilo_se_avisa_con_el_plan_del_que_salio() {
    let mundo = Mundo::nuevo();
    let _principal = dirige(&mundo);
    let avisos = mundo.avisos.escuchar();
    let abiertos = mundo.hilos.abrir_hilos(mundo.hilo, vec![parte("uno"), parte("dos")]).unwrap().unwrap().abiertos;
    let dichos: Vec<i64> = avisos
        .try_iter()
        .filter_map(|a| if let Aviso::Hilo(h) = a { h.propuesta.map(|_| h.id) } else { None })
        .collect();
    assert!(abiertos.iter().all(|a| dichos.contains(&a.hilo.id)), "{dichos:?}");
}

#[test]
fn rf_127_el_hilo_cuenta_sus_fallos_y_recuerda_su_trabajo() {
    let mundo = Mundo::nuevo();
    let quien = Envio { ia: None, modelo: None, esfuerzo: None, ..envio("arregla el pago") };
    let nuevo = |tarea| Nuevo {
        despues_de: vec![],
        titulo: "Pago".into(),
        repositorio: None,
        envio: Envio { tarea, ..quien.clone() },
        agente: None,
        pull: None,
        desde: None,
        ciego: false,
        ensaya: None,
    };
    let cae =
        |id| esperar("se cae", || matches!(hilo(&mundo.hilos, id).estado, Estado::Interrumpido(Motivo::Error(_))));
    mundo.claude.guion(vec![sesion("a"), falla()]);
    let suyo = mundo.hilos.abrir(1, nuevo(Some(Tarea::Depurar))).unwrap().hilo.id;
    cae(suyo);
    assert_eq!(ultimo_caso(&mundo).fallos, 0);
    mundo.claude.guion(vec![sesion("a"), falla()]);
    mundo.continuar(suyo, None);
    esperar("otra vez", || pedidos(&mundo) == 2);
    cae(suyo);
    assert_eq!(ultimo_caso(&mundo).fallos, 1);
    mundo.claude.guion(vec![sesion("a"), texto("ya"), fin()]);
    mundo.continuar(suyo, None);
    quieto(&mundo, suyo);
    assert_eq!((ultimo_caso(&mundo).fallos, ultimo_caso(&mundo).tarea), (2, Some(Tarea::Depurar)));

    // Lo que se agrega después es parte del mismo trabajo, y el turno lo dice.
    mundo.claude.guion(vec![sesion("a"), texto("más"), fin()]);
    mundo.hilos.enviar(suyo, quien.clone()).unwrap();
    esperar("el que sigue", || pedidos(&mundo) == 4);
    quieto(&mundo, suyo);
    assert_eq!((ultimo_caso(&mundo).fallos, ultimo_caso(&mundo).tarea), (0, Some(Tarea::Depurar)));
    let eventos = mundo.hilos.historia(suyo, None, 500).unwrap();
    let dicen = eventos.iter().filter(|e| matches!(e.contenido, Contenido::Inicio { tarea: Some(Tarea::Depurar), .. }));
    assert_eq!(dicen.count(), 4);

    // Una revisión no cambia de qué trata el hilo, y el chat principal no hereda nada.
    mundo.claude.guion(vec![sesion("a"), texto("bien"), fin()]);
    mundo.hilos.enviar(suyo, Envio { tarea: Some(Tarea::Revisar), ..quien.clone() }).unwrap();
    esperar("la revisión", || pedidos(&mundo) == 5);
    quieto(&mundo, suyo);
    mundo.claude.guion(vec![sesion("a"), texto("más"), fin()]);
    mundo.hilos.enviar(suyo, quien.clone()).unwrap();
    esperar("el de después", || pedidos(&mundo) == 6);
    quieto(&mundo, suyo);
    assert_eq!(ultimo_caso(&mundo).tarea, Some(Tarea::Depurar));
    mundo.claude.guion(vec![sesion("p"), texto("hola"), fin()]);
    mundo.hilos.enviar(mundo.hilo, Envio { tarea: Some(Tarea::Depurar), ..quien.clone() }).unwrap();
    esperar("el principal", || pedidos(&mundo) == 7 && mundo.estado() == Estado::Listo);
    mundo.claude.guion(vec![sesion("p"), texto("hola"), fin()]);
    mundo.hilos.enviar(mundo.hilo, quien.clone()).unwrap();
    esperar("el principal", || pedidos(&mundo) == 8 && mundo.estado() == Estado::Listo);
    assert_eq!(ultimo_caso(&mundo).tarea, None);
}

fn opcion(ia: Ia, modelo: &str, empresa: Empresa) -> contratos::balanceador::Opcion {
    contratos::balanceador::Opcion {
        ia,
        modelo: modelo.into(),
        nombre: modelo.into(),
        esfuerzo: Some("high".into()),
        empresa,
        nota: 1_400,
        aprendido: 0,
        duda: 10,
        sustento: contratos::balanceador::Sustento::Medido,
        alcanza: true,
        gasto: Some(1.0),
        casos: 0,
        bien: 0,
        por_que: format!("Balanceador: {modelo}"),
    }
}

#[test]
fn rf_130_el_nivel_llega_al_balanceador_y_sube_tras_dos_fallos() {
    use contratos::balanceador::Nivel;
    let mundo = Mundo::nuevo();
    let quien = Envio { ia: None, modelo: None, esfuerzo: None, tarea: Some(Tarea::Depurar), ..envio("arregla") };
    let pedidas = || mundo.balanceador.pedidas.lock().unwrap().clone();
    let opciones = vec![
        opcion(Ia::Claude, "opus", Empresa::Anthropic),
        opcion(Ia::Claude, "haiku", Empresa::Anthropic),
        opcion(Ia::Copilot, "claude-opus-5.6", Empresa::Anthropic),
        opcion(Ia::Copilot, "gpt-6.3-astra", Empresa::OpenAi),
    ];
    *mundo.balanceador.opciones.lock().unwrap() = opciones;
    mundo.hilos.ensayar(1, Tarea::Depurar, None).unwrap();
    assert_eq!(pedidas().last().unwrap().nivel, Nivel::Medio);
    assert_eq!(pedidas().last().unwrap().aparte, ["fable"]);
    // A reparto llega lo mejor de cada IA y, dentro de ella, de cada empresa.
    let sugeridas = ultimo_caso(&mundo).sugeridas;
    let modelos: Vec<&str> = sugeridas.iter().map(|s| s.modelo.as_str()).collect();
    assert_eq!(modelos, ["opus", "claude-opus-5.6", "gpt-6.3-astra"]);
    let tabla = mundo.hilos.balance(1, Tarea::Depurar).unwrap();
    assert_eq!(tabla.iter().map(|p| (p.nivel, p.opciones.len())).collect::<Vec<_>>(), Nivel::TODOS.map(|n| (n, 4)));

    let nuevo = Nuevo {
        despues_de: vec![],
        titulo: "Pago".into(),
        repositorio: None,
        envio: Envio { nivel: Some(Nivel::Ligero), ..quien.clone() },
        agente: None,
        pull: None,
        desde: None,
        ciego: false,
        ensaya: None,
    };
    let cae =
        |id| esperar("se cae", || matches!(hilo(&mundo.hilos, id).estado, Estado::Interrumpido(Motivo::Error(_))));
    mundo.claude.guion(vec![sesion("a"), falla()]);
    let suyo = mundo.hilos.abrir(1, nuevo).unwrap().hilo.id;
    cae(suyo);
    assert_eq!(pedidas().last().unwrap().nivel, Nivel::Ligero);
    mundo.claude.guion(vec![sesion("a"), falla()]);
    mundo.continuar(suyo, None);
    esperar("otra vez", || pedidos(&mundo) == 2);
    cae(suyo);
    assert_eq!(pedidas().last().unwrap().nivel, Nivel::Ligero);
    mundo.claude.guion(vec![sesion("a"), texto("ya"), fin()]);
    mundo.continuar(suyo, None);
    quieto(&mundo, suyo);
    assert_eq!(pedidas().last().unwrap().nivel, Nivel::Medio);

    // Lo que se agrega sin decirlo hereda el nivel, y el turno lo dice.
    mundo.claude.guion(vec![sesion("a"), texto("más"), fin()]);
    mundo.hilos.enviar(suyo, Envio { tarea: None, ..quien.clone() }).unwrap();
    esperar("el que sigue", || pedidos(&mundo) == 4);
    quieto(&mundo, suyo);
    assert_eq!(pedidas().last().unwrap().nivel, Nivel::Ligero);
    let eventos = mundo.hilos.historia(suyo, None, 500).unwrap();
    let dicen = |e: &&Evento| matches!(e.contenido, Contenido::Inicio { nivel: Some(Nivel::Ligero), .. });
    assert_eq!(eventos.iter().filter(dicen).count(), 4);

    // Lo que reparte una IA llega con su peso.
    let _padre = padre(&mundo, fin());
    delegado(&mundo, Encargo { nivel: Some(Nivel::Alto), ..encargo("paga", true) });
    assert_eq!(pedidas().last().unwrap().nivel, Nivel::Alto);
}

#[test]
fn rf_130_con_una_regla_de_la_persona_o_apagado_no_se_pregunta() {
    let mundo = Mundo::nuevo();
    let pedidas = || mundo.balanceador.pedidas.lock().unwrap().len();
    mundo.hilos.ensayar(1, Tarea::Depurar, None).unwrap();
    assert_eq!(pedidas(), 1);
    mundo.proyectos.0.lock().unwrap().reglas.balance.encendido = false;
    mundo.hilos.ensayar(1, Tarea::Depurar, None).unwrap();
    assert_eq!(pedidas(), 1);
    let mut proyecto = mundo.proyectos.0.lock().unwrap();
    let reglas = &mut proyecto.reglas;
    reglas.balance.encendido = true;
    reglas.reparto[0].origen = contratos::reparto::Origen::Persona;
    drop(proyecto);
    mundo.hilos.ensayar(1, Tarea::Depurar, None).unwrap();
    assert_eq!(pedidas(), 1);
    mundo.hilos.ensayar(1, Tarea::Diseno, None).unwrap();
    assert_eq!(pedidas(), 2);
}
