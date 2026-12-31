//! De lo publicado y lo vivido a una nota por combinación. Funciones sin efectos. Las cuentas: ADR 0069.

use crate::catalogo::{Catalogo, Medido};
use crate::nombre::{self, puesto};
use contratos::aprendizaje::Rendido;
use contratos::balanceador::{Habilidad, Nivel, Sustento};

/// Puntos que equivalen a diez veces más posibilidades de acertar, como en las tablas de Arena.
const ESCALA: f64 = 400.0 / std::f64::consts::LN_10;
/// Lo que suma de duda pasar la nota de un esfuerzo a otro, o de una versión a la siguiente.
const DUDA_ESFUERZO: f64 = 25.0;
const DUDA_VERSION: f64 = 45.0;
/// Cuántos trabajos propios pesan lo mismo que lo publicado. Medido con personas inventadas en `pruebas.rs`.
pub const CASOS_DE_LO_PUBLICADO: f64 = 10.0;
/// Con menos no cambia nada: un tropiezo suelto no debe mover a quien trabaja.
const CASOS_MINIMOS: f64 = 3.0;
/// Lo que cuenta un caso del mismo modelo con otro esfuerzo o en otro programa, y uno de la prueba.
const CASO_PARECIDO: f64 = 0.5;
const CASO_DE_PRUEBA: f64 = 0.5;
const APRENDIDO_MAXIMO: f64 = 300.0;
/// A quien apenas llega a lo que se pide le sale bien 8 de cada 10 veces.
const AL_RAS: f64 = 1.386;

/// Cuántos puntos por debajo del mejor publicado se acepta en cada nivel. Ajustado para que, solo con Claude, salga la
/// tabla del balanceador de `dev-stack`.
fn margen(nivel: Nivel) -> f64 {
    match nivel {
        Nivel::Ligero => 430.0,
        Nivel::Medio => 190.0,
        Nivel::Alto => 100.0,
        Nivel::Critico => 60.0,
    }
}

/// Desde qué esfuerzo se busca, como en el balanceador de `dev-stack`.
pub fn esfuerzo_minimo(nivel: Nivel) -> usize {
    match nivel {
        Nivel::Ligero => 0,
        Nivel::Medio => 1,
        Nivel::Alto => 2,
        Nivel::Critico => 3,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nota {
    pub puntos: f64,
    pub duda: f64,
    pub sustento: Sustento,
}

/// Qué pruebas dicen algo de esa habilidad, cuánto se les suma y cuánta duda agregan. La primera es la suya.
fn pesos(c: &Catalogo, h: Habilidad) -> Vec<(&'static str, f64, f64)> {
    let codigo = c.de_general_a_codigo;
    match h {
        Habilidad::Codigo => vec![("codigo", 0.0, 0.0), ("agente", codigo, 30.0)],
        Habilidad::Visual => vec![("web", 0.0, 0.0), ("agente", 0.0, 60.0)],
        // Search Arena va atrasada y mide gusto, no si el dato es cierto: no manda sola.
        Habilidad::Busqueda => vec![("busqueda", 0.0, 60.0), ("agente", 0.0, 40.0)],
        // Ninguna prueba abierta mide revisar.
        Habilidad::Revision => vec![("codigo", 0.0, 40.0), ("agente", codigo, 50.0)],
        Habilidad::General => vec![("agente", 0.0, 0.0), ("codigo", -codigo, 40.0)],
    }
}

/// La nota publicada de un modelo con ese esfuerzo. Lo que está más cerca de lo que se pregunta pesa más.
pub fn publicada(c: &Catalogo, m: &Medido, mismo: bool, esfuerzo: Option<&str>, h: Habilidad) -> Option<Nota> {
    // Sin esfuerzo que elegir, la CLI usa uno de en medio.
    let pedido = esfuerzo.and_then(puesto).unwrap_or(1);
    let puntos = |e: usize| c.curva[nombre::ESFUERZOS[e]].puntos;
    let (mut suma, mut peso, mut exacta) = (0.0, 0.0, false);
    for (i, (prueba, mas, duda)) in pesos(c, h).into_iter().enumerate() {
        let suyas = m.notas.iter().filter(|n| n.prueba == prueba);
        let de = |n: &crate::catalogo::Nota| n.esfuerzo.as_deref().and_then(puesto);
        let Some(n) = suyas.min_by_key(|n| de(n).map_or(0, |e| e.abs_diff(pedido))) else { continue };
        let lejos = de(n).filter(|e| *e != pedido);
        let nota = n.nota + mas + lejos.map_or(0.0, |e| puntos(pedido) - puntos(e));
        let varianza = n.duda.powi(2) + duda.powi(2) + lejos.map_or(0.0, |_| DUDA_ESFUERZO.powi(2));
        suma += nota / varianza;
        peso += 1.0 / varianza;
        exacta |= i == 0 && lejos.is_none() && !matches!(h, Habilidad::Busqueda | Habilidad::Revision);
    }
    if peso == 0.0 {
        return None;
    }
    let mas_duda = if mismo { 0.0 } else { DUDA_VERSION };
    let sustento = match (mismo, exacta) {
        (false, _) => Sustento::Heredado,
        (_, true) => Sustento::Medido,
        _ => Sustento::Estimado,
    };
    Some(Nota { puntos: suma / peso, duda: (1.0 / peso + mas_duda.powi(2)).sqrt(), sustento })
}

/// Lo que se pide: la mejor nota publicada para eso, menos el margen del nivel.
pub fn exigencia(c: &Catalogo, h: Habilidad, nivel: Nivel) -> f64 {
    let mejor = c.modelos.iter().flat_map(|m| {
        let hay = m.notas.iter().map(|n| n.esfuerzo.as_deref());
        hay.filter_map(|e| publicada(c, m, true, e, h)).filter(|n| n.sustento == Sustento::Medido || !tiene_propia(h))
    });
    mejor.map(|n| n.puntos).fold(0.0, f64::max) - margen(nivel)
}

fn tiene_propia(h: Habilidad) -> bool {
    !matches!(h, Habilidad::Busqueda | Habilidad::Revision)
}

/// Con qué frecuencia debería salirle bien un trabajo que pide `exigencia`.
pub fn acierto(nota: f64, exigencia: f64) -> f64 {
    1.0 / (1.0 + (-(AL_RAS + (nota - exigencia) / ESCALA)).exp())
}

/// Un trabajo propio que cuenta para esta combinación.
pub struct Caso {
    pub peso: f64,
    pub bien: f64,
    pub esperado: f64,
}

pub fn caso(r: &Rendido, exacto: bool, nota: f64, exigencia: f64) -> Caso {
    let cada = if exacto { 1.0 } else { CASO_PARECIDO } * if r.de_prueba { CASO_DE_PRUEBA } else { 1.0 };
    let peso = cada * f64::from(r.de);
    Caso { peso, bien: cada * f64::from(r.bien), esperado: peso * acierto(nota, exigencia) }
}

/// Lo publicado cuenta como `de_antes` trabajos ya vistos: con pocos casos casi no se mueve, y con muchos manda el uso.
pub fn aprendido(casos: &[Caso], de_antes: f64) -> f64 {
    let suma = |de: fn(&Caso) -> f64| casos.iter().map(de).sum::<f64>();
    let (peso, bien, esperado) = (suma(|c| c.peso), suma(|c| c.bien), suma(|c| c.esperado));
    if peso < CASOS_MINIMOS {
        return 0.0;
    }
    let logit = |p: f64| (p / (1.0 - p)).ln();
    let antes = (esperado / peso).clamp(0.02, 0.98);
    let ahora = ((antes * de_antes + bien) / (de_antes + peso)).clamp(0.02, 0.98);
    (ESCALA * (logit(ahora) - logit(antes))).clamp(-APRENDIDO_MAXIMO, APRENDIDO_MAXIMO)
}

/// Dólares por un trabajo típico, llevados a ese esfuerzo.
pub fn gasto(c: &Catalogo, m: &Medido, esfuerzo: Option<&str>) -> Option<f64> {
    let pedido = esfuerzo.and_then(puesto).unwrap_or(1);
    let de = |e: &Option<String>| e.as_deref().and_then(puesto).unwrap_or(2);
    let cerca = m.costos.iter().min_by_key(|x| de(&x.esfuerzo).abs_diff(pedido))?;
    let parte = |e: usize| c.curva_costo[nombre::ESFUERZOS[e]];
    Some(cerca.dolares * parte(pedido) / parte(de(&cerca.esfuerzo)))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_131_cuanto_pesa_lo_propio() {
        let casos = |bien: u32, de: u32| [Caso { peso: de.into(), bien: bien.into(), esperado: f64::from(de) * 0.8 }];
        assert_eq!(aprendido(&[], 10.0), 0.0);
        // Dos no mueven nada; diez iguales a lo esperado, tampoco.
        assert_eq!(aprendido(&casos(0, 2), 10.0), 0.0);
        assert!(aprendido(&casos(8, 10), 10.0).abs() < 1.0);
        // Diez malos de diez bajan mucho más que tres de tres, y nunca pasa del tope.
        assert!(aprendido(&casos(0, 10), 10.0) < aprendido(&casos(0, 3), 10.0) - 60.0);
        assert!(aprendido(&casos(0, 500), 10.0) >= -APRENDIDO_MAXIMO);
        assert!(aprendido(&casos(20, 20), 10.0) > 40.0);
    }

    #[test]
    fn rf_129_a_mas_nivel_mas_se_pide() {
        let c = Catalogo::de_fabrica();
        for h in [Habilidad::Codigo, Habilidad::Visual, Habilidad::Busqueda, Habilidad::Revision, Habilidad::General] {
            let pide = Nivel::TODOS.map(|n| exigencia(&c, h, n));
            assert!(pide.is_sorted() && pide[0] > 500.0, "{h:?} {pide:?}");
        }
    }
}
