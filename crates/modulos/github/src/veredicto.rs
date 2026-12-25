//! De lo que dice GitHub a palabras. Funciones sin efectos.

use contratos::github::*;
use serde_json::Value;

pub fn comprobaciones(rollup: &Value) -> Vec<Comprobacion> {
    let lista = rollup.as_array().into_iter().flatten().filter_map(|c| {
        let texto = |clave: &str| c[clave].as_str().filter(|t| !t.is_empty()).map(String::from);
        // Las viejas («status») dicen `state`; las de Actions, `status` y `conclusion`.
        let estado = match (c["state"].as_str(), c["status"].as_str(), c["conclusion"].as_str()) {
            (Some("SUCCESS"), ..) => EstadoComprobacion::Paso,
            (Some("PENDING" | "EXPECTED"), ..) => EstadoComprobacion::Corre,
            (Some(_), ..) => EstadoComprobacion::Fallo,
            (None, Some("COMPLETED"), Some("SUCCESS" | "NEUTRAL")) => EstadoComprobacion::Paso,
            (None, Some("COMPLETED"), Some("SKIPPED")) => EstadoComprobacion::Omitida,
            (None, Some("COMPLETED"), _) => EstadoComprobacion::Fallo,
            _ => EstadoComprobacion::Corre,
        };
        Some(Comprobacion { nombre: texto("name").or_else(|| texto("context"))?, grupo: texto("workflowName"), estado })
    });
    lista.collect()
}

/// `dato` es un pull request como lo da `gh ... --json`.
pub fn veredicto(dato: &Value, comprobaciones: &[Comprobacion]) -> VeredictoPull {
    if dato["state"].as_str().is_some_and(|e| e != "OPEN") {
        return VeredictoPull::default();
    }
    let de = |estado: EstadoComprobacion| -> Vec<String> {
        comprobaciones.iter().filter(|c| c.estado == estado).map(|c| c.nombre.clone()).collect()
    };
    let (fallo, corren, omitidas) =
        (de(EstadoComprobacion::Fallo), de(EstadoComprobacion::Corre), de(EstadoComprobacion::Omitida));
    let junta = dato["mergeStateStatus"].as_str().unwrap_or_default();
    let mut motivos = Vec::new();
    if dato["isDraft"] == true {
        motivos.push(MotivoPull::Borrador);
    }
    match dato["mergeable"].as_str() {
        Some("CONFLICTING") => motivos.push(MotivoPull::Choca),
        Some("MERGEABLE") => {}
        _ => motivos.push(MotivoPull::SinSaber),
    }
    if !fallo.is_empty() {
        motivos.push(MotivoPull::Fallo(fallo));
    }
    if !corren.is_empty() {
        motivos.push(MotivoPull::Corren(corren));
    }
    match dato["reviewDecision"].as_str() {
        Some("CHANGES_REQUESTED") => motivos.push(MotivoPull::PidenCambios),
        Some("REVIEW_REQUIRED") => motivos.push(MotivoPull::FaltaRevision),
        _ => {}
    }
    if junta == "BEHIND" {
        motivos.push(MotivoPull::Atrasada);
    }
    if junta == "BLOCKED" && motivos.is_empty() {
        motivos.push(MotivoPull::Bloqueada);
    }
    let listo = motivos.is_empty();
    if !omitidas.is_empty() {
        motivos.push(MotivoPull::Omitidas(omitidas));
    }
    if comprobaciones.is_empty() {
        motivos.push(MotivoPull::SinComprobaciones);
    }
    VeredictoPull { listo, motivos }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    fn de(cambio: Value, checks: Value) -> VeredictoPull {
        let mut dato = json!({"state": "OPEN", "isDraft": false, "mergeable": "MERGEABLE",
            "mergeStateStatus": "CLEAN", "reviewDecision": ""});
        for (clave, valor) in cambio.as_object().unwrap() {
            dato[clave] = valor.clone();
        }
        veredicto(&dato, &comprobaciones(&checks))
    }

    fn check(nombre: &str, conclusion: &str) -> Value {
        json!({"name": nombre, "workflowName": "Checks", "status": "COMPLETED", "conclusion": conclusion})
    }

    #[test]
    fn rf_45_cada_caso_dice_que_falta() {
        use MotivoPull::*;
        let bien = json!([check("Pruebas", "SUCCESS")]);
        assert_eq!(de(json!({}), bien.clone()), VeredictoPull { listo: true, motivos: vec![] });
        let casos = [
            (json!({"isDraft": true}), bien.clone(), Borrador),
            (json!({"mergeable": "CONFLICTING", "mergeStateStatus": "DIRTY"}), bien.clone(), Choca),
            (json!({"mergeable": "UNKNOWN"}), bien.clone(), SinSaber),
            (json!({}), json!([check("Pruebas", "FAILURE")]), Fallo(vec!["Pruebas".into()])),
            (json!({}), json!([check("Pruebas", "TIMED_OUT")]), Fallo(vec!["Pruebas".into()])),
            (
                json!({}),
                json!([{"name": "Pruebas", "status": "IN_PROGRESS", "conclusion": ""}]),
                Corren(vec!["Pruebas".into()]),
            ),
            (json!({}), json!([{"context": "ci/viejo", "state": "PENDING"}]), Corren(vec!["ci/viejo".into()])),
            (json!({}), json!([{"context": "ci/viejo", "state": "ERROR"}]), Fallo(vec!["ci/viejo".into()])),
            (json!({"reviewDecision": "REVIEW_REQUIRED", "mergeStateStatus": "BLOCKED"}), bien.clone(), FaltaRevision),
            (json!({"reviewDecision": "CHANGES_REQUESTED", "mergeStateStatus": "BLOCKED"}), bien.clone(), PidenCambios),
            (json!({"mergeStateStatus": "BEHIND"}), bien.clone(), Atrasada),
            (json!({"mergeStateStatus": "BLOCKED"}), bien, Bloqueada),
        ];
        for (cambio, checks, motivo) in casos {
            assert_eq!(de(cambio.clone(), checks), VeredictoPull { listo: false, motivos: vec![motivo] }, "{cambio}");
        }
    }

    #[test]
    fn rf_45_lo_que_no_se_ejecuto_no_parece_aprobado() {
        let v = de(json!({}), json!([check("Pruebas", "SUCCESS"), check("Despliegue", "SKIPPED")]));
        assert_eq!((v.listo, v.motivos), (true, vec![MotivoPull::Omitidas(vec!["Despliegue".into()])]));
        assert_eq!(de(json!({}), json!([])).motivos, [MotivoPull::SinComprobaciones]);
        assert_eq!(de(json!({"state": "MERGED"}), json!([])), VeredictoPull::default());
    }
}
