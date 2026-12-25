//! Versiones nuevas (RF-85, ADR 0038). `github` las busca y las baja; aquí se comprueban y se instalan.

use crate::se_puede_detener;
use crate::taller::Taller;
use contratos::actualizaciones::{ErrorActualizar, VersionNueva};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, TryLockError};
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

/// Los hilos ya se cerraron para instalar: si no se pudo, hay que volver a abrir.
static CERRADA: AtomicBool = AtomicBool::new(false);

fn fallo(e: impl std::fmt::Display) -> ErrorActualizar {
    ErrorActualizar::Fallo(e.to_string())
}

/// Lo que dice `latest.json`, o `None` si no es más nueva que esta. Sin red: lo bajó `github`.
fn leer<R: Runtime>(app: &AppHandle<R>, latest: &str) -> Result<Option<Update>, ErrorActualizar> {
    let latest = serde_json::from_str(latest).map_err(fallo)?;
    let cerrar = app.clone();
    // Solo Windows lo llama, justo antes de abrir el instalador y salir.
    let actualizador = app.updater_builder().on_before_exit(move || {
        CERRADA.store(true, Ordering::SeqCst);
        if let Some(taller) = cerrar.try_state::<Taller>() {
            taller.cerrar();
        }
        cerrar.cleanup_before_exit();
    });
    actualizador.build().map_err(fallo)?.restore_update(latest).map_err(|e| match e {
        Error::TargetNotFound(_) | Error::TargetsNotFound(_) => ErrorActualizar::SinInstalador,
        otro => fallo(otro),
    })
}

fn buscar(app: &AppHandle, taller: &Taller) -> Result<Option<Update>, ErrorActualizar> {
    let latest = taller.github.ultima_version().map_err(ErrorActualizar::GitHub)?;
    latest.map_or(Ok(None), |latest| leer(app, &latest))
}

/// La firma es de quien publica y de esa versión.
fn comprobar(nueva: &Update, bajado: &[u8]) -> Result<(), ErrorActualizar> {
    nueva.verify(bajado).map_err(|_| ErrorActualizar::Falsa)
}

fn archivo(nueva: &Update) -> Result<&str, ErrorActualizar> {
    let ultimo = nueva.download_url.path_segments().and_then(|mut partes| partes.next_back());
    ultimo.filter(|nombre| !nombre.is_empty()).ok_or(ErrorActualizar::SinInstalador)
}

#[tauri::command(async)]
pub fn version_instalada(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command(async)]
pub fn buscar_version(app: AppHandle, taller: State<'_, Taller>) -> Result<Option<VersionNueva>, ErrorActualizar> {
    let nueva = buscar(&app, &taller)?;
    Ok(nueva.map(|n| VersionNueva { version: n.version, notas: n.body.unwrap_or_default() }))
}

/// `false`: la persona prefirió no detener a la IA. De la pantalla no se toma nada.
#[tauri::command(async)]
pub fn actualizar(app: AppHandle, taller: State<'_, Taller>) -> Result<bool, ErrorActualizar> {
    static UNA: Mutex<()> = Mutex::new(());
    let _una = match UNA.try_lock() {
        Ok(una) => una,
        Err(TryLockError::Poisoned(rota)) => rota.into_inner(),
        Err(TryLockError::WouldBlock) => return Err(fallo("Ya se está actualizando")),
    };
    let nueva = buscar(&app, &taller)?.ok_or(ErrorActualizar::AlDia)?;
    // Un programa de desarrollo no salió de un instalador: no hay qué reemplazar.
    if cfg!(debug_assertions) && tauri::utils::platform::bundle_type().is_none() {
        return Err(ErrorActualizar::SinInstalador);
    }
    let bajado = taller.github.bajar_de_version(&nueva.version, archivo(&nueva)?);
    let bajado = bajado.map_err(ErrorActualizar::GitHub)?;
    comprobar(&nueva, &bajado)?;
    let aviso = "Una IA sigue trabajando. Si actualizas, se detiene: lo hecho queda guardado y podrás continuar.";
    if !se_puede_detener(&app, aviso, "¿Actualizar Malacate?", "Actualizar") {
        return Ok(false);
    }
    // En Windows, si se abre el instalador, de aquí no se vuelve.
    if let Err(error) = nueva.install(&bajado) {
        if CERRADA.load(Ordering::SeqCst) {
            app.dialog()
                .message(format!("No se pudo instalar: {error}\n\nMalacate se va a abrir de nuevo, como estaba."))
                .title("No se actualizó")
                .kind(MessageDialogKind::Error)
                .blocking_show();
            app.restart();
        }
        return Err(fallo(error));
    }
    // Al salir se cierran los hilos, como con la ventana.
    app.restart()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;
    use tauri::test::{mock_builder, mock_context, noop_assets};

    const INSTALADOR: &[u8] = b"Malacate de mentira\n";
    const LLAVE: &str = include_str!("../pruebas/llave.pub");
    const PROPIA: &str = include_str!("../pruebas/propia.sig");

    /// Una app 0.1.0 con la llave de prueba, sin ventana.
    fn app(llave: &str) -> tauri::App<tauri::test::MockRuntime> {
        let mut contexto = mock_context(noop_assets());
        let ajustes = json!({"pubkey": llave.trim(), "endpoints": ["https://sin-red.invalid"]});
        contexto.config_mut().plugins.0.insert("updater".into(), ajustes);
        mock_builder().plugin(tauri_plugin_updater::Builder::new().build()).build(contexto).unwrap()
    }

    fn latest(version: &str, firma: &str, plataforma: &str) -> String {
        let url = "https://github.com/x/y/releases/download/v/Malacate-setup.exe";
        let suya = json!({"url": url, "signature": firma.trim()});
        json!({"version": version, "notes": "Novedades", "platforms": {plataforma: suya}}).to_string()
    }

    fn aqui() -> String {
        format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
    }

    fn nueva(llave: &str, firma: &str) -> Update {
        leer(app(llave).handle(), &latest("9.9.9", firma, &aqui())).unwrap().unwrap()
    }

    #[test]
    fn rf_85_acepta_lo_que_firmo_quien_publica() {
        let nueva = nueva(LLAVE, PROPIA);
        assert_eq!((nueva.version.as_str(), nueva.body.as_deref()), ("9.9.9", Some("Novedades")));
        assert_eq!(archivo(&nueva).unwrap(), "Malacate-setup.exe");
        assert_eq!(comprobar(&nueva, INSTALADOR), Ok(()));
    }

    #[test]
    fn rf_85_rechaza_un_archivo_cambiado_o_una_firma_que_no_toca() {
        let falsa = Err(ErrorActualizar::Falsa);
        assert_eq!(comprobar(&nueva(LLAVE, PROPIA), b"otra cosa"), falsa);
        for firma in [include_str!("../pruebas/ajena.sig"), include_str!("../pruebas/otra-version.sig"), "no es firma"]
        {
            assert_eq!(comprobar(&nueva(LLAVE, firma), INSTALADOR), falsa, "{firma}");
        }
        // Sin la llave todavía, no se instala nada.
        assert_eq!(comprobar(&nueva("", PROPIA), INSTALADOR), falsa);
    }

    #[test]
    fn rf_85_una_version_anterior_o_igual_no_se_ofrece() {
        let app = app(LLAVE);
        for version in ["0.0.1", "0.1.0"] {
            let json = latest(version, include_str!("../pruebas/anterior.sig"), &aqui());
            assert!(leer(app.handle(), &json).unwrap().is_none(), "{version}");
        }
    }

    #[test]
    fn rf_85_sin_instalador_para_este_equipo_o_con_datos_rotos() {
        let app = app(LLAVE);
        let ajeno = latest("9.9.9", PROPIA, "plan9-mips");
        assert_eq!(leer(app.handle(), &ajeno).err(), Some(ErrorActualizar::SinInstalador));
        assert!(matches!(leer(app.handle(), "<html>"), Err(ErrorActualizar::Fallo(_))));
    }
}
