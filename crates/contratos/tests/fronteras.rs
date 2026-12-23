use std::fs;
use std::path::Path;

#[test]
fn un_modulo_solo_depende_de_contratos() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let modulos: Vec<_> = fs::read_dir(crates.join("modulos")).unwrap().map(|m| m.unwrap()).collect();
    let nombres: Vec<String> = modulos.iter().map(|m| m.file_name().into_string().unwrap()).collect();
    for modulo in &modulos {
        let manifiesto = fs::read_to_string(modulo.path().join("Cargo.toml")).unwrap();
        for linea in manifiesto.lines().skip_while(|l| !l.contains("dependencies]")) {
            let dependencia = linea.split(['.', '=', ' ']).next().unwrap_or_default();
            assert!(
                !nombres.iter().any(|n| n == dependencia) && !linea.contains("path"),
                "{:?} depende de otro módulo: {linea}",
                modulo.file_name()
            );
        }
    }
}
