//! Las reglas de la persona para un proyecto: frenos de más y comandos exactos permitidos.

use contratos::permisos::{Accion, ClaseRegla, ErrorPermisos, Lugar, Modo, PasoWeb, Regla, Veredicto};
use nucleo::tapar;
use std::path::{Component, Path, PathBuf};

const LARGO: usize = 200;

/// Si ese comando dice siempre lo mismo. Con variables, comodines u otro comando dentro, el mismo texto puede hacer
/// otra cosa mañana.
pub fn recordable(accion: &Accion, lugar: &Lugar) -> bool {
    let Accion::Ejecutar { comando, carpeta } = accion else { return false };
    let aqui = carpeta.as_ref().is_none_or(|c| *c == lugar.carpeta);
    aqui && !comando.contains(['$', '`', '*', '?', '[', '{', '~', '&', '\n', '\r', '\0']) && tapar(comando) == *comando
}

/// Lo que de verdad se compara: sin comillas, sin mayúsculas y con un solo espacio.
fn llano(texto: &str) -> String {
    let limpio = texto.replace(['\'', '"', '\\'], "").to_lowercase();
    limpio.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `a/./b/../c` y `a/c` son la misma ruta.
fn sin_vueltas(ruta: &Path) -> PathBuf {
    let mut salida = PathBuf::new();
    for parte in ruta.components() {
        match parte {
            Component::ParentDir => drop(salida.pop()),
            Component::CurDir => {}
            otra => salida.push(otra),
        }
    }
    salida
}

/// Las formas de nombrar lo que toca una acción.
fn nombres(accion: &Accion, lugar: &Lugar) -> Vec<String> {
    match accion {
        Accion::Leer { rutas } | Accion::Escribir { rutas } => rutas
            .iter()
            .flat_map(|r| {
                let entera = sin_vueltas(&lugar.carpeta.join(r));
                let real = nucleo::ruta_real(&entera).unwrap_or_else(|_| entera.clone());
                [r.clone(), entera, real].map(|r| llano(&r.to_string_lossy()))
            })
            .collect(),
        Accion::Ejecutar { comando, carpeta } => {
            let donde = carpeta.as_ref().map(|c| llano(&c.to_string_lossy()));
            std::iter::once(llano(comando)).chain(donde).collect()
        }
        Accion::Red { destino } => vec![llano(destino)],
        Accion::Herramienta { nombre } => vec![llano(nombre)],
        Accion::Conector { conector, herramienta, datos } => {
            vec![llano(&format!("{conector}/{herramienta}")), llano(datos)]
        }
        Accion::Navegar { sitio, que, .. } => vec![llano(sitio), llano(que)],
        Accion::Manejar { ventana, que, .. } => vec![llano(ventana), llano(que)],
        Accion::Extension { donde, que, .. } => vec![llano(donde), llano(que)],
        // Contestar no hace nada: ningún freno le toca.
        Accion::Preguntar { .. } => Vec::new(),
        Accion::Desconocida { que } => vec![llano(que)],
    }
}

/// Lo que la persona quiso que siempre se le pregunte.
pub fn freno_de(accion: &Accion, lugar: &Lugar, reglas: &[Regla]) -> Option<String> {
    let nombres = nombres(accion, lugar);
    let frenos = reglas.iter().filter(|r| r.clase == ClaseRegla::Freno);
    let suyo = |r: &&Regla| nombres.iter().any(|n| n.contains(llano(&r.texto).trim_end_matches('/')));
    frenos.into_iter().find(suyo).map(|r| format!("Lo detiene tu freno «{}»", r.texto))
}

/// Un freno siempre gana. Un permiso no vale en Plan ni en Preguntar, y solo donde el freno fijo no encontró nada más que la duda.
pub fn aplicar(modo: Modo, accion: &Accion, lugar: &Lugar, reglas: &[Regla], veredicto: Veredicto) -> Veredicto {
    let permitido =
        permiso_de(accion).is_some_and(|(clase, texto)| reglas.iter().any(|r| r.clase == clase && r.texto == texto));
    let recordada = permitido && matches!(veredicto, Veredicto::Preguntar { recordable: true, .. });
    if matches!(veredicto, Veredicto::Negar { .. }) {
        return veredicto;
    }
    if let Some(suyo) = freno_de(accion, lugar, reglas) {
        let motivo = match veredicto {
            Veredicto::Preguntar { motivo, .. } => format!("{motivo}; {suyo}"),
            _ => suyo,
        };
        return Veredicto::Preguntar { motivo, recordable: false, programas: Vec::new() };
    }
    if matches!(modo, Modo::Auto | Modo::SinFreno) && recordada { Veredicto::Permitir } else { veredicto }
}

/// Cómo se guarda el permiso de una acción que se puede recordar.
pub fn permiso_de(accion: &Accion) -> Option<(ClaseRegla, String)> {
    match accion {
        Accion::Ejecutar { comando, .. } => Some((ClaseRegla::Permiso, comando.clone())),
        Accion::Conector { conector, herramienta, .. } => {
            Some((ClaseRegla::Herramienta, format!("{conector}/{herramienta}")))
        }
        Accion::Navegar { paso: PasoWeb::Abrir, sitio, propio: false, .. } => Some((ClaseRegla::Sitio, sitio.clone())),
        _ => None,
    }
}

/// El texto de un freno, tal como se puede guardar.
pub fn freno_valido(texto: &str) -> Result<String, ErrorPermisos> {
    let texto = texto.trim();
    if llano(texto).trim_end_matches('/').is_empty() {
        return Err(ErrorPermisos::TextoVacio);
    }
    if texto.chars().count() > LARGO {
        return Err(ErrorPermisos::MuyLargo);
    }
    if tapar(texto) != texto {
        return Err(ErrorPermisos::ConSecreto);
    }
    Ok(texto.into())
}
