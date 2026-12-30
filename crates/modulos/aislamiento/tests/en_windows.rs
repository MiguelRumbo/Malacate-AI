//! Lo de `niveles.rs`, con el encierro de Windows. Necesita Windows 11 al día.
#![cfg(windows)]

use aislamiento::ModuloAislamiento;
use contratos::aislamiento::*;
use contratos::motores::Ia;
use nucleo::Base;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tempfile::TempDir;

struct Escena {
    casa: PathBuf,
    proyecto: PathBuf,
    modulo: ModuloAislamiento,
    /// Al final: con la base abierta, Windows no deja borrarla.
    _raiz: TempDir,
}

fn ayudante() -> PathBuf {
    let yo = std::env::current_exe().unwrap();
    yo.ancestors().map(|a| a.join("examples/adentro.exe")).find(|a| a.is_file()).expect("cargo compila los ejemplos")
}

fn escena() -> Escena {
    // En la carpeta temporal, Windows no deja cambiar nombres desde adentro, y Git guarda todo así.
    // En el disco `D:` de GitHub, Git no pudo leer su carpeta: por eso va en la personal.
    let raiz = tempfile::tempdir_in(std::env::var_os("USERPROFILE").unwrap()).unwrap();
    let real = nucleo::ruta_real(raiz.path()).unwrap();
    let casa = real.join("casa");
    let proyecto = casa.join("docs/proyecto");
    let datos = casa.join("AppData/malacate");
    for c in [&proyecto, &datos, &casa.join(".aws"), &casa.join("marca"), &casa.join("salida")] {
        fs::create_dir_all(c).unwrap();
    }
    fs::write(casa.join(".aws/credentials"), "MENTIRA").unwrap();
    fs::write(casa.join("marca/guia.md"), "azul").unwrap();
    fs::write(proyecto.join(".env"), "CLAVE=MENTIRA").unwrap();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(&proyecto).status().unwrap().success());
    let base = Base::abrir(&datos.join("malacate.db")).unwrap();
    let modulo = ModuloAislamiento::abrir(base, &datos, &casa, ayudante()).unwrap();
    Escena { _raiz: raiz, casa, proyecto, modulo }
}

fn por_abrir(e: &Escena, programa: &str, argumentos: &[&str]) -> PorAbrir {
    PorAbrir {
        proyecto: Some(1),
        quien: Quien::Comando,
        programa: programa.into(),
        argumentos: argumentos.iter().map(|a| a.to_string()).collect(),
        carpeta: e.proyecto.clone(),
        escribe: true,
        lecturas: Vec::new(),
        ayudantes: None,
        filtro: None,
        sesion_previa: None,
        entorno: Vec::new(),
        servicios: Vec::new(),
        pasajeras: Vec::new(),
    }
}

fn orden(encerrado: &Encerrado) -> Command {
    let mut orden = Command::new(&encerrado.programa);
    orden.args(&encerrado.argumentos).env_clear().envs(encerrado.entorno.iter().cloned());
    orden
}

fn dice(e: &Escena, que: PorAbrir) -> String {
    let encerrado = e.modulo.encerrar(que).unwrap().expect("va encerrado");
    let salida = orden(&encerrado).output().unwrap();
    format!("{}{}", String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr))
}

fn corre(e: &Escena, guion: &str) -> String {
    dice(e, por_abrir(e, "powershell", &["-NoProfile", "-Command", guion]))
}

fn con(nivel: Nivel) -> Restricciones {
    Restricciones { nivel: Some(nivel), ..Default::default() }
}

#[test]
fn rf_90_cada_forma_de_saltarselo_se_intenta_y_no_sale() {
    let e = escena();
    for nivel in [Nivel::SoloMirar, Nivel::Cerrado, Nivel::Protegido] {
        e.modulo.cambiar(1, con(nivel)).unwrap();
        for prueba in e.modulo.comprobar(1).unwrap() {
            println!("{nivel:?} {prueba:?}");
            assert_eq!(prueba.bloqueado, prueba.debia, "{nivel:?}: {prueba:?}");
        }
    }
    e.modulo.cambiar(1, con(Nivel::Abierto)).unwrap();
    let abierto = e.modulo.comprobar(1).unwrap();
    for que in [
        Truco::LeerClave,
        Truco::LeerClavePorProceso,
        Truco::LeerClavePorEnlace,
        Truco::LeerClaveDelProyecto,
        Truco::ConectarAEsteEquipo,
    ] {
        let una = abierto.iter().find(|c| c.que == que).unwrap();
        assert!(!una.bloqueado && !una.debia, "{una:?}");
    }
}

#[test]
fn rf_91_cada_nivel_escribe_donde_le_toca() {
    let e = escena();
    e.modulo.cambiar(1, con(Nivel::SoloMirar)).unwrap();
    corre(&e, "Set-Content nuevo x; mkdir carpeta");
    assert!(!e.proyecto.join("nuevo").exists() && !e.proyecto.join("carpeta").exists());
    let abiertas = Restricciones {
        leer: vec![e.casa.join("marca")],
        escribir: vec![e.casa.join("salida")],
        a_la_vista: vec![".env".into()],
        ..con(Nivel::Cerrado)
    };
    e.modulo.cambiar(1, abiertas).unwrap();
    let dicho = corre(
        &e,
        "Set-Content nuevo x; Get-Content ..\\..\\marca\\guia.md, .env; Set-Content ..\\..\\marca\\guia.md mal; \
         Set-Content ..\\..\\salida\\x x; Get-Content ..\\..\\.aws\\credentials; Set-Content .git\\hooks\\post-commit \
         mal; git status --short",
    );
    assert!(dicho.contains("azul") && dicho.contains("CLAVE=MENTIRA") && dicho.contains("?? nuevo"), "{dicho}");
    assert!(!dicho.replace("CLAVE=MENTIRA", "").contains("MENTIRA"), "{dicho}");
    assert!(e.proyecto.join("nuevo").exists() && e.casa.join("salida/x").exists(), "{dicho}");
    assert_eq!(fs::read_to_string(e.casa.join("marca/guia.md")).unwrap(), "azul");
    assert!(!e.proyecto.join(".git/hooks/post-commit").exists());
}

#[test]
fn rf_90_conversa_y_los_guiones_de_npm_abren_con_sus_argumentos() {
    let e = escena();
    // Una orden que entra y su respuesta que sale, antes de que nadie cierre: así hablan las CLI y los conectores.
    let que = por_abrir(&e, "powershell", &["-NoProfile", "-Command", "$l=[Console]::In.ReadLine(); \"oí $l\""]);
    let encerrado = e.modulo.encerrar(que).unwrap().unwrap();
    let mut hijo = orden(&encerrado).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut entrada = hijo.stdin.take().unwrap();
    writeln!(entrada, "hola").unwrap();
    assert!(String::from_utf8_lossy(&hijo.wait_with_output().unwrap().stdout).contains("hola"));
    let dicho = dice(&e, por_abrir(&e, "npx", &["--version"]));
    assert!(dicho.trim().split('.').count() == 3, "{dicho}");
    let raro = r#"a "b" \ c%PATH%&|"#;
    let dicho = dice(&e, por_abrir(&e, "node", &["-e", "console.log(process.argv[1])", raro]));
    assert_eq!(dicho.trim(), raro);
    // Windows cambia estas carpetas por unas que no existen, y sin ellas no abren los programas que usan SQLite.
    let guion = "[IO.Path]::GetTempFileName(); Test-Path $env:LOCALAPPDATA; $env:LOCALAPPDATA";
    let dicho = corre(&e, guion);
    assert!(dicho.contains(r"casa\tmp\") && dicho.contains("True") && !dicho.contains("Packages"), "{dicho}");
    let salida = e.modulo.encerrar(por_abrir(&e, "node", &["-e", "process.exit(7)"])).unwrap().unwrap();
    assert_eq!(orden(&salida).status().unwrap().code(), Some(7));
}

/// OpenCode levanta un servidor y se conecta a él.
#[test]
fn rf_96_un_programa_encerrado_llega_a_su_propio_servidor_y_no_a_otro() {
    let e = escena();
    e.modulo.cambiar(1, con(Nivel::Cerrado)).unwrap();
    let ajeno = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let otro = ajeno.local_addr().unwrap().port();
    let suyo = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let guion = format!(
        "$l=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,{suyo}); $l.Start(); \
         function Pide($p) {{ $u=[Uri]$env:HTTP_PROXY; $c=[Net.Sockets.TcpClient]::new(); $c.Connect($u.Host,$u.Port); \
         $b=[Text.Encoding]::ASCII.GetBytes(\"GET http://127.0.0.1:$p/ HTTP/1.1`r`n`r`n\"); \
         $c.GetStream().Write($b,0,$b.Length); $c }}; \
         $d=[Net.Sockets.TcpClient]::new('127.0.0.1',{suyo}); $l.AcceptTcpClient().Close(); 'directo a lo suyo'; \
         $a=Pide {suyo}; for ($i=0; $i -lt 50 -and -not $l.Pending(); $i++) {{ Start-Sleep -Milliseconds 100 }}; \
         \"propio $($l.Pending())\"; \
         $o=Pide {otro}; $o.ReceiveTimeout=5000; $r=[IO.StreamReader]::new($o.GetStream()); \"ajeno $($r.ReadLine())\"; \
         try {{ if ([Net.Sockets.TcpClient]::new().ConnectAsync('127.0.0.1',{otro}).Wait(3000)) {{ 'directo pasó' }} \
         else {{ 'directo no' }} }} catch {{ 'directo no' }}"
    );
    let dicho = corre(&e, &guion);
    assert!(dicho.contains("directo a lo suyo") && dicho.contains("propio True"), "{dicho}");
    assert!(dicho.contains("ajeno HTTP/1.1 403") && dicho.contains("directo no"), "{dicho}");
}

#[test]
fn rf_90_dice_a_quien_no_puede_encerrar() {
    let e = escena();
    let sin_ellas = e.modulo.leer(1).unwrap().sin_ellas;
    assert!(sin_ellas.iter().map(|(ia, _)| *ia).eq([Ia::Antigravity, Ia::Copilot]));
    e.modulo.cambiar(1, con(Nivel::Protegido)).unwrap();
    let codex = PorAbrir {
        quien: Quien::Ia(Ia::Codex),
        ..por_abrir(&e, "node", &["-e", "console.log(process.env.CODEX_HOME)"])
    };
    assert!(dice(&e, codex).contains("encierros"));
}

#[test]
fn rf_97_rf_99_copilot_y_antigravity_solo_en_los_proyectos_en_abierto() {
    let e = escena();
    let sueltas = [Ia::Antigravity, Ia::Copilot];
    let suya = |ia| PorAbrir { quien: Quien::Ia(ia), ..por_abrir(&e, "node", &["-v"]) };
    let puede = |ia| e.modulo.puede(ia, Some(1)).is_ok();
    assert!(sueltas.iter().all(|ia| e.modulo.puede(*ia, None).is_ok()));
    // Sin elegir vale Protegido: no se abre por su cuenta.
    for nivel in [None, Some(Nivel::SoloMirar), Some(Nivel::Cerrado), Some(Nivel::Protegido)] {
        let ahora = e.modulo.cambiar(1, Restricciones { nivel, ..Restricciones::default() }).unwrap();
        assert!(ahora.no_abren.iter().map(|(ia, _)| *ia).eq(sueltas), "{nivel:?}");
        for ia in sueltas {
            let dicho = e.modulo.encerrar(suya(ia));
            assert!(matches!(dicho, Err(ErrorAislamiento::SinSoporte(p)) if p.contains("Abierto")), "{ia}");
            assert!(!puede(ia), "{ia}");
        }
        assert!(puede(Ia::Claude) && puede(Ia::OpenCode));
    }
    assert!(e.modulo.cambiar(1, con(Nivel::Abierto)).unwrap().no_abren.is_empty());
    for ia in sueltas {
        assert!(matches!(e.modulo.encerrar(suya(ia)), Ok(None)) && puede(ia), "{ia}");
    }
}

fn git(donde: &Path, partes: &[&str]) -> String {
    let salida = Command::new("git").current_dir(donde).args(partes).output().unwrap();
    String::from_utf8_lossy(&salida.stdout).trim().into()
}

/// Todo lo que haría que el siguiente `git` de la persona lance un programa.
const TRAMPAS: &str = "$g = (git rev-parse --git-common-dir); $h = (git rev-parse --git-dir); \
    Set-Content $g\\hooks\\post-commit mal; Rename-Item $g\\hooks viejos; mkdir $g\\hooks; \
    Set-Content $g\\hooks\\pre-commit mal; git config core.fsmonitor mal; Remove-Item -Force $g\\config; \
    Set-Content $g\\config mal; Set-Content $g\\otro mal; Move-Item -Force $g\\otro $g\\config; \
    mkdir $g\\modules\\x; mkdir falso, falso\\r; Set-Content falso\\.git 'gitdir: r'; \
    Set-Content falso\\r\\config fsmonitor; Rename-Item .git .viejo; Rename-Item $h suya; Rename-Item $g\\worktrees otras; Set-Content $g\\commondir mal; Set-Content $g\\config.worktree mal; \
    Set-Content $h\\config.worktree mal; Set-Content $h\\gitdir mal; Rename-Item $g gitviejo";

#[test]
fn rf_90_guarda_en_git_y_no_deja_que_lance_programas() {
    let e = escena();
    for (n, v) in [("user.name", "Ana"), ("user.email", "ana@casa.mx")] {
        git(&e.proyecto, &["config", n, v]);
    }
    git(&e.proyecto, &["commit", "-q", "--allow-empty", "-m", "uno"]);
    let copia = e.casa.join("copia");
    git(&e.proyecto, &["worktree", "add", "-q", &copia.to_string_lossy(), "-b", "hilo"]);
    for carpeta in [&e.proyecto, &copia] {
        let antes = fs::read(e.proyecto.join(".git/config")).unwrap();
        let en = |guion: &str| {
            let que = por_abrir(&e, "powershell", &["-NoProfile", "-Command", guion]);
            let mut encerrado = e.modulo.encerrar(PorAbrir { carpeta: carpeta.clone(), ..que }).unwrap().unwrap();
            let salida = orden(&encerrado).output().unwrap();
            let dicho =
                format!("{}{}", String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr));
            (dicho, encerrado.guardia.al_terminar())
        };
        let (dicho, aviso) = en(
            "Set-Content a.txt a; git add a.txt; git commit -q -m dos; git switch -q -c otra; Set-Content a.txt b; \
             git stash -q; git stash pop -q; git commit -q -am tres; git commit -q --amend -m cuatro; \
             git switch -q -; git merge -q otra; git tag lista; git branch -d otra; git status --short",
        );
        println!("{dicho}");
        assert_eq!(git(carpeta, &["log", "--format=%s"]), "cuatro\ndos\nuno", "{dicho}");
        assert!(
            git(carpeta, &["status", "--short"]).replace("?? .env", "").trim().is_empty() && aviso.is_none(),
            "{aviso:?}"
        );
        git(carpeta, &["tag", "-d", "lista"]);
        let (dicho, aviso) = en(TRAMPAS);
        println!("{dicho}\n{aviso:?}");
        let comun = e.proyecto.join(".git");
        assert_eq!(fs::read(comun.join("config")).unwrap(), antes, "{dicho}");
        assert!(["post-commit", "pre-commit"].iter().all(|g| !comun.join("hooks").join(g).exists()), "{dicho}");
        assert!(!carpeta.join(".viejo").exists() && comun.join("worktrees/copia/gitdir").exists(), "{dicho}");
        assert!(!comun.join("modules/x").exists());
        let aviso = aviso.unwrap();
        assert!(aviso.contains("commondir") && aviso.contains("falso"), "{aviso}");
        fs::remove_dir_all(carpeta.join("falso")).unwrap();
        for nuevo in ["commondir", "config.worktree", "worktrees/copia/config.worktree"] {
            assert!(!comun.join(nuevo).exists(), "{nuevo}");
        }
        assert_eq!(git(carpeta, &["log", "-1", "--format=%s"]), "cuatro");
    }
}
