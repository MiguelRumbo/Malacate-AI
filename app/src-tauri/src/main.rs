//! Arma los módulos, abre la ventana y le pasa los avisos. Sin lógica de negocio.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actualizar;
mod bandeja;
mod comandos;
mod demo;
mod demo_conector;
mod demo_github;
mod demo_nube;
mod notificar;
mod portapapeles;
mod taller;
mod vista;

use contratos::avisos::Aviso;
use contratos::hilos::Estado;
use contratos::permisos::{Accion, Solicitud};
use contratos::respaldos::Respaldo;
use std::error::Error;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use taller::Taller;
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

fn main() -> ExitCode {
    // Así se abre a sí misma para encerrar a una IA (ADR 0042).
    if let Some(codigo) = aislamiento::atender(std::env::args_os().skip(1)) {
        return codigo;
    }
    // Así lo abre la CLI de una IA para pedir ayudantes: sin ventana, solo pasa mensajes a la app (ADR 0016).
    let mut argumentos = std::env::args_os().skip(1);
    let primero = argumentos.next();
    if primero.as_ref().is_some_and(|a| a == demo_nube::ARGUMENTO) {
        demo_nube::atender(argumentos);
        return ExitCode::SUCCESS;
    }
    if primero.as_ref().is_some_and(|a| a == demo_conector::ARGUMENTO) {
        demo_conector::atender();
        return ExitCode::SUCCESS;
    }
    // Y así lo abre antes de cada acción, para saber si procede (ADR 0045).
    if primero.as_ref().is_some_and(|a| a == "filtro") {
        let Some(llave) = argumentos.next() else { return ExitCode::from(2) };
        let revisado = delegacion::filtro(llave.as_ref(), std::io::stdin().lock());
        if argumentos.next().is_some_and(|a| a == motores::PARA_ANTIGRAVITY) {
            println!("{}", motores::para_antigravity(&revisado));
            return ExitCode::SUCCESS;
        }
        return match revisado {
            Ok(()) => ExitCode::SUCCESS,
            Err(por_que) => {
                eprintln!("{por_que}");
                ExitCode::from(2)
            }
        };
    }
    if primero.is_some_and(|a| a == "ayudantes") {
        let Some(llave) = argumentos.next() else { return ExitCode::from(2) };
        return match delegacion::puente(llave.as_ref(), std::io::stdin().lock(), std::io::stdout()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(vista::solo_principal(tauri::generate_handler![
            actualizar::version_instalada,
            actualizar::buscar_version,
            actualizar::actualizar,
            comandos::proyectos,
            comandos::elegir_carpeta,
            comandos::registrar_proyecto,
            comandos::agregar_repositorio,
            comandos::quitar_repositorio,
            comandos::motores,
            comandos::hilo_principal,
            comandos::hilos,
            comandos::copias,
            comandos::retomar_copia,
            comandos::abrir_hilo,
            comandos::encadenar_hilo,
            comandos::encadenados,
            comandos::abrir_encadenado,
            comandos::quitar_encadenado,
            comandos::bifurcar,
            comandos::buscar,
            comandos::deshacible,
            comandos::deshacer,
            comandos::rehacer,
            comandos::abrir_propuesta,
            comandos::manual,
            comandos::sugerir_preparar,
            comandos::ensayar_reparto,
            comandos::balance,
            comandos::estado_del_balanceador,
            comandos::actualizar_balanceador,
            comandos::planear_afinacion,
            comandos::afinar_balanceador,
            comandos::detener_afinacion,
            comandos::borrar_afinaciones,
            comandos::terminar_hilo,
            comandos::juntar_hilo,
            comandos::archivar_hilo,
            comandos::borrar_hilo,
            comandos::restaurar_hilo,
            comandos::vaciar_hilo,
            comandos::historia,
            comandos::cola,
            comandos::enviar,
            comandos::guardar_imagen,
            comandos::imagen,
            comandos::retirar,
            comandos::detener,
            comandos::continuar,
            comandos::entorno,
            comandos::visto,
            comandos::pedir_recorrido,
            comandos::recorrido,
            comandos::capturas,
            comandos::de_fuera,
            comandos::asomarse,
            comandos::traer_conversaciones,
            comandos::cambios,
            comandos::detalle,
            comandos::archivos,
            comandos::archivo,
            comandos::mapa,
            comandos::notas,
            comandos::anotar,
            comandos::cambiar_nota,
            comandos::quitar_nota,
            comandos::enviar_notas,
            comandos::github_repositorio,
            comandos::recuerdos,
            comandos::responder_recuerdo,
            comandos::agentes,
            comandos::crear_agente,
            comandos::cambiar_agente,
            comandos::encender_agente,
            comandos::quitar_agente,
            comandos::archivos_de_ia,
            comandos::interpretar_archivos,
            comandos::detener_interpretar,
            comandos::no_interpretar,
            comandos::encender_propuesta,
            comandos::conectores,
            comandos::crear_conector,
            comandos::cambiar_conector,
            comandos::encender_conector,
            comandos::apagar_conector,
            comandos::skills,
            comandos::elegir_skill,
            comandos::sumar_hallada,
            comandos::quitar_capacidad,
            comandos::repartir_capacidad,
            comandos::en_tu_equipo,
            comandos::traer_agente,
            comandos::de_cuenta,
            comandos::buscar_de_cuenta,
            comandos::usar_de_cuenta,
            comandos::mandar_archivos,
            comandos::agenda,
            comandos::vigias,
            comandos::encargar_pull,
            comandos::soltar_pull,
            comandos::crear_cita,
            comandos::cambiar_cita,
            comandos::encender_cita,
            comandos::quitar_cita,
            comandos::empezar_cita,
            comandos::pipelines,
            comandos::crear_pipeline,
            comandos::cambiar_pipeline,
            comandos::quitar_pipeline,
            comandos::iniciar_corrida,
            comandos::corridas,
            comandos::aprobar_corrida,
            comandos::corregir_corrida,
            comandos::repetir_corrida,
            comandos::saltar_paso,
            comandos::detener_corrida,
            comandos::dejar_corrida,
            comandos::comparar,
            comandos::comparaciones,
            comandos::una_comparacion,
            comandos::guardar_leccion,
            comandos::detalle_comparado,
            comandos::detener_comparacion,
            comandos::seguir_comparacion,
            comandos::elegir_comparada,
            comandos::github_pulls,
            comandos::github_pull,
            comandos::github_issues,
            comandos::github_issue,
            comandos::github_salida,
            comandos::github_guardar,
            comandos::github_publicar,
            comandos::github_comentar,
            comandos::github_pedir_revision,
            comandos::github_unir,
            comandos::github_abrir,
            comandos::resultados,
            comandos::desglose,
            comandos::liberar,
            comandos::permisos_pendientes,
            comandos::resolver_permiso,
            comandos::contestar_pregunta,
            comandos::cambiar_reglas,
            comandos::permitir_siempre,
            comandos::permitir_programas,
            comandos::reglas_de_permiso,
            comandos::agregar_freno,
            comandos::quitar_regla,
            comandos::ajustes,
            comandos::cambiar_ajustes,
            comandos::aislamiento,
            comandos::cambiar_aislamiento,
            comandos::comprobar_aislamiento,
            comandos::archivos_tapados,
            comandos::contenedor_de_aws,
            comandos::banco,
            comandos::crear_banco,
            comandos::abrir_banco,
            comandos::cerrar_banco,
            comandos::cambiar_maestra,
            comandos::borrar_banco,
            comandos::credenciales,
            comandos::guardar_credencial,
            comandos::borrar_credencial,
            comandos::entrar_con,
            comandos::respaldos,
            comandos::respaldar,
            comandos::borrar_respaldo,
            comandos::guardar_respaldo_en,
            comandos::volver_a_respaldo,
            comandos::equipo,
            comandos::abrir_terminal,
            comandos::leer_terminal,
            comandos::escribir_terminal,
            comandos::ajustar_terminal,
            comandos::cerrar_terminal,
            comandos::nube_revisar,
            comandos::nube_permitir,
            comandos::nube_mandar,
            comandos::nube_mandados,
            comandos::nube_olvidar,
            comandos::nube_ver,
            comandos::extensiones,
            comandos::poner_extension,
            comandos::docker_estado,
            comandos::docker_contenedores,
            comandos::docker_medidas,
            comandos::docker_mover,
            comandos::docker_registros,
            comandos::docker_correr,
            comandos::docker_imagenes,
            comandos::docker_quitar_imagen,
            comandos::docker_prestar,
            comandos::bases_conexiones,
            comandos::bases_guardar,
            comandos::bases_quitar,
            comandos::bases_prestar,
            comandos::bases_abrir,
            comandos::bases_cerrar,
            comandos::bases_estructura,
            comandos::bases_columnas,
            comandos::bases_consultar,
            comandos::bases_detener,
            comandos::bases_perfiles,
            comandos::bases_elegir_archivo,
            comandos::consumo,
            comandos::usos,
            comandos::exportar_consumo,
            comandos::buscar_consumo_anterior,
            comandos::sumar_consumo_anterior,
            comandos::quitar_consumo_anterior,
            comandos::consumo_en_pausa,
            comandos::pausar_consumo,
            comandos::borrar_consumo,
            comandos::aprendido,
            comandos::responder_ajuste,
            comandos::deshacer_ajuste,
            comandos::pausar_aprendizaje,
            comandos::borrar_aprendizaje,
            comandos::cuotas,
            comandos::actualizar_cuotas,
            comandos::paquete,
            comandos::decisiones,
            comandos::guardar_decision,
            comandos::cambiar_decision,
            comandos::quitar_decision,
            comandos::adjuntos,
            comandos::elegir_para_adjuntar,
            comandos::adjuntar,
            comandos::adjuntar_enlace,
            comandos::cambiar_adjunto,
            comandos::quitar_adjunto,
            portapapeles::imagen_copiada,
            vista::vista_servidores,
            vista::vista_abrir,
            vista::vista_senalar,
            vista::vista_leer,
            vista::vista_foto,
            vista::vista_recargar,
            vista::vista_cerrar,
            vista::pagina_de_ia,
            vista::tomar_pagina,
            vista::cerrar_pagina,
            comandos::ventanas_abiertas,
            comandos::prestar_ventana,
            comandos::escritorio_de_ia,
            comandos::recorte_de_ia,
            comandos::tomar_escritorio,
            comandos::quitar_ventana,
        ]))
        .setup(|app| {
            if let Err(error) = preparar(app.handle()) {
                if let Some(falla) = error.downcast_ref::<taller::NoAbre>().cloned()
                    && let Some((respaldos, uno)) = falla.para_volver()
                {
                    ofrecer_respaldo(app.handle(), &falla.texto, respaldos, uno);
                    return Ok(());
                }
                let salida = app.handle().clone();
                // Sigue sin su ventana, o la persona no la encontró: que la enseñe.
                if let Some(taller::NoAbre { ya_abierta: Some(datos), .. }) = error.downcast_ref()
                    && bandeja::pedir_que_vuelva(datos)
                {
                    salida.exit(0);
                    return Ok(());
                }
                app.dialog()
                    .message(error.to_string())
                    .title("Malacate no se pudo abrir")
                    .kind(MessageDialogKind::Error)
                    .show(move |_| salida.exit(1));
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("la configuración de la ventana es válida")
        .run(|app, evento| {
            if let RunEvent::Exit = evento
                && let Some(taller) = app.try_state::<Taller>()
            {
                taller.cerrar();
            }
        });
    ExitCode::SUCCESS
}

/// Con `MALACATE_DATOS`, esa carpeta en vez de la de siempre. Si no se puede usar, falla: nunca abre los datos de siempre
/// cuando se pidió otra cosa.
fn carpeta_de_datos<E: Error + 'static>(
    pedida: Option<OsString>,
    comun: impl FnOnce() -> Result<PathBuf, E>,
) -> Result<PathBuf, Box<dyn Error>> {
    let Some(pedida) = pedida.map(PathBuf::from) else { return Ok(comun()?) };
    if !pedida.is_absolute() {
        return Err("MALACATE_DATOS debe ser una ruta completa. No se abrió nada.".into());
    }
    Ok(pedida)
}

/// Los datos no abren, pero hay una copia que sí. Lo que no abrió se aparta, no se borra.
fn ofrecer_respaldo(app: &AppHandle, por_que: &str, respaldos: nucleo::Respaldos, uno: Respaldo) {
    let salida = app.clone();
    let horas = (nucleo::ahora() - uno.cuando) / (60 * 60 * 1000);
    let hace = match horas {
        ..1 => "menos de una hora".to_string(),
        1 => "1 hora".into(),
        2..48 => format!("{horas} horas"),
        _ => format!("{} días", horas / 24),
    };
    app.dialog()
        .message(format!(
            "{por_que}\n\nHay un respaldo de hace {hace}. Lo de ahora no se borra: queda guardado aparte."
        ))
        .title("Malacate no se pudo abrir")
        .kind(MessageDialogKind::Error)
        .buttons(MessageDialogButtons::OkCancelCustom("Volver al respaldo".into(), "Cerrar".into()))
        .show(
            move |si| if si && respaldos.pedir_volver(&uno.nombre).is_ok() { salida.restart() } else { salida.exit(1) },
        );
}

fn preparar(app: &AppHandle) -> Result<(), Box<dyn Error>> {
    let simulado = std::env::var_os("MALACATE_SIMULADO").is_some_and(|v| v == "1");
    let datos = carpeta_de_datos(std::env::var_os("MALACATE_DATOS"), || app.path().app_data_dir())?;
    let datos = if simulado { datos.join("simulado") } else { datos };
    let casa = app.path().home_dir()?;
    let (registros, lugares) = if simulado {
        (demo::registros(&datos), taller::lugares(&demo_conector::casa(&datos)))
    } else {
        (taller::registros(&casa), taller::lugares(&casa))
    };
    let motores = |aislamiento| if simulado { demo::motores() } else { taller::motores(aislamiento, &datos) };
    let mut taller = Taller::abrir(&datos, &casa, motores, registros, lugares)?;
    if simulado {
        demo_conector::poner(&*taller.capacidades);
        let github = Arc::new(demo_github::GitHubDemo::nuevo(taller.git.clone()));
        taller = taller.con_github(github)?;
        demo::inventar_registros(&datos, &taller.proyectos.listar().unwrap_or_default());
    }

    // Antes de abrir la ventana: así no nace con otros colores.
    app.set_theme(comandos::tema(&nucleo::leer_ajustes(&taller.base)?));
    let avisos = taller.avisos.escuchar();
    let respaldos = taller.respaldos.clone();
    std::thread::spawn(move || {
        loop {
            // Si no se pudo, se intenta en la siguiente vuelta; Ajustes dice de cuándo es el último.
            let _ = respaldos.diario();
            std::thread::sleep(std::time::Duration::from_secs(60 * 60));
        }
    });
    app.manage(taller);
    app.manage(vista::Detenida::default());
    app.manage(vista::Foto::default());
    app.state::<Taller>().navegador.conectar(std::sync::Arc::new(vista::DeIas::nuevas(app)));
    let pantalla = app.clone();
    std::thread::spawn(move || {
        for aviso in avisos {
            // La otra app quedó adelante y tapa la pregunta.
            if let Aviso::Permiso(Solicitud { accion: Accion::Manejar { .. }, .. }) = &aviso
                && let Some(ventana) = pantalla.get_webview_window("principal")
            {
                let _ = ventana.set_focus();
                let _ = ventana.request_user_attention(Some(tauri::UserAttentionType::Critical));
            }
            let _ = pantalla.emit_to("principal", "aviso", aviso);
        }
    });

    let ventana = WebviewWindowBuilder::new(app, "principal", WebviewUrl::default())
        .title(if simulado { "Malacate (simulado)" } else { "Malacate" })
        .inner_size(1440.0, 900.0)
        .min_inner_size(960.0, 600.0)
        // Un enlace en la respuesta de una IA no puede llevarse la ventana a otra página.
        .on_navigation(|url| url.scheme() == "tauri" || cfg!(windows) && url.host_str() == Some("tauri.localhost"))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        // En Windows se queda con el arrastre y no deja ordenar las reglas.
        .disable_drag_drop_handler()
        .build()?;
    notificar::vigilar(app);
    bandeja::poner(app, &datos);
    let app = app.clone();
    ventana.on_window_event(move |evento| {
        if let WindowEvent::CloseRequested { api, .. } = evento {
            api.prevent_close();
            bandeja::al_cerrar(&app);
        }
    });
    Ok(())
}

/// Si ninguna IA trabaja, o la persona acepta detenerla. Espera la respuesta: nunca desde el hilo de la ventana.
fn se_puede_detener(app: &AppHandle, aviso: &str, titulo: &str, boton: &str) -> bool {
    // Un hilo que espera cuota no pregunta: al volver a abrir sigue esperando.
    let ocupada =
        app.state::<Taller>().estados().iter().any(|e| matches!(e, Estado::Trabajando | Estado::EsperaPermiso));
    !ocupada
        || app
            .dialog()
            .message(aviso)
            .title(titulo)
            .buttons(MessageDialogButtons::OkCancelCustom(boton.into(), "Seguir aquí".into()))
            .blocking_show()
}

/// Fuera del hilo de la ventana: cerrar espera a que cada IA termine.
fn cerrar(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let aviso = "Una IA sigue trabajando. Si cierras, se detiene: lo hecho queda guardado y podrás continuar.";
        if se_puede_detener(&app, aviso, "¿Cerrar Malacate?", "Cerrar") {
            app.state::<Taller>().cerrar();
            app.exit(0);
        }
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rnf_04_unos_datos_aparte_nunca_abren_los_de_siempre() {
        let comun = || Ok::<_, std::io::Error>(PathBuf::from("siempre"));
        assert_eq!(carpeta_de_datos(None, comun).unwrap(), PathBuf::from("siempre"));
        let aparte = std::env::temp_dir().join("aparte");
        assert_eq!(carpeta_de_datos(Some(aparte.clone().into()), comun).unwrap(), aparte);
        for mala in ["", "aparte", "~/aparte"] {
            assert!(carpeta_de_datos(Some(mala.into()), comun).is_err(), "{mala}");
        }
    }
}
