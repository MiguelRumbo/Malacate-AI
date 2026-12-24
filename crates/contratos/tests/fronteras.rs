use std::fs;
use std::path::Path;

/// Las dependencias propias, también las de pruebas: ahí se colaría igual una tripa ajena.
fn dependencias(manifiesto: &str) -> Vec<&str> {
    let mut dentro = false;
    let mut nombres = Vec::new();
    for linea in manifiesto.lines().map(str::trim) {
        if linea.starts_with('[') {
            dentro = linea.contains("dependencies");
        } else if dentro && let Some((nombre, _)) = linea.split_once(['.', '=', ' ']) {
            nombres.push(nombre);
        }
    }
    nombres
}

#[test]
fn rnf_05_ningun_modulo_depende_de_otro() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let modulos: Vec<String> = fs::read_dir(raiz.join("modulos"))
        .unwrap()
        .map(|m| m.unwrap().file_name().into_string().unwrap())
        .filter(|m| raiz.join("modulos").join(m).join("Cargo.toml").exists())
        .collect();
    assert!(modulos.len() >= 2);
    let mut revisar: Vec<String> = modulos.iter().map(|m| format!("modulos/{m}")).collect();
    revisar.extend(["contratos", "nucleo"].map(String::from));
    for crate_ in revisar {
        let Ok(texto) = fs::read_to_string(raiz.join(&crate_).join("Cargo.toml")) else { continue };
        let ajenos: Vec<_> = dependencias(&texto).into_iter().filter(|d| modulos.iter().any(|m| m == d)).collect();
        assert!(ajenos.is_empty(), "{crate_} depende de {ajenos:?}; usa su contrato");
    }
}

#[test]
fn reconoce_una_dependencia_de_modulo() {
    let texto = "[package]\nname = \"x\"\n[dependencies]\ncontratos.workspace = true\n[dev-dependencies]\nmotores = { path = \"y\" }";
    assert_eq!(dependencias(texto), ["contratos", "motores"]);
}
