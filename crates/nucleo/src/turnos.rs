//! Turnos para lo que ocupa la máquina entera: compilar y probar. Ver ADR 0061.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::sleep;
use std::time::{Duration, Instant};

const RESPIRO: Duration = Duration::from_millis(100);

/// Quién ocupa un turno. Lo que un mismo hilo haga a la vez cuenta como uno.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeQuien {
    Hilo(i64),
    Corrida(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entrada {
    Directa,
    TrasEsperar(Duration),
    /// Se cansó de esperar y entra aunque no quepa.
    Cansada(Duration),
    /// Ya no hace falta. No entró.
    Cortada,
}

#[derive(Default)]
struct Dentro {
    ocupan: Vec<DeQuien>,
    fila: VecDeque<DeQuien>,
}

#[derive(Default)]
pub struct Turnos(Mutex<Dentro>);

impl Turnos {
    fn dentro(&self) -> MutexGuard<'_, Dentro> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Espera en orden de llegada. `cuantos` se lee cada vez; 0 es que nadie espera. `en_fila` recibe a los que ocupan.
    pub fn esperar(
        &self,
        quien: DeQuien,
        cuantos: &dyn Fn() -> usize,
        corta: &dyn Fn() -> bool,
        limite: Duration,
        en_fila: &mut dyn FnMut(&[DeQuien]),
    ) -> Entrada {
        let desde = Instant::now();
        let mut dicho = false;
        loop {
            if corta() {
                self.dentro().fila.retain(|q| *q != quien);
                return Entrada::Cortada;
            }
            let caben = cuantos();
            let cansada = desde.elapsed() >= limite;
            let ocupan = {
                let mut d = self.dentro();
                if !d.ocupan.contains(&quien) {
                    if !d.fila.contains(&quien) {
                        d.fila.push_back(quien);
                    }
                    let entra = caben == 0 || (d.fila.front() == Some(&quien) && d.ocupan.len() < caben);
                    if entra || cansada {
                        d.fila.retain(|q| *q != quien);
                        d.ocupan.push(quien);
                    }
                }
                if d.ocupan.contains(&quien) {
                    return match (dicho, cansada) {
                        (false, _) => Entrada::Directa,
                        (true, false) => Entrada::TrasEsperar(desde.elapsed()),
                        (true, true) => Entrada::Cansada(desde.elapsed()),
                    };
                }
                d.ocupan.clone()
            };
            if !dicho {
                en_fila(&ocupan);
                dicho = true;
            }
            sleep(RESPIRO);
        }
    }

    pub fn soltar(&self, quien: DeQuien) {
        self.dentro().ocupan.retain(|q| *q != quien);
    }

    /// Lo había soltado mientras la persona contestaba: entra aunque no quepa.
    pub fn volver(&self, quien: DeQuien) {
        let mut d = self.dentro();
        if !d.ocupan.contains(&quien) {
            d.ocupan.push(quien);
        }
    }
}

const ANTES_DE_OTRO: &[&str] = &[
    "sudo",
    "time",
    "nice",
    "ionice",
    "env",
    "nohup",
    "command",
    "exec",
    "npx",
    "bunx",
    "pnpx",
    "xvfb-run",
    "start",
    "bash",
    "sh",
    "zsh",
    "cmd",
    "powershell",
    "pwsh",
    "wsl",
    "&",
];

const SIEMPRE: &[&str] = &[
    "tsc",
    "vue-tsc",
    "webpack",
    "rollup",
    "esbuild",
    "vitest",
    "jest",
    "mocha",
    "pytest",
    "tox",
    "nox",
    "make",
    "gmake",
    "nmake",
    "ninja",
    "meson",
    "scons",
    "bazel",
    "msbuild",
    "xcodebuild",
    "gradle",
    "gradlew",
    "mvn",
    "mvnw",
    "ctest",
    "rustc",
    "gcc",
    "g++",
    "clang",
    "clang++",
    "javac",
    "tauri",
    "electron-builder",
    "pyinstaller",
];

const CON_ORDEN: &[(&str, &[&str])] = &[
    ("cargo", &["build", "b", "test", "t", "check", "c", "clippy", "bench", "doc", "install", "nextest", "tauri"]),
    ("deno", &["test", "compile"]),
    ("vite", &["build"]),
    ("next", &["build"]),
    ("nuxt", &["build", "generate"]),
    ("astro", &["build"]),
    ("ng", &["build", "test"]),
    ("expo", &["export", "prebuild"]),
    ("eas", &["build"]),
    ("turbo", &["build", "test"]),
    ("nx", &["build", "test"]),
    ("playwright", &["test"]),
    ("cypress", &["run"]),
    ("go", &["build", "test", "install", "vet"]),
    ("dotnet", &["build", "test", "publish"]),
    ("flutter", &["build", "test"]),
    ("dart", &["compile", "test"]),
    ("swift", &["build", "test"]),
    ("docker", &["build", "buildx"]),
    ("docker-compose", &["build"]),
    ("podman", &["build"]),
    ("sam", &["build"]),
    ("cmake", &["--build"]),
];

/// Los guiones de `package.json` que compilan o prueban, por su nombre.
const GUIONES: &[&str] =
    &["build", "test", "compile", "bundle", "dist", "tipos", "types", "typecheck", "type-check", "e2e"];

const SIN_FIN: &[&str] = &["--watch", "-w", "--watchall", "--ui", "--help", "-h", "--version", "-v", "--serve"];

/// Compila, prueba o arma algo grande. Lo que no se reconoce no espera.
pub fn pesado(comando: &str) -> bool {
    comando.split(['\n', ';', '|', '&', '(', ')', '`']).any(|parte| {
        let palabras: Vec<String> = parte
            .split_whitespace()
            .map(|p| p.trim_matches(['"', '\'', '{', '}', '$', ',']).to_lowercase())
            .filter(|p| !p.is_empty())
            .collect();
        palabras_pesadas(&palabras)
    })
}

fn palabras_pesadas(palabras: &[String]) -> bool {
    let es_opcion = |p: &str| p.starts_with('-') || (p.starts_with('/') && p.len() <= 3) || p.starts_with('+');
    let mut resto = palabras;
    // Lo que va antes: `CI=1 sudo env bash -lc`, y el nombre con que la CLI llama a su consola.
    while let Some(p) = resto.first() {
        let nombre = programa(p);
        let asigna =
            p.split_once('=').is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_'));
        if !(asigna || es_opcion(p) || p.ends_with(':') || ANTES_DE_OTRO.contains(&nombre)) {
            break;
        }
        resto = &resto[1..];
    }
    let Some((primera, resto)) = resto.split_first() else { return false };
    if resto.iter().any(|p| SIN_FIN.contains(&p.as_str())) {
        return false;
    }
    let nombre = programa(primera);
    if SIEMPRE.contains(&nombre) {
        return true;
    }
    let tiene = |cuales: &[&str]| resto.iter().any(|p| cuales.contains(&p.as_str()));
    if matches!(nombre, "npm" | "pnpm" | "yarn" | "bun") {
        return de_node(nombre, resto);
    }
    if matches!(nombre, "python" | "python3" | "py") {
        return tiene(&["pytest", "unittest", "tox", "pyinstaller", "build"]);
    }
    match nombre {
        "blender" => tiene(&["-b", "--background"]),
        "godot" | "godot4" => resto.iter().any(|p| p.starts_with("--export") || p == "--import"),
        "docker" if tiene(&["compose"]) => tiene(&["build", "--build"]),
        // Las que llevan otra orden antes, como `cargo +nightly --locked test`.
        _ => CON_ORDEN.iter().any(|(p, ordenes)| *p == nombre && sueltas_o_opcion(resto, ordenes)),
    }
}

fn de_node(nombre: &str, resto: &[String]) -> bool {
    let mut palabras = Vec::new();
    let mut resto = resto.iter();
    while let Some(p) = resto.next() {
        match p.as_str() {
            // Llevan un valor detrás.
            "--prefix" | "-c" | "--filter" | "-f" | "--dir" | "--cwd" | "workspace" => drop(resto.next()),
            "run" | "run-script" if palabras.is_empty() => palabras.push(p.clone()),
            p if p.starts_with('-') => {}
            _ => palabras.push(p.clone()),
        }
    }
    let palabras: Vec<&str> = palabras.iter().map(String::as_str).collect();
    let guion = |p: &str| GUIONES.iter().any(|g| p == *g || p.split([':', '-', '_']).any(|t| t == *g));
    match palabras.as_slice() {
        ["exec" | "x" | "dlx", otra @ ..] => palabras_pesadas(&otra.iter().map(|p| p.to_string()).collect::<Vec<_>>()),
        ["run" | "run-script", cual, ..] => guion(cual),
        ["test" | "t" | "ci", ..] => true,
        // Las demás corren un guion sin decir `run`.
        [cual, ..] => nombre != "npm" && guion(cual),
        [] => false,
    }
}

/// La primera palabra que manda. `cmake --build` es la única que empieza con guion.
fn sueltas_o_opcion(resto: &[String], ordenes: &[&str]) -> bool {
    resto
        .iter()
        .find(|p| ordenes.contains(&p.as_str()) || !(p.starts_with('-') || p.starts_with('+')))
        .is_some_and(|p| ordenes.contains(&p.as_str()))
}

fn programa(palabra: &str) -> &str {
    let nombre = palabra.rsplit(['/', '\\']).next().unwrap_or(palabra);
    [".exe", ".cmd", ".bat", ".ps1", ".sh"].iter().find_map(|fin| nombre.strip_suffix(fin)).unwrap_or(nombre)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    #[test]
    fn rf_115_reconoce_lo_que_compila_o_prueba() {
        for si in [
            "cargo test -p hilos",
            "cargo +nightly --locked build --release",
            "cd app && npm run build",
            "npm --prefix app test",
            "npm --prefix app run tipos",
            "CI=1 pnpm build",
            "yarn workspace web build",
            "npx vitest run src",
            "npx tsc --noEmit",
            "pnpm exec playwright test",
            "/bin/bash -lc 'cargo clippy --workspace'",
            "bash -lc \"make -j8\"",
            "powershell -Command \"dotnet build\"",
            "C:\\gradle\\bin\\gradlew.bat assembleDebug",
            "./gradlew assembleDebug",
            "python -m pytest tests",
            "go test ./...",
            "docker compose up --build -d",
            "docker build .",
            "cmake --build build",
            "blender -b escena.blend -f 1",
            "echo hola; cargo check 2>&1 | tail -5",
            "Bash: cargo test",
            "comando: npm test",
            "npm run test:unit",
        ] {
            assert!(pesado(si), "{si}");
        }
        for no in [
            "ls -la",
            "git status",
            "git commit -m \"build: cargo test\"",
            "cat Cargo.toml",
            "npm run dev",
            "npm install lodash",
            "npm start",
            "cargo fmt",
            "cargo add serde",
            "cargo --version",
            "npx vitest --watch",
            "tsc --watch",
            "vite",
            "grep -rn test src",
            "echo make",
            "docker ps",
            "go mod tidy",
            "blender escena.blend",
            "python servidor.py",
            "rg \"npm run build\" docs",
            "",
        ] {
            assert!(!pesado(no), "{no}");
        }
    }

    fn entrar(t: &Turnos, quien: i64) -> Entrada {
        t.esperar(DeQuien::Hilo(quien), &|| 1, &|| false, Duration::from_secs(5), &mut |_| {})
    }

    #[test]
    fn rf_115_pasan_de_a_uno_y_en_orden() {
        let t = Arc::new(Turnos::default());
        assert_eq!(entrar(&t, 1), Entrada::Directa);
        assert_eq!(entrar(&t, 1), Entrada::Directa, "lo suyo cuenta como uno");
        let orden = Arc::new(Mutex::new(Vec::new()));
        let mut manos = Vec::new();
        for quien in [2, 3] {
            let (suyo, orden) = (t.clone(), orden.clone());
            manos.push(thread::spawn(move || {
                let mut vistos = Vec::new();
                let entrada = suyo.esperar(DeQuien::Hilo(quien), &|| 1, &|| false, Duration::from_secs(5), &mut |v| {
                    vistos = v.to_vec();
                });
                orden.lock().unwrap().push(quien);
                suyo.soltar(DeQuien::Hilo(quien));
                (entrada, vistos)
            }));
            while !t.dentro().fila.contains(&DeQuien::Hilo(quien)) {
                sleep(Duration::from_millis(5));
            }
        }
        assert!(orden.lock().unwrap().is_empty());
        t.soltar(DeQuien::Hilo(1));
        let vistos: Vec<_> = manos.into_iter().map(|m| m.join().unwrap()).collect();
        assert!(matches!(vistos[0].0, Entrada::TrasEsperar(_)));
        assert_eq!(vistos[0].1, [DeQuien::Hilo(1)]);
        assert_eq!(*orden.lock().unwrap(), [2, 3]);
        assert!(t.dentro().ocupan.is_empty() && t.dentro().fila.is_empty());
    }

    #[test]
    fn rf_115_nadie_espera_para_siempre() {
        let t = Turnos::default();
        entrar(&t, 1);
        let corto = |quien, corta: &AtomicBool| {
            let parar = || corta.load(Ordering::SeqCst);
            t.esperar(DeQuien::Hilo(quien), &|| 1, &parar, Duration::from_millis(120), &mut |_| {})
        };
        assert!(matches!(corto(2, &AtomicBool::new(false)), Entrada::Cansada(_)));
        assert_eq!(corto(3, &AtomicBool::new(true)), Entrada::Cortada);
        assert!(t.dentro().fila.is_empty(), "quien se va no estorba");
        // Con 0 no hay turnos.
        let libre = t.esperar(DeQuien::Corrida(1), &|| 0, &|| false, Duration::ZERO, &mut |_| panic!("esperó"));
        assert_eq!(libre, Entrada::Directa);
    }
}
