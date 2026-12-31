//! Seguir con la ventana cerrada: el icono junto al reloj, y volver a la ventana. Ver el ADR 0058.

use crate::taller::Taller;
use crate::{cerrar, notificar};
use contratos::avisos::Aviso;
use contratos::hilos::Estado;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

const PEDIDO: &str = "traer-la-ventana";
const CADA_CUANTO: Duration = Duration::from_millis(400);
/// Lo que la segunda espera a que la primera conteste.
const CONTESTA: Duration = Duration::from_secs(3);

/// El icono se ve: hay a dónde volver.
#[derive(Default)]
pub struct Bandeja(AtomicBool);

pub fn poner(app: &AppHandle, datos: &Path) {
    let puesto = se_vera() && crear(app).is_ok();
    app.manage(Bandeja(AtomicBool::new(puesto)));
    let (app, pedido) = (app.clone(), datos.join(PEDIDO));
    let _ = std::fs::remove_file(&pedido);
    thread::spawn(move || {
        loop {
            thread::sleep(CADA_CUANTO);
            if pedido.exists() && std::fs::remove_file(&pedido).is_ok() {
                traer(&app);
            }
        }
    });
}

/// Ya hay una abierta con esos datos: que enseñe su ventana. `false`: no contestó.
pub fn pedir_que_vuelva(datos: &Path) -> bool {
    let pedido: PathBuf = datos.join(PEDIDO);
    if std::fs::write(&pedido, "").is_err() {
        return false;
    }
    let hasta = Instant::now() + CONTESTA;
    while Instant::now() < hasta {
        if !pedido.exists() {
            return true;
        }
        thread::sleep(CADA_CUANTO / 4);
    }
    let _ = std::fs::remove_file(&pedido);
    false
}

/// Sin quien dibuje los iconos, Linux acepta ponerlo y no lo enseña.
#[cfg(target_os = "linux")]
fn se_vera() -> bool {
    use gtk::gio::{BusType, Cancellable, DBusCallFlags, bus_get_sync};
    use gtk::glib::prelude::ToVariant;
    let Ok(bus) = bus_get_sync(BusType::Session, Cancellable::NONE) else { return false };
    let dicho = bus.call_sync(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "NameHasOwner",
        Some(&("org.kde.StatusNotifierWatcher",).to_variant()),
        None,
        DBusCallFlags::NONE,
        1000,
        Cancellable::NONE,
    );
    dicho.ok().and_then(|d| d.get::<(bool,)>()).is_some_and(|(hay,)| hay)
}

#[cfg(not(target_os = "linux"))]
fn se_vera() -> bool {
    true
}

fn crear(app: &AppHandle) -> Result<(), String> {
    let texto = |e: tauri::Error| e.to_string();
    let dice = MenuItemBuilder::with_id("estado", resumen(&[])).enabled(false).build(app).map_err(texto)?;
    let abrir = MenuItemBuilder::with_id("abrir", "Abrir Malacate").build(app).map_err(texto)?;
    let salir = MenuItemBuilder::with_id("salir", "Salir").build(app).map_err(texto)?;
    let menu =
        MenuBuilder::new(app).item(&dice).separator().item(&abrir).separator().item(&salir).build().map_err(texto)?;
    let mut icono = TrayIconBuilder::with_id("malacate")
        .menu(&menu)
        .tooltip("Malacate")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, evento| match evento.id().as_ref() {
            "abrir" => traer(app),
            "salir" => cerrar(app),
            _ => {}
        })
        .on_tray_icon_event(|icono, evento| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = evento {
                traer(icono.app_handle());
            }
        });
    if let Some(dibujo) = app.default_window_icon() {
        icono = icono.icon(dibujo.clone());
    }
    // En Linux, sin la biblioteca del icono no devuelve un error: se cae.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| icono.build(app)))
        .map_err(|_| "falta la biblioteca".to_string())?
        .map_err(texto)?;
    contar(app, dice);
    Ok(())
}

/// Mantiene al día la primera línea del menú.
fn contar(app: &AppHandle, dice: MenuItem<tauri::Wry>) {
    let avisos = app.state::<Taller>().avisos.escuchar();
    let app = app.clone();
    thread::spawn(move || {
        let mut antes = String::new();
        let mut poner = || {
            let ahora = resumen(&app.state::<Taller>().estados());
            if ahora != antes {
                let _ = dice.set_text(&ahora);
                antes = ahora;
            }
        };
        poner();
        for aviso in avisos {
            if matches!(aviso, Aviso::Hilo(_) | Aviso::HiloEstado { .. }) {
                poner();
            }
        }
    });
}

fn resumen(estados: &[Estado]) -> String {
    let cuantos = |cual: fn(&Estado) -> bool| estados.iter().filter(|e| cual(e)).count();
    let trabajan = cuantos(|e| matches!(e, Estado::Trabajando));
    let piden = cuantos(|e| matches!(e, Estado::EsperaPermiso));
    let esperan = cuantos(|e| matches!(e, Estado::EsperaCuota { .. } | Estado::EsperaLugar));
    let parte = |n: usize, uno: &str, varios: &str| match n {
        0 => None,
        1 => Some(format!("1 {uno}")),
        n => Some(format!("{n} {varios}")),
    };
    let partes: Vec<String> = [
        parte(piden, "te necesita", "te necesitan"),
        parte(trabajan, "trabajando", "trabajando"),
        parte(esperan, "en espera", "en espera"),
    ]
    .into_iter()
    .flatten()
    .collect();
    if partes.is_empty() { "Nada trabajando".into() } else { partes.join(", ") }
}

pub fn traer(app: &AppHandle) {
    if let Some(ventana) = app.get_webview_window("principal") {
        let _ = ventana.show();
        let _ = ventana.unminimize();
        let _ = ventana.set_focus();
    }
}

/// La persona pulsó la X.
pub fn al_cerrar(app: &AppHandle) {
    let app = app.clone();
    // Fuera del hilo de la ventana: puede preguntar.
    thread::spawn(move || {
        let taller = app.state::<Taller>();
        if !nucleo::leer_ajustes(&taller.base).is_ok_and(|a| a.segundo_plano) {
            return cerrar(&app);
        }
        if app.state::<Bandeja>().0.load(Ordering::SeqCst) {
            esconder(&app);
            return una_vez(&app, "Para cerrarla del todo, usa «Salir» en su icono.");
        }
        // Sin icono, lo único que la trae es volver a abrirla: solo vale la pena si hay algo en marcha.
        if !taller.estados().iter().any(contratos::hilos::Estado::en_marcha) {
            return cerrar(&app);
        }
        // Al cerrar la pregunta sin elegir, sigue: eso se puede deshacer.
        let cierra = app
            .dialog()
            .message(
                "Hay trabajo en marcha. Puede seguir sin la ventana: para volver, abre Malacate otra vez. Si la cierras \
                 del todo, se detiene; lo hecho queda guardado y podrás continuar.",
            )
            .title("¿Seguir sin la ventana?")
            .buttons(MessageDialogButtons::OkCancelCustom("Cerrar del todo".into(), "Seguir sin ventana".into()))
            .blocking_show();
        if cierra {
            taller.cerrar();
            app.exit(0);
        } else {
            esconder(&app);
        }
    });
}

fn esconder(app: &AppHandle) {
    if let Some(ventana) = app.get_webview_window("principal") {
        let _ = ventana.hide();
    }
}

/// La primera vez de cada sesión: si no, parece que se cerró.
fn una_vez(app: &AppHandle, como: &str) {
    static DICHO: AtomicBool = AtomicBool::new(false);
    if !DICHO.swap(true, Ordering::SeqCst) {
        notificar::mostrar(app, "Malacate sigue junto al reloj", como);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use contratos::hilos::Motivo;

    #[test]
    fn rf_112_el_icono_dice_que_pasa() {
        assert_eq!(resumen(&[]), "Nada trabajando");
        assert_eq!(resumen(&[Estado::Listo, Estado::Interrumpido(Motivo::Detenido)]), "Nada trabajando");
        let varios = [Estado::Trabajando, Estado::EsperaPermiso, Estado::Trabajando, Estado::EsperaLugar];
        assert_eq!(resumen(&varios), "1 te necesita, 2 trabajando, 1 en espera");
    }

    #[test]
    fn rf_112_abrirla_otra_vez_trae_la_que_ya_estaba() {
        let datos = tempfile::tempdir().unwrap();
        let pedido = datos.path().join(PEDIDO);
        let primera = thread::spawn(move || {
            while std::fs::remove_file(&pedido).is_err() {
                thread::sleep(Duration::from_millis(20));
            }
        });
        assert!(pedir_que_vuelva(datos.path()));
        primera.join().unwrap();
        assert!(!pedir_que_vuelva(datos.path()), "nadie contesta");
        assert!(!datos.path().join(PEDIDO).exists());
    }
}
