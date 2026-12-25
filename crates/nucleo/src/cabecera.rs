//! La cabecera entre `---` que llevan las skills, los agentes y las reglas de las IAs.

/// Sus líneas y lo que sigue. Sin cabecera, ninguna línea y el texto entero.
pub fn cabecera(texto: &str) -> (Vec<&str>, &str) {
    let texto = texto.trim_start_matches('\u{feff}');
    let sin = (Vec::new(), texto);
    let Some((primera, resto)) = texto.split_once('\n') else { return sin };
    if primera.trim() != "---" {
        return sin;
    }
    let (mut lineas, mut leido) = (Vec::new(), 0);
    for linea in resto.split_inclusive('\n') {
        leido += linea.len();
        if linea.trim_end() == "---" {
            return (lineas, &resto[leido..]);
        }
        lineas.push(linea.trim_end_matches(['\n', '\r']));
    }
    // Sin cierre, todo es cabecera.
    (lineas, "")
}

/// Un campo, en una línea o en varias con sangría. No es YAML completo: basta para textos y listas cortas.
pub fn campo(cabecera: &[&str], nombre: &str) -> Option<String> {
    let suya = |l: &&str| l.strip_prefix(nombre).and_then(|r| r.trim_start().strip_prefix(':')).is_some();
    let donde = cabecera.iter().position(suya)?;
    let valor = cabecera[donde].split_once(':')?.1.trim();
    let siguen = cabecera[donde + 1..].iter().take_while(|l| l.is_empty() || l.starts_with([' ', '\t']));
    let resto: Vec<&str> = siguen.map(|l| l.trim()).collect();
    let marca = matches!(valor, "" | ">" | "|" | ">-" | "|-" | ">+" | "|+");
    let entero = if marca { resto.join(" ") } else { [&[valor], &resto[..]].concat().join(" ") };
    let entero = entero.trim();
    let sin = |c: char| entero.strip_prefix(c).and_then(|r| r.strip_suffix(c));
    let entero = sin('"').or_else(|| sin('\'')).unwrap_or(entero);
    (!entero.is_empty()).then(|| entero.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn separa_la_cabecera_del_texto() {
        let (lineas, cuerpo) = cabecera("---\nname: x\r\ntools: a, b\n---\n# Hola\n---\nsigue");
        assert_eq!((lineas, cuerpo), (vec!["name: x", "tools: a, b"], "# Hola\n---\nsigue"));
        assert_eq!(cabecera("# Sin\n---\n"), (vec![], "# Sin\n---\n"));
        assert_eq!(cabecera("---\nname: x"), (vec!["name: x"], ""));
        assert_eq!(cabecera(""), (vec![], ""));
    }
}
