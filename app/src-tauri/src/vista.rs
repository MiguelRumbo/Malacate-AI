//! La ventana de la vista previa (ADR 0021) y las de las páginas que maneja una IA (ADR 0031). La página de adentro no
//! puede llamar a la app: la app le pregunta a ella.

use crate::taller::Taller;
use contratos::hilos::ErrorHilos;
use contratos::navegador::{ErrorNavegador, PaginaDeIa, Recuadro, Ventanas, Vista};
use std::collections::HashMap;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tauri::ipc::Invoke;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

const NOMBRE: &str = "vista";
const ESPERA: Duration = Duration::from_secs(3);

/// La última dirección a la que la página quiso ir y no se le dejó.
#[derive(Default)]
pub struct Detenida(Mutex<Option<String>>);

/// Cómo se veía lo último que se señaló, en PNG. Se guarda solo si la persona sigue con la nota.
#[derive(Default)]
pub struct Foto(Mutex<Option<Vec<u8>>>);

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
                let suya = ["about:blank", "about:srcdoc"].contains(&url.as_str())
                    || taller.navegador.direccion(url.as_str()).is_ok();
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
    let senalado = senalado.map(|(suyo, recuadro)| {
        let foto = recuadro.and_then(|r| fotografiar(&ventana, Some(r)));
        *app.state::<Foto>().0.lock().unwrap_or_else(PoisonError::into_inner) = foto;
        suyo
    });
    if senalado.is_some()
        && let Some(principal) = app.get_webview_window("principal")
    {
        let _ = principal.set_focus();
    }
    Ok(Vista { pagina, senalando, senalado, detenida })
}

/// Guarda la foto de lo señalado. `None`: no la hay.
#[tauri::command(async)]
pub fn vista_foto(app: AppHandle, taller: State<'_, Taller>, proyecto: i64) -> Result<Option<i64>, ErrorHilos> {
    let foto = app.state::<Foto>().0.lock().unwrap_or_else(PoisonError::into_inner).take();
    foto.map(|datos| taller.hilos.guardar_imagen(proyecto, &datos)).transpose()
}

/// La ventana se fotografía ella misma. Con `r` se recorta lo señalado; si algo falla, la nota va sin imagen.
#[cfg(target_os = "linux")]
fn fotografiar(ventana: &WebviewWindow, r: Option<Recuadro>) -> Option<Vec<u8>> {
    use gtk::{cairo, gdk, gio};
    use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebViewExt};
    let (enviar, recibir) = mpsc::channel();
    let recortar = move |foto: cairo::Surface| {
        let foto = cairo::ImageSurface::try_from(foto).ok()?;
        let Some(r) = r else {
            return gdk::pixbuf_get_from_surface(&foto, 0, 0, foto.width(), foto.height())?
                .save_to_bufferv("png", &[])
                .ok();
        };
        let escala = f64::from(foto.width()) / r.ventana;
        let punto = |n: f64, tope: i32| ((n * escala).round() as i32).clamp(0, tope);
        let (x, y) = (punto(r.x, foto.width() - 1), punto(r.y, foto.height() - 1));
        let ancho = punto(r.ancho, foto.width() - x).max(1);
        let alto = punto(r.alto, foto.height() - y).max(1);
        gdk::pixbuf_get_from_surface(&foto, x, y, ancho, alto)?.save_to_bufferv("png", &[]).ok()
    };
    let pedir = ventana.with_webview(move |vista| {
        let nada = None::<&gio::Cancellable>;
        vista.inner().snapshot(SnapshotRegion::Visible, SnapshotOptions::NONE, nada, move |foto| {
            let _ = enviar.send(foto.ok().and_then(recortar));
        });
    });
    pedir.ok()?;
    recibir.recv_timeout(ESPERA).ok()?
}

/// Pedírselo a la propia ventana exige código sin las garantías de Rust, y aquí no se usa. Entera la toma el sistema, aunque
/// otra la tape. De una nota no hay recorte.
#[cfg(windows)]
fn fotografiar(ventana: &WebviewWindow, r: Option<Recuadro>) -> Option<Vec<u8>> {
    let id = ventana.hwnd().ok()?.0 as usize as u32;
    if r.is_some() { None } else { escritorio::fotografiar(id) }
}

#[cfg(not(any(target_os = "linux", windows)))]
fn fotografiar(_: &WebviewWindow, _: Option<Recuadro>) -> Option<Vec<u8>> {
    None
}

#[tauri::command(async)]
pub fn vista_recargar(app: AppHandle) -> Result<(), ErrorNavegador> {
    ventana(&app)?.eval("location.reload()").map_err(fallo)
}

#[tauri::command(async)]
pub fn vista_cerrar(app: AppHandle) -> Result<(), ErrorNavegador> {
    ventana(&app).map_or(Ok(()), |v| v.destroy().map_err(fallo))
}

/// Una página lenta no detiene a la IA para siempre: después lee lo que haya.
const CARGA: Duration = Duration::from_secs(20);

pub struct DeIas {
    app: AppHandle,
    /// Quién espera a que termine de cargar la página de cada hilo.
    cargas: Arc<Mutex<HashMap<i64, Sender<()>>>>,
}

impl DeIas {
    pub fn nuevas(app: &AppHandle) -> Self {
        Self { app: app.clone(), cargas: Arc::default() }
    }

    fn ventana(&self, hilo: i64) -> Option<WebviewWindow> {
        self.app.get_webview_window(&format!("ia-{hilo}"))
    }

    fn cargas(cargas: &Mutex<HashMap<i64, Sender<()>>>) -> MutexGuard<'_, HashMap<i64, Sender<()>>> {
        cargas.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn abrir(&self, hilo: i64, url: tauri::Url) -> tauri::Result<()> {
        let (revisa, cierra) = (self.app.clone(), self.app.clone());
        let cargas = self.cargas.clone();
        let ventana = WebviewWindowBuilder::new(&self.app, format!("ia-{hilo}"), WebviewUrl::External(url))
            .title("La IA maneja esta página")
            .inner_size(1100.0, 760.0)
            .focused(false)
            // Nace vacía: ni las sesiones de la persona ni lo que dejó otra IA.
            .incognito(true)
            .initialization_script(navegador::AVISOS)
            .on_navigation(move |url| revisa.state::<Taller>().navegador.deja_ir(hilo, url.as_str()))
            .on_new_window(|_, _| NewWindowResponse::Deny)
            .on_download(|_, _| false)
            .on_page_load(move |_, carga| {
                if carga.event() == PageLoadEvent::Finished
                    && let Some(espera) = Self::cargas(&cargas).remove(&hilo)
                {
                    let _ = espera.send(());
                }
            })
            .build()?;
        ventana.on_window_event(move |evento| {
            if matches!(evento, WindowEvent::Destroyed) {
                let app = cierra.clone();
                std::thread::spawn(move || app.state::<Taller>().navegador.cerrar(hilo));
            }
        });
        Ok(())
    }
}

impl Ventanas for DeIas {
    fn ir(&self, hilo: i64, direccion: &str) -> Result<(), String> {
        let url = direccion.parse::<tauri::Url>().map_err(|_| "Esa dirección no se entiende".to_string())?;
        let (enviar, recibir) = mpsc::channel();
        Self::cargas(&self.cargas).insert(hilo, enviar);
        let hecho = match self.ventana(hilo) {
            Some(ya) => ya.navigate(url),
            None => self.abrir(hilo, url),
        };
        hecho.map_err(|e| format!("No se pudo abrir la ventana: {e}"))?;
        let _ = recibir.recv_timeout(CARGA);
        Ok(())
    }

    fn donde(&self, hilo: i64) -> Option<String> {
        self.ventana(hilo)?.url().ok().map(|u| u.to_string())
    }

    fn correr(&self, hilo: i64, guion: &str) -> Result<String, String> {
        let ventana = self.ventana(hilo).ok_or("La página se cerró. Ábrela otra vez si hace falta.")?;
        let (enviar, recibir) = mpsc::channel();
        ventana.eval_with_callback(guion, move |dice| drop(enviar.send(dice))).map_err(|e| e.to_string())?;
        recibir.recv_timeout(CARGA).map_err(|_| "La página no contesta.".into())
    }

    fn rotular(&self, hilo: i64, titulo: &str) {
        if let Some(ventana) = self.ventana(hilo) {
            let _ = ventana.set_title(titulo);
        }
    }

    fn foto(&self, hilo: i64) -> Result<Vec<u8>, String> {
        let ventana = self.ventana(hilo).ok_or("La página se cerró. Ábrela otra vez si hace falta.")?;
        fotografiar(&ventana, None).ok_or_else(|| "En este equipo no se pudo tomar la foto. Sigue sin ella.".into())
    }

    fn cerrar(&self, hilo: i64) {
        if let Some(ventana) = self.ventana(hilo) {
            let _ = ventana.destroy();
        }
    }
}

#[tauri::command(async)]
pub fn pagina_de_ia(taller: State<'_, Taller>, hilo: i64) -> Option<PaginaDeIa> {
    taller.navegador.de_ia(hilo)
}

#[tauri::command(async)]
pub fn tomar_pagina(app: AppHandle, taller: State<'_, Taller>, hilo: i64, tomada: bool) {
    taller.navegador.tomar(hilo, tomada);
    if tomada && let Some(ventana) = app.get_webview_window(&format!("ia-{hilo}")) {
        let _ = ventana.set_focus();
    }
}

#[tauri::command(async)]
pub fn cerrar_pagina(taller: State<'_, Taller>, hilo: i64) {
    taller.navegador.cerrar(hilo);
}
