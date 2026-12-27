//! JSON con comentarios y comas de más, como lo escriben algunas CLI.

/// El mismo texto en JSON corriente. Lo que va entre comillas no se toca.
pub fn sin_comentarios(texto: &str) -> String {
    let mut limpio = String::with_capacity(texto.len());
    let mut letras = texto.trim_start_matches('\u{feff}').chars().peekable();
    // La coma espera a ver qué sigue: antes de cerrar sobra.
    let mut coma = false;
    while let Some(letra) = letras.next() {
        match (letra, letras.peek()) {
            ('/', Some('/')) => {
                while letras.peek().is_some_and(|l| *l != '\n') {
                    letras.next();
                }
            }
            ('/', Some('*')) => {
                letras.next();
                let mut antes = ' ';
                for l in letras.by_ref() {
                    if antes == '*' && l == '/' {
                        break;
                    }
                    antes = l;
                }
                limpio.push(' ');
            }
            _ if letra.is_whitespace() => limpio.push(letra),
            (',', _) => {
                if std::mem::replace(&mut coma, true) {
                    limpio.push(',');
                }
            }
            _ => {
                if std::mem::take(&mut coma) && !matches!(letra, '}' | ']') {
                    limpio.push(',');
                }
                limpio.push(letra);
                if letra == '"' {
                    let mut escapada = false;
                    for l in letras.by_ref() {
                        limpio.push(l);
                        if l == '"' && !escapada {
                            break;
                        }
                        escapada = l == '\\' && !escapada;
                    }
                }
            }
        }
    }
    limpio
}

#[cfg(test)]
mod pruebas {
    use super::sin_comentarios;

    #[test]
    fn quita_comentarios_y_comas_sin_tocar_los_textos() {
        let limpio = |t: &str| sin_comentarios(t).split_whitespace().collect::<Vec<_>>().join(" ");
        let texto =
            "\u{feff}{ // uno\n \"a\": \"x // no \\\" , }\", /* dos\n */ \"b\": [1, 2, ], \"c\": {\"d\": 1,},\n}";
        assert_eq!(limpio(texto), "{ \"a\": \"x // no \\\" , }\" ,\"b\": [1 ,2 ] ,\"c\": {\"d\": 1} }");
        // Lo roto sigue roto, y no se cuelga.
        assert_eq!(limpio("[1,,2]"), "[1,,2]");
        for roto in ["{\"a", "/* sin fin", "/", ","] {
            limpio(roto);
        }
    }
}
