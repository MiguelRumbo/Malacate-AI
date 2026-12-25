//! Cómo escribe una IA una tecla o una combinación: `ctrl+s`, `Enter`, `num7`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tecla {
    Letra(char),
    /// Del teclado numérico.
    Numero(u8),
    NumPunto,
    NumMas,
    NumMenos,
    NumEnter,
    F(u8),
    Ctrl,
    Shift,
    Alt,
    Enter,
    Esc,
    Tab,
    Espacio,
    Retroceso,
    Supr,
    Insert,
    Inicio,
    Fin,
    RePag,
    AvPag,
    Arriba,
    Abajo,
    Izquierda,
    Derecha,
}

const NOMBRES: [(&str, Tecla); 48] = [
    ("ctrl", Tecla::Ctrl),
    ("control", Tecla::Ctrl),
    ("shift", Tecla::Shift),
    ("mayus", Tecla::Shift),
    ("alt", Tecla::Alt),
    ("enter", Tecla::Enter),
    ("return", Tecla::Enter),
    ("intro", Tecla::Enter),
    ("esc", Tecla::Esc),
    ("escape", Tecla::Esc),
    ("tab", Tecla::Tab),
    ("espacio", Tecla::Espacio),
    ("space", Tecla::Espacio),
    ("retroceso", Tecla::Retroceso),
    ("backspace", Tecla::Retroceso),
    ("supr", Tecla::Supr),
    ("delete", Tecla::Supr),
    ("del", Tecla::Supr),
    ("insert", Tecla::Insert),
    ("inicio", Tecla::Inicio),
    ("home", Tecla::Inicio),
    ("fin", Tecla::Fin),
    ("end", Tecla::Fin),
    ("repag", Tecla::RePag),
    ("pageup", Tecla::RePag),
    ("avpag", Tecla::AvPag),
    ("pagedown", Tecla::AvPag),
    ("arriba", Tecla::Arriba),
    ("up", Tecla::Arriba),
    ("abajo", Tecla::Abajo),
    ("down", Tecla::Abajo),
    ("izquierda", Tecla::Izquierda),
    ("left", Tecla::Izquierda),
    ("derecha", Tecla::Derecha),
    ("right", Tecla::Derecha),
    ("num.", Tecla::NumPunto),
    ("num+", Tecla::NumMas),
    ("num-", Tecla::NumMenos),
    ("numenter", Tecla::NumEnter),
    ("num0", Tecla::Numero(0)),
    ("num1", Tecla::Numero(1)),
    ("num2", Tecla::Numero(2)),
    ("num3", Tecla::Numero(3)),
    ("num4", Tecla::Numero(4)),
    ("num5", Tecla::Numero(5)),
    ("num6", Tecla::Numero(6)),
    ("num7", Tecla::Numero(7)),
    ("num8", Tecla::Numero(8)),
];

fn una(nombre: &str) -> Option<Tecla> {
    let mut letras = nombre.chars();
    if let (Some(letra), None) = (letras.next(), letras.next()) {
        return (!letra.is_control()).then_some(if letra == ' ' { Tecla::Espacio } else { Tecla::Letra(letra) });
    }
    let nombre = nombre.to_lowercase();
    let con_numero = || match nombre.strip_prefix('f')?.parse() {
        Ok(n @ 1..=12) => Some(Tecla::F(n)),
        _ => None,
    };
    let de_lista = NOMBRES.iter().find(|(n, _)| *n == nombre).map(|(_, t)| *t);
    de_lista.or_else(con_numero).or((nombre == "num9").then_some(Tecla::Numero(9)))
}

/// Las que se mantienen y, al final, la que se pulsa. El error se le dice a la IA.
pub fn combinacion(texto: &str) -> Result<Vec<Tecla>, String> {
    let mal = || {
        format!(
            "No conozco la tecla «{}». Usa una letra, Enter, Esc, Tab, Supr, flechas (arriba, abajo…), F1 a F12, num0 \
             a num9, y ctrl, shift o alt con «+».",
            texto.chars().take(40).collect::<String>()
        )
    };
    // «+» y «ctrl++» llevan el signo como tecla.
    let (antes, ultima) = match texto.strip_suffix('+') {
        Some("") => (None, "+"),
        Some(resto) if resto.ends_with('+') => (Some(&resto[..resto.len() - 1]), "+"),
        // «num+» es una sola.
        Some(resto) if resto == "num" || resto.ends_with("+num") => {
            (resto.strip_suffix("+num"), &texto[texto.len() - 4..])
        }
        Some(_) => return Err(mal()),
        None => texto.rsplit_once('+').map_or((None, texto), |(antes, ultima)| (Some(antes), ultima)),
    };
    let mut todas = Vec::new();
    for nombre in antes.into_iter().flat_map(|a| a.split('+')) {
        let tecla =
            una(nombre.trim()).filter(|t| [Tecla::Ctrl, Tecla::Shift, Tecla::Alt].contains(t)).ok_or_else(mal)?;
        if !todas.contains(&tecla) {
            todas.push(tecla);
        }
    }
    let ultima = una(if ultima == " " { ultima } else { ultima.trim() }).ok_or_else(mal)?;
    todas.push(ultima);
    let tiene = |t| todas.contains(&t);
    // Salen de la ventana prestada.
    if (tiene(Tecla::Alt) && [Tecla::Tab, Tecla::Esc, Tecla::Espacio].contains(&ultima))
        || (tiene(Tecla::Ctrl) && tiene(Tecla::Alt))
        || (tiene(Tecla::Ctrl) && ultima == Tecla::Esc)
    {
        return Err(format!("«{texto}» es del sistema, no de la ventana. No se puede."));
    }
    Ok(todas)
}

/// Borra, o cierra la ventana.
pub fn delicada(combinacion: &[Tecla]) -> bool {
    let Some((ultima, antes)) = combinacion.split_last() else { return false };
    match ultima {
        Tecla::Supr => true,
        Tecla::F(4) => antes.contains(&Tecla::Alt),
        Tecla::Letra(l) => antes.contains(&Tecla::Ctrl) && ['q', 'w'].contains(&l.to_ascii_lowercase()),
        _ => false,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use Tecla::*;

    #[test]
    fn rf_72_como_se_escribe_una_tecla() {
        for (texto, teclas) in [
            ("g", vec![Letra('g')]),
            ("Ctrl+Shift+S", vec![Ctrl, Shift, Letra('S')]),
            ("+", vec![Letra('+')]),
            ("ctrl++", vec![Ctrl, Letra('+')]),
            ("num+", vec![NumMas]),
            ("shift+num+", vec![Shift, NumMas]),
            ("num9", vec![Numero(9)]),
            ("shift+num7", vec![Shift, Numero(7)]),
            ("F12", vec![F(12)]),
            ("espacio", vec![Espacio]),
            ("ñ", vec![Letra('ñ')]),
        ] {
            assert_eq!(combinacion(texto).unwrap(), teclas, "{texto}");
        }
        for mala in ["", "hola", "ctrl+", "s+ctrl", "f13", "super", "alt+tab", "ctrl+alt+t", "ctrl+esc", "win+r"] {
            assert!(combinacion(mala).is_err(), "{mala}");
        }
        let suena = |t: &str| delicada(&combinacion(t).unwrap());
        assert!(suena("supr") && suena("alt+f4") && suena("ctrl+Q") && !suena("ctrl+s") && !suena("q"));
    }
}
