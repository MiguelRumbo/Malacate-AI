//! Parte un comando de shell en órdenes simples. Lo que no entiende es un error.

use crate::DUDOSO;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Union {
    Fin,
    Y,
    O,
    Tubo,
}

#[derive(Debug, Default)]
pub struct Palabra {
    pub texto: String,
    /// Tiene un comodín sin comillas.
    pub comodin: bool,
    /// Lleva `$?`, cuyo valor no se conoce.
    pub variable: bool,
}

#[derive(Debug)]
pub struct Orden {
    /// Lo que la une con la orden anterior.
    pub antes: Union,
    pub palabras: Vec<Palabra>,
    pub entradas: Vec<Palabra>,
    /// Con `true` agrega al final en vez de vaciar.
    pub salidas: Vec<(Palabra, bool)>,
}

impl Orden {
    fn nueva(antes: Union) -> Self {
        Orden { antes, palabras: vec![], entradas: vec![], salidas: vec![] }
    }

    fn vacia(&self) -> bool {
        self.palabras.is_empty() && self.entradas.is_empty() && self.salidas.is_empty()
    }
}

pub fn separar(comando: &str) -> Result<Vec<Orden>, &'static str> {
    if comando.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
        return Err(DUDOSO);
    }
    let mut lector = Lector { letras: comando.chars().collect(), i: 0 };
    let mut ordenes = vec![];
    let mut actual = Orden::nueva(Union::Fin);
    while let Some(c) = lector.ver(0) {
        match c {
            ' ' | '\t' => lector.i += 1,
            '\\' if lector.ver(1) == Some('\n') => lector.i += 2,
            '#' => {
                while lector.ver(0).is_some_and(|c| c != '\n') {
                    lector.i += 1;
                }
            }
            '\n' if actual.vacia() => lector.i += 1,
            '&' if lector.ver(1) == Some('>') => {
                lector.i += 1;
                lector.redirigir(&mut actual)?;
            }
            '\n' | ';' | '&' | '|' => {
                let doble = lector.ver(1) == Some(c);
                let union = match (c, doble) {
                    ('&', true) => Union::Y,
                    ('|', true) => Union::O,
                    ('|', false) if lector.ver(1) != Some('&') => Union::Tubo,
                    // Con un solo `&` seguiría corriendo después del turno.
                    ('|' | '&', false) => return Err(DUDOSO),
                    _ => Union::Fin,
                };
                lector.i += if matches!(union, Union::Y | Union::O) { 2 } else { 1 };
                if actual.vacia() {
                    return Err(DUDOSO);
                }
                ordenes.push(std::mem::replace(&mut actual, Orden::nueva(union)));
            }
            '<' | '>' => lector.redirigir(&mut actual)?,
            _ => {
                let inicio = lector.i;
                let palabra = lector.palabra()?;
                let numero = lector.letras[inicio..lector.i].iter().all(char::is_ascii_digit);
                if !(numero && matches!(lector.ver(0), Some('<' | '>'))) {
                    actual.palabras.push(palabra);
                }
            }
        }
    }
    if !actual.vacia() {
        ordenes.push(actual);
    } else if actual.antes != Union::Fin || ordenes.is_empty() {
        return Err(DUDOSO);
    }
    Ok(ordenes)
}

struct Lector {
    letras: Vec<char>,
    i: usize,
}

fn separa(c: Option<char>) -> bool {
    matches!(c, None | Some(' ' | '\t' | '\n' | ';' | '&' | '|' | '<' | '>'))
}

impl Lector {
    fn ver(&self, mas: usize) -> Option<char> {
        self.letras.get(self.i + mas).copied()
    }

    fn redirigir(&mut self, orden: &mut Orden) -> Result<(), &'static str> {
        let entrada = self.ver(0) == Some('<');
        let mut agrega = false;
        self.i += 1;
        match (entrada, self.ver(0)) {
            (true, Some('<' | '>' | '&' | '(')) | (false, Some('(')) => return Err(DUDOSO),
            (false, Some('&')) => {
                self.i += 1;
                let inicio = self.i;
                while self.ver(0).is_some_and(|c| c.is_ascii_digit()) {
                    self.i += 1;
                }
                return if self.i > inicio && separa(self.ver(0)) { Ok(()) } else { Err(DUDOSO) };
            }
            (false, Some(c @ ('>' | '|'))) => {
                agrega = c == '>';
                self.i += 1;
            }
            _ => {}
        }
        while matches!(self.ver(0), Some(' ' | '\t')) {
            self.i += 1;
        }
        // En zsh, `>!` escribe en el archivo que sigue.
        if separa(self.ver(0)) || self.ver(0) == Some('!') {
            return Err(DUDOSO);
        }
        let destino = self.palabra()?;
        if destino.comodin || destino.variable {
            return Err(DUDOSO);
        }
        if entrada {
            orden.entradas.push(destino)
        } else {
            orden.salidas.push((destino, agrega))
        }
        Ok(())
    }

    fn palabra(&mut self) -> Result<Palabra, &'static str> {
        let mut p = Palabra::default();
        let mut anterior = None;
        while !separa(self.ver(0)) {
            let c = self.letras[self.i];
            self.i += 1;
            match c {
                '\'' => loop {
                    let c = self.ver(0).ok_or(DUDOSO)?;
                    self.i += 1;
                    if c == '\'' {
                        break;
                    }
                    p.texto.push(c);
                },
                '"' => self.comillas(&mut p)?,
                '\\' => {
                    let c = self.ver(0).ok_or(DUDOSO)?;
                    self.i += 1;
                    if c == '\n' {
                        continue;
                    }
                    p.texto.push(c);
                }
                '$' => self.dolar(&mut p, separa(self.ver(0)))?,
                '`' | '(' | ')' | '{' | '}' => return Err(DUDOSO),
                '~' if matches!(anterior, None | Some('=' | ':')) => return Err(DUDOSO),
                // zsh cambia `=ls` por la ruta del programa.
                '=' if anterior.is_none() => return Err(DUDOSO),
                _ => {
                    p.comodin |= matches!(c, '*' | '?' | '[');
                    p.texto.push(c);
                }
            }
            anterior = Some(c);
        }
        Ok(p)
    }

    fn comillas(&mut self, p: &mut Palabra) -> Result<(), &'static str> {
        loop {
            let c = self.ver(0).ok_or(DUDOSO)?;
            self.i += 1;
            match c {
                '"' => return Ok(()),
                '`' => return Err(DUDOSO),
                '$' => {
                    let literal =
                        self.ver(0).is_some_and(|c| matches!(c, '"' | ' ' | '|' | ')' | '/' | '\\' | '.' | ','));
                    self.dolar(p, literal)?;
                }
                '\\' => match self.ver(0).ok_or(DUDOSO)? {
                    '\n' => self.i += 1,
                    c @ ('$' | '`' | '"' | '\\') => {
                        self.i += 1;
                        p.texto.push(c);
                    }
                    _ => p.texto.push('\\'),
                },
                _ => p.texto.push(c),
            }
        }
    }

    fn dolar(&mut self, p: &mut Palabra, literal: bool) -> Result<(), &'static str> {
        if self.ver(0) == Some('?') {
            self.i += 1;
            p.variable = true;
            p.texto.push('0');
        } else if literal {
            p.texto.push('$');
        } else {
            return Err(DUDOSO);
        }
        Ok(())
    }
}
