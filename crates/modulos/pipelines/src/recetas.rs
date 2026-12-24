//! Qué pasos se pueden guardar, y los de fábrica.

use contratos::pipelines::*;
use contratos::reparto::Tarea;
use nucleo::tapar;

const NOMBRE: usize = 60;
const DETALLE: usize = 200;
const INSTRUCCIONES: usize = 4_000;
const ORDEN: usize = 500;
const MAXIMO: usize = 12;

/// La receta como se puede guardar.
pub fn revisar(receta: &Receta) -> Result<Receta, ErrorPipelines> {
    let linea = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let cabe = |t: String, largo: usize| {
        if t.is_empty() {
            Err(ErrorPipelines::TextoVacio)
        } else if t.chars().count() > largo {
            Err(ErrorPipelines::MuyLargo)
        } else if tapar(&t) != t {
            Err(ErrorPipelines::ConSecreto)
        } else {
            Ok(t)
        }
    };
    let nombre = linea(&receta.nombre);
    if nombre.is_empty() {
        return Err(ErrorPipelines::NombreVacio);
    }
    let pasos = receta.pasos.iter().map(|paso| {
        Ok(match paso {
            Paso::Ia { titulo, instrucciones, tarea, solo_lectura, ia } => Paso::Ia {
                titulo: cabe(linea(titulo), NOMBRE)?,
                instrucciones: cabe(instrucciones.trim().into(), INSTRUCCIONES)?,
                tarea: *tarea,
                // Quien revisa no corrige lo suyo.
                solo_lectura: *solo_lectura || *tarea == Tarea::Revisar,
                ia: *ia,
            },
            Paso::Comprobar { orden } => Paso::Comprobar { orden: cabe(orden.trim().into(), ORDEN)? },
            otro => otro.clone(),
        })
    });
    let pasos: Vec<Paso> = pasos.collect::<Result<_, _>>()?;
    if !matches!(pasos.first(), Some(Paso::Ia { .. })) || pasos.len() > MAXIMO {
        return Err(ErrorPipelines::Pasos);
    }
    let antes_de_publicar = &pasos[..pasos.len() - 1];
    let revisa_sin_nada = |i: usize| es_revision(&pasos[i]) && constructor(&pasos, i).is_none();
    if antes_de_publicar.contains(&Paso::Publicar) || (0..pasos.len()).any(revisa_sin_nada) {
        return Err(ErrorPipelines::Orden);
    }
    let detalle = linea(&receta.detalle);
    let detalle = if detalle.is_empty() { detalle } else { cabe(detalle, DETALLE)? };
    Ok(Receta { nombre: cabe(nombre, NOMBRE)?, detalle, pasos })
}

pub fn es_revision(paso: &Paso) -> bool {
    matches!(paso, Paso::Ia { tarea: Tarea::Revisar, .. })
}

/// El último paso antes de `i` que pudo cambiar archivos.
pub fn constructor(pasos: &[Paso], i: usize) -> Option<usize> {
    pasos[..i].iter().rposition(|p| matches!(p, Paso::Ia { solo_lectura: false, .. }))
}

/// El último paso de una IA antes de `i` que no era una revisión.
pub fn autor(pasos: &[Paso], i: usize) -> Option<usize> {
    pasos[..i].iter().rposition(|p| matches!(p, Paso::Ia { .. }) && !es_revision(p))
}

/// Mensajes de IA hasta la primera parada, contando lo más que puede volver atrás una revisión.
pub fn sin_parar(pasos: &[Paso], vueltas: u32) -> u32 {
    let para = pasos.iter().position(|p| matches!(p, Paso::Aprobar | Paso::Publicar)).unwrap_or(pasos.len());
    let cuantas = |de: usize, a: usize| pasos[de..a].iter().filter(|p| matches!(p, Paso::Ia { .. })).count() as u32;
    let revisa = (0..para).filter(|&i| es_revision(&pasos[i]));
    let vuelta = revisa.filter_map(|i| constructor(pasos, i).map(|c| cuantas(c, i + 1))).max();
    cuantas(0, para) + vueltas * vuelta.unwrap_or(0)
}

/// El tercero del diseño, comparar dos IAs, ya está al abrir un hilo.
pub fn de_fabrica() -> Vec<Receta> {
    let ia = |titulo: &str, tarea, solo_lectura, instrucciones: &str| Paso::Ia {
        titulo: titulo.into(),
        instrucciones: instrucciones.into(),
        tarea,
        solo_lectura,
        ia: None,
    };
    let revisa = || {
        ia(
            "Revisar",
            Tarea::Revisar,
            true,
            "Revisa los cambios de esta copia buscando errores que rompan algo de verdad. Por cada uno di el archivo, \
             la línea, cómo se provoca y cómo se arregla. Los gustos no cuentan.",
        )
    };
    vec![
        Receta {
            nombre: "Cambio con revisión".into(),
            detalle: "Una IA construye, otra revisa y tú decides en cada parada.".into(),
            pasos: vec![
                ia(
                    "Planear",
                    Tarea::Planear,
                    true,
                    "Mira el código y propón cómo hacerlo: qué archivos tocarás, en qué orden y cómo se va a \
                     comprobar. Di qué dudas quedan. Todavía no escribas código.",
                ),
                Paso::Aprobar,
                ia(
                    "Construir",
                    Tarea::Implementar,
                    false,
                    "Haz el cambio como dice el plan aprobado, con sus pruebas. Al final di en pocas líneas qué \
                     hiciste y qué probaste.",
                ),
                revisa(),
                Paso::Aprobar,
                Paso::Publicar,
            ],
        },
        Receta {
            nombre: "Arreglar un error".into(),
            detalle: "Primero la causa, luego el arreglo y una revisión.".into(),
            pasos: vec![
                ia(
                    "Buscar la causa",
                    Tarea::Investigar,
                    true,
                    "Encuentra por qué pasa y cómo se provoca, con el archivo y la línea. Separa lo comprobado de lo \
                     que supones. Todavía no lo arregles.",
                ),
                ia(
                    "Arreglar",
                    Tarea::Depurar,
                    false,
                    "Escribe primero una prueba que reproduzca el error y después arréglalo con lo mínimo. Corre las \
                     pruebas.",
                ),
                revisa(),
                Paso::Aprobar,
            ],
        },
    ]
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn receta(pasos: Vec<Paso>) -> Receta {
        Receta { nombre: " Mi  flujo ".into(), detalle: String::new(), pasos }
    }

    #[test]
    fn rf_60_solo_se_guardan_pasos_que_tienen_sentido() {
        for de_fabrica in de_fabrica() {
            assert_eq!(revisar(&de_fabrica), Ok(de_fabrica));
        }
        let [cambio, _] = de_fabrica().try_into().unwrap();
        let [plan, _, hace, revisa, ..] = &cambio.pasos[..] else { panic!() };
        let falla = |pasos: &[&Paso]| revisar(&receta(pasos.iter().map(|p| (*p).clone()).collect())).unwrap_err();
        assert_eq!(falla(&[]), ErrorPipelines::Pasos);
        assert_eq!(falla(&[&Paso::Aprobar, hace]), ErrorPipelines::Pasos);
        assert_eq!(falla(&[hace; 13]), ErrorPipelines::Pasos);
        assert_eq!(falla(&[hace, &Paso::Publicar, &Paso::Aprobar]), ErrorPipelines::Orden);
        assert_eq!(falla(&[plan, revisa]), ErrorPipelines::Orden);
        assert_eq!(falla(&[hace, &Paso::Comprobar { orden: " ".into() }]), ErrorPipelines::TextoVacio);
        let con_llave = Paso::Comprobar { orden: "subir --password=Xk39dkLmmq2".into() };
        assert_eq!(falla(&[hace, &con_llave]), ErrorPipelines::ConSecreto);
        assert_eq!(revisar(&Receta { nombre: " ".into(), ..cambio.clone() }), Err(ErrorPipelines::NombreVacio));

        // Quien revisa nunca escribe, aunque la receta diga otra cosa.
        let Paso::Ia { titulo, instrucciones, tarea, ia, .. } = revisa.clone() else { panic!() };
        let suelto = Paso::Ia { titulo, instrucciones, tarea, solo_lectura: false, ia };
        let guardada = revisar(&receta(vec![hace.clone(), suelto])).unwrap();
        assert_eq!((guardada.nombre.as_str(), &guardada.pasos[1]), ("Mi flujo", revisa));
    }
    #[test]
    fn rf_76_cuanto_hace_sin_la_persona() {
        let [cambio, error] = de_fabrica().try_into().unwrap();
        // Planea y espera el visto bueno.
        assert_eq!(sin_parar(&cambio.pasos, 2), 1);
        // Busca, arregla y revisa; puede arreglar y revisar dos veces más.
        assert_eq!(sin_parar(&error.pasos, 2), 7);
        assert_eq!(sin_parar(&cambio.pasos[2..3], 2), 1);
        // Dos revisiones comparten las vueltas.
        let seguidas = [&cambio.pasos[2], &cambio.pasos[3], &cambio.pasos[3]].map(Clone::clone);
        assert_eq!(sin_parar(&seguidas, 2), 9);
    }
}
