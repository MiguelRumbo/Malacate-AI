//! Los tipos de la pantalla se generan desde los contratos.

use crate::actualizaciones::{ErrorActualizar, VersionNueva};
use crate::agenda::*;
use crate::agentes::*;
use crate::aislamiento::{Comprobado, ErrorAislamiento, Intento, Nivel, Proteccion, Restricciones, Soporte, Truco};
use crate::ajustes::{Ajustes, Apariencia, Fondo};
use crate::aprendizaje::{
    Ajuste, Aprendido, Conteo, ErrorAprendizaje, Preferida, Que as QueAprendio, Situacion as SituacionDeAjuste,
};
use crate::bases::{Cifrado, ClaseServidor, Columna, Conexion, DondeBase, ErrorBases, FichaBase, Filas, Tabla};
use crate::capacidades::{
    Capacidad, ClaseDeHallazgo, Conector, EnTuEquipo, ErrorCapacidades, EstadoConector, FichaConector, Herramienta,
    Skill,
};
use crate::comparaciones::*;
use crate::consumo::{
    Anterior, ErrorConsumo, Fila, FilaDeUso, Filtro, Hallazgo, Informe, InformeDeUsos, ParteDeUso, Por, Suma, SumaDeUso,
};
use crate::contexto::{Adjunto, Candidato, Decision, ErrorContexto, Origen, Paquete, Prueba, Recuerdo};
use crate::credenciales::{Credencial, ErrorCredenciales, EstadoBanco, PorGuardar, Secreto};
use crate::cuotas::{CuotaDeIa, ErrorCuotas};
use crate::docker::{
    Contenedor, ErrorDocker, EstadoDocker, ImagenDocker, Marcha, MedidaDocker, OrdenDocker, SalidaDocker,
};
use crate::equipo::{Equipo, Uso};
use crate::escritorio::{ErrorEscritorio, EscritorioDeIa, VentanaAbierta};
use crate::extensiones::{AccesoIa, EstadoExtension, Extension};
use crate::git::*;
use crate::github::*;
use crate::instrucciones::{
    ArchivoDeIa, Carga, ClaseDeArchivo, DelProyecto, ErrorInstrucciones, EstadoDeArchivo, Lector, Propuesta, QueDice,
};
use crate::navegador::*;
use crate::nube::{ErrorNube, Mandado, PorEncargar, PorMandar};
use crate::pipelines::{
    Causa as CausaDeCorrida, Como as ComoAcabo, Corrida, Encargo as EncargoDePipeline, ErrorPipelines, EstadoCorrida,
    Falta as FaltaEnCorrida, Hecho as PasoHecho, Parada, Paso as PasoDePipeline, Pipeline, Receta,
};
use crate::reparto::{Eleccion, Origen as OrigenDeRegla, PorQue, Preferencia, Regla as ReglaDeReparto, Tarea};
use crate::respaldos::{ClaseRespaldo, ErrorRespaldos, Respaldo};
use crate::terminal::{ErrorTerminal, Tamano, Tramo};
use crate::{avisos::*, hilos::*, motores::*, permisos::*, proyectos::*};
use std::path::Path;
use ts_rs::{Config, TS};

macro_rules! declarar {
    ($($tipo:ty),+ $(,)?) => {{
        let config = Config::new().with_large_int("number");
        [$(format!("export {}\n", <$tipo>::decl(&config))),+].join("\n")
    }};
}

#[test]
fn tipos_de_pantalla_al_dia() {
    let tipos = declarar![
        VersionNueva,
        ErrorActualizar,
        ErrorNube,
        Mandado,
        PorEncargar,
        PorMandar,
        Ia,
        Modelo,
        Consumo,
        ClaseDeUso,
        UsoAnotado,
        Modo,
        Accion,
        Solicitud,
        Respuesta,
        ErrorPermisos,
        Apariencia,
        Fondo,
        Ajustes,
        ClaseRegla,
        PasoWeb,
        PasoEscritorio,
        Pregunta,
        Opcion,
        Regla,
        Relevo,
        Reglas,
        Proyecto,
        ErrorProyectos,
        PorQue,
        Tarea,
        OrigenDeRegla,
        Preferencia,
        ReglaDeReparto,
        Eleccion,
        Motivo,
        Estado,
        Situacion,
        Hilo,
        Nuevo,
        Abierto,
        Parte,
        Apertura,
        Deshacible,
        Entrega,
        Envio,
        EnCola,
        Autor,
        AbrirHilos,
        QueOcupa,
        GitDelHilo,
        Entorno,
        Resultado,
        ParteUsada,
        Desglose,
        Contenido,
        Evento,
        ErrorHilos,
        Ventana,
        CuotaDeIa,
        ErrorCuotas,
        Decision,
        Recuerdo,
        Prueba,
        Paquete,
        Origen,
        Adjunto,
        Dictamen,
        Revisor,
        Formato,
        Candidato,
        ErrorContexto,
        EstadoCopia,
        Juntada,
        Copia,
        ErrorGit,
        ClaseCambio,
        Cambio,
        Cambios,
        ClaseLinea,
        Linea,
        Detalle,
        Publicado,
        Union,
        Periodo,
        Sobre,
        Nota,
        TramoDeIa,
        EnMapa,
        Mapa,
        Filtro,
        Por,
        Suma,
        Anterior,
        Hallazgo,
        Fila,
        Informe,
        SumaDeUso,
        ParteDeUso,
        FilaDeUso,
        InformeDeUsos,
        ErrorConsumo,
        QueAprendio,
        SituacionDeAjuste,
        Ajuste,
        Conteo,
        Figura,
        Ficha,
        Agente,
        ErrorAgentes,
        ClaseDeArchivo,
        Carga,
        Lector,
        EstadoDeArchivo,
        ArchivoDeIa,
        QueDice,
        Propuesta,
        DelProyecto,
        ErrorInstrucciones,
        FichaConector,
        EstadoConector,
        Herramienta,
        Conector,
        Skill,
        Capacidad,
        ClaseDeHallazgo,
        EnTuEquipo,
        ErrorCapacidades,
        PasoDePipeline,
        Receta,
        Pipeline,
        EncargoDePipeline,
        Corrida,
        PasoHecho,
        ComoAcabo,
        EstadoCorrida,
        Parada,
        FaltaEnCorrida,
        CausaDeCorrida,
        ErrorPipelines,
        Preferida,
        Aprendido,
        AComparar,
        Letra,
        Falla,
        Candidata,
        Ensayo,
        Quedo,
        Comparacion,
        ErrorComparaciones,
        ErrorAprendizaje,
        Aviso,
        Repositorio,
        EstadoPull,
        MotivoPull,
        VeredictoPull,
        Pull,
        EstadoComprobacion,
        Comprobacion,
        ClaseComentario,
        Comentario,
        ArchivoPull,
        PullDetalle,
        Issue,
        IssueDetalle,
        Salida,
        NuevoPull,
        ErrorGitHub,
        Senalado,
        PaginaDeIa,
        Vista,
        ErrorNavegador,
        VentanaAbierta,
        EscritorioDeIa,
        ErrorEscritorio,
        Uso,
        Equipo,
        Respaldo,
        Credencial,
        ErrorCredenciales,
        EstadoBanco,
        PorGuardar,
        Secreto,
        ClaseRespaldo,
        Nivel,
        Restricciones,
        Soporte,
        Intento,
        Proteccion,
        Truco,
        Comprobado,
        ErrorAislamiento,
        ErrorRespaldos,
        Tamano,
        Tramo,
        ErrorTerminal,
        Quien,
        Cuando,
        Programa,
        ComoFue,
        Vez,
        Cita,
        ErrorAgenda,
        PasoExtension,
        Extension,
        EstadoExtension,
        AccesoIa,
        EstadoDocker,
        Marcha,
        Contenedor,
        MedidaDocker,
        ImagenDocker,
        OrdenDocker,
        SalidaDocker,
        ErrorDocker,
        ClaseServidor,
        Cifrado,
        DondeBase,
        FichaBase,
        Conexion,
        Tabla,
        Columna,
        Filas,
        ErrorBases,
    ];
    let nuevo = format!("// Generado desde crates/contratos con MALACATE_TIPOS=1. No editar.\n\n{tipos}");
    let archivo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/src/contratos.ts");
    if std::env::var_os("MALACATE_TIPOS").is_some() {
        std::fs::write(&archivo, &nuevo).unwrap();
    }
    let guardado = std::fs::read_to_string(&archivo).unwrap_or_default();
    assert!(guardado == nuevo, "Cambió un contrato: corre MALACATE_TIPOS=1 cargo test -p contratos");
}
