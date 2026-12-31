//! Claude y Codex de verdad, con lo que la persona les instaló y dentro del bloqueo de este sistema. Contesta un modelo de
//! mentira: no gastan ni usan cuentas. Escriben en `~/.claude` y `~/.codex`: solo en una carpeta personal desechable.

#[path = "../../modulos/motores/src/adaptadores/de_mentira.rs"]
#[allow(dead_code)]
mod de_mentira;

use aislamiento::ModuloAislamiento;
use capacidades::{Lugares, ModuloCapacidades};
use contratos::aislamiento::{Aislamiento, Nivel, Restricciones};
use contratos::capacidades::Capacidades;
use contratos::motores::*;
use contratos::permisos::Modo;
use de_mentira::{proyecto, recibido, turno};
use motores::{MotorClaude, MotorCodex};
use nucleo::Base;
use permisos::ModuloPermisos;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};

const SKILL: &str = "---\nname: saludar\ndescription: MARCA_PARA_QUE\n---\nMARCA_SKILL\n";

struct Mundo {
    casa: PathBuf,
    datos: tempfile::TempDir,
    aislamiento: Arc<ModuloAislamiento>,
    base: Base,
}

impl Mundo {
    fn nuevo(nivel: Nivel) -> Self {
        assert!(std::env::var_os("MALACATE_CASA_DESECHABLE").is_some(), "escribiría en tu carpeta personal");
        de_mentira::encender();
        let casa = std::env::home_dir().unwrap();
        let datos = tempfile::tempdir_in(casa.join(if cfg!(windows) { "AppData/Roaming" } else { "" })).unwrap();
        let base = Base::abrir(&datos.path().join("malacate.db")).unwrap();
        let ayudante = PathBuf::from(env!("CARGO_BIN_EXE_ensayo"));
        let aislamiento = ModuloAislamiento::abrir(base.clone(), datos.path(), &casa, ayudante).unwrap();
        aislamiento.cambiar(1, Restricciones { nivel: Some(nivel), ..Default::default() }).unwrap();
        Self { casa, datos, aislamiento: Arc::new(aislamiento), base }
    }

    fn poner(&self, ruta: &str, dice: &str) {
        let ruta = self.casa.join(ruta);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, dice).unwrap();
    }

    fn pedido(&self, carpeta: &Path, mensaje: &str) -> Pedido {
        Pedido { proyecto: Some(1), ..de_mentira::pedido(carpeta, Modo::Auto, mensaje) }
    }
}

fn todo_lo_recibido() -> String {
    recibido().iter().map(|r| r.to_string()).collect::<Vec<_>>().join("\n")
}

/// Sus plugins y sus instrucciones llegan; con «Solo lo encendido», los archivos del proyecto no.
#[test]
#[ignore = "usa la CLI instalada con un modelo de mentira, y escribe en una carpeta personal desechable"]
fn claude_carga_sus_plugins_y_deja_los_archivos_si_se_le_pide() {
    let _turno = de_mentira::TURNO.lock().unwrap_or_else(PoisonError::into_inner);
    assert!(std::env::var("ANTHROPIC_BASE_URL").is_ok_and(|u| u.contains("127.0.0.1")), "usaría tu cuenta");
    for nivel in [Nivel::Protegido, Nivel::Abierto] {
        let mundo = Mundo::nuevo(nivel);
        // Uno que Claude bajó y otro de una carpeta de este equipo, que lee donde está.
        let bajado = ".claude/plugins/cache/dev/metodo/1.0.0";
        let (tienda, local) = (".claude/plugins/marketplaces/dev", "mis-plugins");
        let instalado =
            |donde: &str| json!([{"scope": "user", "installPath": mundo.casa.join(donde), "version": "1.0.0"}]);
        let instalados = json!({"version": 2, "plugins": {"metodo@dev": instalado(bajado),
            "propio@local": instalado(".claude/plugins/cache/local/propio/1.0.0")}});
        mundo.poner(".claude/plugins/installed_plugins.json", &instalados.to_string());
        let puestos = json!({"enabledPlugins": {"metodo@dev": true, "propio@local": true}});
        mundo.poner(".claude/settings.json", &puestos.to_string());
        let de = |fuente: Value, lugar: &str| {
            let lugar = mundo.casa.join(lugar);
            json!({"source": fuente, "installLocation": lugar, "lastUpdated": "2026-01-01T00:00:00.000Z"})
        };
        let tiendas = json!({"dev": de(json!({"source": "github", "repo": "x/y"}), tienda),
            "local": de(json!({"source": "directory", "path": mundo.casa.join(local)}), local)});
        mundo.poner(".claude/plugins/known_marketplaces.json", &tiendas.to_string());
        for (tienda, nombre, plugin, raiz) in
            [(tienda, "dev", "metodo", bajado.to_string()), (local, "local", "propio", format!("{local}/propio"))]
        {
            let suyo = json!({"name": plugin, "source": format!("./{plugin}"), "version": "1.0.0"});
            let catalogo = json!({"name": nombre, "owner": {"name": "x"}, "plugins": [suyo]});
            mundo.poner(&format!("{tienda}/.claude-plugin/marketplace.json"), &catalogo.to_string());
            let ficha = json!({"name": plugin, "version": "1.0.0"}).to_string();
            mundo.poner(&format!("{tienda}/{plugin}/.claude-plugin/plugin.json"), &ficha);
            mundo.poner(&format!("{raiz}/.claude-plugin/plugin.json"), &ficha);
            let skill = SKILL.replace("MARCA_SKILL", &format!("MARCA_{plugin}"));
            mundo.poner(&format!("{raiz}/skills/saludar/SKILL.md"), &skill);
        }
        mundo.poner(".claude/CLAUDE.md", "MARCA_PERSONAL\n");
        let proyecto = proyecto();
        fs::write(proyecto.path().join("CLAUDE.md"), "MARCA_DEL_PROYECTO\n").unwrap();
        let motor = MotorClaude { aislamiento: mundo.aislamiento.clone() };
        if let Err(por_que) = mundo.aislamiento.puede(Ia::Claude, Some(1)) {
            println!("no se encierra aquí: {por_que}");
            continue;
        }
        for (plugin, sin_archivos) in [("metodo", false), ("propio", true)] {
            recibido();
            let mensaje = format!("usa Skill {}", json!({"skill": format!("{plugin}:saludar")}));
            let pedido = mundo.pedido(proyecto.path(), &mensaje);
            let (eventos, _) = turno(&motor, Pedido { sin_archivos, ..pedido }, |_| true);
            let dicho = todo_lo_recibido();
            let intentos = mundo.aislamiento.leer(1).unwrap().intentos;
            assert_eq!(eventos.last(), Some(&EventoMotor::Fin), "{nivel:?} {eventos:?}\n{intentos:?}");
            let marca = format!("MARCA_{plugin}");
            assert!(dicho.contains(&marca), "{nivel:?}: no cargó la skill de {plugin}: {eventos:?}");
            assert!(dicho.contains("MARCA_PERSONAL"), "{nivel:?}: perdió las instrucciones de la persona");
            assert_eq!(dicho.contains("MARCA_DEL_PROYECTO"), !sin_archivos, "{nivel:?}");
        }
    }
}

/// Codex se abre con los plugins apagados: sus skills se las da Malacate, y las puede leer.
#[test]
#[ignore = "usa la CLI instalada con un modelo de mentira, y escribe en una carpeta personal desechable"]
fn codex_lee_las_skills_de_sus_plugins() {
    let _turno = de_mentira::TURNO.lock().unwrap_or_else(PoisonError::into_inner);
    for nivel in [Nivel::Protegido, Nivel::Abierto] {
        let mundo = Mundo::nuevo(nivel);
        mundo.poner(
            ".codex/config.toml",
            "model = \"mentira\"\nmodel_provider = \"falso\"\n[model_providers.falso]\nname = \"falso\"\n\
             base_url = \"http://127.0.0.1:11434/v1\"\nwire_api = \"responses\"\n[plugins.\"metodo@dev\"]\nenabled = true\n",
        );
        mundo.poner(".codex/plugins/cache/dev/metodo/1.0.0/skills/saludar/SKILL.md", SKILL);
        mundo.poner(".agents/skills/comun/SKILL.md", &SKILL.replace("saludar", "comun"));
        let agente = "name = \"revisor\"\ndescription = \"MARCA_AGENTE\"\ndeveloper_instructions = \"Revisa.\"\n";
        mundo.poner(".codex/agents/revisor.toml", agente);
        let casa = |r: &str| mundo.casa.join(r);
        let lugares = Lugares {
            claude_json: casa(".claude.json"),
            claude: casa(".claude"),
            codex: casa(".codex"),
            gemini: casa(".gemini"),
            opencode: casa(".config/opencode"),
            copilot: casa(".copilot"),
            agentes: casa(".agents"),
        };
        let permisos = Arc::new(ModuloPermisos::abrir(mundo.base.clone(), Default::default()).unwrap());
        let aislamiento = mundo.aislamiento.clone();
        let suyo =
            ModuloCapacidades::abrir(mundo.base.clone(), permisos, aislamiento, mundo.datos.path(), lugares).unwrap();
        let skills = suyo.skills_de(1, Ia::Codex, Modo::Auto);
        let nombres: Vec<&str> = skills.iter().map(|s| s.nombre.as_str()).collect();
        let dadas: &[&str] = if nivel == Nivel::Abierto { &["metodo:saludar"] } else { &["comun", "metodo:saludar"] };
        assert_eq!(nombres, dadas);

        let archivo = skills.last().unwrap().carpeta.join("SKILL.md");
        let lee = if cfg!(windows) { "Get-Content" } else { "cat" };
        let comando = format!("{lee} \"{}\"", archivo.display());
        let proyecto = proyecto();
        // Según la versión, su consola se llama de una u otra forma.
        let mensaje = ["exec_command", "shell_command"]
            .map(|cual| format!("usa {cual} {}", json!({"cmd": comando, "command": comando})))
            .join("\n");
        let mut pedido = mundo.pedido(proyecto.path(), &mensaje);
        pedido.lecturas = skills.iter().map(|s| s.raiz.clone()).collect();
        pedido.skills = skills;
        recibido();
        let motor = MotorCodex { aislamiento: mundo.aislamiento.clone() };
        let (eventos, _) = turno(&motor, pedido, |_| true);
        let dicho = todo_lo_recibido();
        let intentos = mundo.aislamiento.leer(1).unwrap().intentos;
        assert_eq!(eventos.last(), Some(&EventoMotor::Fin), "{nivel:?} {eventos:?}\n{intentos:?}");
        assert!(dicho.contains("MARCA_SKILL"), "{nivel:?}: no pudo leerla: {eventos:?}");
        assert!(dicho.contains("revisor") && dicho.contains("MARCA_AGENTE"), "{nivel:?}: no ve su agente");
        // La que carga él mismo no se le repite. Encerrado se le da: en Windows no la encuentra.
        assert!(nivel == Nivel::Protegido || dicho.contains("- comun:"), "no cargó la de `~/.agents`");
    }
}
