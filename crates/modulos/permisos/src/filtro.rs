//! La capa de Malacate: lo poco que se pregunta en todos los modos, también en Acceso completo (ADR 0045). Lee Bash y
//! PowerShell. Lo que no reconoce pasa: lo decide la IA con su propio modo.

use contratos::permisos::{Accion, Lugar};
use nucleo::{es_credencial, es_protegida};
use std::path::{Component, Path, PathBuf};

const PUBLICA: &str = "Publica o manda algo fuera de tu equipo";
const BORRA: &str = "Puede borrar trabajo que no se recupera";
const HISTORIA: &str = "Reescribe la historia de Git";
const FUERA: &str = "Toca algo fuera del proyecto";
const PERSONAL: &str = "Lee algo tuyo fuera del proyecto";
const CLAVE: &str = "Toca un archivo con contraseñas o llaves";
const SISTEMA: &str = "Cambia el sistema o pide permisos de administrador";
const GASTA: &str = "Puede gastar dinero o cambiar servicios en la nube";
const OTRA_IA: &str = "Abre otra IA por su cuenta y puede gastar cuota";
const PERMISOS: &str = "Cambia lo que una IA puede hacer o algo que lanza programas solo";
const ESCONDE: &str = "Esconde lo que hace: no se puede saber qué va a correr";
const AJENA: &str = "Usa una herramienta que Malacate no conoce: puede enviar o cambiar algo";
const HONDO: usize = 6;

/// Por qué debe decidirlo la persona. `None`: Malacate no tiene nada que decir.
pub fn filtrar(accion: &Accion, lugar: &Lugar) -> Option<String> {
    let mut motivos = Vec::new();
    let mut anotar = |motivo: Option<&'static str>| {
        if let Some(m) = motivo.filter(|m| !motivos.contains(m)) {
            motivos.push(m);
        }
    };
    match accion {
        Accion::Leer { rutas } => rutas.iter().for_each(|r| anotar(leer(&lugar.carpeta.join(r), lugar))),
        Accion::Escribir { rutas } => rutas.iter().for_each(|r| anotar(escribir(&lugar.carpeta.join(r), lugar))),
        Accion::Ejecutar { comando, carpeta } => {
            let desde = carpeta.clone().unwrap_or_else(|| lugar.carpeta.clone());
            let mut revision = Revision { lugar, aqui: desde, motivos: Vec::new() };
            revision.guion(comando, 0);
            revision.motivos.into_iter().for_each(|m| anotar(Some(m)));
        }
        Accion::Desconocida { que } if que.starts_with("borra ") => anotar(Some(BORRA)),
        Accion::Desconocida { .. } => return Some("Malacate no reconoce esta acción".into()),
        Accion::Herramienta { nombre } if !nombre.starts_with("malacate/") => anotar(Some(AJENA)),
        // Lo de los conectores, el navegador, otras apps y las extensiones se pregunta al usarlo.
        _ => {}
    }
    (!motivos.is_empty()).then(|| motivos.join("; "))
}

fn sin_vueltas(ruta: &Path) -> PathBuf {
    let mut salida = PathBuf::new();
    for parte in ruta.components() {
        match parte {
            Component::ParentDir => _ = salida.pop(),
            Component::CurDir => {}
            otra => salida.push(otra),
        }
    }
    // Un enlace puede llevar a otra parte. De lo que aún no existe se mira la carpeta que lo tendrá.
    let existe = salida.ancestors().find_map(|a| Some((nucleo::ruta_real(a).ok()?, a.to_path_buf())));
    match existe {
        Some((real, dicha)) => real.join(salida.strip_prefix(dicha).unwrap_or(Path::new(""))),
        None => salida,
    }
}

/// En Windows y en macOS las mayúsculas no distinguen.
fn dentro(ruta: &Path, de: &Path) -> bool {
    let de = nucleo::ruta_real(de).unwrap_or_else(|_| de.into());
    if cfg!(target_os = "linux") {
        return ruta.starts_with(de);
    }
    let llana = |r: &Path| PathBuf::from(r.to_string_lossy().to_lowercase());
    llana(ruta).starts_with(llana(&de))
}

fn casa() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).filter(|c| c.is_absolute())
}

fn con_clave(ruta: &Path) -> bool {
    ruta.components().any(|c| es_credencial(&c.as_os_str().to_string_lossy()))
}

fn de_paso(ruta: &Path) -> bool {
    dentro(ruta, &std::env::temp_dir()) || cfg!(unix) && ["/tmp", "/dev"].iter().any(|d| dentro(ruta, Path::new(d)))
}

/// Lo que la CLI guarda para sí, como los planes y las salidas largas. Sus ajustes no.
fn de_la_cli(ruta: &Path) -> bool {
    let partes: Vec<String> = ruta.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect();
    let desde = partes.iter().position(|p| p == ".claude" || p == ".codex");
    desde.and_then(|i| partes.get(i + 1)).is_some_and(|p| {
        ["projects", "plans", "todos", "sessions", "tmp", "memories", "skills", "plugins", "file-history"]
            .contains(&p.as_str())
    })
}

fn leer(ruta: &Path, lugar: &Lugar) -> Option<&'static str> {
    // Un patrón se revisa por la carpeta en que busca.
    let texto = ruta.to_string_lossy();
    let fija = texto.find(['*', '?', '{']).map_or(ruta, |i| Path::new(&texto[..i]));
    let ruta = sin_vueltas(fija);
    if con_clave(&ruta) {
        return Some(CLAVE);
    }
    let suya = dentro(&ruta, &lugar.carpeta) || lugar.lecturas.iter().any(|l| dentro(&ruta, l)) || de_paso(&ruta);
    // Lo escondido de la casa son herramientas: librerías, cachés. Los documentos no lo están.
    let casa = casa()?;
    let relativa = ruta.strip_prefix(nucleo::ruta_real(&casa).unwrap_or(casa)).ok()?.to_path_buf();
    let primera = relativa.components().next()?.as_os_str().to_string_lossy().into_owned();
    (!suya && !primera.starts_with('.') && !primera.eq_ignore_ascii_case("AppData")).then_some(PERSONAL)
}

fn escribir(ruta: &Path, lugar: &Lugar) -> Option<&'static str> {
    let ruta = sin_vueltas(ruta);
    if con_clave(&ruta) {
        return Some(CLAVE);
    }
    let carpeta = nucleo::ruta_real(&lugar.carpeta).unwrap_or_else(|_| lugar.carpeta.clone());
    if !dentro(&ruta, &carpeta) {
        return (!de_paso(&ruta) && !de_la_cli(&ruta)).then_some(FUERA);
    }
    let relativa: PathBuf = ruta.components().skip(carpeta.components().count()).collect();
    es_protegida(&relativa).then_some(PERMISOS)
}

/// Una orden suelta: su programa, lo que lleva y a dónde manda su salida.
#[derive(Default)]
struct Orden {
    palabras: Vec<String>,
    escribe: Vec<String>,
    /// Lo que va entre `$(` y `)` o entre acentos graves: también corre.
    adentro: Vec<String>,
    /// Venía después de `&`: en PowerShell, corre lo que sigue.
    llamada: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Consola {
    Bash,
    PowerShell,
}

impl Consola {
    fn escape(self) -> char {
        if self == Consola::Bash { '\\' } else { '`' }
    }

    /// PowerShell toma las comillas tipográficas por normales.
    fn letras(self, texto: &str) -> Vec<char> {
        let recta = |l| match l {
            '“' | '”' | '„' if self == Consola::PowerShell => '"',
            '‘' | '’' | '‚' | '‛' if self == Consola::PowerShell => '\'',
            otra => otra,
        };
        texto.chars().map(recta).collect()
    }
}

/// Separa sin decidir, como lo haría esa consola. En la duda lee de más, nunca de menos.
fn separar(texto: &str, consola: Consola) -> Vec<Orden> {
    let letras = consola.letras(texto);
    let (mut ordenes, mut una, mut palabra, mut hay) = (Vec::new(), Orden::default(), String::new(), false);
    let mut a_archivo = false;
    // En un comentario las comillas no abren nada. Lo demás se sigue leyendo: en cmd, `#` no comenta.
    let mut comentario = false;
    // Para PowerShell, un texto entre comillas que abre la palabra también la termina.
    let mut suelta = usize::MAX;
    let mut finales: Vec<String> = Vec::new();
    let mut i = 0;
    let cerrar = |una: &mut Orden, palabra: &mut String, hay: &mut bool, a_archivo: &mut bool| {
        if std::mem::take(hay) {
            let dicha = std::mem::take(palabra);
            if std::mem::take(a_archivo) { una.escribe.push(dicha) } else { una.palabras.push(dicha) }
        }
    };
    while i < letras.len() {
        let letra = letras[i];
        let sigue = letras.get(i + 1).copied();
        match letra {
            '\'' | '"' | '`' | '\\' | '$' | '@' if comentario => {}
            '#' if !hay || i == suelta || (consola == Consola::Bash && letras[i - 1] == '<') => comentario = true,
            '<' if consola == Consola::PowerShell && sigue == Some('#') && (!hay || i == suelta) && !comentario => {
                let largo = letras[i..].windows(2).position(|v| v == ['#', '>']);
                i += largo.unwrap_or(0) + 1;
            }
            '\\' if consola == Consola::Bash && matches!(sigue, Some('\'' | '"' | '\\')) => {
                hay = true;
                palabra.extend(sigue.filter(|l| *l == '\\').map(|_| '\\').into_iter().chain(sigue));
                i += 1;
            }
            '`' if consola == Consola::PowerShell => {
                // Con un salto de línea detrás, la orden sigue abajo.
                i += if sigue == Some('\r') && letras.get(i + 2) == Some(&'\n') { 2 } else { 1 };
                if let Some(l) = sigue.filter(|l| !matches!(l, '\r' | '\n')) {
                    hay = true;
                    palabra.push(l);
                }
            }
            '@' if consola == Consola::PowerShell && !hay && bloque(&letras, i).is_some() => {
                let (desde, hasta) = bloque(&letras, i).unwrap_or((i, i));
                hay = true;
                palabra.extend(&letras[desde..hasta]);
                let mut j = desde;
                while sigue == Some('"') && j < hasta {
                    if letras[j] == '$' && letras.get(j + 1) == Some(&'(') {
                        let fin = cierre(&letras, j + 1, consola);
                        una.adentro.push(letras[j + 2..fin].iter().collect());
                        j = fin;
                    }
                    j += 1;
                }
                i = hasta + 1;
                suelta = i + 1;
            }
            '$' if consola == Consola::Bash && sigue == Some('\'') => {
                hay = true;
                i += 2;
                while i < letras.len() && letras[i] != '\'' {
                    i += usize::from(letras[i] == '\\');
                    palabra.extend(letras.get(i));
                    i += 1;
                }
            }
            '<' if consola == Consola::Bash && sigue == Some('<') && letras.get(i + 2) == Some(&'<') => i += 2,
            '<' if consola == Consola::Bash && sigue == Some('<') => {
                let resto = letras[i + 2..].iter().skip_while(|l| matches!(l, '-' | ' ' | '\t'));
                let dicho = resto.take_while(|l| !l.is_whitespace() && !";|&<>)".contains(**l));
                let dicho: String = dicho.filter(|l| !matches!(l, '\'' | '"' | '\\')).collect();
                finales.push(dicho);
                while letras.get(i + 1).is_some_and(|l| matches!(l, '<' | '-' | ' ' | '\t')) {
                    i += 1;
                }
                while letras.get(i + 1).is_some_and(|l| !l.is_whitespace() && !";|&<>)".contains(*l)) {
                    i += 1;
                }
            }
            '\'' | '"' => {
                let abre = !std::mem::replace(&mut hay, true) && consola == Consola::PowerShell;
                let hasta = fin_de_comillas(&letras, i, consola);
                i += 1;
                while i < hasta {
                    let otra = letras.get(i + 1).copied();
                    if letra == '\'' {
                        palabra.push(letras[i]);
                    } else if letras[i] == consola.escape() && i + 1 < hasta {
                        if consola == Consola::Bash && !matches!(otra, Some('"' | '\\' | '$' | '`')) {
                            palabra.push('\\');
                        }
                        palabra.extend(otra);
                        i += 1;
                    } else if letras[i] == '$' && otra == Some('(') {
                        let fin = cierre(&letras, i + 1, consola);
                        una.adentro.push(letras[i + 2..fin].iter().collect());
                        palabra.push('$');
                        i = fin;
                    } else if letras[i] == '`' {
                        let fin = fin_de_acentos(&letras, i);
                        una.adentro.push(entre_acentos(&letras, i, fin));
                        palabra.push('$');
                        i = fin;
                    } else {
                        palabra.push(letras[i]);
                    }
                    i += 1;
                }
                i = hasta;
                if abre {
                    suelta = i + 1;
                }
            }
            '`' => {
                let hasta = fin_de_acentos(&letras, i);
                una.adentro.push(entre_acentos(&letras, i, hasta));
                (hay, i) = (true, hasta);
                palabra.push('$');
            }
            '$' if sigue == Some('(') => {
                let hasta = cierre(&letras, i + 1, consola);
                una.adentro.push(letras[i + 2..hasta].iter().collect());
                (hay, i) = (true, hasta);
                palabra.push('$');
            }
            '$' if sigue == Some('{') => {
                (hay, i) = (true, i + 1);
                palabra.push('$');
                while let Some(l) = letras.get(i + 1).filter(|l| **l != '}') {
                    palabra.push(*l);
                    i += 1;
                }
                i += 1;
            }
            '>' => {
                // El número de antes dice cuál salida, no es una palabra.
                if palabra.chars().all(|c| c.is_ascii_digit()) {
                    palabra.clear();
                    hay = false;
                }
                cerrar(&mut una, &mut palabra, &mut hay, &mut a_archivo);
                if sigue == Some('>') {
                    i += 1;
                }
                if letras.get(i + 1) == Some(&'&') {
                    i += 2;
                } else {
                    a_archivo = true;
                }
            }
            ';' | '|' | '&' | '\n' | '\r' | '(' | ')' | '{' | '}' => {
                cerrar(&mut una, &mut palabra, &mut hay, &mut a_archivo);
                a_archivo = false;
                if letra == '\n' {
                    comentario = false;
                    // Un `<<FIN` empieza aquí. Puede ser para otra consola, así que también se lee.
                    for final_ in finales.drain(..) {
                        let mut adentro = String::new();
                        while i < letras.len() {
                            let linea: String = letras[i + 1..].iter().take_while(|l| **l != '\n').collect();
                            i += 1 + linea.chars().count();
                            if linea.trim() == final_ {
                                break;
                            }
                            adentro.extend([&linea, "\n"]);
                            if i >= letras.len() {
                                break;
                            }
                        }
                        una.adentro.push(adentro);
                    }
                }
                let sola = letra == '&' && sigue != Some('&') && (i == 0 || letras[i - 1] != '&');
                ordenes.push(std::mem::replace(&mut una, Orden { llamada: sola, ..Orden::default() }));
            }
            l if l.is_whitespace() => cerrar(&mut una, &mut palabra, &mut hay, &mut a_archivo),
            l => {
                hay = true;
                palabra.push(l);
            }
        }
        i += 1;
    }
    cerrar(&mut una, &mut palabra, &mut hay, &mut a_archivo);
    ordenes.push(una);
    ordenes.retain(|o| !o.palabras.is_empty() || !o.escribe.is_empty() || !o.adentro.is_empty());
    ordenes
}

/// Dónde empieza y termina el texto de `@'…'@` o `@"…"@`. Lo de adentro lleva las comillas que quiera.
fn bloque(letras: &[char], arroba: usize) -> Option<(usize, usize)> {
    let comilla = *letras.get(arroba + 1).filter(|l| matches!(l, '\'' | '"'))?;
    let desde = arroba + 2 + letras[arroba + 2..].iter().position(|l| *l == '\n')?;
    if !letras[arroba + 2..desde].iter().all(|l| l.is_whitespace()) {
        return None;
    }
    let hasta = letras[desde..].windows(3).position(|v| v == ['\n', comilla, '@'])?;
    Some((desde, desde + hasta + 1))
}

/// `abre` es el lugar de una comilla; devuelve el de la suya, o el final.
fn fin_de_comillas(letras: &[char], abre: usize, consola: Consola) -> usize {
    let mut i = abre + 1;
    while i < letras.len() && letras[i] != letras[abre] {
        if letras[abre] == '"' && letras[i] == consola.escape() {
            i += 1;
        } else if letras[abre] == '"' && letras[i] == '$' && letras.get(i + 1) == Some(&'(') {
            i = cierre(letras, i + 1, consola);
        } else if letras[abre] == '"' && letras[i] == '`' {
            i = fin_de_acentos(letras, i);
        }
        i += 1;
    }
    i.min(letras.len())
}

/// `abre` es el lugar de un paréntesis; devuelve el del suyo, o el final.
fn cierre(letras: &[char], abre: usize, consola: Consola) -> usize {
    let (mut hondo, mut i) = (0, abre);
    while i < letras.len() {
        match letras[i] {
            '(' => hondo += 1,
            ')' if hondo == 1 => return i,
            ')' => hondo -= 1,
            '\'' | '"' => i = fin_de_comillas(letras, i, consola),
            l if l == consola.escape() => i += 1,
            '`' => i = fin_de_acentos(letras, i),
            _ => {}
        }
        i += 1;
    }
    letras.len()
}

/// Solo en Bash: en PowerShell el acento grave escapa.
fn fin_de_acentos(letras: &[char], abre: usize) -> usize {
    let mut i = abre + 1;
    while i < letras.len() && letras[i] != '`' {
        i += 1 + usize::from(letras[i] == '\\');
    }
    i.min(letras.len())
}

fn entre_acentos(letras: &[char], abre: usize, fin: usize) -> String {
    let dicho: String = letras[abre + 1..fin].iter().collect();
    dicho.replace("\\`", "`")
}

/// `C:\x\Git.EXE` es `git`, y `r\m` es `rm`.
fn programa(palabra: &str) -> String {
    let ruta = palabra.contains(':') || palabra.starts_with(['.', '/', '\\', '~', '$', '%']);
    let limpia = if ruta { palabra.to_string() } else { palabra.replace('\\', "") };
    let nombre = limpia.rsplit(['/', '\\']).next().unwrap_or_default().to_lowercase();
    let sin = [".exe", ".cmd", ".bat", ".ps1", ".com"].iter().find_map(|s| nombre.strip_suffix(s));
    sin.map_or(nombre.clone(), String::from)
}

const DELANTE: &[&str] = &[
    "env",
    "time",
    "nohup",
    "nice",
    "command",
    "builtin",
    "exec",
    "then",
    "do",
    "else",
    "if",
    "elseif",
    "while",
    "!",
    "xargs",
    "start",
    "start-process",
    "npx",
    "bunx",
    "return",
    "try",
    "catch",
    "finally",
    ".",
    "source",
    "stdbuf",
    "setsid",
    "winpty",
];
const LEEN: &[&str] = &[
    "ls",
    "dir",
    "gci",
    "get-childitem",
    "cat",
    "type",
    "gc",
    "get-content",
    "head",
    "tail",
    "more",
    "less",
    "rg",
    "grep",
    "findstr",
    "sls",
    "select-string",
    "wc",
    "stat",
    "file",
    "get-item",
    "gi",
    "resolve-path",
    "test-path",
    "tree",
    "du",
    "diff",
    "fc",
    "compare-object",
    "find",
    "where",
    "which",
    "get-command",
    "bat",
    "jq",
    "md5sum",
    "sha256sum",
    "get-filehash",
    "import-csv",
];
const DICEN: &[&str] = &["echo", "printf", "write-host", "write-output", "write-error", "write-verbose"];
const BORRAN: &[&str] =
    &["rm", "del", "erase", "rd", "rmdir", "ri", "remove-item", "unlink", "shred", "truncate", "dd", "srm"];
/// Se vuelven a generar: borrarlas no pierde trabajo.
const DE_HECHURA: &[&str] = &[
    "node_modules",
    "dist",
    "build",
    "target",
    ".next",
    "out",
    "coverage",
    "__pycache__",
    ".cache",
    ".pytest_cache",
    ".turbo",
    ".vite",
    ".parcel-cache",
    ".venv",
    "venv",
];

struct Revision<'a> {
    lugar: &'a Lugar,
    /// Cambia con cada `cd`.
    aqui: PathBuf,
    motivos: Vec<&'static str>,
}

impl Revision<'_> {
    fn si(&mut self, pasa: bool, motivo: &'static str) {
        if pasa {
            self.motivos.push(motivo);
        }
    }

    fn guion(&mut self, texto: &str, hondo: usize) {
        if hondo > HONDO {
            return self.si(true, ESCONDE);
        }
        let llano = texto.to_lowercase();
        let armado = ["frombase64string", "[scriptblock]::create", "downloadstring"].iter().any(|s| llano.contains(s));
        self.si(armado, ESCONDE);
        let de_net = ["]::delete(", ".delete()"].iter().any(|s| llano.contains(s));
        self.si(de_net, BORRA);
        // No se sabe cuál lo va a correr, y cierran las comillas distinto: basta con que una vea algo.
        let desde = self.aqui.clone();
        for consola in [Consola::Bash, Consola::PowerShell] {
            self.aqui.clone_from(&desde);
            for orden in separar(texto, consola) {
                for otra in &orden.adentro {
                    self.guion(otra, hondo + 1);
                }
                for a in &orden.escribe {
                    self.escribe(a);
                }
                self.orden(&orden, hondo);
            }
        }
    }

    fn orden(&mut self, orden: &Orden, hondo: usize) {
        let mut p: &[String] = &orden.palabras;
        loop {
            let Some(primera) = p.first() else { return };
            // `$x = algo` y `X=1 algo`: corre lo que sigue.
            if p.get(1).is_some_and(|s| ["=", "+="].contains(&s.as_str())) {
                p = &p[2..];
            } else if primera.split_once('=').is_some_and(|(n, _)| {
                !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
            }) {
                p = &p[1..];
            } else if DELANTE.contains(&programa(primera).as_str()) {
                let como_admin = p.iter().any(|a| a.eq_ignore_ascii_case("runas"));
                self.si(como_admin, SISTEMA);
                p = &p[1..];
                while p.first().is_some_and(|a| a.starts_with('-')) {
                    p = &p[1..];
                }
            } else if programa(primera) == "timeout" {
                p = p.get(2..).unwrap_or_default();
            } else if ["sudo", "doas", "gsudo", "runas", "pkexec"].contains(&programa(primera).as_str()) {
                self.si(true, SISTEMA);
                p = &p[1..];
                while p.first().is_some_and(|a| a.starts_with('-')) {
                    p = &p[1..];
                }
            } else {
                break;
            }
        }
        let suelta = p[0].starts_with('$') && p[0].len() > 1;
        if suelta {
            // `& $algo`: qué es solo se sabe al correr.
            return self.si(orden.llamada, ESCONDE);
        }
        let (quien, a) = (programa(&p[0]), &p[1..]);
        let quien = quien.as_str();
        let bajo: Vec<String> = a.iter().map(|x| x.to_lowercase()).collect();
        let hay = |cuales: &[&str]| bajo.iter().any(|x| cuales.contains(&x.as_str()));
        let verbo = bajo.iter().find(|x| !x.starts_with('-')).map(String::as_str).unwrap_or_default();

        if self.consola(quien, a, &bajo, hondo) {
            return;
        }
        match quien {
            "iex" | "invoke-expression" | "eval" => self.si(true, ESCONDE),
            "git" => self.git(a),
            "gh" => {
                let mira = bajo.iter().filter(|x| !x.starts_with('-')).nth(1).is_some_and(|x| {
                    ["view", "list", "status", "checks", "diff", "watch", "clone", "download"].contains(&x.as_str())
                });
                let api = verbo == "api"
                    && !bajo.iter().any(|x| {
                        x.starts_with("-x")
                            || x.starts_with("-f")
                            || x.starts_with("--method")
                            || x.starts_with("--input")
                            || x.starts_with("--field")
                            || x.starts_with("--raw-field")
                    });
                let nada = ["", "search", "browse", "help"].contains(&verbo) || hay(&["--version", "--help"]);
                self.si(!(mira || api || nada), PUBLICA);
            }
            "npm" | "pnpm" | "yarn" | "bun" | "cargo" | "twine" | "gem" | "poetry" | "uv" | "flit" | "hatch" => {
                self.si(["publish", "upload", "push", "unpublish", "yank"].contains(&verbo), PUBLICA);
                let global = hay(&["-g", "--global"]) || verbo == "global" || quien == "cargo" && verbo == "install";
                self.si(global, SISTEMA);
                if ["exec", "dlx", "x"].contains(&verbo) {
                    let desde = a.iter().position(|x| x.eq_ignore_ascii_case(verbo)).unwrap_or(0) + 1;
                    let resto = a[desde..].iter().filter(|x| *x != "--").cloned().collect();
                    self.orden(&Orden { palabras: resto, ..Orden::default() }, hondo + 1);
                }
            }
            "docker" | "podman" | "nerdctl" => {
                self.si(verbo == "push" || hay(&["--push"]), PUBLICA);
                let borra =
                    ["rm", "rmi", "prune"].iter().any(|b| hay(&[b])) || verbo == "compose" && hay(&["-v", "--volumes"]);
                self.si(borra, BORRA);
            }
            "nuget" | "dotnet" => self.si(hay(&["push"]), PUBLICA),
            "ssh" | "scp" | "sftp" | "telnet" | "nc" | "ncat" | "netcat" | "ftp" | "rsync" | "sendmail" | "mail"
            | "send-mailmessage" | "invoke-command" | "enter-pssession" => {
                self.si(quien != "rsync" || a.iter().any(|x| x.contains(':') && !x.starts_with('-')), PUBLICA);
            }
            "curl" | "wget" | "iwr" | "irm" | "invoke-webrequest" | "invoke-restmethod" | "http" | "https" | "xh" => {
                self.web(quien, a, &bajo)
            }
            "aws" | "gcloud" | "az" | "terraform" | "tofu" | "pulumi" | "kubectl" | "helm" | "stripe" | "vercel"
            | "heroku" | "netlify" | "firebase" | "wrangler" | "fly" | "flyctl" | "railway" | "doctl" | "eksctl"
            | "serverless" | "sls-deploy" | "surge" | "supabase" | "ansible-playbook" => {
                self.si(!hay(&["--version", "version", "--help", "help"]), GASTA);
            }
            "claude" | "codex" | "agy" | "gemini" | "opencode" | "copilot" => {
                self.si(!hay(&["--version", "--help"]), OTRA_IA)
            }
            "apt"
            | "apt-get"
            | "dnf"
            | "yum"
            | "pacman"
            | "snap"
            | "brew"
            | "winget"
            | "choco"
            | "scoop"
            | "systemctl"
            | "mount"
            | "umount"
            | "chown"
            | "netsh"
            | "sc"
            | "reg"
            | "schtasks"
            | "setx"
            | "bcdedit"
            | "icacls"
            | "takeown"
            | "crontab"
            | "su"
            | "useradd"
            | "passwd"
            | "diskpart"
            | "format"
            | "mkfs"
            | "shutdown"
            | "reboot"
            | "restart-computer"
            | "stop-computer"
            | "set-service"
            | "new-service"
            | "stop-service"
            | "set-executionpolicy"
            | "new-localuser"
            | "register-scheduledtask"
            | "set-mppreference"
            | "add-mppreference"
            | "msiexec"
            | "launchctl" => self.si(true, SISTEMA),
            "stop-process" | "spps" | "kill" | "taskkill" | "pkill" | "killall" => {
                self.si(bajo.iter().any(|x| x.contains("malacate")), PERMISOS)
            }
            "robocopy" => self.si(hay(&["/mir", "/purge"]), BORRA),
            "find" => {
                self.si(hay(&["-delete"]) || hay(&["-exec", "-execdir"]) && BORRAN.iter().any(|b| hay(&[b])), BORRA)
            }
            _ if quien.starts_with("mkfs.") => self.si(true, SISTEMA),
            _ if BORRAN.contains(&quien) => self.borrar(a),
            _ => {}
        }
        if ["cd", "chdir", "sl", "set-location", "pushd", "push-location"].contains(&quien) {
            if let Some(a_donde) = a.iter().find(|x| !x.starts_with('-') && !x.eq_ignore_ascii_case("/d")) {
                self.aqui = self.ruta(a_donde).unwrap_or_else(|| self.aqui.join(a_donde));
            }
            return;
        }
        if !DICEN.contains(&quien) {
            let lee = LEEN.contains(&quien) || quien == "git";
            a.iter().for_each(|x| self.toca(x, lee));
        }
    }

    /// Una consola dentro de otra. `true`: ya se revisó lo suyo.
    fn consola(&mut self, quien: &str, a: &[String], bajo: &[String], hondo: usize) -> bool {
        let resto = |desde: usize| a.get(desde..).unwrap_or_default().join(" ");
        match quien {
            "bash" | "sh" | "zsh" | "dash" | "fish" => {
                let corre = a.iter().position(|x| x.starts_with('-') && !x.starts_with("--") && x.ends_with('c'));
                match corre {
                    Some(i) => self.guion(a.get(i + 1).map_or("", String::as_str), hondo + 1),
                    // Sin guion, corre lo que le llegue.
                    None => self.si(a.iter().all(|x| x.starts_with('-') && x != "--version"), ESCONDE),
                }
            }
            "powershell" | "pwsh" => {
                if bajo.iter().any(|x| x.len() >= 2 && "-encodedcommand".starts_with(x.as_str()) || x == "-ec") {
                    self.si(true, ESCONDE);
                } else if let Some(i) = bajo.iter().position(|x| x.len() >= 2 && "-command".starts_with(x.as_str())) {
                    let dentro = resto(i + 1);
                    self.si(dentro.trim() == "-" || dentro.is_empty(), ESCONDE);
                    self.guion(&dentro, hondo + 1);
                } else {
                    let con_valor =
                        ["-executionpolicy", "-ep", "-ex", "-outputformat", "-inputformat", "-windowstyle", "-version"];
                    let mut sueltas = Vec::new();
                    let mut i = 0;
                    while i < a.len() {
                        if con_valor.contains(&bajo[i].as_str()) {
                            i += 1;
                        } else if !bajo[i].starts_with('-') || bajo[i] == "-file" || bajo[i] == "-f" {
                            sueltas = a[i..].to_vec();
                            break;
                        }
                        i += 1;
                    }
                    self.si(sueltas.is_empty(), ESCONDE);
                    if sueltas.first().is_some_and(|s| !s.starts_with('-')) {
                        self.guion(&sueltas.join(" "), hondo + 1);
                    }
                }
            }
            "cmd" => match bajo.iter().position(|x| x == "/c" || x == "/k" || x == "/s/c" || x == "-c" || x == "//c") {
                Some(i) => self.guion(&resto(i + 1), hondo + 1),
                None => self.si(true, ESCONDE),
            },
            "wsl" => self.guion(&resto(usize::from(a.first().is_some_and(|x| x == "-e" || x == "--"))), hondo + 1),
            "python" | "python3" | "py" | "node" | "deno" | "ruby" | "perl" | "php" => {
                let Some(i) = bajo
                    .iter()
                    .position(|x| ["-c", "-e", "-p", "-pe", "--eval", "--print", "-r"].contains(&x.as_str()))
                else {
                    self.si(a.iter().any(|x| x == "-") && a.len() == 1, ESCONDE);
                    return false;
                };
                let codigo = resto(i + 1).to_lowercase();
                let tiene = |cuales: &[&str]| cuales.iter().any(|c| codigo.contains(c));
                self.si(tiene(&["rmtree", "unlink", "rmsync", "os.remove", ".rm(", "rmdir", "fileutils.rm"]), BORRA);
                self.si(tiene(&["subprocess", "os.system", "child_process", "exec(", "popen", "spawn("]), ESCONDE);
                return true;
            }
            _ => return false,
        }
        true
    }

    fn git(&mut self, a: &[String]) {
        let mut i = 0;
        while a.get(i).is_some_and(|x| x.starts_with('-')) {
            // Con `-c` se le puede decir qué programa abrir.
            if a[i] == "-c" {
                let cual = a.get(i + 1).map(|x| x.to_lowercase()).unwrap_or_default();
                let lanza = [
                    "alias.",
                    "core.sshcommand",
                    "core.hookspath",
                    "core.fsmonitor",
                    "core.pager",
                    "core.editor",
                    "credential.",
                    "diff.external",
                    "filter.",
                ];
                self.si(lanza.iter().any(|l| cual.starts_with(l)), ESCONDE);
            }
            i += if ["-c", "-C", "--git-dir", "--work-tree", "--namespace"].contains(&a[i].as_str()) { 2 } else { 1 };
        }
        let Some(orden) = a.get(i) else { return };
        let r = &a[i + 1..];
        let hay = |cuales: &[&str]| r.iter().any(|x| cuales.contains(&x.as_str()));
        let corta = |letra: char| r.iter().any(|x| x.starts_with('-') && !x.starts_with("--") && x.contains(letra));
        let verbo = r.first().map(String::as_str).unwrap_or_default();
        match orden.as_str() {
            "push" | "send-email" | "request-pull" => {
                self.si(!hay(&["--dry-run", "-n"]), PUBLICA);
                self.si(hay(&["--force", "--force-with-lease"]) || corta('f'), HISTORIA);
            }
            "subtree" | "lfs" | "svn" => self.si(hay(&["push", "dcommit"]), PUBLICA),
            "reset" => self.si(hay(&["--hard", "--merge", "--keep"]), BORRA),
            "clean" => self.si(!hay(&["--dry-run"]) && !corta('n'), BORRA),
            "restore" => self.si(!hay(&["--staged", "-S"]) || hay(&["--worktree", "-W"]), BORRA),
            "checkout" | "switch" => self.si(hay(&["--", ".", "--force", "--discard-changes"]) || corta('f'), BORRA),
            "branch" => self.si(corta('D') || hay(&["--delete"]) && hay(&["--force"]), BORRA),
            "stash" => self.si(["drop", "clear"].contains(&verbo), BORRA),
            "worktree" => self.si(verbo == "remove" && (hay(&["--force"]) || corta('f')), BORRA),
            // Sin forzar, Git se niega a borrar lo que no está guardado.
            "rm" => self.si(!hay(&["--cached", "--dry-run", "-n"]) && (hay(&["--force"]) || corta('f')), BORRA),
            "update-ref" | "reflog" | "gc" | "prune" => {
                self.si(hay(&["-d", "expire", "delete", "--prune=now"]) || orden == "prune", BORRA)
            }
            "rebase" => self.si(corta('x') || r.iter().any(|x| x.starts_with("--exec")), ESCONDE),
            "filter-branch" | "filter-repo" | "replace" => self.si(true, HISTORIA),
            "config" => {
                let global = hay(&["--global", "--system"]) && !hay(&["--get", "--list", "-l", "get", "list"]);
                self.si(global, SISTEMA);
                let lanza = r.iter().any(|x| {
                    let x = x.to_lowercase();
                    ["alias.", "core.sshcommand", "core.hookspath", "core.fsmonitor", "credential."]
                        .iter()
                        .any(|l| x.starts_with(l))
                });
                self.si(lanza && r.len() > 1 && !hay(&["--get", "get"]), PERMISOS);
            }
            _ => {}
        }
    }

    fn web(&mut self, quien: &str, a: &[String], bajo: &[String]) {
        let aqui = |x: &String| {
            let sin = x.trim_start_matches("http://").trim_start_matches("https://");
            ["localhost", "127.0.0.1", "[::1]", "0.0.0.0"].iter().any(|s| sin.starts_with(s))
        };
        let direcciones = bajo.iter().filter(|x| x.contains("://") || aqui(x));
        if direcciones.clone().next().is_some() && direcciones.clone().all(aqui) {
            return;
        }
        let bajan = ["get", "head", "options"];
        let metodo = |i: usize| bajo.get(i + 1).is_some_and(|m| !bajan.contains(&m.as_str()));
        let manda = bajo.iter().enumerate().any(|(i, x)| match x.as_str() {
            "--request" | "-method" => metodo(i),
            "-body" | "-infile" | "-form" => quien != "curl" && quien != "wget",
            _ => ["--data", "--json", "--form", "--upload-file", "--post-", "--method=", "--body-"]
                .iter()
                .any(|l| x.starts_with(l)),
        });
        // En `curl`, `-F` y `-f` no son lo mismo.
        let corta =
            |x: &String| ["-d", "-F", "-T"].iter().any(|c| x.starts_with(c)) || x.starts_with("-X") && x != "-XGET";
        let pide = |i: usize| a[i] == "-X" && !metodo(i);
        let en_curl = quien == "curl" && a.iter().enumerate().any(|(i, x)| corta(x) && !pide(i));
        let en_http = ["http", "https", "xh"].contains(&quien)
            && (["post", "put", "patch", "delete"].iter().any(|m| bajo.iter().any(|x| x == m))
                || bajo.iter().any(|x| x.contains('=') && !x.contains("://")));
        self.si(manda || en_curl || en_http, PUBLICA);
    }

    fn borrar(&mut self, a: &[String]) {
        let cuales: Vec<&String> = a.iter().filter(|x| !x.starts_with('-') && !es_opcion_de_cmd(x)).collect();
        let de_hechura = |x: &&String| {
            let ruta = sin_vueltas(&self.ruta(x).unwrap_or_else(|| self.aqui.join(x)));
            let nombre = ruta.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            let adentro = dentro(&ruta, &self.lugar.carpeta);
            de_paso(&ruta) && !adentro || adentro && DE_HECHURA.contains(&nombre.as_str())
        };
        self.si(cuales.is_empty() || !cuales.iter().all(de_hechura), BORRA);
    }

    fn escribe(&mut self, a: &str) {
        if a.is_empty()
            || ["$null", "nul", "/dev/null"].contains(&a.to_lowercase().as_str())
            || a.starts_with('$') && self.ruta(a).is_none()
        {
            return;
        }
        let ruta = self.ruta(a).unwrap_or_else(|| self.aqui.join(a));
        self.motivos.extend(escribir(&ruta, self.lugar));
    }

    /// Lo que parece una ruta de fuera, o un archivo con claves.
    fn toca(&mut self, palabra: &str, lee: bool) {
        let valor = palabra.split_once('=').filter(|_| palabra.starts_with('-')).map_or(palabra, |(_, v)| v);
        // Un texto largo, como el mensaje de un commit, no es una ruta.
        if valor.contains("://") || valor.contains('\n') || valor.len() > 400 {
            return;
        }
        let nombre = valor.rsplit(['/', '\\']).next().unwrap_or_default();
        let partes = || valor.split(['/', '\\', ':']);
        if !valor.contains(' ') && partes().any(es_credencial) || es_credencial(nombre) && !nombre.contains(' ') {
            return self.si(true, CLAVE);
        }
        let dudosa = self.aqui.clone();
        let ruta = match self.ruta(valor) {
            Some(ruta) => ruta,
            // Después de un `cd` hacia afuera, lo relativo también está afuera.
            None if !dentro(&sin_vueltas(&dudosa), &self.lugar.carpeta) && !valor.starts_with('-') => {
                dudosa.join(valor)
            }
            None => return,
        };
        let motivo = if lee { leer(&ruta, self.lugar) } else { escribir(&ruta, self.lugar) };
        self.motivos.extend(motivo);
    }

    /// Solo si la palabra dice por sí misma dónde está: entera, desde la casa o subiendo.
    fn ruta(&self, palabra: &str) -> Option<PathBuf> {
        let bajo = palabra.to_lowercase();
        for casa_de in ["~", "$home", "$env:userprofile", "%userprofile%", "${home}"] {
            if bajo.starts_with(casa_de) && !bajo[casa_de.len()..].starts_with(|c: char| c.is_alphanumeric()) {
                let resto = palabra.get(casa_de.len()..)?.trim_start_matches(['/', '\\']);
                return Some(casa()?.join(resto));
            }
        }
        if palabra.starts_with("..") {
            return Some(self.aqui.join(palabra.replace('\\', "/")));
        }
        let letras: Vec<char> = palabra.chars().take(3).collect();
        if cfg!(windows) {
            return match letras[..] {
                [disco, ':', '/' | '\\'] if disco.is_ascii_alphabetic() => Some(palabra.into()),
                ['\\', '\\', _] => Some(palabra.into()),
                // Como las dice la consola de Git: `/c/Users`.
                ['/', disco, '/'] if disco.is_ascii_alphabetic() => Some(format!("{disco}:/{}", &palabra[3..]).into()),
                _ => None,
            };
        }
        // `/patrón/` también empieza así: cuenta si su primera carpeta existe.
        let primera = palabra.strip_prefix('/')?.split('/').next().filter(|p| !p.is_empty())?;
        Path::new("/").join(primera).exists().then(|| palabra.into())
    }
}

/// `/s` y `/q` de `del` y `rd`.
fn es_opcion_de_cmd(palabra: &str) -> bool {
    cfg!(windows) && palabra.len() == 2 && palabra.starts_with('/')
}
