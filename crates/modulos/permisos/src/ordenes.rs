//! Las órdenes que se reconocen como seguras, con sus opciones. Todo lo demás es un error.

use crate::DUDOSO;
use crate::rutas::{
    Alcanza, CREDENCIAL, Carpeta, PROTEGIDA, R, RUTA_DUDOSA, Ruta, recorrer, remoto_con_token, sin_credenciales,
};
use crate::separador::{Orden, Palabra, Union, separar};
use nucleo::es_credencial;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const PISA: &str = "Puede borrar o reemplazar un archivo que ya existe";
const NIVELES: usize = 3;

const ASIGNACIONES: [&str; 9] =
    ["CI", "RUST_BACKTRACE", "RUST_LOG", "NO_COLOR", "FORCE_COLOR", "CARGO_TERM_COLOR", "NODE_ENV", "LANG", "LC_ALL"];
/// Programas que admiten comodines, porque sus argumentos sueltos son rutas.
const CON_COMODIN: [&str; 17] = [
    "ls", "cat", "head", "tail", "wc", "grep", "rg", "sort", "uniq", "diff", "echo", "find", "touch", "mkdir", "cp",
    "mv", "git",
];
/// Los que solo leen y muestran: pueden abrir lo adjunto.
const LECTORES: [&str; 22] = [
    "ls",
    "cat",
    "head",
    "tail",
    "wc",
    "sort",
    "uniq",
    "diff",
    "sed",
    "grep",
    "rg",
    "find",
    "cp",
    "stat",
    "file",
    "du",
    "cut",
    "nl",
    "cmp",
    "comm",
    "sha256sum",
    "md5sum",
];
/// Lanzan otra orden o llevan el código en la orden: permitirlos sería permitir cualquier cosa.
const LANZADORES: &[&str] = &[
    "xargs",
    "eval",
    "exec",
    "source",
    ".",
    "nohup",
    "nice",
    "ionice",
    "command",
    "builtin",
    "watch",
    "parallel",
    "script",
    "strace",
    "trap",
    "alias",
    "export",
    "set",
    "unset",
    "setsid",
    "busybox",
    "env",
    "timeout",
    "time",
    "stdbuf",
    "flock",
    "chroot",
    "unshare",
    "systemd-run",
    "bwrap",
    "awk",
    "gawk",
    "mawk",
    "fish",
    "ksh",
    "tcsh",
    "csh",
    "pwsh",
    "powershell",
    "cmd",
    "osascript",
    "expect",
];
const INTERPRETES: &[&str] =
    &["python", "node", "nodejs", "deno", "bun", "perl", "ruby", "php", "lua", "tsx", "ts-node", "pypy", "tclsh"];
/// Con la siguiente palabra se sabe qué corren: `npm run revisar`, `npx tsc`.
const CORREDORES: [&str; 5] = ["run", "exec", "dlx", "tool", "x"];
const TAREAS: [&str; 4] = ["test", "build", "lint", "typecheck"];

pub struct Revision<'a> {
    carpeta: &'a Carpeta,
    /// Todas las carpetas en las que podría estar el shell en este punto.
    bases: Vec<PathBuf>,
    vistas: Vec<PathBuf>,
    solo_y: bool,
    creados: HashSet<PathBuf>,
    carpetas_nuevas: HashSet<PathBuf>,
    presupuesto: usize,
    pub motivos: Vec<&'static str>,
    /// Hace algo más que leer.
    pub cambia: bool,
    /// Ya corrió código del proyecto, que pudo crear enlaces.
    ejecuto: bool,
    /// El programa en curso es uno de `LECTORES`.
    lector: bool,
    permitidos: &'a [String],
    pub uso_permitido: bool,
    /// Los que bastaría permitir.
    pub faltan: Vec<String>,
    /// Un comodín del tubo en curso podría volverse opción.
    comodin_en_tubo: bool,
}

struct Args<'a> {
    sueltos: Vec<&'a str>,
    opciones: Vec<(&'a str, &'a str)>,
}

impl<'a> Args<'a> {
    fn tiene(&self, nombres: &[&str]) -> bool {
        self.opciones.iter().any(|(n, _)| nombres.contains(n))
    }

    fn valores(&self, nombres: &[&str]) -> Vec<&'a str> {
        self.opciones.iter().filter(|(n, _)| nombres.contains(n)).map(|(_, v)| *v).collect()
    }
}

/// Separa opciones de argumentos y falla ante una opción que no está en la lista.
/// En `largas`, `x` no lleva valor, `x=` lo lleva pegado y `x:` pegado o aparte.
fn opciones<'a>(args: &[&'a str], cortas: &str, con_valor: &str, largas: &[&str]) -> R<Args<'a>> {
    let mut r = Args { sueltos: vec![], opciones: vec![] };
    let mut resto = args.iter().copied();
    while let Some(a) = resto.next() {
        if a == "--" {
            r.sueltos.extend(resto);
            break;
        } else if let Some(larga) = a.strip_prefix("--") {
            let (nombre, valor) = larga.split_once('=').map_or((larga, None), |(n, v)| (n, Some(v)));
            let acepta = |fin: &str| largas.iter().any(|l| l.strip_suffix(fin) == Some(nombre));
            let valor = match valor {
                Some(v) if acepta("=") || acepta(":") => v,
                None if largas.contains(&nombre) => "",
                None if acepta(":") => resto.next().ok_or(DUDOSO)?,
                _ => return Err(DUDOSO),
            };
            r.opciones.push((nombre, valor));
        } else if a.len() > 1 && a.starts_with('-') {
            for (i, c) in a.char_indices().skip(1) {
                let fin = i + c.len_utf8();
                if cortas.contains(c) {
                    r.opciones.push((&a[i..fin], ""));
                } else if con_valor.contains(c) {
                    let valor = if fin < a.len() { &a[fin..] } else { resto.next().ok_or(DUDOSO)? };
                    r.opciones.push((&a[i..fin], valor));
                    break;
                } else {
                    return Err(DUDOSO);
                }
            }
        } else {
            r.sueltos.push(a);
        }
    }
    Ok(r)
}

/// Cómo se nombra un programa al permitirlo: con su suborden, si la tiene. `None`: no se permite así.
fn clave(programa: &str, args: &[&str]) -> Option<String> {
    let palabra = |t: &str| {
        t.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '@')
            && t.chars().all(|c| c.is_ascii_alphanumeric() || "-_:@/".contains(c))
    };
    let corto = programa.rsplit('/').next()?;
    // Con el código en la orden o por la entrada, cada vez harían otra cosa.
    let en_linea = |a: &&str| ["-", "--eval", "--print"].contains(a) || a.starts_with(['-']) && !a.starts_with("-m");
    let suelto = INTERPRETES.contains(&corto.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.'))
        && args.first().is_none_or(en_linea);
    if LANZADORES.contains(&corto) || suelto {
        return None;
    }
    let mut partes = vec![programa];
    let mut resto = args.iter().copied().filter(|a| *a != "-m").peekable();
    if let Some(orden) = resto.next_if(|a| palabra(a) && (!a.contains('/') || a.starts_with('@'))) {
        partes.push(orden);
        if CORREDORES.contains(&orden) {
            // Sin saber qué corre, sería permitirlo todo.
            partes.push(resto.next().filter(|a| palabra(a))?);
        }
    } else if matches!(corto, "npx" | "bunx" | "uvx") {
        return None;
    }
    Some(partes.join(" "))
}

fn exige(condicion: bool) -> R {
    if condicion { Ok(()) } else { Err(DUDOSO) }
}

/// Las terminaciones de filtros como `*.rs`. Vacío si alguno no es tan simple.
fn finales<'a>(filtros: &[&'a str]) -> Vec<&'a str> {
    let simple =
        |f: &&'a str| f.strip_prefix('*').filter(|f| f.starts_with('.') && f[1..].chars().all(char::is_alphanumeric));
    filtros.iter().map(simple).collect::<Option<_>>().unwrap_or_default()
}

fn numero(texto: &str) -> bool {
    !texto.is_empty() && texto.bytes().all(|b| b.is_ascii_digit())
}

/// Un nombre del registro de paquetes, nunca una ruta, dirección o repositorio.
fn paquete(nombre: &str) -> bool {
    let simple = |t: &str| {
        t.starts_with(|c: char| c.is_ascii_alphanumeric())
            && t.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
    };
    let sin_ambito = match nombre.strip_prefix('@').map(|r| r.split_once('/')) {
        None => nombre,
        Some(Some((ambito, resto))) if simple(ambito) => resto,
        _ => return false,
    };
    let (propio, version) = sin_ambito.split_once('@').unwrap_or((sin_ambito, "1"));
    simple(propio)
        && simple(version.trim_start_matches(['^', '~']))
        && ![".tgz", ".tar.gz", ".tar"].iter().any(|f| nombre.ends_with(f))
}

/// `printf` puede cambiar variables con `%n`, y zsh evalúa los números como código.
fn printf(args: &[&str]) -> R {
    let (formato, valores) = args.split_first().ok_or(DUDOSO)?;
    exige(!formato.starts_with('-'))?;
    let mut numeros = false;
    let mut letras = formato.chars();
    while let Some(c) = letras.next() {
        if c != '%' {
            continue;
        }
        loop {
            match letras.next().ok_or(DUDOSO)? {
                '*' => numeros = true,
                '0'..='9' | '.' | '-' | '+' | ' ' | '#' => {}
                's' | 'b' | 'q' | 'c' | '%' => break,
                'd' | 'i' | 'u' | 'x' | 'X' | 'o' | 'f' | 'e' | 'g' => {
                    numeros = true;
                    break;
                }
                _ => return Err(DUDOSO),
            }
        }
    }
    exige(!numeros || valores.iter().all(|v| v.bytes().all(|b| b.is_ascii_digit() || b == b'.')))
}

impl<'a> Revision<'a> {
    pub fn nueva(carpeta: &'a Carpeta, base: PathBuf, permitidos: &'a [String]) -> Self {
        Revision {
            carpeta,
            bases: vec![base.clone()],
            vistas: vec![base],
            solo_y: true,
            creados: HashSet::new(),
            carpetas_nuevas: HashSet::new(),
            presupuesto: 50_000,
            motivos: vec![],
            cambia: false,
            ejecuto: false,
            lector: false,
            permitidos,
            uso_permitido: false,
            faltan: Vec::new(),
            comodin_en_tubo: false,
        }
    }

    /// Revisa todas las órdenes, aunque una falle, para explicar todos los motivos.
    pub fn guion(&mut self, texto: &str, nivel: usize) {
        let ordenes = match separar(texto) {
            Ok(o) if nivel <= NIVELES => o,
            _ => return self.anotar(DUDOSO),
        };
        for (i, orden) in ordenes.iter().enumerate() {
            let en_tubo = orden.antes == Union::Tubo || ordenes.get(i + 1).is_some_and(|o| o.antes == Union::Tubo);
            self.comodin_en_tubo &= orden.antes == Union::Tubo;
            if let Err(motivo) = self.orden(orden, en_tubo, nivel) {
                self.anotar(motivo);
            }
            let inicial = |p: &Palabra| p.comodin && p.texto.starts_with(['*', '?', '[']);
            self.comodin_en_tubo |= en_tubo && orden.palabras.iter().any(inicial);
            // Las partes de un tubo corren a la vez: una puede crear el archivo que otra expande.
            if self.comodin_en_tubo && self.cambia {
                self.anotar(DUDOSO);
            }
        }
    }

    pub fn anotar(&mut self, motivo: &'static str) {
        if !self.motivos.contains(&motivo) {
            self.motivos.push(motivo);
        }
    }

    fn orden(&mut self, orden: &Orden, en_tubo: bool, nivel: usize) -> R {
        match orden.antes {
            Union::Fin => (self.bases, self.solo_y) = (self.vistas.clone(), true),
            Union::O => (self.bases, self.solo_y) = (self.vistas.clone(), false),
            Union::Y | Union::Tubo => {}
        }
        for p in &orden.entradas {
            self.leer(&p.texto)?;
        }
        let cambiaba = self.cambia;
        for (p, agrega) in orden.salidas.iter().filter(|(p, _)| p.texto != "/dev/null") {
            if *agrega { self.escribir(&p.texto)? } else { self.vaciar(&p.texto)? }
        }

        let mut palabras = orden.palabras.as_slice();
        let mut externo = false;
        let programa = loop {
            let (p, resto) = palabras.split_first().ok_or(DUDOSO)?;
            exige(!p.comodin && !p.variable)?;
            palabras = resto;
            match p.texto.as_str() {
                "env" => externo = true,
                "timeout" => {
                    let (tiempo, resto) = palabras.split_first().ok_or(DUDOSO)?;
                    exige(!tiempo.variable && numero(tiempo.texto.trim_end_matches(['s', 'm', 'h'])))?;
                    (palabras, externo) = (resto, true);
                }
                t => match t.split_once('=') {
                    Some((nombre, _)) if ASIGNACIONES.contains(&nombre) => {}
                    _ => break t,
                },
            }
        };
        let corto = programa.strip_prefix("/usr/bin/").or_else(|| programa.strip_prefix("/bin/"));
        externo |= corto.is_some();
        let programa = corto.unwrap_or(programa);

        let args = self.expandir(programa, palabras, cambiaba)?;
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        if programa == "cd" {
            // En un tubo o lanzado por otro programa no cambia la carpeta de lo que sigue.
            exige(!en_tubo && !externo)?;
            return self.cd(&args);
        }
        self.lector = LECTORES.contains(&programa);
        let r = self.programa(programa, &args, nivel);
        self.lector = false;
        r
    }

    fn expandir(&mut self, programa: &str, palabras: &[Palabra], cambiaba: bool) -> R<Vec<String>> {
        let mut args = vec![];
        for (i, p) in palabras.iter().enumerate() {
            exige(!p.variable || matches!(programa, "echo" | "printf"))?;
            if !p.comodin {
                args.push(p.texto.clone());
                continue;
            }
            exige(CON_COMODIN.contains(&programa))?;
            // Lo que ya hizo este comando pudo crear un archivo llamado como una opción.
            exige(!cambiaba || !p.texto.starts_with(['*', '?', '[']))?;
            // Un comodín no puede elegir la suborden de git ni el destino de una copia.
            exige(programa != "git" || (i > 0 && !palabras[0].texto.starts_with('-')))?;
            exige(!matches!(programa, "cp" | "mv") || i + 1 < palabras.len())?;
            let mut hallados = vec![];
            for base in &self.bases {
                for h in self.carpeta.expandir(base, &p.texto, &mut self.presupuesto)? {
                    exige(!h.starts_with('-'))?;
                    self.resolver(base, &h, false)?;
                    hallados.push(h);
                }
            }
            if hallados.is_empty() {
                hallados.push(p.texto.clone());
            }
            args.append(&mut hallados);
        }
        Ok(args)
    }

    fn cd(&mut self, args: &[&str]) -> R {
        let [destino] = args else { return Err(DUDOSO) };
        exige(!destino.starts_with('-'))?;
        let mut nuevas = vec![];
        for base in &self.bases {
            let r = self.resolver(base, destino, false)?;
            // El shell recuerda el camino del enlace, y `cd ..` vuelve por él.
            if r.por_enlace {
                return Err(RUTA_DUDOSA);
            }
            nuevas.push(r.real);
        }
        if !self.solo_y {
            nuevas.append(&mut self.bases);
        }
        for n in &nuevas {
            if !self.vistas.contains(n) {
                self.vistas.push(n.clone());
            }
        }
        nuevas.sort();
        nuevas.dedup();
        self.bases = nuevas;
        // Sin este tope, cada `cd` podría duplicar las carpetas posibles.
        if self.vistas.len() > 8 {
            self.vistas.truncate(8);
            return Err(DUDOSO);
        }
        Ok(())
    }

    fn resolver(&self, base: &Path, ruta: &str, escribe: bool) -> R<Ruta> {
        let ruta = Path::new(ruta);
        let r = match (escribe, self.lector) {
            (true, _) => self.carpeta.escribir(base, ruta),
            (false, true) => self.carpeta.leer_adjunto(base, ruta),
            (false, false) => self.carpeta.leer(base, ruta),
        }?;
        // Una instalación puede dejar ahí un enlace hacia afuera.
        if self.ejecuto && !r.real.exists() {
            return Err(RUTA_DUDOSA);
        }
        Ok(r)
    }

    fn leer(&self, ruta: &str) -> R {
        self.bases.iter().try_for_each(|b| self.resolver(b, ruta, false).map(drop))
    }

    fn leer_todas(&self, rutas: &[&str]) -> R {
        rutas.iter().try_for_each(|r| self.leer(r))
    }

    fn escribir(&mut self, ruta: &str) -> R {
        self.cambia = true;
        for b in &self.bases {
            let real = self.resolver(b, ruta, true)?.real;
            self.creados.insert(real);
        }
        Ok(())
    }

    /// Escribir desde cero: no puede llevarse algo que ya estaba.
    fn vaciar(&mut self, ruta: &str) -> R {
        for b in &self.bases {
            let real = self.resolver(b, ruta, true)?.real;
            if real.exists() || self.creados.contains(&real) {
                return Err(PISA);
            }
        }
        self.escribir(ruta)
    }

    fn leer_dentro(&mut self, rutas: &[&str], que: &Alcanza) -> R {
        for ruta in if rutas.is_empty() { &["."] } else { rutas } {
            for b in &self.bases {
                let r = self.resolver(b, ruta, false)?;
                sin_credenciales(&r.real, que, &mut self.presupuesto)?;
            }
        }
        Ok(())
    }

    fn programa(&mut self, programa: &str, args: &[&str], nivel: usize) -> R {
        match programa {
            "true" | "false" | "echo" => Ok(()),
            "basename" | "dirname" | "uname" | "whoami" | "tr" => Ok(()),
            // Solo mostrar la hora: con otra cosa la cambia.
            "date" => exige(args.iter().all(|a| a.starts_with('+') || *a == "-u")),
            // Solo si algo existe: comparar números evalúa código en algunos shells.
            "test" | "[" => match args {
                ["-f" | "-d" | "-e" | "-s", ruta] if programa == "test" => self.leer(ruta),
                ["-f" | "-d" | "-e" | "-s", ruta, "]"] if programa == "[" => self.leer(ruta),
                _ => Err(DUDOSO),
            },
            "stat" | "file" => self.leer_todas(&opciones(args, "Lbi", "c", &["format=", "brief"])?.sueltos),
            "du" => self.leer_todas(&opciones(args, "shackm", "d", &["max-depth=", "summarize"])?.sueltos),
            "cut" => self.leer_todas(&opciones(args, "s", "dfcb", &["delimiter=", "fields=", "characters="])?.sueltos),
            "nl" => self.leer_todas(&opciones(args, "", "bw", &[])?.sueltos),
            "cmp" | "comm" => self.leer_todas(&opciones(args, "s123l", "", &[])?.sueltos),
            "sha256sum" | "md5sum" => self.leer_todas(&opciones(args, "b", "", &[])?.sueltos),
            "node" | "npm" | "python3" | "cargo" | "rustc" | "java" | "go" | "openpencil"
                if matches!(args, ["--version" | "-v" | "-V"]) =>
            {
                Ok(())
            }
            "pwd" => opciones(args, "LP", "", &[]).map(drop),
            "printf" => printf(args),
            "sleep" => exige(args.iter().all(|a| numero(a))),
            "which" => opciones(args, "a", "", &[]).map(drop),
            "ls" => {
                let largas = ["all", "almost-all", "human-readable", "color", "color=", "recursive", "directory"];
                self.leer_todas(&opciones(args, "laAhtrRS1dFiksGgopnmxCcuX", "", &largas)?.sueltos)
            }
            "cat" => self.leer_todas(&opciones(args, "nAbEsTvet", "", &[])?.sueltos),
            "head" | "tail" => {
                self.leer_todas(&opciones(args, "qv0123456789", "nc", &["lines=", "bytes=", "quiet"])?.sueltos)
            }
            "wc" => self.leer_todas(&opciones(args, "lwcmL", "", &["lines", "words", "bytes"])?.sueltos),
            "sort" => {
                let largas = ["unique", "reverse", "numeric-sort", "key=", "field-separator="];
                self.leer_todas(&opciones(args, "nrubfhVgMsc", "kt", &largas)?.sueltos)
            }
            "uniq" => {
                let a = opciones(args, "cdui", "fsw", &["count", "repeated", "unique"])?;
                // El segundo argumento es un archivo que se escribe.
                exige(a.sueltos.len() <= 1)?;
                self.leer_todas(&a.sueltos)
            }
            "diff" => {
                let largas = ["unified=", "brief", "recursive", "color", "color=", "side-by-side"];
                let a = opciones(args, "urqNwbiyBa", "U", &largas)?;
                self.leer_dentro(&a.sueltos, &Alcanza { ocultos: true, sigue_enlaces: true, finales: vec![] })
            }
            "sed" => {
                let ["-n", guion, rutas @ ..] = args else { return Err(DUDOSO) };
                exige(guion.chars().all(|c| c.is_ascii_digit() || ",$p".contains(c)))?;
                self.leer_todas(&opciones(rutas, "", "", &[])?.sueltos)
            }
            "grep" => self.grep(args),
            "rg" => self.rg(args),
            "find" => self.find(args),
            "mkdir" => {
                for ruta in opciones(args, "pv", "", &["parents", "verbose"])?.sueltos {
                    self.escribir(ruta)?;
                    for b in &self.bases {
                        let r = self.resolver(b, ruta, true)?.real;
                        self.carpetas_nuevas.extend(r.ancestors().map(PathBuf::from));
                    }
                }
                Ok(())
            }
            "touch" => opciones(args, "c", "", &[])?.sueltos.iter().try_for_each(|r| self.escribir(r)),
            "tee" => {
                let a = opciones(args, "a", "", &[])?;
                a.sueltos.iter().try_for_each(|r| if a.tiene(&["a"]) { self.escribir(r) } else { self.vaciar(r) })
            }
            "cp" => {
                let largas = ["recursive", "archive", "verbose", "no-clobber", "force"];
                let a = opciones(args, "rRavpfn", "", &largas)?;
                self.copiar(&a.sueltos, false, a.tiene(&["r", "R", "a", "recursive", "archive"]))
            }
            "mv" => self.copiar(&opciones(args, "vfn", "", &["verbose", "no-clobber", "force"])?.sueltos, true, true),
            "sh" | "bash" | "zsh" | "dash" => {
                let (["-c" | "-lc", guion] | ["-l", "-c", guion]) = args else { return Err(DUDOSO) };
                let antes = (self.bases.clone(), self.solo_y, std::mem::replace(&mut self.vistas, self.bases.clone()));
                self.guion(guion, nivel + 1);
                (self.bases, self.solo_y, self.vistas) = antes;
                Ok(())
            }
            "git" => {
                let antes = self.bases.clone();
                let r = self.git(args);
                self.bases = antes;
                r
            }
            _ => {
                self.cambia = true;
                let r = match self.proyecto(programa, args) {
                    Err(DUDOSO) => self.permitido(programa, args),
                    otro => otro,
                };
                self.ejecuto = true;
                r
            }
        }
    }

    fn grep(&mut self, args: &[&str]) -> R {
        let largas = [
            "include=",
            "exclude=",
            "exclude-dir=",
            "color",
            "color=",
            "context=",
            "max-count=",
            "regexp=",
            "recursive",
            "line-number",
            "ignore-case",
            "files-with-matches",
            "count",
            "extended-regexp",
            "fixed-strings",
            "word-regexp",
        ];
        let a = opciones(args, "rRnilLvwxchHoEFPqsaI", "eABCm", &largas)?;
        let mut rutas = a.sueltos.as_slice();
        if !a.tiene(&["e", "regexp"]) {
            rutas = rutas.split_first().ok_or(DUDOSO)?.1;
        }
        if !a.tiene(&["r", "R", "recursive"]) {
            return self.leer_todas(rutas);
        }
        let finales = finales(&a.valores(&["include"]));
        self.leer_dentro(rutas, &Alcanza { ocultos: true, sigue_enlaces: a.tiene(&["R"]), finales })
    }

    fn rg(&mut self, args: &[&str]) -> R {
        let largas = [
            "files",
            "type=",
            "glob=",
            "hidden",
            "line-number",
            "ignore-case",
            "smart-case",
            "json",
            "color=",
            "heading",
            "no-heading",
            "count",
            "files-with-matches",
            "fixed-strings",
            "word-regexp",
            "max-count=",
            "context=",
            "regexp=",
            "sort=",
            "stats",
            "multiline",
        ];
        let a = opciones(args, "niIwvcloFSsUPNHqp", "eABCgtTmMr", &largas)?;
        let mut rutas = a.sueltos.as_slice();
        if !a.tiene(&["e", "regexp", "files"]) {
            rutas = rutas.split_first().ok_or(DUDOSO)?.1;
        }
        // Un `-g` que incluye también saca a la luz los archivos ocultos.
        let incluye: Vec<&str> = a.valores(&["g", "glob"]).into_iter().filter(|g| !g.starts_with('!')).collect();
        let ocultos = a.tiene(&["hidden"]) || !incluye.is_empty();
        self.leer_dentro(rutas, &Alcanza { ocultos, sigue_enlaces: false, finales: finales(&incluye) })
    }

    fn find(&mut self, args: &[&str]) -> R {
        let corte = args.iter().position(|a| a.starts_with(['-', '!', '('])).unwrap_or(args.len());
        self.leer_todas(&args[..corte])?;
        let mut resto = args[corte..].iter();
        while let Some(a) = resto.next() {
            match *a {
                "-name" | "-iname" | "-path" | "-ipath" | "-type" | "-maxdepth" | "-mindepth" | "-size" | "-mtime"
                | "-mmin" | "-regex" => {
                    resto.next().ok_or(DUDOSO)?;
                }
                "!" | "(" | ")" | "-not" | "-o" | "-a" | "-or" | "-and" | "-print" | "-print0" | "-prune"
                | "-empty" => {}
                _ => return Err(DUDOSO),
            }
        }
        Ok(())
    }

    fn copiar(&mut self, rutas: &[&str], mueve: bool, dentro: bool) -> R {
        let [origenes @ .., destino] = rutas else { return Err(DUDOSO) };
        exige(!origenes.is_empty())?;
        self.cambia = true;
        for base in self.bases.clone() {
            let hacia = self.resolver(&base, destino, true)?;
            let es_carpeta = hacia.real.is_dir() || self.carpetas_nuevas.contains(&hacia.real);
            exige(!hacia.por_enlace && (es_carpeta || origenes.len() == 1))?;
            for origen in origenes {
                let de = self.resolver(&base, origen, mueve)?;
                // Mover o copiar un enlace relativo cambia a dónde apunta.
                if de.por_enlace {
                    return Err(RUTA_DUDOSA);
                }
                let mut partes = vec![(PathBuf::new(), de.real.is_dir())];
                if dentro {
                    // Lo que este mismo comando acaba de crear aún no se puede mirar.
                    exige(de.real.exists() && !self.creados.iter().any(|c| c.starts_with(&de.real)))?;
                    exige(!mueve || !self.bases.iter().chain(&self.vistas).any(|b| b.starts_with(&de.real)))?;
                    if de.real.is_dir() {
                        recorrer(&de.real, &mut self.presupuesto, &mut |r, tipo| {
                            if tipo.is_symlink() {
                                return Err(RUTA_DUDOSA);
                            }
                            if r.file_name().is_some_and(|n| es_credencial(&n.to_string_lossy())) {
                                return Err(CREDENCIAL);
                            }
                            partes.push((r.into(), tipo.is_dir()));
                            Ok(true)
                        })?;
                    }
                }
                let con_nombre = hacia.real.join(de.real.file_name().ok_or(DUDOSO)?);
                let contenido = origen.ends_with(['/', '.']);
                for (parte, carpeta) in &partes {
                    for (llega, cuenta) in [(&con_nombre, es_carpeta), (&hacia.real, !es_carpeta || contenido)] {
                        let llega = if parte.as_os_str().is_empty() { llega.clone() } else { llega.join(parte) };
                        let previo = llega.symlink_metadata();
                        if previo.as_ref().is_ok_and(|m| m.is_symlink()) {
                            return Err(RUTA_DUDOSA);
                        }
                        self.carpeta.escribir(&base, &llega)?;
                        if cuenta && !carpeta && (previo.is_ok_and(|m| !m.is_dir()) || self.creados.contains(&llega)) {
                            return Err(PISA);
                        }
                        if cuenta {
                            self.creados.insert(llega);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn git(&mut self, mut args: &[&str]) -> R {
        let (orden, resto) = loop {
            match args {
                ["--no-pager" | "-P", resto @ ..] => args = resto,
                ["-C", donde, resto @ ..] => {
                    let mut bases = vec![];
                    for b in &self.bases {
                        bases.push(self.resolver(b, donde, false)?.real);
                    }
                    (self.bases, args) = (bases, resto);
                }
                [orden, resto @ ..] => break (*orden, resto),
                [] => return Err(DUDOSO),
            }
        };
        for base in &self.bases {
            for c in base.ancestors().take_while(|c| c.starts_with(&self.carpeta.real) && !c.join(".git").exists()) {
                if c.join("HEAD").symlink_metadata().is_ok() {
                    return Err(PROTEGIDA);
                }
            }
        }
        let sueltos = match orden {
            "status" | "diff" | "log" | "show" | "rev-parse" => {
                let largas = [
                    "short",
                    "branch",
                    "porcelain",
                    "porcelain=",
                    "untracked-files=",
                    "ignored",
                    "stat",
                    "stat=",
                    "name-only",
                    "name-status",
                    "cached",
                    "staged",
                    "numstat",
                    "shortstat",
                    "summary",
                    "color",
                    "color=",
                    "no-color",
                    "word-diff",
                    "unified=",
                    "ignore-all-space",
                    "ignore-space-change",
                    "no-ext-diff",
                    "no-textconv",
                    "merge-base",
                    "diff-filter=",
                    "patch",
                    "no-patch",
                    "minimal",
                    "oneline",
                    "graph",
                    "all",
                    "decorate",
                    "decorate=",
                    "max-count=",
                    "author=",
                    "since=",
                    "until=",
                    "after=",
                    "before=",
                    "grep=",
                    "format=",
                    "pretty",
                    "pretty=",
                    "date=",
                    "reverse",
                    "follow",
                    "no-merges",
                    "merges",
                    "first-parent",
                    "abbrev-commit",
                    "show-toplevel",
                    "abbrev-ref",
                    "verify",
                    "is-inside-work-tree",
                ];
                opciones(resto, "sbvzuoalpwRMCUit0123456789", "nSG", &largas)?.sueltos
            }
            "add" => {
                self.cambia = true;
                opciones(resto, "AvunN", "", &["all", "update", "verbose", "dry-run", "intent-to-add"])?.sueltos
            }
            "commit" => {
                self.cambia = true;
                let a = opciones(
                    resto,
                    "aqvs",
                    "m",
                    &["message:", "all", "quiet", "verbose", "signoff", "allow-empty", "amend", "no-edit"],
                )?;
                // Sin mensaje abriría un editor.
                exige(a.tiene(&["m", "message", "no-edit"]))?;
                a.sueltos
            }
            "branch" => {
                let a = opciones(
                    resto,
                    "arvldm",
                    "",
                    &[
                        "all",
                        "remotes",
                        "list",
                        "delete",
                        "move",
                        "merged",
                        "no-merged",
                        "show-current",
                        "verbose",
                        "sort=",
                        "format=",
                    ],
                )?;
                self.cambia = !a.sueltos.is_empty() && !a.tiene(&["l", "list"]);
                return exige(a.sueltos.iter().all(|s| !s.contains(':')));
            }
            "switch" | "checkout" => {
                self.cambia = true;
                let crear = if orden == "switch" { "-c" } else { "-b" };
                let (nueva, nombres) = match resto {
                    [o, nombres @ ..] if *o == crear => (true, nombres),
                    _ => (false, resto),
                };
                exige(matches!(nombres.len(), 1 | 2) && (nueva || nombres.len() == 1))?;
                exige(nombres.iter().all(|n| *n == "-" || !n.starts_with(['-', '.']) && !n.contains(':')))?;
                // `git checkout nota.txt` no cambia de rama: tira lo que no se guardó de ese archivo.
                let archivo = |n: &str| self.bases.iter().any(|b| b.join(n).symlink_metadata().is_ok());
                return exige(nueva || orden == "switch" || !archivo(nombres[0]));
            }
            "stash" => {
                let (verbo, resto) = resto.split_first().map_or(("push", resto), |(v, r)| (*v, r));
                self.cambia = !["list", "show"].contains(&verbo);
                exige(["push", "pop", "apply", "list", "show"].contains(&verbo))?;
                opciones(resto, "uqp", "m", &["include-untracked", "quiet", "message:", "index", "patch", "stat"])?
                    .sueltos
            }
            "merge" | "rebase" | "cherry-pick" | "revert" => {
                self.cambia = true;
                let largas = [
                    "abort",
                    "continue",
                    "skip",
                    "quit",
                    "ff",
                    "no-ff",
                    "ff-only",
                    "squash",
                    "no-commit",
                    "no-edit",
                    "message:",
                    "onto:",
                    "autostash",
                    "quiet",
                    "stat",
                ];
                let a = opciones(resto, "nqx", "m", &largas)?;
                // En `rebase`, `-x` corre un programa.
                exige(orden != "rebase" || !a.tiene(&["x"]))?;
                a.sueltos
            }
            "tag" => {
                let a = opciones(resto, "aldn", "m", &["annotate", "list", "delete", "message:", "sort=", "contains"])?;
                self.cambia = !a.sueltos.is_empty();
                exige(!a.tiene(&["a", "annotate"]) || a.tiene(&["m", "message"]))?;
                a.sueltos
            }
            "reset" => {
                self.cambia = true;
                opciones(resto, "q", "", &["soft", "mixed", "quiet"])?.sueltos
            }
            "restore" => {
                self.cambia = true;
                let a = opciones(resto, "Sq", "", &["staged", "quiet"])?;
                exige(a.tiene(&["S", "staged"]))?;
                a.sueltos
            }
            "rm" => {
                self.cambia = true;
                opciones(resto, "rqn", "", &["cached", "dry-run", "quiet"])?.sueltos
            }
            "fetch" | "pull" => {
                self.cambia = true;
                let a = opciones(
                    resto,
                    "aptqv",
                    "",
                    &["all", "prune", "tags", "quiet", "verbose", "ff-only", "no-rebase", "rebase"],
                )?;
                // Con dos puntos puede ser otra dirección, o un programa.
                exige(a.sueltos.iter().all(|s| !s.contains(':')))?;
                a.sueltos
            }
            "remote" => {
                exige(matches!(resto, [] | ["-v" | "--verbose"] | ["get-url", _]))?;
                // La dirección puede llevar un token.
                let muestra = !resto.is_empty() && self.bases.iter().any(|b| remoto_con_token(b));
                return if muestra { Err(CREDENCIAL) } else { Ok(()) };
            }
            "worktree" => return exige(matches!(resto, ["list"] | ["list", "--porcelain" | "-v"])),
            "merge-base" => opciones(resto, "a", "", &["all", "is-ancestor"])?.sueltos,
            "ls-files" => {
                opciones(resto, "cdmosz", "", &["others", "modified", "exclude-standard", "deleted"])?.sueltos
            }
            "blame" | "shortlog" => opciones(resto, "swnetf", "L", &[])?.sueltos,
            _ => return Err(DUDOSO),
        };
        // Puede ser una rama en vez de una ruta, así que no tiene que existir.
        for s in sueltos {
            for parte in [s].into_iter().chain(s.split(':').filter(|p| !p.is_empty())) {
                for b in &self.bases {
                    self.carpeta.leer(b, Path::new(parte))?;
                }
            }
        }
        Ok(())
    }

    /// Un programa que el freno no conoce, permitido por la persona en este hilo.
    fn permitido(&mut self, programa: &str, args: &[&str]) -> R {
        let clave = clave(programa, args).ok_or(DUDOSO)?;
        if !self.permitidos.contains(&clave) {
            if !self.faltan.contains(&clave) {
                self.faltan.push(clave);
            }
            return Err(DUDOSO);
        }
        self.uso_permitido = true;
        // Lo que parece una ruta no sale de la copia, tampoco pegada a una opción.
        for parte in args.iter().flat_map(|a| a.split(['=', ',', ':'])).filter(|p| p.contains('/') || *p == "..") {
            self.leer(parte)?;
        }
        Ok(())
    }

    /// Probar, compilar e instalar. Ejecuta código del proyecto: es lo que el freno acepta sin ver.
    fn proyecto(&mut self, programa: &str, args: &[&str]) -> R {
        let corte = args.iter().position(|a| *a == "--").unwrap_or(args.len());
        let (args, extra) = (&args[..corte], args.get(corte + 1..).unwrap_or_default());
        match (programa, args) {
            ("cargo", ["test" | "build" | "check" | "fmt" | "clippy", resto @ ..]) => {
                let largas = [
                    "package:",
                    "workspace",
                    "all",
                    "all-targets",
                    "all-features",
                    "no-default-features",
                    "features:",
                    "release",
                    "quiet",
                    "verbose",
                    "lib",
                    "bins",
                    "bin:",
                    "test:",
                    "tests",
                    "example:",
                    "offline",
                    "locked",
                    "frozen",
                    "no-run",
                    "no-fail-fast",
                    "message-format=",
                    "jobs:",
                    "doc",
                    "check",
                    "no-deps",
                ];
                let a = opciones(resto, "qvr", "pjF", &largas)?;
                exige(a.sueltos.is_empty() || args[0] == "test")?;
                match args[0] {
                    "test" => {
                        let largas = [
                            "nocapture",
                            "exact",
                            "ignored",
                            "include-ignored",
                            "show-output",
                            "list",
                            "test-threads:",
                            "skip:",
                        ];
                        opciones(extra, "q", "", &largas).map(drop)
                    }
                    "clippy" => exige(opciones(extra, "", "DWAF", &[])?.sueltos.is_empty()),
                    "fmt" => exige(matches!(extra, [] | ["--check"])),
                    _ => exige(extra.is_empty()),
                }
            }
            ("npm" | "pnpm" | "yarn", ["run", tarea, resto @ ..]) if TAREAS.contains(tarea) => self.tarea(resto, extra),
            ("npm" | "pnpm" | "yarn", ["test", resto @ ..]) => self.tarea(resto, extra),
            ("pnpm" | "yarn", [tarea, resto @ ..]) if TAREAS.contains(tarea) => self.tarea(resto, extra),
            ("yarn", []) => exige(extra.is_empty()),
            // En yarn, `ci` e `i` son scripts del proyecto.
            ("npm" | "pnpm" | "yarn", ["install" | "add", resto @ ..])
            | ("npm" | "pnpm", ["i", resto @ ..])
            | ("npm", ["ci", resto @ ..]) => {
                let largas = [
                    "save-dev",
                    "save",
                    "save-exact",
                    "no-audit",
                    "no-fund",
                    "ignore-scripts",
                    "frozen-lockfile",
                    "immutable",
                    "prefer-offline",
                    "legacy-peer-deps",
                    "dev",
                    "exact",
                ];
                let a = opciones(resto, "DSEP", "", &largas)?;
                exige(extra.is_empty() && a.sueltos.iter().all(|p| paquete(p)))
            }
            ("python" | "python3", ["-m", modulo @ ("pip" | "pytest"), resto @ ..]) if extra.is_empty() => {
                self.proyecto(modulo, resto)
            }
            ("pip" | "pip3", ["install", resto @ ..]) => {
                let a = opciones(resto, "q", "r", &["quiet", "requirement:"])?;
                let listas = a.valores(&["r", "requirement"]);
                exige(extra.is_empty() && a.sueltos.is_empty() && !listas.is_empty())?;
                // También acepta direcciones.
                exige(listas.iter().all(|l| !l.contains(':')))?;
                self.leer_todas(&listas)
            }
            ("pytest", _) => {
                let largas = ["tb=", "maxfail=", "lf", "ff", "last-failed", "co", "collect-only", "durations="];
                let a = opciones(args, "qvxsl", "kmr", &largas)?;
                // `@archivo` agrega opciones.
                exige(extra.is_empty() && a.sueltos.iter().all(|s| !s.starts_with('@')))?;
                a.sueltos.iter().try_for_each(|s| self.leer(s.split("::").next().unwrap_or_default()))
            }
            ("go", ["test" | "build" | "vet", resto @ ..]) if extra.is_empty() => {
                let mut resto = resto.iter();
                while let Some(a) = resto.next() {
                    match a.split_once('=').map_or(*a, |(n, _)| n) {
                        "-run" | "-count" | "-timeout" | "-bench" => {
                            if !a.contains('=') {
                                resto.next().ok_or(DUDOSO)?;
                            }
                        }
                        "-v" | "-race" | "-short" | "-json" | "-cover" => {}
                        o => {
                            exige(!o.starts_with('-'))?;
                            self.leer(a)?;
                        }
                    }
                }
                Ok(())
            }
            ("make", _) => {
                let a = opciones(args, "ks", "j", &[])?;
                exige(extra.is_empty() && a.valores(&["j"]).iter().all(|v| numero(v)))?;
                exige(a.sueltos.iter().all(|o| ["all", "build", "test", "check", "lint"].contains(o)))
            }
            _ => Err(DUDOSO),
        }
    }

    fn tarea(&self, args: &[&str], extra: &[&str]) -> R {
        for grupo in [args, extra] {
            let a = opciones(grupo, "s", "", &["run", "silent", "coverage", "ci", "watch=", "no-watch"])?;
            self.leer_todas(&a.sueltos)?;
        }
        Ok(())
    }
}
