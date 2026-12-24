//! La ventana de la vista previa (ADR 0021). La página de adentro no puede llamar a la app: la app le pregunta a ella.

use crate::taller::Taller;
use contratos::navegador::{ErrorNavegador, Vista};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::Duration;
use tauri::ipc::Invoke;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const NOMBRE: &str = "vista";
const ESPERA: Duration = Duration::from_secs(3);

/// La última dirección a la que la página quiso ir y no se le dejó.
#[derive(Default)]
pub struct Detenida(Mutex<Option<String>>);

/// Tauri ya rechaza lo que pide una página de fuera. Esto lo rechaza además por la ventana de la que viene.
pub fn solo_principal(
    atender: impl Fn(Invoke) -> bool + Send + Sync + 'static,
) -> impl Fn(Invoke) -> bool + Send + Sync + 'static {
    move |pedido| {
        if pedido.message.webview_ref().label() == "principal" {
            return atender(pedido);
        }
        pedido.resolver.reject("No disponible");
        true
    }
}

fn fallo(error: tauri::Error) -> ErrorNavegador {
    ErrorNavegador::Fallo(error.to_string())
}

fn ventana(app: &AppHandle) -> Result<WebviewWindow, ErrorNavegador> {
    app.get_webview_window(NOMBRE).ok_or(ErrorNavegador::Cerrada)
}

#[tauri::command(async)]
pub fn vista_servidores(taller: State<'_, Taller>) -> Vec<u16> {
    taller.navegador.servidores()
}

/// Abre la ventana o, si ya está, la lleva a esa dirección.
#[tauri::command(async)]
pub fn vista_abrir(app: AppHandle, taller: State<'_, Taller>, direccion: String) -> Result<Vista, ErrorNavegador> {
    let ajustes = nucleo::leer_ajustes(&taller.base).map_err(|e| ErrorNavegador::Fallo(e.to_string()))?;
    if !ajustes.vista {
        return Err(ErrorNavegador::Apagado);
    }
    let pagina = taller.navegador.direccion(&direccion)?;
    let url = pagina.parse::<tauri::Url>().map_err(|_| ErrorNavegador::Afuera)?;
    if let Some(ya) = app.get_webview_window(NOMBRE) {
        ya.navigate(url).map_err(fallo)?;
        let _ = ya.set_focus();
    } else {
        let revisa = app.clone();
        WebviewWindowBuilder::new(&app, NOMBRE, WebviewUrl::External(url))
            .title("Vista previa")
            .inner_size(1100.0, 760.0)
            // Aparte de los datos de la app y del navegador de la persona.
            .data_directory(taller.datos.join("vista"))
            .on_navigation(move |url| {
                let taller = revisa.state::<Taller>();
                let suya = url.as_str() == "about:blank" || taller.navegador.direccion(url.as_str()).is_ok();
                if !suya {
                    let lugar = format!("{}://{}", url.scheme(), url.host_str().unwrap_or_default());
                    *revisa.state::<Detenida>().0.lock().unwrap_or_else(PoisonError::into_inner) = Some(lugar);
                }
                suya
            })
            .on_new_window(|_, _| NewWindowResponse::Deny)
            .on_download(|_, _| false)
            .on_page_load(|ventana, carga| {
                if carga.event() == PageLoadEvent::Finished {
                    let _ = ventana.set_title(&format!("Vista previa: {}", carga.url()));
                }
            })
            .build()
            .map_err(fallo)?;
    }
    Ok(Vista { pagina: Some(pagina), ..Vista::default() })
}

#[tauri::command(async)]
pub fn vista_senalar(app: AppHandle, taller: State<'_, Taller>, senalar: bool) -> Result<(), ErrorNavegador> {
    let ventana = ventana(&app)?;
    ventana.eval(taller.navegador.guion(senalar)).map_err(fallo)?;
    if senalar {
        let _ = ventana.set_focus();
    }
    Ok(())
}

#[tauri::command(async)]
pub fn vista_leer(app: AppHandle, taller: State<'_, Taller>) -> Result<Vista, ErrorNavegador> {
    let Ok(ventana) = ventana(&app) else { return Ok(Vista::default()) };
    let detenida = app.state::<Detenida>().0.lock().unwrap_or_else(PoisonError::into_inner).take();
    let pagina = ventana.url().ok().map(|u| u.to_string());
    let (enviar, recibir) = mpsc::channel();
    let pregunta = taller.navegador.pregunta();
    ventana.eval_with_callback(pregunta, move |dice| drop(enviar.send(dice))).map_err(fallo)?;
    let dice = recibir.recv_timeout(ESPERA).map_err(|_| ErrorNavegador::Tarde)?;
    let (senalando, senalado) = taller.navegador.entender(&dice);
    if senalado.is_some()
        && let Some(principal) = app.get_webview_window("principal")
    {
        let _ = principal.set_focus();
    }
    Ok(Vista { pagina, senalando, senalado, detenida })
}

#[tauri::command(async)]
pub fn vista_cerrar(app: AppHandle) -> Result<(), ErrorNavegador> {
    ventana(&app).map_or(Ok(()), |v| v.destroy().map_err(fallo))
}
