//! Lo que la pantalla puede pedir. Cada comando llama a un solo servicio.

use crate::taller::Taller;
use contratos::agenda::{Cita, ErrorAgenda, Programa, Vigia};
use contratos::agentes::{Agente, ErrorAgentes, Ficha};
use contratos::aislamiento::{Comprobado, ErrorAislamiento, Proteccion, Restricciones};
use contratos::ajustes::{Ajustes, Apariencia};
use contratos::aprendizaje::{Aprendido, ErrorAprendizaje};
use contratos::balanceador::{Afinado, ErrorBalanceador, EstadoDelBalanceador, Nivel, PlanDeAfinar, PorNivel};
use contratos::bases::{Columna, Conexion, ErrorBases, FichaBase, Filas, Tabla};
use contratos::capacidades::{
    Capacidad, Conector, ConectorDeCuenta, EnTuEquipo, ErrorCapacidades, FichaConector, SinCuenta, Skill,
};
use contratos::comparaciones::{AComparar, Comparacion, ErrorComparaciones, Letra, Quedo};
use contratos::consumo::{ErrorConsumo, Filtro, Hallazgo, Informe, InformeDeUsos, Por};
use contratos::contexto::{Adjunto, Candidato, Decision, ErrorContexto, Paquete, Prueba, Recuerdo};
use contratos::credenciales::{Credencial, ErrorCredenciales, EstadoBanco, PorGuardar, Secreto};
use contratos::cuotas::{CuotaDeIa, ErrorCuotas};
use contratos::docker::{Contenedor, ErrorDocker, EstadoDocker, ImagenDocker, MedidaDocker, OrdenDocker, SalidaDocker};
use contratos::equipo::Equipo;
use contratos::escritorio::{ErrorEscritorio, EscritorioDeIa, VentanaAbierta};
use contratos::extensiones::{AccesoIa, EstadoExtension, Extension};
use contratos::git::{Cambios, Copia, Detalle, ErrorGit, Juntada};
use contratos::github::*;
use contratos::hilos::*;
use contratos::instrucciones::{DelProyecto, ErrorInstrucciones, Manda};
use contratos::motores::{ErrorMotor, Ia, Modelo, Motor};
use contratos::nube::{ErrorNube, Mandado, PorEncargar, PorMandar};
use contratos::permisos::{ErrorPermisos, Modo, Regla, Solicitud};
use contratos::pipelines::{Corrida, Encargo, ErrorPipelines, Pipeline, Receta};
use contratos::proyectos::{ErrorProyectos, Proyecto, Reglas};
use contratos::reparto::{Eleccion, Tarea};
use contratos::respaldos::{ClaseRespaldo, ErrorRespaldos, Respaldo};
use contratos::terminal::{ErrorTerminal, Tamano, Tramo};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, PoisonError};
use tauri::{AppHandle, Manager, State, Theme};
use tauri_plugin_dialog::DialogExt;

#[derive(Serialize)]
pub struct EstadoMotor {
    ia: Ia,
    version: Option<String>,
    problema: Option<String>,
    modelos: Vec<Modelo>,
    modos: Vec<Modo>,
}

const SIN_SESION: &str = "Inicia sesión";

#[tauri::command(async)]
pub fn proyectos(taller: State<'_, Taller>) -> Result<Vec<Proyecto>, ErrorProyectos> {
    taller.proyectos.listar()
}

#[tauri::command(async)]
pub fn elegir_carpeta(app: AppHandle, taller: State<'_, Taller>) -> Option<String> {
    let carpeta = app.dialog().file().blocking_pick_folder()?.into_path().ok()?;
    let texto = carpeta.display().to_string();
    *taller.elegida.lock().unwrap_or_else(PoisonError::into_inner) = Some(carpeta);
    Some(texto)
}

/// La carpeta no viene de la pantalla: es la que la persona eligió en el diálogo del sistema.
#[tauri::command(async)]
pub fn registrar_proyecto(taller: State<'_, Taller>, nombre: String, ia: Ia) -> Result<Proyecto, ErrorProyectos> {
    let elegida = taller.elegida.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let elegida = elegida.ok_or_else(|| ErrorProyectos::CarpetaInvalida("Elige primero una carpeta".into()))?;
    taller.proyectos.registrar(&elegida, &nombre, ia)
}

/// Suma al proyecto la carpeta que la persona eligió en el diálogo del sistema.
#[tauri::command(async)]
pub fn agregar_repositorio(taller: State<'_, Taller>, proyecto: i64) -> Result<Proyecto, ErrorProyectos> {
    let elegida = taller.elegida.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let elegida = elegida.ok_or_else(|| ErrorProyectos::CarpetaInvalida("Elige primero una carpeta".into()))?;
    taller.proyectos.agregar_repositorio(proyecto, &elegida)
}

#[tauri::command(async)]
pub fn quitar_repositorio(
    taller: State<'_, Taller>,
    proyecto: i64,
    carpeta: PathBuf,
) -> Result<Proyecto, ErrorProyectos> {
    taller.proyectos.quitar_repositorio(proyecto, &carpeta)
}

#[tauri::command(async)]
pub fn motores(taller: State<'_, Taller>) -> Vec<EstadoMotor> {
    let consultas: Vec<_> = taller
        .motores
        .iter()
        .cloned()
        .map(|motor| {
            std::thread::spawn(move || {
                let (ia, modos) = (motor.ia(), motor.modos());
                let sin_modos = modos.is_empty().then(|| "En este equipo no se puede limitar lo que hace".to_string());
                match motor.version() {
                    // Sin la lista de modelos todavía se puede trabajar con el de siempre.
                    Ok(version) => {
                        let modelos = motor.modelos();
                        let sin_sesion = matches!(modelos, Err(ErrorMotor::SinSesion)).then(|| SIN_SESION.to_string());
                        let (version, problema) = (Some(version), sin_modos.or(sin_sesion));
                        EstadoMotor { ia, version, problema, modelos: modelos.unwrap_or_default(), modos }
                    }
                    Err(error) => EstadoMotor {
                        ia,
                        version: None,
                        problema: Some(match error {
                            ErrorMotor::NoInstalado(_) => "Sin instalar".into(),
                            ErrorMotor::SinSesion => SIN_SESION.into(),
                            otro => otro.to_string(),
                        }),
                        modelos: Vec::new(),
                        modos,
                    },
                }
            })
        })
        .collect();
    consultas.into_iter().filter_map(|c| c.join().ok()).collect()
}

#[tauri::command(async)]
pub fn hilo_principal(taller: State<'_, Taller>, proyecto: i64) -> Result<Hilo, ErrorHilos> {
    taller.hilos.principal(proyecto)
}

#[tauri::command(async)]
pub fn hilos(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Hilo>, ErrorHilos> {
    taller.hilos.todos(proyecto)
}

#[tauri::command(async)]
pub fn copias(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Copia>, ErrorGit> {
    let proyecto = taller.proyectos.obtener(proyecto).map_err(|e| ErrorGit(format!("{e:?}")))?;
    let mut copias = Vec::new();
    for repositorio in proyecto.repositorios() {
        copias.extend(taller.git.copias(repositorio)?);
    }
    let ciegos = taller.hilos.ciegos(proyecto.id).map_err(|e| ErrorGit(format!("{e:?}")))?;
    let ciega = |c: &Copia| ciegos.iter().any(|h| h.copia.as_ref() == Some(&c.carpeta));
    copias.retain(|c| !c.carpeta.starts_with(&taller.papelera) && !ciega(c));
    Ok(copias)
}

/// `copia` viene de la pantalla, pero `hilos` solo acepta una que el repositorio reconozca.
#[tauri::command(async)]
pub fn retomar_copia(taller: State<'_, Taller>, proyecto: i64, copia: PathBuf) -> Result<Hilo, ErrorHilos> {
    taller.hilos.de_copia(proyecto, &copia)
}

#[tauri::command(async)]
pub fn bifurcar(taller: State<'_, Taller>, hilo: i64, turno: i64, titulo: String) -> Result<Abierto, ErrorHilos> {
    taller.hilos.bifurcar(hilo, turno, &titulo)
}

#[tauri::command(async)]
pub fn buscar(taller: State<'_, Taller>, que: String) -> Result<Vec<Encontrado>, ErrorHilos> {
    taller.hilos.buscar(&que)
}

#[tauri::command(async)]
pub fn deshacible(taller: State<'_, Taller>, hilo: i64) -> Result<Deshacible, ErrorHilos> {
    taller.hilos.deshacible(hilo)
}

#[tauri::command(async)]
pub fn deshacer(taller: State<'_, Taller>, hilo: i64, turno: i64) -> Result<Vec<String>, ErrorHilos> {
    taller.hilos.deshacer(hilo, turno)
}

#[tauri::command(async)]
pub fn rehacer(taller: State<'_, Taller>, hilo: i64, turno: i64) -> Result<Vec<String>, ErrorHilos> {
    taller.hilos.rehacer(hilo, turno)
}

#[tauri::command(async)]
pub fn abrir_hilo(taller: State<'_, Taller>, proyecto: i64, mut nuevo: Nuevo) -> Result<Abierto, ErrorHilos> {
    if let Some(pull) = nuevo.pull {
        let traido =
            carpeta_de(&taller, proyecto, nuevo.repositorio.clone()).and_then(|c| taller.github.traer(&c, pull));
        nuevo.desde = Some(traido.map_err(|e| match e {
            ErrorGitHub::Ajeno => ErrorHilos::Git(
                "Ese pull request viene de la copia de otra cuenta. Malacate no trae código de ahí.".into(),
            ),
            ErrorGitHub::Git(motivo) | ErrorGitHub::Fallo(motivo) => ErrorHilos::Git(motivo),
            otro => ErrorHilos::Git(format!("No se pudo traer el pull request ({otro:?}).")),
        })?);
    }
    taller.hilos.abrir(proyecto, nuevo)
}

#[tauri::command(async)]
pub fn encadenar_hilo(taller: State<'_, Taller>, proyecto: i64, nuevo: Nuevo) -> Result<Encadenado, ErrorHilos> {
    taller.hilos.encadenar(proyecto, nuevo)
}

#[tauri::command(async)]
pub fn encadenados(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Encadenado>, ErrorHilos> {
    taller.hilos.encadenados(proyecto)
}

#[tauri::command(async)]
pub fn abrir_encadenado(taller: State<'_, Taller>, id: i64) -> Result<Abierto, ErrorHilos> {
    taller.hilos.abrir_encadenado(id)
}

#[tauri::command(async)]
pub fn quitar_encadenado(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorHilos> {
    taller.hilos.quitar_encadenado(id)
}

#[tauri::command(async)]
pub fn sugerir_preparar(taller: State<'_, Taller>, proyecto: i64) -> Result<Option<String>, ErrorProyectos> {
    taller.proyectos.sugerir_preparar(proyecto)
}

#[tauri::command(async)]
pub fn manual(taller: State<'_, Taller>, proyecto: i64) -> Result<String, ErrorHilos> {
    taller.hilos.manual(proyecto)
}

#[tauri::command(async)]
pub fn abrir_propuesta(
    taller: State<'_, Taller>,
    hilo: i64,
    propuesta: i64,
    partes: Vec<Nuevo>,
) -> Result<Apertura, ErrorHilos> {
    taller.hilos.abrir_propuesta(hilo, propuesta, partes)
}

#[tauri::command(async)]
pub fn ensayar_reparto(
    taller: State<'_, Taller>,
    proyecto: i64,
    tarea: Tarea,
    nivel: Option<Nivel>,
) -> Result<Eleccion, ErrorHilos> {
    taller.hilos.ensayar(proyecto, tarea, nivel)
}

#[tauri::command(async)]
pub fn balance(taller: State<'_, Taller>, proyecto: i64, tarea: Tarea) -> Result<Vec<PorNivel>, ErrorHilos> {
    taller.hilos.balance(proyecto, tarea)
}

#[tauri::command(async)]
pub fn estado_del_balanceador(taller: State<'_, Taller>) -> EstadoDelBalanceador {
    taller.balanceador.estado()
}

#[tauri::command(async)]
pub fn actualizar_balanceador(taller: State<'_, Taller>) -> Result<bool, ErrorBalanceador> {
    taller.balanceador.actualizar()
}

#[tauri::command(async)]
pub fn planear_afinacion(
    taller: State<'_, Taller>,
    proyecto: i64,
    tope: u32,
) -> Result<PlanDeAfinar, ErrorBalanceador> {
    taller.balanceador.planear(proyecto, tope)
}

/// Manda mensajes de verdad: la pantalla lo llama solo desde el botón que dice cuántos.
#[tauri::command(async)]
pub fn afinar_balanceador(taller: State<'_, Taller>, proyecto: i64, tope: u32) -> Result<Afinado, ErrorBalanceador> {
    taller.balanceador.afinar(proyecto, tope)
}

#[tauri::command(async)]
pub fn detener_afinacion(taller: State<'_, Taller>) {
    taller.balanceador.detener();
}

#[tauri::command(async)]
pub fn borrar_afinaciones(taller: State<'_, Taller>) -> Result<(), ErrorAprendizaje> {
    taller.aprendizaje.borrar_pruebas()
}

#[tauri::command(async)]
pub fn terminar_hilo(taller: State<'_, Taller>, hilo: i64) -> Result<(), ErrorHilos> {
    taller.hilos.terminar(hilo)
}

#[tauri::command(async)]
pub fn juntar_hilo(taller: State<'_, Taller>, hilo: i64) -> Result<Juntada, ErrorHilos> {
    taller.hilos.juntar(hilo)
}

#[tauri::command(async)]
pub fn archivar_hilo(taller: State<'_, Taller>, hilo: i64) -> Result<(), ErrorHilos> {
    taller.hilos.archivar(hilo)
}

#[tauri::command(async)]
pub fn borrar_hilo(taller: State<'_, Taller>, hilo: i64) -> Result<(), ErrorHilos> {
    taller.hilos.borrar(hilo)
}

#[tauri::command(async)]
pub fn restaurar_hilo(taller: State<'_, Taller>, hilo: i64) -> Result<(), ErrorHilos> {
    taller.hilos.restaurar(hilo)
}

#[tauri::command(async)]
pub fn vaciar_hilo(taller: State<'_, Taller>, hilo: i64) -> Result<(), ErrorHilos> {
    taller.hilos.vaciar(hilo)
}

#[tauri::command(async)]
pub fn historia(
    taller: State<'_, Taller>,
    hilo: i64,
    antes_de: Option<i64>,
    cuantos: u32,
) -> Result<Vec<Evento>, ErrorHilos> {
    taller.hilos.historia(hilo, antes_de, cuantos)
}

#[tauri::command(async)]
pub fn cola(taller: State<'_, Taller>, hilo: i64) -> Result<Vec<EnCola>, ErrorHilos> {
    taller.hilos.cola(hilo)
}

/// Los bytes llegan tal cual, sin pasar por JSON; el proyecto, en el encabezado.
#[tauri::command(async)]
pub fn guardar_imagen(taller: State<'_, Taller>, pedido: tauri::ipc::Request<'_>) -> Result<i64, ErrorHilos> {
    let falta = || ErrorHilos::ImagenInvalida("No llegó completa.".into());
    let proyecto = pedido.headers().get("proyecto").and_then(|p| p.to_str().ok()?.parse().ok()).ok_or_else(falta)?;
    let tauri::ipc::InvokeBody::Raw(datos) = pedido.body() else { return Err(falta()) };
    taller.hilos.guardar_imagen(proyecto, datos)
}

#[tauri::command(async)]
pub fn imagen(taller: State<'_, Taller>, id: i64) -> Result<tauri::ipc::Response, ErrorHilos> {
    taller.hilos.imagen(id).map(tauri::ipc::Response::new)
}

#[tauri::command(async)]
pub fn enviar(taller: State<'_, Taller>, hilo: i64, envio: Envio) -> Result<EnCola, ErrorHilos> {
    taller.hilos.enviar(hilo, envio)
}

#[tauri::command(async)]
pub fn retirar(taller: State<'_, Taller>, mensaje: i64) -> Result<(), ErrorHilos> {
    taller.hilos.retirar(mensaje)
}

#[tauri::command(async)]
pub fn detener(taller: State<'_, Taller>, hilo: i64) -> Result<(), ErrorHilos> {
    taller.hilos.detener(hilo)
}

#[tauri::command(async)]
pub fn continuar(taller: State<'_, Taller>, hilo: i64, ia: Option<Ia>) -> Result<(), ErrorHilos> {
    taller.hilos.continuar(hilo, ia)
}

#[tauri::command(async)]
pub fn entorno(taller: State<'_, Taller>, hilo: i64) -> Result<Entorno, ErrorHilos> {
    taller.hilos.entorno(hilo)
}

#[tauri::command(async)]
pub fn visto(taller: State<'_, Taller>, hilo: i64) -> Result<(), ErrorHilos> {
    taller.hilos.visto(hilo)
}

#[tauri::command(async)]
pub fn pedir_recorrido(taller: State<'_, Taller>, hilo: i64) -> Result<EnCola, ErrorHilos> {
    taller.hilos.pedir_recorrido(hilo)
}

#[tauri::command(async)]
pub fn recorrido(taller: State<'_, Taller>, hilo: i64) -> Result<Option<Recorrida>, ErrorHilos> {
    taller.hilos.recorrido(hilo)
}

/// Aparte: leer los registros de cada CLI tarda.
#[tauri::command(async)]
pub fn de_fuera(taller: State<'_, Taller>, proyecto: i64) -> Result<Fuera, ErrorHilos> {
    taller.hilos.de_fuera(proyecto)
}

#[tauri::command(async)]
pub fn asomarse(taller: State<'_, Taller>, proyecto: i64, cual: Cual) -> Result<Asomo, ErrorHilos> {
    taller.hilos.asomarse(proyecto, &cual)
}

#[tauri::command(async)]
pub fn traer_conversaciones(
    taller: State<'_, Taller>,
    proyecto: i64,
    cuales: Vec<Cual>,
) -> Result<Traidas, ErrorHilos> {
    taller.hilos.traer(proyecto, &cuales)
}

#[tauri::command(async)]
pub fn capturas(taller: State<'_, Taller>, hilo: i64) -> Result<Vec<Captura>, ErrorHilos> {
    taller.hilos.capturas(hilo)
}

#[tauri::command(async)]
pub fn cambios(taller: State<'_, Taller>, hilo: i64, periodo: Periodo) -> Result<Cambios, ErrorHilos> {
    taller.hilos.cambios(hilo, periodo)
}

/// `ruta` viene de la pantalla, pero `git` no sale de la carpeta del hilo ni sigue enlaces.
#[tauri::command(async)]
pub fn detalle(
    taller: State<'_, Taller>,
    hilo: i64,
    periodo: Periodo,
    ruta: String,
    antes: Option<String>,
) -> Result<Detalle, ErrorHilos> {
    taller.hilos.detalle(hilo, periodo, &ruta, antes.as_deref())
}

#[tauri::command(async)]
pub fn archivos(taller: State<'_, Taller>, hilo: i64) -> Result<Option<Vec<String>>, ErrorHilos> {
    taller.hilos.archivos(hilo)
}

#[tauri::command(async)]
pub fn archivo(taller: State<'_, Taller>, hilo: i64, ruta: String) -> Result<Detalle, ErrorHilos> {
    taller.hilos.archivo(hilo, &ruta)
}

#[tauri::command(async)]
pub fn mapa(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Mapa>, ErrorHilos> {
    taller.hilos.mapa(proyecto)
}

#[tauri::command(async)]
pub fn notas(taller: State<'_, Taller>, hilo: i64) -> Result<Vec<Nota>, ErrorHilos> {
    taller.hilos.notas(hilo)
}

#[tauri::command(async)]
pub fn anotar(taller: State<'_, Taller>, hilo: i64, sobre: Sobre, texto: String) -> Result<Nota, ErrorHilos> {
    taller.hilos.anotar(hilo, sobre, &texto)
}

#[tauri::command(async)]
pub fn cambiar_nota(taller: State<'_, Taller>, id: i64, texto: String) -> Result<Nota, ErrorHilos> {
    taller.hilos.cambiar_nota(id, &texto)
}

#[tauri::command(async)]
pub fn quitar_nota(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorHilos> {
    taller.hilos.quitar_nota(id)
}

#[tauri::command(async)]
pub fn enviar_notas(taller: State<'_, Taller>, hilo: i64, envio: Envio) -> Result<EnCola, ErrorHilos> {
    taller.hilos.enviar_notas(hilo, envio)
}

#[tauri::command(async)]
pub fn resultados(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Resultado>, ErrorHilos> {
    taller.hilos.resultados(proyecto)
}

#[tauri::command(async)]
pub fn desglose(taller: State<'_, Taller>, hilo: i64, ia: Ia) -> Result<Option<Desglose>, ErrorHilos> {
    taller.hilos.desglose(hilo, ia)
}

#[tauri::command(async)]
pub fn liberar(taller: State<'_, Taller>, hilo: i64, ia: Ia) -> Result<(), ErrorHilos> {
    taller.hilos.liberar(hilo, ia)
}

#[tauri::command(async)]
pub fn permisos_pendientes(taller: State<'_, Taller>) -> Result<Vec<Solicitud>, ErrorPermisos> {
    taller.permisos.pendientes()
}

#[tauri::command(async)]
pub fn resolver_permiso(taller: State<'_, Taller>, id: i64, permitir: bool) -> Result<(), ErrorPermisos> {
    taller.permisos.resolver(id, permitir)
}

#[tauri::command(async)]
pub fn contestar_pregunta(
    taller: State<'_, Taller>,
    id: i64,
    respuestas: Vec<Vec<String>>,
) -> Result<(), ErrorPermisos> {
    taller.permisos.contestar(id, &respuestas)
}

#[tauri::command(async)]
pub fn cambiar_reglas(taller: State<'_, Taller>, proyecto: i64, reglas: Reglas) -> Result<Proyecto, ErrorProyectos> {
    taller.proyectos.cambiar_reglas(proyecto, reglas)
}

#[tauri::command(async)]
pub fn cuotas(taller: State<'_, Taller>) -> Result<Vec<CuotaDeIa>, ErrorCuotas> {
    taller.cuotas.todas()
}

/// Lo nuevo llega por aviso; vuelve cuando todas contestaron.
#[tauri::command(async)]
pub fn actualizar_cuotas(taller: State<'_, Taller>) {
    for lectura in taller.leer_cuotas() {
        let _ = lectura.join();
    }
}

#[tauri::command(async)]
pub fn paquete(taller: State<'_, Taller>, id: i64) -> Result<Paquete, ErrorContexto> {
    taller.contexto.paquete(id)
}

#[tauri::command(async)]
pub fn decisiones(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Decision>, ErrorContexto> {
    taller.contexto.decisiones(proyecto)
}

#[tauri::command(async)]
pub fn guardar_decision(taller: State<'_, Taller>, proyecto: i64, texto: String) -> Result<Decision, ErrorContexto> {
    taller.contexto.guardar_decision(proyecto, &texto)
}

#[tauri::command(async)]
pub fn cambiar_decision(taller: State<'_, Taller>, id: i64, texto: String) -> Result<Decision, ErrorContexto> {
    taller.contexto.cambiar_decision(id, &texto)
}

#[tauri::command(async)]
pub fn quitar_decision(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorContexto> {
    taller.contexto.quitar_decision(id)
}

#[tauri::command(async)]
pub fn adjuntos(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Adjunto>, ErrorContexto> {
    taller.contexto.adjuntos(proyecto)
}

/// Lo elegido en el diálogo del sistema, ya revisado. Vacío: la persona lo cerró.
#[tauri::command(async)]
pub fn elegir_para_adjuntar(app: AppHandle, taller: State<'_, Taller>, carpeta: bool) -> Vec<Candidato> {
    let dialogo = app.dialog().file();
    let elegidos =
        if carpeta { dialogo.blocking_pick_folder().map(|c| vec![c]) } else { dialogo.blocking_pick_files() };
    let rutas: Vec<PathBuf> = elegidos.into_iter().flatten().filter_map(|r| r.into_path().ok()).collect();
    let candidatos = rutas.iter().map(|r| taller.contexto.revisar(r)).collect();
    *taller.por_adjuntar.lock().unwrap_or_else(PoisonError::into_inner) = rutas;
    candidatos
}

/// `cual` es el lugar que ocupa en lo último que se eligió: la ruta no viene de la pantalla.
#[tauri::command(async)]
pub fn adjuntar(
    taller: State<'_, Taller>,
    proyecto: i64,
    cual: usize,
    tapar: bool,
    apagadas: Vec<Ia>,
) -> Result<Adjunto, ErrorContexto> {
    let ruta = taller.por_adjuntar.lock().unwrap_or_else(PoisonError::into_inner).get(cual).cloned();
    let ruta = ruta.ok_or_else(|| ErrorContexto::NoSePuede("Elígelo otra vez.".into()))?;
    taller.contexto.adjuntar(proyecto, &ruta, tapar, &apagadas)
}

#[tauri::command(async)]
pub fn adjuntar_enlace(
    taller: State<'_, Taller>,
    proyecto: i64,
    url: String,
    apagadas: Vec<Ia>,
) -> Result<Adjunto, ErrorContexto> {
    taller.contexto.adjuntar_enlace(proyecto, &url, &apagadas)
}

#[tauri::command(async)]
pub fn cambiar_adjunto(
    taller: State<'_, Taller>,
    id: i64,
    fijado: bool,
    apagadas: Vec<Ia>,
) -> Result<Adjunto, ErrorContexto> {
    taller.contexto.cambiar_adjunto(id, fijado, &apagadas)
}

#[tauri::command(async)]
pub fn quitar_adjunto(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorContexto> {
    taller.contexto.quitar_adjunto(id)
}

#[tauri::command(async)]
pub fn permitir_siempre(taller: State<'_, Taller>, id: i64) -> Result<Regla, ErrorPermisos> {
    taller.permisos.permitir_siempre(id)
}

#[tauri::command(async)]
pub fn reglas_de_permiso(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Regla>, ErrorPermisos> {
    taller.permisos.reglas(proyecto)
}

#[tauri::command(async)]
pub fn agregar_freno(taller: State<'_, Taller>, proyecto: i64, texto: String) -> Result<Regla, ErrorPermisos> {
    taller.permisos.agregar_freno(proyecto, &texto)
}

#[tauri::command(async)]
pub fn quitar_regla(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorPermisos> {
    taller.permisos.quitar_regla(id)
}

/// `repositorio` viene de la pantalla: solo vale uno del proyecto. `None`: el principal.
fn carpeta_de(taller: &Taller, proyecto: i64, repositorio: Option<PathBuf>) -> Result<PathBuf, ErrorGitHub> {
    let proyecto = taller.proyectos.obtener(proyecto).map_err(|_| ErrorGitHub::NoExiste)?;
    let pedido = repositorio.unwrap_or(proyecto.carpeta.clone());
    proyecto.repositorios().any(|r| r == pedido).then_some(pedido).ok_or(ErrorGitHub::NoExiste)
}

/// La carpeta sale del hilo, nunca de la pantalla.
fn copia_de(taller: &Taller, hilo: i64) -> Result<PathBuf, ErrorGitHub> {
    taller.hilos.entorno(hilo).map(|e| e.carpeta).map_err(|_| ErrorGitHub::NoExiste)
}

#[tauri::command(async)]
pub fn github_repositorio(
    taller: State<'_, Taller>,
    proyecto: i64,
    repositorio: Option<PathBuf>,
) -> Result<Repositorio, ErrorGitHub> {
    taller.github.repositorio(&carpeta_de(&taller, proyecto, repositorio)?)
}

#[tauri::command(async)]
pub fn github_pulls(
    taller: State<'_, Taller>,
    proyecto: i64,
    repositorio: Option<PathBuf>,
) -> Result<Vec<Pull>, ErrorGitHub> {
    taller.github.pulls(&carpeta_de(&taller, proyecto, repositorio)?)
}

#[tauri::command(async)]
pub fn github_pull(
    taller: State<'_, Taller>,
    proyecto: i64,
    repositorio: Option<PathBuf>,
    numero: u64,
) -> Result<PullDetalle, ErrorGitHub> {
    taller.github.pull(&carpeta_de(&taller, proyecto, repositorio)?, numero)
}

#[tauri::command(async)]
pub fn github_issues(
    taller: State<'_, Taller>,
    proyecto: i64,
    repositorio: Option<PathBuf>,
) -> Result<Vec<Issue>, ErrorGitHub> {
    taller.github.issues(&carpeta_de(&taller, proyecto, repositorio)?)
}

#[tauri::command(async)]
pub fn github_issue(
    taller: State<'_, Taller>,
    proyecto: i64,
    repositorio: Option<PathBuf>,
    numero: u64,
) -> Result<IssueDetalle, ErrorGitHub> {
    taller.github.issue(&carpeta_de(&taller, proyecto, repositorio)?, numero)
}

#[tauri::command(async)]
pub fn github_salida(taller: State<'_, Taller>, hilo: i64) -> Result<Salida, ErrorGitHub> {
    taller.github.salida(&copia_de(&taller, hilo)?)
}

#[tauri::command(async)]
pub fn github_guardar(taller: State<'_, Taller>, hilo: i64, titulo: String) -> Result<(), ErrorGitHub> {
    taller.github.guardar(&copia_de(&taller, hilo)?, &titulo)
}

#[tauri::command(async)]
pub fn github_publicar(
    taller: State<'_, Taller>,
    hilo: i64,
    commit: String,
    nuevo: Option<NuevoPull>,
) -> Result<Option<u64>, ErrorGitHub> {
    taller.github.publicar(&copia_de(&taller, hilo)?, &commit, nuevo)
}

#[tauri::command(async)]
pub fn github_comentar(
    taller: State<'_, Taller>,
    proyecto: i64,
    repositorio: Option<PathBuf>,
    numero: u64,
    texto: String,
) -> Result<(), ErrorGitHub> {
    taller.github.comentar(&carpeta_de(&taller, proyecto, repositorio)?, numero, &texto)
}

#[tauri::command(async)]
pub fn github_pedir_revision(
    taller: State<'_, Taller>,
    proyecto: i64,
    repositorio: Option<PathBuf>,
    numero: u64,
    quien: String,
) -> Result<(), ErrorGitHub> {
    taller.github.pedir_revision(&carpeta_de(&taller, proyecto, repositorio)?, numero, &quien)
}

#[tauri::command(async)]
pub fn github_unir(
    taller: State<'_, Taller>,
    proyecto: i64,
    repositorio: Option<PathBuf>,
    numero: u64,
    commit: String,
) -> Result<(), ErrorGitHub> {
    taller.github.unir(&carpeta_de(&taller, proyecto, repositorio)?, numero, &commit)
}

/// En el navegador de la persona. La dirección se arma aquí, no llega de la pantalla. Sin `numero`, el repositorio.
#[tauri::command(async)]
pub fn github_abrir(
    taller: State<'_, Taller>,
    proyecto: i64,
    repositorio: Option<PathBuf>,
    numero: Option<u64>,
) -> Result<(), ErrorGitHub> {
    let nombre = taller.github.repositorio(&carpeta_de(&taller, proyecto, repositorio)?)?.nombre;
    // GitHub lleva de un issue a su pull request cuando el número es de uno.
    let parte = numero.map(|n| format!("/issues/{n}")).unwrap_or_default();
    nucleo::abrir_afuera(&format!("https://github.com/{nombre}{parte}")).map_err(|e| ErrorGitHub::Fallo(e.to_string()))
}

#[tauri::command(async)]
pub fn ajustes(taller: State<'_, Taller>) -> Result<Ajustes, String> {
    nucleo::leer_ajustes(&taller.base).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn cambiar_ajustes(app: AppHandle, taller: State<'_, Taller>, ajustes: Ajustes) -> Result<(), String> {
    nucleo::guardar_ajustes(&taller.base, &ajustes).map_err(|e| e.to_string())?;
    app.set_theme(tema(&ajustes));
    Ok(())
}

#[tauri::command(async)]
pub fn banco(taller: State<'_, Taller>) -> EstadoBanco {
    taller.credenciales.estado()
}

#[tauri::command(async)]
pub fn crear_banco(taller: State<'_, Taller>, maestra: Secreto) -> Result<(), ErrorCredenciales> {
    taller.credenciales.crear(maestra)
}

#[tauri::command(async)]
pub fn abrir_banco(taller: State<'_, Taller>, maestra: Secreto) -> Result<(), ErrorCredenciales> {
    taller.credenciales.abrir(maestra)
}

#[tauri::command(async)]
pub fn cerrar_banco(taller: State<'_, Taller>) {
    taller.credenciales.cerrar();
}

#[tauri::command(async)]
pub fn cambiar_maestra(taller: State<'_, Taller>, vieja: Secreto, nueva: Secreto) -> Result<(), ErrorCredenciales> {
    taller.credenciales.cambiar_maestra(vieja, nueva)
}

#[tauri::command(async)]
pub fn borrar_banco(taller: State<'_, Taller>) -> Result<(), ErrorCredenciales> {
    taller.credenciales.borrar_todo()
}

#[tauri::command(async)]
pub fn aislamiento(taller: State<'_, Taller>, proyecto: i64) -> Result<Proteccion, ErrorAislamiento> {
    taller.aislamiento.leer(proyecto)
}

#[tauri::command(async)]
pub fn cambiar_aislamiento(
    taller: State<'_, Taller>,
    proyecto: i64,
    restricciones: Restricciones,
) -> Result<Proteccion, ErrorAislamiento> {
    taller.aislamiento.cambiar(proyecto, restricciones)
}

/// Prueba de verdad en este equipo, con una clave de mentira.
#[tauri::command(async)]
pub fn comprobar_aislamiento(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Comprobado>, ErrorAislamiento> {
    taller.aislamiento.comprobar(proyecto)
}

/// Con la última carpeta que la persona eligió en el diálogo del sistema.
#[tauri::command(async)]
pub fn contenedor_de_aws(taller: State<'_, Taller>, region: String) -> Result<Vec<String>, ErrorAislamiento> {
    let elegida = taller.elegida.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let elegida = elegida.ok_or_else(|| ErrorAislamiento::Fallo("elige primero la carpeta de las claves".into()))?;
    taller.aislamiento.contenedor_de_aws(&elegida, &region)
}

/// Los archivos del proyecto que una IA encerrada ve vacíos.
#[tauri::command(async)]
pub fn archivos_tapados(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<PathBuf>, ErrorAislamiento> {
    let suyo = taller.proyectos.listar().ok().and_then(|p| p.into_iter().find(|p| p.id == proyecto));
    let suyo = suyo.ok_or_else(|| ErrorAislamiento::Fallo("ese proyecto ya no está".into()))?;
    taller.aislamiento.tapados(proyecto, &suyo.carpeta)
}

#[tauri::command(async)]
pub fn credenciales(taller: State<'_, Taller>) -> Result<Vec<Credencial>, ErrorCredenciales> {
    taller.credenciales.lista()
}

#[tauri::command(async)]
pub fn guardar_credencial(taller: State<'_, Taller>, una: PorGuardar) -> Result<Credencial, ErrorCredenciales> {
    let sitio = taller.navegador.sitio(&una.sitio).ok_or(ErrorCredenciales::SitioInvalido)?;
    taller.credenciales.guardar(PorGuardar { sitio, ..una })
}

#[tauri::command(async)]
pub fn borrar_credencial(taller: State<'_, Taller>, id: String) -> Result<(), ErrorCredenciales> {
    taller.credenciales.borrar(&id)
}

/// Permite entrar con esa. El sitio lo dice la solicitud, no la pantalla.
#[tauri::command(async)]
pub fn entrar_con(taller: State<'_, Taller>, solicitud: i64, credencial: String) -> Result<(), ErrorCredenciales> {
    taller.entrar_con(solicitud, &credencial)
}

#[tauri::command(async)]
pub fn ventanas_abiertas(taller: State<'_, Taller>) -> Result<Vec<VentanaAbierta>, ErrorEscritorio> {
    taller.escritorio.ventanas()
}

#[tauri::command(async)]
pub fn prestar_ventana(taller: State<'_, Taller>, solicitud: i64, ventana: u32) -> Result<(), ErrorEscritorio> {
    taller.prestar_ventana(solicitud, ventana)
}

#[tauri::command(async)]
pub fn escritorio_de_ia(taller: State<'_, Taller>, hilo: i64) -> Option<EscritorioDeIa> {
    taller.escritorio.de_ia(hilo)
}

/// Vacío si ya no hay.
#[tauri::command(async)]
pub fn recorte_de_ia(taller: State<'_, Taller>, hilo: i64) -> tauri::ipc::Response {
    tauri::ipc::Response::new(taller.escritorio.recorte(hilo).unwrap_or_default())
}

#[tauri::command(async)]
pub fn tomar_escritorio(taller: State<'_, Taller>, hilo: i64, tomada: bool) {
    taller.escritorio.tomar(hilo, tomada);
}

#[tauri::command(async)]
pub fn quitar_ventana(taller: State<'_, Taller>, hilo: i64) {
    taller.escritorio.quitar(hilo);
}

fn no_respaldo(e: impl std::fmt::Display) -> ErrorRespaldos {
    ErrorRespaldos::Respaldo(e.to_string())
}

#[tauri::command(async)]
pub fn respaldos(taller: State<'_, Taller>) -> Vec<Respaldo> {
    taller.respaldos.listar()
}

#[tauri::command(async)]
pub fn respaldar(taller: State<'_, Taller>) -> Result<Respaldo, ErrorRespaldos> {
    taller.respaldos.hacer(ClaseRespaldo::Pedido).map_err(no_respaldo)
}

#[tauri::command(async)]
pub fn borrar_respaldo(taller: State<'_, Taller>, nombre: String) -> Result<(), ErrorRespaldos> {
    taller.respaldos.borrar(&nombre).map_err(no_respaldo)
}

/// La persona elige dónde. `false`: cerró el diálogo.
#[tauri::command(async)]
pub fn guardar_respaldo_en(app: AppHandle, taller: State<'_, Taller>, nombre: String) -> Result<bool, ErrorRespaldos> {
    let ruta = taller.respaldos.ruta(&nombre).map_err(no_respaldo)?;
    let Some(archivo) = app.dialog().file().set_file_name("respaldo-malacate.sqlite").blocking_save_file() else {
        return Ok(false);
    };
    let archivo = archivo.into_path().map_err(no_respaldo)?;
    // Una IA pudo dejar en la carpeta un enlace con ese nombre hacia otro archivo (L-0004).
    if archivo.is_symlink() {
        return Err(ErrorRespaldos::EsEnlace);
    }
    std::fs::copy(ruta, archivo).map_err(no_respaldo)?;
    Ok(true)
}

/// Cierra y vuelve a abrir: el cambio se hace antes de que nadie use la base.
#[tauri::command(async)]
pub fn volver_a_respaldo(app: AppHandle, taller: State<'_, Taller>, nombre: String) -> Result<(), ErrorRespaldos> {
    if taller.estados().iter().any(|e| matches!(e, Estado::Trabajando | Estado::EsperaPermiso)) {
        return Err(ErrorRespaldos::Ocupada);
    }
    taller.respaldos.pedir_volver(&nombre).map_err(no_respaldo)?;
    taller.cerrar();
    app.restart()
}

/// Tarda la primera vez: hace falta comparar dos lecturas.
#[tauri::command(async)]
pub fn equipo(taller: State<'_, Taller>) -> Equipo {
    nucleo::leer_equipo(&taller.datos)
}

#[tauri::command(async)]
pub fn consumo(taller: State<'_, Taller>, filtro: Filtro, por: Por) -> Result<Informe, ErrorConsumo> {
    taller.consumo.informe(filtro, por)
}

#[tauri::command(async)]
pub fn usos(taller: State<'_, Taller>, filtro: Filtro) -> Result<InformeDeUsos, ErrorConsumo> {
    taller.consumo.usos(filtro)
}

/// La persona elige dónde. `false`: cerró el diálogo.
#[tauri::command(async)]
pub fn exportar_consumo(app: AppHandle, taller: State<'_, Taller>, filtro: Filtro) -> Result<bool, ErrorConsumo> {
    let Some(archivo) = app.dialog().file().set_file_name("consumo-malacate.csv").blocking_save_file() else {
        return Ok(false);
    };
    let falla = |e: &dyn std::fmt::Display| ErrorConsumo(format!("No se pudo guardar el archivo: {e}"));
    let archivo = archivo.into_path().map_err(|e| falla(&e))?;
    // Una IA pudo dejar en la carpeta un enlace con ese nombre hacia otro archivo (L-0004).
    if archivo.is_symlink() {
        return Err(falla(&"es un enlace a otro archivo. Elige otro nombre"));
    }
    std::fs::write(archivo, taller.consumo.exportar(filtro)?).map_err(|e| falla(&e))?;
    Ok(true)
}

/// Hasta cuándo es «antes de Malacate»: desde su primer mensaje, la app ya lo mide.
fn antes_de(taller: &Taller, proyecto: i64) -> Result<(Vec<PathBuf>, i64), ErrorConsumo> {
    let suyo = taller.proyectos.obtener(proyecto).map_err(|_| ErrorConsumo("Ese proyecto ya no existe.".into()))?;
    let estreno = taller.hilos.estreno(proyecto).map_err(|e| ErrorConsumo(format!("{e:?}")))?;
    Ok((suyo.repositorios().map(PathBuf::from).collect(), estreno.unwrap_or_else(nucleo::ahora)))
}

#[tauri::command(async)]
pub fn buscar_consumo_anterior(taller: State<'_, Taller>, proyecto: i64) -> Result<Hallazgo, ErrorConsumo> {
    let (carpetas, antes) = antes_de(&taller, proyecto)?;
    taller.consumo.buscar_anterior(proyecto, &carpetas, antes)
}

#[tauri::command(async)]
pub fn sumar_consumo_anterior(taller: State<'_, Taller>, proyecto: i64) -> Result<Hallazgo, ErrorConsumo> {
    let (carpetas, antes) = antes_de(&taller, proyecto)?;
    taller.consumo.sumar_anterior(proyecto, &carpetas, antes)
}

#[tauri::command(async)]
pub fn quitar_consumo_anterior(taller: State<'_, Taller>, proyecto: i64) -> Result<(), ErrorConsumo> {
    taller.consumo.quitar_anterior(proyecto)
}

#[tauri::command(async)]
pub fn consumo_en_pausa(taller: State<'_, Taller>, proyecto: i64) -> Result<bool, ErrorConsumo> {
    taller.consumo.en_pausa(proyecto)
}

#[tauri::command(async)]
pub fn pausar_consumo(taller: State<'_, Taller>, proyecto: i64, pausa: bool) -> Result<(), ErrorConsumo> {
    taller.consumo.pausar(proyecto, pausa)
}

#[tauri::command(async)]
pub fn borrar_consumo(taller: State<'_, Taller>, proyecto: Option<i64>) -> Result<(), ErrorConsumo> {
    taller.consumo.borrar(proyecto)
}

#[tauri::command(async)]
pub fn aprendido(taller: State<'_, Taller>, proyecto: i64) -> Result<Aprendido, ErrorAprendizaje> {
    taller.aprendizaje.aprendido(proyecto)
}

#[tauri::command(async)]
pub fn responder_ajuste(taller: State<'_, Taller>, ajuste: i64, si: bool) -> Result<(), ErrorAprendizaje> {
    taller.aprendizaje.responder(ajuste, si)
}

#[tauri::command(async)]
pub fn deshacer_ajuste(taller: State<'_, Taller>, ajuste: i64) -> Result<(), ErrorAprendizaje> {
    taller.aprendizaje.deshacer(ajuste)
}

#[tauri::command(async)]
pub fn pausar_aprendizaje(taller: State<'_, Taller>, proyecto: i64, pausa: bool) -> Result<(), ErrorAprendizaje> {
    taller.aprendizaje.pausar(proyecto, pausa)
}

#[tauri::command(async)]
pub fn borrar_aprendizaje(taller: State<'_, Taller>, proyecto: i64) -> Result<(), ErrorAprendizaje> {
    taller.aprendizaje.borrar(proyecto)
}

#[tauri::command(async)]
pub fn abrir_terminal(taller: State<'_, Taller>, hilo: i64, tamano: Tamano) -> Result<(), ErrorTerminal> {
    taller.terminal.abrir(hilo, tamano)
}

/// Espera a que salga algo: no puede ocupar a los que atienden a los demás comandos.
#[tauri::command]
pub fn permitir_programas(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorPermisos> {
    taller.permisos.permitir_programas(id)
}

#[tauri::command]
pub async fn leer_terminal(app: AppHandle, hilo: i64, desde: i64) -> Result<Tramo, ErrorTerminal> {
    en_espera(app, move |taller| taller.terminal.leer(hilo, desde)).await
}

/// Si el programa no lee lo que se le escribe, espera.
#[tauri::command]
pub async fn escribir_terminal(app: AppHandle, hilo: i64, texto: String) -> Result<(), ErrorTerminal> {
    en_espera(app, move |taller| taller.terminal.escribir(hilo, &texto)).await
}

async fn en_espera<T: Send + 'static>(
    app: AppHandle,
    que: impl FnOnce(&Taller) -> Result<T, ErrorTerminal> + Send + 'static,
) -> Result<T, ErrorTerminal> {
    let hecho = tauri::async_runtime::spawn_blocking(move || que(&app.state::<Taller>())).await;
    hecho.unwrap_or_else(|e| Err(ErrorTerminal::NoAbrio(e.to_string())))
}

#[tauri::command(async)]
pub fn ajustar_terminal(taller: State<'_, Taller>, hilo: i64, tamano: Tamano) -> Result<(), ErrorTerminal> {
    taller.terminal.ajustar(hilo, tamano)
}

#[tauri::command(async)]
pub fn cerrar_terminal(taller: State<'_, Taller>, hilo: i64) {
    taller.terminal.cerrar(hilo)
}

/// La ventana entera cambia de tema, y con ella los colores de la pantalla. `None`: el del equipo.
pub fn tema(ajustes: &Ajustes) -> Option<Theme> {
    match ajustes.apariencia {
        Apariencia::Sistema => None,
        Apariencia::Clara => Some(Theme::Light),
        Apariencia::Oscura => Some(Theme::Dark),
    }
}

#[tauri::command(async)]
pub fn comparar(taller: State<'_, Taller>, proyecto: i64, que: AComparar) -> Result<Comparacion, ErrorComparaciones> {
    taller.comparaciones.comparar(proyecto, que)
}

#[tauri::command(async)]
pub fn comparaciones(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Comparacion>, ErrorComparaciones> {
    taller.comparaciones.abiertas(proyecto)
}

#[tauri::command(async)]
pub fn detalle_comparado(
    taller: State<'_, Taller>,
    id: i64,
    letra: Letra,
    archivo: u32,
) -> Result<Detalle, ErrorComparaciones> {
    taller.comparaciones.detalle(id, letra, archivo)
}

#[tauri::command(async)]
pub fn detener_comparacion(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorComparaciones> {
    taller.comparaciones.detener(id)
}

#[tauri::command(async)]
pub fn seguir_comparacion(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorComparaciones> {
    taller.comparaciones.seguir(id)
}

#[tauri::command(async)]
pub fn elegir_comparada(
    taller: State<'_, Taller>,
    id: i64,
    eleccion: Quedo,
) -> Result<Comparacion, ErrorComparaciones> {
    taller.comparaciones.elegir(id, eleccion)
}

#[tauri::command(async)]
pub fn una_comparacion(taller: State<'_, Taller>, id: i64) -> Result<Comparacion, ErrorComparaciones> {
    taller.comparaciones.una(id)
}

#[tauri::command]
pub fn guardar_leccion(
    taller: State<'_, Taller>,
    proyecto: i64,
    texto: String,
    prueba: Prueba,
    propuesta: Option<i64>,
) -> Result<Decision, ErrorContexto> {
    taller.contexto.guardar_leccion(proyecto, &texto, &prueba, propuesta)
}

#[tauri::command(async)]
pub fn recuerdos(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Recuerdo>, ErrorContexto> {
    taller.contexto.recuerdos(proyecto)
}

#[tauri::command(async)]
pub fn responder_recuerdo(
    taller: State<'_, Taller>,
    id: i64,
    guardar: Option<String>,
) -> Result<Option<Decision>, ErrorContexto> {
    taller.contexto.responder_recuerdo(id, guardar.as_deref())
}

#[tauri::command(async)]
pub fn agentes(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Agente>, ErrorAgentes> {
    taller.agentes.todos(proyecto)
}

#[tauri::command(async)]
pub fn crear_agente(taller: State<'_, Taller>, proyecto: i64, ficha: Ficha) -> Result<Agente, ErrorAgentes> {
    taller.agentes.crear(proyecto, &ficha)
}

#[tauri::command(async)]
pub fn cambiar_agente(taller: State<'_, Taller>, id: i64, ficha: Ficha) -> Result<Agente, ErrorAgentes> {
    taller.agentes.cambiar(id, &ficha)
}

#[tauri::command(async)]
pub fn encender_agente(taller: State<'_, Taller>, id: i64, encendido: bool) -> Result<Agente, ErrorAgentes> {
    taller.agentes.encender(id, encendido)
}

#[tauri::command(async)]
pub fn quitar_agente(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorAgentes> {
    taller.agentes.quitar(id)
}

#[tauri::command(async)]
pub fn archivos_de_ia(taller: State<'_, Taller>, proyecto: i64) -> Result<DelProyecto, ErrorInstrucciones> {
    taller.instrucciones.del_proyecto(proyecto)
}

/// Gasta un mensaje de esa IA. Contesta cuando acaba.
#[tauri::command(async)]
pub fn interpretar_archivos(taller: State<'_, Taller>, proyecto: i64, ia: Ia) -> Result<(), ErrorInstrucciones> {
    taller.instrucciones.interpretar(proyecto, ia)
}

#[tauri::command(async)]
pub fn detener_interpretar(taller: State<'_, Taller>, proyecto: i64) {
    taller.instrucciones.detener(proyecto);
}

#[tauri::command(async)]
pub fn no_interpretar(taller: State<'_, Taller>, proyecto: i64, no: bool) -> Result<(), ErrorInstrucciones> {
    taller.instrucciones.decir_no(proyecto, no)
}

#[tauri::command(async)]
pub fn encender_propuesta(taller: State<'_, Taller>, id: i64, encendida: bool) -> Result<(), ErrorInstrucciones> {
    taller.instrucciones.encender(id, encendida)
}

#[tauri::command(async)]
pub fn conectores(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Conector>, ErrorCapacidades> {
    taller.capacidades.conectores(proyecto)
}

#[tauri::command(async)]
pub fn crear_conector(
    taller: State<'_, Taller>,
    proyecto: i64,
    ficha: FichaConector,
    ias: Vec<Ia>,
) -> Result<i64, ErrorCapacidades> {
    taller.capacidades.crear(proyecto, &ficha, &ias)
}

#[tauri::command(async)]
pub fn cambiar_conector(taller: State<'_, Taller>, id: i64, ficha: FichaConector) -> Result<(), ErrorCapacidades> {
    taller.capacidades.cambiar(id, &ficha)
}

/// `visto` es la ficha que la persona tenía delante al aprobar.
#[tauri::command(async)]
pub fn encender_conector(
    taller: State<'_, Taller>,
    proyecto: i64,
    id: i64,
    visto: FichaConector,
) -> Result<(), ErrorCapacidades> {
    taller.capacidades.encender(proyecto, id, &visto)
}

#[tauri::command(async)]
pub fn apagar_conector(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorCapacidades> {
    taller.capacidades.apagar(id)
}

#[tauri::command(async)]
pub fn skills(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Skill>, ErrorCapacidades> {
    taller.capacidades.skills(proyecto)
}

/// La carpeta no viene de la pantalla: es la que la persona elige en el diálogo del sistema. `None`: no eligió.
#[tauri::command(async)]
pub fn elegir_skill(
    app: AppHandle,
    taller: State<'_, Taller>,
    proyecto: i64,
    ias: Vec<Ia>,
) -> Result<Option<i64>, ErrorCapacidades> {
    let elegida = app.dialog().file().blocking_pick_folder().and_then(|c| c.into_path().ok());
    elegida.map(|carpeta| taller.capacidades.sumar_skill(proyecto, &carpeta, &ias)).transpose()
}

#[tauri::command(async)]
pub fn sumar_hallada(
    taller: State<'_, Taller>,
    proyecto: i64,
    ia: Ia,
    nombre: String,
    ias: Vec<Ia>,
) -> Result<i64, ErrorCapacidades> {
    taller.capacidades.sumar_hallada(proyecto, ia, &nombre, &ias)
}

#[tauri::command(async)]
pub fn quitar_capacidad(taller: State<'_, Taller>, cual: Capacidad) -> Result<(), ErrorCapacidades> {
    taller.capacidades.quitar(cual)
}

#[tauri::command(async)]
pub fn repartir_capacidad(
    taller: State<'_, Taller>,
    proyecto: i64,
    cual: Capacidad,
    ias: Vec<Ia>,
) -> Result<(), ErrorCapacidades> {
    taller.capacidades.repartir(proyecto, cual, &ias)
}

#[tauri::command(async)]
pub fn en_tu_equipo(taller: State<'_, Taller>, proyecto: i64) -> Vec<EnTuEquipo> {
    taller.capacidades.en_tu_equipo(proyecto)
}

/// La pantalla dice cuál, no su ruta: Malacate la vuelve a buscar.
#[tauri::command(async)]
pub fn traer_agente(
    taller: State<'_, Taller>,
    proyecto: i64,
    ia: Ia,
    nombre: String,
) -> Result<(), ErrorInstrucciones> {
    let hallado = taller.capacidades.agente_hallado(ia, &nombre);
    let (ruta, texto) = hallado.ok_or(ErrorInstrucciones::NoExiste)?;
    taller.instrucciones.traer_agente(proyecto, &nombre, &ruta, &texto)
}

#[tauri::command(async)]
pub fn de_cuenta(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<ConectorDeCuenta>, ErrorCapacidades> {
    taller.capacidades.de_cuenta(proyecto)
}

/// Le pregunta a la CLI de cada IA, también a las que no trabajan en el proyecto que se ve. No usa ningún conector ni gasta.
/// Devuelve de cuáles no se pudo saber.
#[tauri::command(async)]
pub fn buscar_de_cuenta(taller: State<'_, Taller>) -> Result<Vec<(Ia, SinCuenta)>, ErrorCapacidades> {
    // A la vez: cada una tarda lo que tarda su servicio.
    let preguntar = |m: &Arc<dyn Motor>| {
        let conectores = m.de_cuenta();
        // Si no los dice, se queda con los que ya estén en el equipo.
        if !matches!(conectores, Err(ErrorMotor::NoInstalado(_) | ErrorMotor::SinSesion))
            && let Ok(Some(suyos)) = m.complementos()
        {
            taller.capacidades.anotar_complementos(m.ia(), suyos);
        }
        conectores
    };
    let dichos: Vec<_> = std::thread::scope(|s| {
        let preguntas: Vec<_> = taller.motores.iter().map(|m| (m.ia(), s.spawn(|| preguntar(m)))).collect();
        let nada = |_| Err(ErrorMotor::Falla(String::new()));
        preguntas.into_iter().map(|(ia, p)| (ia, p.join().unwrap_or_else(nada))).collect()
    });
    let mut fallas = Vec::new();
    for (ia, dicho) in dichos {
        match dicho {
            // Con la sesión vencida la lista llega vacía: no por eso se pierde lo que la persona eligió.
            Ok(hay) if hay.is_empty() => {}
            Ok(hay) => taller.capacidades.anotar_cuenta(ia, &hay)?,
            Err(ErrorMotor::NoInstalado(_)) => fallas.push((ia, SinCuenta::SinInstalar)),
            Err(ErrorMotor::SinSesion) => fallas.push((ia, SinCuenta::SinSesion)),
            Err(_) => fallas.push((ia, SinCuenta::NoContesto)),
        }
    }
    Ok(fallas)
}

#[tauri::command(async)]
pub fn usar_de_cuenta(
    taller: State<'_, Taller>,
    proyecto: i64,
    ia: Ia,
    id: String,
    si: bool,
) -> Result<(), ErrorCapacidades> {
    taller.capacidades.usar_de_cuenta(proyecto, ia, &id, si)
}

#[tauri::command(async)]
pub fn mandar_archivos(taller: State<'_, Taller>, proyecto: i64, manda: Manda) -> Result<(), ErrorInstrucciones> {
    taller.instrucciones.mandar(proyecto, manda)
}

/// De todos los proyectos.
#[tauri::command(async)]
pub fn agenda(taller: State<'_, Taller>) -> Result<Vec<Cita>, ErrorAgenda> {
    taller.agenda.todas()
}

#[tauri::command(async)]
pub fn vigias(taller: State<'_, Taller>) -> Result<Vec<Vigia>, ErrorAgenda> {
    taller.agenda.vigias()
}

#[tauri::command(async)]
pub fn encargar_pull(taller: State<'_, Taller>, proyecto: i64, hilo: i64, numero: u64) -> Result<Vigia, ErrorAgenda> {
    taller.agenda.encargar_pull(proyecto, hilo, numero)
}

#[tauri::command(async)]
pub fn soltar_pull(taller: State<'_, Taller>, hilo: i64) -> Result<(), ErrorAgenda> {
    taller.agenda.soltar_pull(hilo)
}

#[tauri::command(async)]
pub fn crear_cita(taller: State<'_, Taller>, proyecto: i64, programa: Programa) -> Result<Cita, ErrorAgenda> {
    taller.agenda.crear(proyecto, &programa)
}

#[tauri::command(async)]
pub fn cambiar_cita(taller: State<'_, Taller>, id: i64, programa: Programa) -> Result<Cita, ErrorAgenda> {
    taller.agenda.cambiar(id, &programa)
}

#[tauri::command(async)]
pub fn encender_cita(taller: State<'_, Taller>, id: i64, encendida: bool) -> Result<Cita, ErrorAgenda> {
    taller.agenda.encender(id, encendida)
}

#[tauri::command(async)]
pub fn quitar_cita(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorAgenda> {
    taller.agenda.quitar(id)
}

#[tauri::command(async)]
pub fn empezar_cita(taller: State<'_, Taller>, id: i64) -> Result<Cita, ErrorAgenda> {
    taller.agenda.empezar(id)
}

#[tauri::command(async)]
pub fn pipelines(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Pipeline>, ErrorPipelines> {
    taller.pipelines.todos(proyecto)
}

#[tauri::command(async)]
pub fn crear_pipeline(taller: State<'_, Taller>, proyecto: i64, receta: Receta) -> Result<Pipeline, ErrorPipelines> {
    taller.pipelines.crear(proyecto, &receta)
}

#[tauri::command(async)]
pub fn cambiar_pipeline(taller: State<'_, Taller>, id: i64, receta: Receta) -> Result<Pipeline, ErrorPipelines> {
    taller.pipelines.cambiar(id, &receta)
}

#[tauri::command(async)]
pub fn quitar_pipeline(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorPipelines> {
    taller.pipelines.quitar(id)
}

#[tauri::command(async)]
pub fn iniciar_corrida(taller: State<'_, Taller>, pipeline: i64, encargo: Encargo) -> Result<Corrida, ErrorPipelines> {
    taller.pipelines.iniciar(pipeline, encargo)
}

#[tauri::command(async)]
pub fn corridas(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Corrida>, ErrorPipelines> {
    taller.pipelines.corridas(proyecto)
}

#[tauri::command(async)]
pub fn aprobar_corrida(taller: State<'_, Taller>, id: i64, huella: String) -> Result<Corrida, ErrorPipelines> {
    taller.pipelines.aprobar(id, &huella)
}

#[tauri::command(async)]
pub fn corregir_corrida(taller: State<'_, Taller>, id: i64, nota: String) -> Result<Corrida, ErrorPipelines> {
    taller.pipelines.corregir(id, &nota)
}

#[tauri::command(async)]
pub fn repetir_corrida(taller: State<'_, Taller>, id: i64) -> Result<Corrida, ErrorPipelines> {
    taller.pipelines.repetir(id)
}

#[tauri::command(async)]
pub fn saltar_paso(taller: State<'_, Taller>, id: i64) -> Result<Corrida, ErrorPipelines> {
    taller.pipelines.saltar(id)
}

#[tauri::command(async)]
pub fn detener_corrida(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorPipelines> {
    taller.pipelines.detener(id)
}

#[tauri::command(async)]
pub fn dejar_corrida(taller: State<'_, Taller>, id: i64) -> Result<Corrida, ErrorPipelines> {
    taller.pipelines.dejar(id)
}

/// Pregunta a GitHub: puede tardar.
#[tauri::command(async)]
pub fn nube_revisar(taller: State<'_, Taller>, proyecto: i64, hilo: i64) -> Result<PorMandar, ErrorNube> {
    taller.nube.revisar(proyecto, hilo)
}

#[tauri::command(async)]
pub fn nube_permitir(taller: State<'_, Taller>, proyecto: i64, ia: Ia, si: bool) -> Result<(), ErrorNube> {
    taller.nube.permitir(proyecto, ia, si)
}

#[tauri::command(async)]
pub fn nube_mandar(
    taller: State<'_, Taller>,
    proyecto: i64,
    hilo: i64,
    que: PorEncargar,
    tamano: Tamano,
) -> Result<Mandado, ErrorNube> {
    taller.nube.mandar(proyecto, hilo, &que, tamano)
}

#[tauri::command(async)]
pub fn nube_mandados(taller: State<'_, Taller>, proyecto: i64) -> Result<Vec<Mandado>, ErrorNube> {
    taller.nube.mandados(proyecto)
}

#[tauri::command(async)]
pub fn nube_olvidar(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorNube> {
    taller.nube.olvidar(id)
}

#[tauri::command(async)]
pub fn nube_ver(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorNube> {
    taller.nube.ver(id)
}

#[tauri::command(async)]
pub fn extensiones(taller: State<'_, Taller>) -> Result<Vec<EstadoExtension>, String> {
    taller.extensiones.lista()
}

#[tauri::command(async)]
pub fn poner_extension(taller: State<'_, Taller>, cual: Extension, encendida: bool) -> Result<(), String> {
    taller.extensiones.poner(cual, encendida)
}

#[tauri::command(async)]
pub fn docker_estado(taller: State<'_, Taller>) -> Result<EstadoDocker, ErrorDocker> {
    taller.docker.estado()
}

#[tauri::command(async)]
pub fn docker_contenedores(taller: State<'_, Taller>) -> Result<Vec<Contenedor>, ErrorDocker> {
    taller.docker.contenedores()
}

#[tauri::command(async)]
pub fn docker_medidas(taller: State<'_, Taller>) -> Result<Vec<MedidaDocker>, ErrorDocker> {
    taller.docker.medidas()
}

#[tauri::command(async)]
pub fn docker_mover(taller: State<'_, Taller>, contenedor: String, orden: OrdenDocker) -> Result<(), ErrorDocker> {
    taller.docker.mover(&contenedor, orden)
}

#[tauri::command(async)]
pub fn docker_registros(taller: State<'_, Taller>, contenedor: String, lineas: u32) -> Result<String, ErrorDocker> {
    taller.docker.registros(&contenedor, lineas)
}

#[tauri::command(async)]
pub fn docker_correr(
    taller: State<'_, Taller>,
    contenedor: String,
    orden: String,
) -> Result<SalidaDocker, ErrorDocker> {
    taller.docker.correr(&contenedor, &orden)
}

#[tauri::command(async)]
pub fn docker_imagenes(taller: State<'_, Taller>) -> Result<Vec<ImagenDocker>, ErrorDocker> {
    taller.docker.imagenes()
}

#[tauri::command(async)]
pub fn docker_quitar_imagen(taller: State<'_, Taller>, imagen: String) -> Result<(), ErrorDocker> {
    taller.docker.quitar_imagen(&imagen)
}

#[tauri::command(async)]
pub fn docker_prestar(taller: State<'_, Taller>, contenedor: String, acceso: AccesoIa) -> Result<(), ErrorDocker> {
    taller.docker.prestar(&contenedor, acceso)
}

#[tauri::command(async)]
pub fn bases_conexiones(taller: State<'_, Taller>) -> Result<Vec<Conexion>, ErrorBases> {
    taller.bases.conexiones()
}

#[tauri::command(async)]
pub fn bases_guardar(taller: State<'_, Taller>, id: Option<i64>, ficha: FichaBase) -> Result<i64, ErrorBases> {
    taller.bases.guardar(id, &ficha)
}

#[tauri::command(async)]
pub fn bases_quitar(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorBases> {
    taller.bases.quitar(id)
}

#[tauri::command(async)]
pub fn bases_prestar(taller: State<'_, Taller>, id: i64, acceso: AccesoIa) -> Result<(), ErrorBases> {
    taller.bases.prestar(id, acceso)
}

#[tauri::command(async)]
pub fn bases_abrir(taller: State<'_, Taller>, id: i64, clave: Option<Secreto>) -> Result<(), ErrorBases> {
    taller.bases.abrir(id, clave)
}

#[tauri::command(async)]
pub fn bases_cerrar(taller: State<'_, Taller>, id: i64) -> Result<(), ErrorBases> {
    taller.bases.cerrar(id)
}

#[tauri::command(async)]
pub fn bases_estructura(taller: State<'_, Taller>, id: i64) -> Result<Vec<Tabla>, ErrorBases> {
    taller.bases.estructura(id)
}

#[tauri::command(async)]
pub fn bases_columnas(taller: State<'_, Taller>, id: i64, tabla: String) -> Result<Vec<Columna>, ErrorBases> {
    taller.bases.columnas(id, &tabla)
}

#[tauri::command(async)]
pub fn bases_consultar(
    taller: State<'_, Taller>,
    id: i64,
    texto: String,
    confirmada: bool,
) -> Result<Filas, ErrorBases> {
    taller.bases.consultar(id, &texto, confirmada)
}

#[tauri::command(async)]
pub fn bases_detener(taller: State<'_, Taller>, id: i64) {
    taller.bases.detener(id);
}

#[tauri::command(async)]
pub fn bases_perfiles(taller: State<'_, Taller>) -> Result<Vec<String>, ErrorBases> {
    taller.bases.perfiles()
}

/// El archivo de una base SQLite. Al guardar la conexión se revisa otra vez.
#[tauri::command(async)]
pub fn bases_elegir_archivo(app: AppHandle) -> Option<String> {
    let archivo = app.dialog().file().blocking_pick_file()?.into_path().ok()?;
    Some(archivo.display().to_string())
}
