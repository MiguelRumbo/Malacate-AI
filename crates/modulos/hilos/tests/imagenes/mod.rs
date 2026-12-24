//! Las imágenes de un mensaje.

use crate::comun::*;
use crate::reabrir;
use contratos::hilos::*;
use contratos::motores::*;
use std::fs;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nresto";

fn no_sirve<T>(que: Result<T, ErrorHilos>) -> bool {
    matches!(que, Err(ErrorHilos::ImagenInvalida(_)))
}

#[test]
fn rf_79_la_imagen_llega_a_la_ia_y_queda_en_la_conversacion() {
    let mundo = Mundo::nuevo();
    let id = mundo.hilos.guardar_imagen(1, PNG).unwrap();
    mundo.claude.guion(vec![texto("Es un botón."), Paso::Emite(EventoMotor::ImagenesSinVer), fin()]);
    mundo.hilos.enviar(mundo.hilo, Envio { imagenes: vec![id], ..envio("mira") }).unwrap();
    esperar("el turno", || mundo.claude.registro.mensajes().len() == 1 && mundo.estado() == Estado::Listo);

    let recibido = mundo.claude.registro.recibidos.lock().unwrap()[0].imagenes.clone();
    assert_eq!(recibido.iter().map(|r| fs::read(r).unwrap()).collect::<Vec<_>>(), [PNG]);
    let contenidos = mundo.contenidos();
    assert_eq!(contenidos[..2], [Contenido::Mensaje("mira".into()), Contenido::Imagenes(vec![id])]);
    assert!(contenidos.contains(&Contenido::ImagenesSinVer));
    assert_eq!(mundo.hilos.imagen(id).unwrap(), PNG);
}

#[test]
fn rf_79_la_ia_que_releva_tambien_la_recibe() {
    let mundo = Mundo::nuevo();
    mundo.proyectos.ias(vec![Ia::Claude, Ia::Codex]);
    let id = mundo.hilos.guardar_imagen(1, PNG).unwrap();
    let limite = EventoMotor::Limite { reinicio: Some(nucleo::ahora() / 1000 + 3600), detalle: "agotada".into() };
    mundo.claude.guion(vec![Paso::Emite(EventoMotor::Sesion("s1".into())), Paso::Emite(limite)]);
    mundo.codex.guion(vec![texto("Ya la vi."), fin()]);
    mundo.hilos.enviar(mundo.hilo, Envio { ia: None, imagenes: vec![id], ..envio("mira") }).unwrap();
    esperar("a Codex", || mundo.codex.registro.recibidos.lock().unwrap().len() == 1);
    assert_eq!(mundo.codex.registro.recibidos.lock().unwrap()[0].imagenes.len(), 1);
}

#[test]
fn rf_79_solo_pasa_lo_que_es_una_imagen_de_ese_proyecto() {
    let mundo = Mundo::nuevo();
    assert!(no_sirve(mundo.hilos.guardar_imagen(1, b"<svg onload=alert(1)>")));
    assert!(no_sirve(mundo.hilos.guardar_imagen(1, &[PNG, &vec![0; 5 * 1024 * 1024]].concat())));
    let id = mundo.hilos.guardar_imagen(1, PNG).unwrap();
    mundo.base.con(|c| c.execute("UPDATE imagenes SET proyecto = 2", [])).unwrap();
    let mandar = |imagenes| mundo.hilos.enviar(mundo.hilo, Envio { imagenes, ..envio("mira") });
    assert!(no_sirve(mandar(vec![id])));
    assert!(no_sirve(mandar(vec![99])));
    assert!(no_sirve(mandar(vec![id; 7])));
    assert!(mundo.contenidos().is_empty());
}

#[test]
fn rf_79_la_que_nadie_mando_se_borra_al_dia_siguiente() {
    let mundo = Mundo::nuevo();
    let [suelta, mandada, nueva] = [0; 3].map(|_| mundo.hilos.guardar_imagen(1, PNG).unwrap());
    mundo.claude.guion(vec![texto("Vista."), fin()]);
    mundo.hilos.enviar(mundo.hilo, Envio { imagenes: vec![mandada], ..envio("mira") }).unwrap();
    esperar("el turno", || mundo.claude.registro.mensajes().len() == 1 && mundo.estado() == Estado::Listo);
    mundo.base.con(|c| c.execute("UPDATE imagenes SET creada = 0 WHERE id <> ?1", [nueva])).unwrap();

    let (_base, _motor, hilos) = reabrir(&mundo);
    assert!(no_sirve(hilos.imagen(suelta)));
    assert_eq!(hilos.imagen(mandada).unwrap(), PNG);
    assert_eq!(hilos.imagen(nueva).unwrap(), PNG);
    assert_eq!(fs::read_dir(mundo.carpeta.path().join("imagenes")).unwrap().count(), 2);
}
