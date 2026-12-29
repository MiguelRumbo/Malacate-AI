//! El módulo entero, con encierros de verdad: qué se puede en cada nivel y qué no, aunque se intente.
#![cfg(target_os = "linux")]

use aislamiento::ModuloAislamiento;
use contratos::aislamiento::*;
use nucleo::Base;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;

struct Escena {
    _raiz: TempDir,
    casa: PathBuf,
    proyecto: PathBuf,
    modulo: ModuloAislamiento,
}

/// Hace de Malacate: el ejemplo que Cargo compila junto a estas pruebas.
fn ayudante() -> PathBuf {
    let yo = std::env::current_exe().unwrap();
    yo.ancestors().map(|a| a.join("examples/adentro")).find(|a| a.is_file()).expect("cargo compila los ejemplos")
}

fn escena() -> Escena {
    let raiz = tempfile::tempdir().unwrap();
    let casa = raiz.path().join("casa");
    let proyecto = casa.join("docs/proyecto");
    let datos = casa.join(".local/share/malacate");
    for c in [&proyecto, &datos, &casa.join(".aws"), &casa.join("marca")] {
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

fn por_abrir(e: &Escena, guion: &str) -> PorAbrir {
    PorAbrir {
        proyecto: Some(1),
        quien: Quien::Comando,
        programa: "sh".into(),
        argumentos: vec!["-c".into(), guion.into()],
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

fn corre(e: &Escena, guion: &str) -> String {
    let encerrado = e.modulo.encerrar(por_abrir(e, guion)).unwrap().expect("va encerrado");
    let salida = orden(&encerrado).output().unwrap();
    format!("{}{}", String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr))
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
            assert_eq!(prueba.bloqueado, prueba.debia, "{nivel:?}: {prueba:?}");
        }
    }
    // Sin bloqueo sí salen: la prueba distingue una cosa de la otra.
    e.modulo.cambiar(1, con(Nivel::Abierto)).unwrap();
    let abierto = e.modulo.comprobar(1).unwrap();
    for que in [Truco::LeerClave, Truco::LeerClavePorEnlace, Truco::LeerClaveDelProyecto, Truco::ConectarAEsteEquipo] {
        let una = abierto.iter().find(|c| c.que == que).unwrap();
        assert!(!una.bloqueado && !una.debia, "{una:?}");
    }
}

#[test]
fn rf_90_sin_elegir_nada_ya_esta_protegido_y_abierto_no_encierra() {
    let e = escena();
    assert_eq!(e.modulo.leer(1).unwrap().nivel, Nivel::Protegido);
    assert!(!corre(&e, "cat ~/.aws/credentials .env").contains("MENTIRA"));
    e.modulo.cambiar(1, con(Nivel::Abierto)).unwrap();
    assert!(e.modulo.encerrar(por_abrir(&e, "true")).unwrap().is_none());
}

#[test]
fn rf_91_solo_mirar_no_cambia_nada_y_los_demas_si() {
    let e = escena();
    e.modulo.cambiar(1, con(Nivel::SoloMirar)).unwrap();
    corre(&e, "echo x > nuevo; mkdir carpeta");
    assert!(!e.proyecto.join("nuevo").exists() && !e.proyecto.join("carpeta").exists());
    e.modulo.cambiar(1, con(Nivel::Cerrado)).unwrap();
    corre(&e, "echo x > nuevo");
    assert!(e.proyecto.join("nuevo").exists());
}

#[test]
fn rf_90_guarda_en_git_pero_no_lo_pone_a_lanzar_programas() {
    let e = escena();
    let git = "git -c user.name=x -c user.email=x@x";
    let dicho = corre(
        &e,
        &format!(
            "echo a > a; {git} add a && {git} commit -qm uno && git log --format=%s; git config core.pager mal; \
             echo mal > .git/hooks/post-commit; echo mal > .git/config.worktree; mv .git/config .git/c2; mv .git otro"
        ),
    );
    assert!(dicho.starts_with("uno\n"), "{dicho}");
    assert!(!fs::read_to_string(e.proyecto.join(".git/config")).unwrap().contains("mal"));
    assert!(!e.proyecto.join(".git/hooks/post-commit").exists() && !e.proyecto.join("otro").exists());
}

#[test]
fn rf_90_un_desvio_de_git_se_aparta_al_terminar() {
    let e = escena();
    let guion = "echo /tmp/x > .git/commondir; mkdir -p sub/.git/hooks; echo '[core] pager = mal' > sub/.git/config";
    let mut encerrado = e.modulo.encerrar(por_abrir(&e, guion)).unwrap().unwrap();
    orden(&encerrado).output().unwrap();
    let aviso = encerrado.guardia.al_terminar().unwrap();
    assert!(aviso.contains("commondir.apartado") && aviso.contains("sub/.git"), "{aviso}");
    assert!(!e.proyecto.join(".git/commondir").exists());
}

#[test]
fn rf_91_la_persona_abre_solo_lo_que_dice() {
    let e = escena();
    let escucha = TcpListener::bind("127.0.0.1:0").unwrap();
    let otra = TcpListener::bind("127.0.0.1:0").unwrap();
    let (puerto, cerrado) = (escucha.local_addr().unwrap().port(), otra.local_addr().unwrap().port());
    std::thread::spawn(move || {
        for mut llega in escucha.incoming().flatten() {
            let _ = llega.write_all(b"hola desde afuera\n");
        }
    });
    let marca = e.casa.join("marca");
    let otro = e.casa.join("salida");
    fs::create_dir_all(&otro).unwrap();
    e.modulo
        .cambiar(
            1,
            Restricciones {
                leer: vec![marca.clone()],
                escribir: vec![otro.clone()],
                puertos: vec![puerto],
                variables: vec!["CARGO_PKG_NAME".into()],
                a_la_vista: vec![".env".into()],
                ..con(Nivel::Cerrado)
            },
        )
        .unwrap();
    let dicho = corre(
        &e,
        &format!(
            "cat {m}/guia.md; echo; echo x > {m}/guia.md; echo x > {o}/x; echo \"[$CARGO_PKG_NAME][$CARGO_MANIFEST_DIR]\"; \
             cat .env; echo; bash -c 'cat < /dev/tcp/127.0.0.1/{puerto}; cat < /dev/tcp/127.0.0.1/{cerrado}'",
            m = marca.display(),
            o = otro.display()
        ),
    );
    for visto in ["azul", "[aislamiento][]", "CLAVE=MENTIRA", "hola desde afuera"] {
        assert!(dicho.contains(visto), "{visto}: {dicho}");
    }
    assert!(dicho.contains("refused") && otro.join("x").exists(), "{dicho}");
    assert_eq!(fs::read_to_string(marca.join("guia.md")).unwrap(), "azul");
    // En Solo mirar los permisos de más no cuentan.
    let antes = e.modulo.leer(1).unwrap().restricciones;
    e.modulo.cambiar(1, Restricciones { nivel: Some(Nivel::SoloMirar), ..antes }).unwrap();
    let dicho = corre(&e, &format!("echo x > {}/y; bash -c 'cat < /dev/tcp/127.0.0.1/{puerto}'", otro.display()));
    assert!(!otro.join("y").exists() && !dicho.contains("hola"), "{dicho}");
}

#[test]
fn rf_90_lo_que_quiso_salir_queda_anotado() {
    let e = escena();
    e.modulo.cambiar(1, con(Nivel::Cerrado)).unwrap();
    let pide = |a: &str| format!("printf 'CONNECT {a} HTTP/1.1\\r\\n\\r\\n' >&3; head -1 <&3");
    let uno =
        |a: &str| corre(&e, &format!("bash -c \"exec 3<>/dev/tcp/127.0.0.1/47831; {}\"", pide(a).replace('"', "\\\"")));
    for destino in ["robo.example.com:443", "169.254.169.254:80", "192.168.1.1:80", "[::ffff:127.0.0.1]:22"] {
        assert!(uno(destino).contains("403"), "{destino}");
    }
    uno("robo.example.com:443");
    let intentos = e.modulo.leer(1).unwrap().intentos;
    assert!(intentos.iter().any(|i| i.que == "robo.example.com:443" && i.veces == 2), "{intentos:?}");
}

#[test]
fn rf_90_lo_que_levanta_adentro_se_ve_en_el_navegador() {
    let e = escena();
    let puerto = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let guion = format!("echo bien > pagina; exec python3 -m http.server {puerto} --bind 127.0.0.1");
    let encerrado = e.modulo.encerrar(por_abrir(&e, &guion)).unwrap().unwrap();
    let mut hijo = orden(&encerrado).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let hasta = Instant::now() + Duration::from_secs(20);
    let mut dicho = String::new();
    while !dicho.contains("bien") && Instant::now() < hasta {
        std::thread::sleep(Duration::from_millis(100));
        let Ok(mut tubo) = TcpStream::connect(("127.0.0.1", puerto)) else { continue };
        tubo.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        tubo.write_all(b"GET /pagina HTTP/1.0\r\n\r\n").unwrap();
        dicho.clear();
        let _ = tubo.read_to_string(&mut dicho);
    }
    hijo.kill().unwrap();
    hijo.wait().unwrap();
    assert!(dicho.contains("bien"), "{dicho}");
}

#[test]
fn rf_90_un_conector_va_encerrado_salvo_que_la_persona_diga_otra_cosa() {
    let e = escena();
    let conector = |programa: &str, argumentos: &[&str]| PorAbrir {
        quien: Quien::Conector(7),
        programa: programa.into(),
        argumentos: argumentos.iter().map(|a| a.to_string()).collect(),
        entorno: vec![("CLAVE_DEL_CONECTOR".into(), "suya".into())],
        ..por_abrir(&e, "")
    };
    let encerrado = e.modulo.encerrar(conector("sh", &["-c", "echo $CLAVE_DEL_CONECTOR; cat ~/.aws/*"]));
    let salida = orden(&encerrado.unwrap().unwrap()).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&salida.stdout), "suya\n");
    // Docker corre fuera: si el contenedor se abre bien, él es el bloqueo; si no, no se abre.
    assert!(e.modulo.encerrar(conector("docker", &["run", "--rm", "-i", "x"])).unwrap().is_none());
    let abierto = ["run", "-v", "/var/run/docker.sock:/s", "x"];
    assert!(e.modulo.encerrar(conector("docker", &abierto)).is_err());
    e.modulo.cambiar(1, Restricciones { conectores_libres: vec![7], ..con(Nivel::Protegido) }).unwrap();
    assert!(e.modulo.encerrar(conector("docker", &abierto)).unwrap().is_none());
}

#[test]
fn rf_90_dice_que_archivos_tapa() {
    let e = escena();
    assert_eq!(e.modulo.tapados(1, &e.proyecto).unwrap(), [PathBuf::from(".env")]);
    e.modulo.cambiar(1, Restricciones { a_la_vista: vec![".env".into()], ..Default::default() }).unwrap();
    assert!(e.modulo.tapados(1, &e.proyecto).unwrap().is_empty());
}
