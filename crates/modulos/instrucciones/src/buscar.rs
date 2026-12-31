//! Qué archivos para IAs hay en una carpeta y cuáles carga cada CLI por su cuenta. Solo mira: no los abre con ninguna IA.
//! Las reglas de carga salen de la documentación de cada una y de lo que se midió. Ver el ADR 0040.

use contratos::instrucciones::{Carga, ClaseDeArchivo, Manda};
use contratos::motores::Ia;
use nucleo::{cabecera, campo, es_credencial, ruta_real};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

const CARPETAS: usize = 4_000;
const HONDO: usize = 6;
/// Como Claude Code.
const SALTOS: usize = 4;
/// Más no se lee: ninguna CLI carga tanto.
pub const MAXIMO: u64 = 1 << 20;

const APARTE: &[&str] =
    &["node_modules", "target", "dist", "build", "vendor", "venv", "__pycache__", "worktrees", "Pods"];
/// Las ocultas donde las IAs guardan lo suyo. En las demás no se entra.
const DE_IAS: &[&str] =
    &[".claude", ".codex", ".agents", ".agent", ".gemini", ".github", ".cursor", ".windsurf", ".clinerules", ".kiro"];
/// Valen en cualquier carpeta.
const SUELTOS: &[&str] = &[
    "claude.md",
    "claude.local.md",
    "agents.md",
    "agents.override.md",
    "gemini.md",
    "codex.md",
    ".cursorrules",
    ".windsurfrules",
    ".clinerules",
    ".github/copilot-instructions.md",
];

pub struct Hallado {
    pub ruta: String,
    pub clase: ClaseDeArchivo,
    pub bytes: u64,
    /// Sin enlaces: dos nombres pueden ser el mismo archivo.
    pub real: PathBuf,
}

/// `ruta` es relativa y con `/`.
pub fn clase(ruta: &str) -> Option<ClaseDeArchivo> {
    use ClaseDeArchivo::*;
    let baja = ruta.to_lowercase();
    let partes: Vec<&str> = baja.split('/').collect();
    let nombre = *partes.last()?;
    let md = nombre.ends_with(".md");
    // Lo que hay desde la última carpeta de una IA: también valen en una subcarpeta del proyecto.
    let desde = partes.iter().rposition(|p| DE_IAS.contains(p)).filter(|i| i + 1 < partes.len());
    if let Some(i) = desde {
        let adentro = &partes[i + 1..];
        let suya = match (partes[i], adentro) {
            (".claude", ["settings.json" | "settings.local.json"]) => Some(Permisos),
            (".claude" | ".agents", ["agents", ..]) if md => Some(Agente),
            (".codex", ["agents", _]) if nombre.ends_with(".toml") => Some(Agente),
            (".claude" | ".agents" | ".codex" | ".github", ["skills", .., "skill.md"]) => Some(Skill),
            (".claude" | ".agents" | ".agent" | ".windsurf", ["rules", ..]) if md => Some(Instrucciones),
            (".cursor", ["rules", ..]) if md || nombre.ends_with(".mdc") => Some(Instrucciones),
            (".clinerules", [_]) | (".kiro", ["steering", _]) if md => Some(Instrucciones),
            (".github", ["instructions", ..]) if nombre.ends_with(".instructions.md") => Some(Instrucciones),
            _ => None,
        };
        // Lo de adentro de una skill o de un agente no son instrucciones del proyecto.
        if suya.is_some() || adentro.len() > 1 {
            return suya;
        }
    }
    if baja == ".mcp.json" {
        return Some(Conectores);
    }
    SUELTOS.iter().any(|s| baja == *s || !s.contains('/') && nombre == *s).then_some(Instrucciones)
}

/// Con `/` en cualquier sistema. `None`: sale de la carpeta o no es texto.
pub fn relativa(raiz: &Path, completa: &Path) -> Option<String> {
    let partes: Option<Vec<&str>> = completa.strip_prefix(raiz).ok()?.components().map(normal).collect();
    partes.filter(|p| !p.is_empty()).map(|p| p.join("/"))
}

fn normal(parte: Component<'_>) -> Option<&str> {
    match parte {
        Component::Normal(p) => p.to_str(),
        _ => None,
    }
}

/// `raiz` ya va sin enlaces. Un enlace que sale de ella no se sigue.
pub fn buscar(raiz: &Path) -> Vec<Hallado> {
    let mut hallados: Vec<Hallado> = Vec::new();
    let (mut pendientes, mut vistas) = (vec![(raiz.to_path_buf(), 0)], 0);
    while let Some((carpeta, hondo)) = pendientes.pop() {
        vistas += 1;
        if vistas > CARPETAS {
            break;
        }
        for entrada in fs::read_dir(&carpeta).into_iter().flatten().flatten() {
            let Ok(tipo) = entrada.file_type() else { continue };
            let nombre = entrada.file_name().to_string_lossy().into_owned();
            if tipo.is_dir() {
                let entra = !APARTE.contains(&nombre.as_str())
                    && (!nombre.starts_with('.') || DE_IAS.contains(&nombre.to_lowercase().as_str()));
                if entra && hondo < HONDO {
                    pendientes.push((entrada.path(), hondo + 1));
                }
            } else if let Some(ruta) = relativa(raiz, &entrada.path())
                && let Some(clase) = clase(&ruta)
            {
                hallados.extend(hallado(raiz, ruta, clase));
            }
        }
    }
    for ruta in Vista::de(raiz).importados {
        if !hallados.iter().any(|h| h.ruta == ruta) {
            hallados.extend(hallado(raiz, ruta, ClaseDeArchivo::Instrucciones));
        }
    }
    // Los de la raíz primero.
    hallados.sort_by(|a, b| (a.ruta.matches('/').count(), &a.ruta).cmp(&(b.ruta.matches('/').count(), &b.ruta)));
    hallados
}

fn hallado(raiz: &Path, ruta: String, clase: ClaseDeArchivo) -> Option<Hallado> {
    let real = ruta_real(raiz.join(&ruta)).ok().filter(|r| r.starts_with(raiz))?;
    let datos = fs::metadata(&real).ok().filter(fs::Metadata::is_file)?;
    let llave = real.file_name().is_some_and(|n| es_credencial(&n.to_string_lossy()));
    (!llave).then_some(Hallado { ruta, clase, bytes: datos.len(), real })
}

/// El texto de un archivo del proyecto, si cabe y no sale de él.
pub fn leer(raiz: &Path, ruta: &str) -> Option<String> {
    let h = hallado(raiz, ruta.into(), ClaseDeArchivo::Instrucciones).filter(|h| h.bytes <= MAXIMO)?;
    fs::read_to_string(h.real).ok()
}

/// Lo que hace falta saber de una carpeta para decir qué carga cada CLI ahí.
pub struct Vista<'a> {
    raiz: &'a Path,
    /// Con uno de estos, Claude Code no lee `AGENTS.md` por su cuenta.
    con_claude: bool,
    /// Los que suma con `@ruta` lo que Claude carga al empezar.
    importados: BTreeSet<String>,
    manda: Manda,
}

const DE_CLAUDE: &[&str] = &["CLAUDE.md", ".claude/CLAUDE.md", "CLAUDE.local.md"];

impl<'a> Vista<'a> {
    pub fn de(raiz: &'a Path) -> Self {
        let hay = |ruta: &&&str| raiz.join(ruta).is_file();
        let con_claude = DE_CLAUDE.iter().any(|r| hay(&r));
        let primeros: &[&str] = if con_claude { DE_CLAUDE } else { &["AGENTS.md", ".claude/AGENTS.md"] };
        let mut importados = BTreeSet::new();
        let mut tanda: Vec<String> = primeros.iter().filter(hay).map(|r| r.to_string()).collect();
        for _ in 0..SALTOS {
            let mut nuevos = Vec::new();
            for ruta in tanda {
                let desde = Path::new(&ruta).parent().unwrap_or(Path::new("")).to_path_buf();
                for pedida in leer(raiz, &ruta).iter().flat_map(|t| importa(t)) {
                    let suya = limpia(&desde.join(pedida)).filter(|r| raiz.join(r).is_file());
                    nuevos.extend(suya.filter(|r| importados.insert(r.clone())));
                }
            }
            tanda = nuevos;
        }
        Self { raiz, con_claude, importados, manda: Manda::Archivos }
    }

    pub fn con(self, manda: Manda) -> Self {
        Self { manda, ..self }
    }

    pub fn importa(&self, ruta: &str) -> bool {
        self.importados.contains(ruta)
    }

    /// Como la abre Malacate. Un archivo que no está en esta copia no lo carga nadie.
    pub fn carga(&self, ia: Ia, ruta: &str) -> Carga {
        // Copilot y Antigravity no tienen cómo dejar de cargarlos.
        let apagados = self.manda == Manda::Encendido && ia == Ia::Claude;
        if apagados || !self.raiz.join(ruta).is_file() {
            return Carga::No;
        }
        match ia {
            Ia::Claude => self.claude(ruta),
            // Malacate lo abre sin confiar en la carpeta, y así no carga ninguno del proyecto.
            // OpenCode tampoco: la configuración del repositorio puede traer programas, y va junta con sus instrucciones.
            Ia::Codex | Ia::OpenCode => Carga::No,
            Ia::Antigravity => self.antigravity(ruta),
            Ia::Copilot => self.copilot(ruta),
        }
    }

    fn claude(&self, ruta: &str) -> Carga {
        if DE_CLAUDE.contains(&ruta) || self.importa(ruta) {
            return Carga::Sola;
        }
        if !self.con_claude && ["AGENTS.md", ".claude/AGENTS.md"].contains(&ruta) {
            return Carga::Sola;
        }
        if ruta.starts_with(".claude/rules/") {
            return if self.tiene(ruta, "paths") { Carga::SiToca } else { Carga::Sola };
        }
        let nombre = ruta.rsplit('/').next().unwrap_or(ruta);
        let honda = ruta.contains('/') && !ruta.starts_with('.');
        let suya = ["CLAUDE.md", "CLAUDE.local.md"].contains(&nombre)
            || ruta.contains("/.claude/rules/")
            || nombre == "AGENTS.md" && !self.con_claude;
        if honda && suya { Carga::SiToca } else { Carga::No }
    }

    fn antigravity(&self, ruta: &str) -> Carga {
        if ["AGENTS.md", "GEMINI.md", ".agents/AGENTS.md", ".agents/GEMINI.md"].contains(&ruta) {
            return Carga::Sola;
        }
        let regla = ruta.strip_prefix(".agents/rules/").or_else(|| ruta.strip_prefix(".agent/rules/"));
        if !regla.is_some_and(|r| !r.contains('/')) {
            return Carga::No;
        }
        let texto = leer(self.raiz, ruta).unwrap_or_default();
        match campo(&cabecera(&texto).0, "trigger").as_deref() {
            Some("always_on") => Carga::Sola,
            Some("model_decision" | "glob") => Carga::SiToca,
            // Sin decir cuándo, la CLI la descarta sin avisar.
            _ => Carga::No,
        }
    }

    fn copilot(&self, ruta: &str) -> Carga {
        const SUYAS: &[&str] =
            &["AGENTS.md", "CLAUDE.md", "GEMINI.md", ".claude/CLAUDE.md", ".github/copilot-instructions.md"];
        if SUYAS.contains(&ruta) {
            return Carga::Sola;
        }
        if !ruta.starts_with(".github/instructions/") || !ruta.ends_with(".instructions.md") {
            return Carga::No;
        }
        let donde = campo(&cabecera(&leer(self.raiz, ruta).unwrap_or_default()).0, "applyTo");
        if donde.is_none_or(|d| d.trim_matches(['"', '\'']) == "**") { Carga::Sola } else { Carga::SiToca }
    }

    fn tiene(&self, ruta: &str, nombre: &str) -> bool {
        leer(self.raiz, ruta).is_some_and(|t| campo(&cabecera(&t).0, nombre).is_some())
    }
}

/// `a/./b/../c`, sin salir de la raíz.
fn limpia(ruta: &Path) -> Option<String> {
    let mut partes: Vec<&str> = Vec::new();
    for parte in ruta.components() {
        match parte {
            Component::Normal(p) => partes.push(p.to_str()?),
            Component::CurDir => {}
            Component::ParentDir => drop(partes.pop()?),
            _ => return None,
        }
    }
    Some(partes.join("/"))
}

/// Las rutas que un archivo suma con `@ruta`, fuera de los bloques y trozos de código.
fn importa(texto: &str) -> Vec<String> {
    let (mut rutas, mut en_bloque) = (Vec::new(), false);
    for linea in texto.lines() {
        if linea.trim_start().starts_with("```") {
            en_bloque = !en_bloque;
            continue;
        }
        if en_bloque {
            continue;
        }
        // Los trozos impares van entre comillas invertidas.
        for trozo in linea.split('`').step_by(2) {
            let palabras = trozo.split_whitespace().filter_map(|p| p.strip_prefix('@'));
            rutas.extend(palabras.filter(|p| !p.is_empty()).map(String::from));
        }
    }
    rutas
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_86_reconoce_los_archivos_de_ia() {
        use ClaseDeArchivo::*;
        let casos = [
            ("CLAUDE.md", Some(Instrucciones)),
            ("Claude.md", Some(Instrucciones)),
            ("codex.md", Some(Instrucciones)),
            ("api/AGENTS.md", Some(Instrucciones)),
            (".claude/CLAUDE.md", Some(Instrucciones)),
            (".claude/rules/api/uno.md", Some(Instrucciones)),
            (".cursor/rules/a.mdc", Some(Instrucciones)),
            (".github/copilot-instructions.md", Some(Instrucciones)),
            (".github/instructions/ts.instructions.md", Some(Instrucciones)),
            (".claude/agents/revisor.md", Some(Agente)),
            (".codex/agents/revisor.toml", Some(Agente)),
            (".agents/agents/uno/agent.md", Some(Agente)),
            (".claude/settings.json", Some(Permisos)),
            (".claude/skills/pdf/SKILL.md", Some(Skill)),
            (".mcp.json", Some(Conectores)),
            // Lo de adentro de una skill no es del proyecto.
            (".claude/skills/pdf/AGENTS.md", None),
            (".github/workflows/checks.yml", None),
            ("README.md", None),
            ("docs/claude.txt", None),
        ];
        for (ruta, espera) in casos {
            assert_eq!(clase(ruta), espera, "{ruta}");
        }
    }

    #[test]
    fn rf_86_solo_cuentan_las_rutas_que_claude_importa() {
        let texto = "Lee @AGENTS.md y @docs/a.md\ncorreo a@b.c `@no.md` @\n```\n@tampoco.md\n```\n@si.md";
        assert_eq!(importa(texto), ["AGENTS.md", "docs/a.md", "si.md"]);
        assert_eq!(limpia(Path::new("a/../b/./c.md")).as_deref(), Some("b/c.md"));
        assert_eq!(limpia(Path::new("../fuera.md")), None);
        assert_eq!(limpia(Path::new("/etc/passwd")), None);
    }

    fn con(archivos: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
        let carpeta = tempfile::tempdir().unwrap();
        let raiz = ruta_real(carpeta.path()).unwrap();
        for (ruta, texto) in archivos {
            let ruta = raiz.join(ruta);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, texto).unwrap();
        }
        (carpeta, raiz)
    }

    #[test]
    fn rf_86_dice_que_carga_cada_ia() {
        use Carga::*;
        let casos = [
            ("CLAUDE.md", "@docs/a.md", [Sola, No, No]),
            ("docs/a.md", "@b.md", [Sola, No, No]),
            ("docs/b.md", "", [Sola, No, No]),
            ("AGENTS.md", "", [No, No, Sola]),
            ("GEMINI.md", "", [No, No, Sola]),
            ("codex.md", "", [No, No, No]),
            ("api/CLAUDE.md", "", [SiToca, No, No]),
            ("api/AGENTS.md", "", [No, No, No]),
            (".claude/rules/todo.md", "Siempre", [Sola, No, No]),
            (".claude/rules/api.md", "---\npaths: api/**\n---\nAquí", [SiToca, No, No]),
            (".agents/rules/uno.md", "---\ntrigger: always_on\n---\nSí", [No, No, Sola]),
            (".agents/rules/dos.md", "---\ntrigger: glob\n---\nSí", [No, No, SiToca]),
            (".agents/rules/tres.md", "Sin decir cuándo", [No, No, No]),
        ];
        let (_queda, raiz) = con(&casos.map(|(ruta, texto, _)| (ruta, texto)));
        let vista = Vista::de(&raiz);
        for (ruta, _, espera) in casos {
            let carga = [Ia::Claude, Ia::Codex, Ia::Antigravity].map(|ia| vista.carga(ia, ruta));
            assert_eq!(carga, espera, "{ruta}");
        }
        assert_eq!(vista.carga(Ia::Claude, "no/CLAUDE.md"), No);
        let rutas: Vec<_> = buscar(&raiz).into_iter().map(|h| h.ruta).collect();
        assert_eq!(rutas.len(), casos.len(), "{rutas:?}");
        // Sin CLAUDE.md, Claude sí lee AGENTS.md.
        fs::remove_file(raiz.join("CLAUDE.md")).unwrap();
        let vista = Vista::de(&raiz);
        assert_eq!(vista.carga(Ia::Claude, "AGENTS.md"), Sola);
        assert_eq!(vista.carga(Ia::Claude, "api/AGENTS.md"), SiToca);
    }

    #[test]
    fn rf_86_copilot_lee_las_de_todas_y_opencode_ninguna_del_proyecto() {
        use Carga::*;
        let casos = [
            ("AGENTS.md", "", Sola),
            ("CLAUDE.md", "", Sola),
            (".github/copilot-instructions.md", "", Sola),
            (".github/instructions/todo.instructions.md", "---\napplyTo: \"**\"\n---\nSí", Sola),
            (".github/instructions/api.instructions.md", "---\napplyTo: api/**\n---\nAquí", SiToca),
            ("api/AGENTS.md", "", No),
        ];
        let (_queda, raiz) = con(&casos.map(|(ruta, texto, _)| (ruta, texto)));
        let vista = Vista::de(&raiz);
        for (ruta, _, espera) in casos {
            assert_eq!(vista.carga(Ia::Copilot, ruta), espera, "{ruta}");
            assert_eq!(vista.carga(Ia::OpenCode, ruta), No, "{ruta}");
        }
    }

    #[test]
    fn rf_86_no_sale_de_la_carpeta_ni_abre_llaves() {
        let (_fuera, fuera) = con(&[("AGENTS.md", "de otro")]);
        let (_queda, raiz) = con(&[
            ("CLAUDE.md", &format!("@{}/AGENTS.md @../AGENTS.md @.env @sigue.md", fuera.display())),
            (".env", "CLAVE=1"),
            ("sigue.md", "@CLAUDE.md"),
            ("node_modules/x/AGENTS.md", "de una librería"),
            (".otra/AGENTS.md", "escondido"),
        ]);
        let rutas = |raiz: &Path| buscar(raiz).into_iter().map(|h| h.ruta).collect::<Vec<_>>();
        assert_eq!(rutas(&raiz), ["CLAUDE.md", "sigue.md"]);
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(fuera.join("AGENTS.md"), raiz.join("AGENTS.md")).unwrap();
            std::os::unix::fs::symlink(raiz.join("CLAUDE.md"), raiz.join("GEMINI.md")).unwrap();
            assert_eq!(rutas(&raiz), ["CLAUDE.md", "GEMINI.md", "sigue.md"]);
            assert_eq!(leer(&raiz, "AGENTS.md"), None);
        }
    }
}
