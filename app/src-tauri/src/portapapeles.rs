//! La imagen copiada. En Linux la ventana avisa que se pegó algo, pero no entrega la imagen.

use tauri::ipc::Response;

/// Se pide solo cuando la persona pega. Vacío: no hay una imagen copiada.
#[tauri::command(async)]
pub fn imagen_copiada(app: tauri::AppHandle) -> Response {
    Response::new(leer(&app).unwrap_or_default())
}

#[cfg(target_os = "linux")]
fn leer(app: &tauri::AppHandle) -> Option<Vec<u8>> {
    let (enviar, recibir) = std::sync::mpsc::channel();
    let pedir = app.run_on_main_thread(move || {
        gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD).request_image(move |_, imagen| {
            // Sin apretarla mucho: la pantalla la vuelve a dibujar.
            let _ = enviar.send(imagen.and_then(|i| i.save_to_bufferv("png", &[("compression", "1")]).ok()));
        });
    });
    pedir.ok()?;
    recibir.recv_timeout(std::time::Duration::from_secs(5)).ok()?
}

/// En Windows y macOS la ventana sí la entrega al pegar.
#[cfg(not(target_os = "linux"))]
fn leer(_: &tauri::AppHandle) -> Option<Vec<u8>> {
    None
}
