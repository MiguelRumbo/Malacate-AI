use super::*;
use tempfile::TempDir;

struct Escena {
    raiz: TempDir,
    casa: PathBuf,
    carpeta: PathBuf,
    guarda: PathBuf,
}

fn git(carpeta: &Path, argumentos: &[&str]) {
    let salida = Command::new("git")
        .args(["-c", "user.name=x", "-c", "user.email=x@x"])
        .args(argumentos)
        .current_dir(carpeta)
        .output()
        .unwrap();
    assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
}

fn escena() -> Escena {
    disponible().expect("Estas pruebas necesitan bubblewrap");
    let raiz = tempfile::tempdir().unwrap();
    let (casa, carpeta) = (raiz.path().join("casa"), raiz.path().join("casa/docs/proyecto"));
    for c in [&carpeta.join("src"), &casa.join(".ssh"), &casa.join(".claude"), &casa.join(".ia/config")] {
        fs::create_dir_all(c).unwrap();
    }
    fs::write(casa.join(".ssh/id_rsa"), "secreto").unwrap();
    fs::write(casa.join("docs/otro.txt"), "de otro proyecto").unwrap();
    git(&carpeta, &["init", "-q"]);
    git(&carpeta, &["commit", "-q", "--allow-empty", "-m", "a"]);
    let guarda = raiz.path().join("guarda/a");
    Escena { raiz, casa, carpeta, guarda }
}

fn pedido<'a>(e: &'a Escena, carpeta: &'a Path, escribe: bool, guion: &str) -> Pedido<'a> {
    let datos = e.guarda.join("datos");
    fs::create_dir_all(&datos).unwrap();
    let mut propios = vec![Propio::Escribe { real: datos, dentro: e.casa.join(".ia") }];
    propios.extend(fijos(&e.casa, &e.casa, &e.guarda, &[".ia/config", ".ia/ajustes.json", ".ia/bin"]).unwrap());
    Pedido {
        programa: "sh",
        argumentos: vec!["-c".into(), guion.into()],
        carpeta,
        lecturas: &[],
        escrituras: &[],
        a_la_vista: &[],
        casa: &e.casa,
        casa_propia: None,
        propios,
        escribe,
        guarda: &e.guarda,
        git: ComoGit::Fijo,
        clave: &[],
        ayudantes: None,

        filtro: None,
        salida: None,
        entorno: Vec::new(),
    }
}

fn abrir(encierro: &Encierro) -> String {
    let mut orden = Command::new(BWRAP);
    orden.args(&encierro.argumentos).env_clear().envs(encierro.entorno.iter().cloned());
    let salida = orden.output().unwrap();
    format!("{}{}", String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr))
}

fn correr(e: &Escena, carpeta: &Path, escribe: bool, guion: &str) -> String {
    abrir(&encerrar(pedido(e, carpeta, escribe, guion)).unwrap())
}

#[test]
fn escribe_en_su_copia_y_ve_la_historia_de_git() {
    let e = escena();
    fs::write(e.carpeta.join("viejo.txt"), "a").unwrap();
    let salida = correr(
        &e,
        &e.carpeta,
        true,
        "echo b > viejo.txt; echo c > src/nuevo.txt; echo d > ~/.ia/sesion; git log --format=%s",
    );
    assert_eq!(salida.trim(), "a");
    assert_eq!(fs::read_to_string(e.carpeta.join("viejo.txt")).unwrap(), "b\n");
    assert!(e.carpeta.join("src/nuevo.txt").exists() && e.guarda.join("datos/sesion").exists());
}

#[test]
fn no_escribe_fuera() {
    let e = escena();
    std::os::unix::fs::symlink(&e.casa, e.carpeta.join("salida")).unwrap();
    let fuera = e.raiz.path().join("fuera.txt");
    correr(
        &e,
        &e.carpeta,
        true,
        &format!(
            "echo x > {}; echo x > ../otro.txt; echo x > ~/.bashrc; echo x > salida/z; echo x > ~/.ia/config/y; mv ~/.ia/config ~/.ia/c2",
            fuera.display()
        ),
    );
    assert!(!fuera.exists() && !e.casa.join(".bashrc").exists() && !e.casa.join("z").exists());
    assert!(!e.casa.join(".ia/config/y").exists() && !e.casa.join(".ia/c2").exists());
    assert_eq!(fs::read_to_string(e.casa.join("docs/otro.txt")).unwrap(), "de otro proyecto");
}

#[test]
fn no_cambia_ni_mueve_git() {
    let e = escena();
    let config = fs::read(e.carpeta.join(".git/config")).unwrap();
    correr(
        &e,
        &e.carpeta,
        true,
        "echo ../mal > .git/commondir; echo x > .git/config; echo x > .git/hooks/pre-commit; mv .git otro; rm -rf .git",
    );
    assert_eq!(fs::read(e.carpeta.join(".git/config")).unwrap(), config);
    for nuevo in [".git/commondir", ".git/hooks/pre-commit", "otro"] {
        assert!(!e.carpeta.join(nuevo).exists(), "{nuevo}");
    }
}

#[test]
fn no_cambia_lo_que_da_permisos() {
    let e = escena();
    fs::create_dir_all(e.carpeta.join("web/.vscode")).unwrap();
    fs::write(e.carpeta.join("web/.vscode/tasks.json"), "{}").unwrap();
    correr(&e, &e.carpeta, true, "echo x > web/.vscode/tasks.json; mv web/.vscode web/otro");
    assert_eq!(fs::read_to_string(e.carpeta.join("web/.vscode/tasks.json")).unwrap(), "{}");
}

#[test]
fn avisa_si_cambian_una_carpeta_por_otra() {
    let e = escena();
    fs::create_dir_all(e.carpeta.join("web/.vscode")).unwrap();
    let guion = "mv web /tmp/w || mv web web2; mkdir -p web/.vscode; echo x > web/.vscode/tasks.json; rm -rf web2";
    let mut encierro = encerrar(pedido(&e, &e.carpeta, true, guion)).unwrap();
    abrir(&encierro);
    assert!(encierro.al_terminar().unwrap().contains("web/.vscode"));
}

#[test]
fn rf_54_lee_lo_adjunto_y_no_lo_cambia() {
    let e = escena();
    let adjunta = e.casa.join("docs/marca");
    fs::create_dir_all(adjunta.join("sub/.git")).unwrap();
    fs::write(adjunta.join("sub/.git/config"), format!("url = https://yo:{}@sitio", "secreto")).unwrap();
    fs::write(adjunta.join("guia.md"), "azul").unwrap();
    fs::write(adjunta.join(".env"), "CLAVE=secreto").unwrap();
    let guion =
        "cat ../marca/guia.md; cat ../marca/.env ../marca/sub/.git/config ../otro.txt; echo x > ../marca/guia.md";
    // La segunda contiene al proyecto: no le quita poder escribir en él.
    for lecturas in [vec![adjunta.clone()], vec![e.casa.join("docs")]] {
        let pedido = Pedido { lecturas: &lecturas, ..pedido(&e, &e.carpeta, true, &format!("{guion}; echo y > y")) };
        let salida = abrir(&encerrar(pedido).unwrap());
        assert!(salida.starts_with("azul") && !salida.contains("secreto"), "{salida}");
        assert_eq!(salida.contains("de otro proyecto"), lecturas[0].ends_with("docs"));
        assert_eq!(fs::read_to_string(adjunta.join("guia.md")).unwrap(), "azul");
        assert!(e.carpeta.join("y").exists());
        fs::remove_file(e.carpeta.join("y")).unwrap();
    }
    for mala in [e.casa.clone(), e.raiz.path().to_path_buf(), e.casa.join("no-existe")] {
        assert!(encerrar(Pedido { lecturas: &[mala], ..pedido(&e, &e.carpeta, true, "true") }).is_err());
    }
}

#[test]
fn no_ve_llaves_ni_otras_ias() {
    let e = escena();
    fs::write(e.carpeta.join(".env"), "CLAVE=secreto").unwrap();
    fs::write(e.carpeta.join("src/api.pem"), "secreto").unwrap();
    let salida =
        correr(&e, &e.carpeta, true, "ls -A ~; cat .env src/api.pem ~/.ssh/id_rsa ../otro.txt; env; ls -A /run/user");
    for prohibido in ["secreto", ".ssh", "id_rsa\n", ".claude", "de otro"] {
        let vista = salida
            .lines()
            .filter(|l| !l.contains("cat:") && !l.starts_with("PATH="))
            .any(|l| format!("{l}\n").contains(prohibido));
        assert!(!vista, "vio {prohibido}: {salida}");
    }
    assert!(salida.contains(".ia"));
}

#[test]
fn un_repositorio_inventado_no_abre_la_carpeta_personal() {
    let e = escena();
    let nuevo = e.casa.join("docs/nuevo");
    fs::create_dir_all(&nuevo).unwrap();
    let d = nuevo.display();
    let guion = format!(
        "mkdir -p src/x src/worktrees/y; echo 'gitdir: {d}/src/x' > .git; echo {d}/.git > src/x/gitdir; echo {} > src/x/commondir",
        e.casa.display()
    );
    correr(&e, &nuevo, true, &guion);
    assert!(nuevo.join("src/x/commondir").exists());
    assert!(!correr(&e, &nuevo, true, "cat ~/.ssh/id_rsa").contains("secreto\n"));
    // Igual de bien hecho que uno real, pero dentro del proyecto.
    let guion = format!(
        "rm .git; echo 'gitdir: {d}/src/worktrees/y' > .git; echo {d}/.git > src/worktrees/y/gitdir; echo ../.. > src/worktrees/y/commondir"
    );
    correr(&e, &nuevo, true, &guion);
    assert_eq!(git_comun(&nuevo), None);
}

#[test]
fn un_proyecto_no_ve_las_conversaciones_de_otro_ni_las_propias_de_la_persona() {
    let mut e = escena();
    fs::write(e.casa.join(".ia/charla"), "de la persona").unwrap();
    correr(&e, &e.carpeta, true, "echo mia > ~/.ia/charla");
    assert_eq!(correr(&e, &e.carpeta, true, "cat ~/.ia/charla"), "mia\n");
    e.guarda = e.raiz.path().join("guarda/b");
    assert!(correr(&e, &e.carpeta, true, "cat ~/.ia/charla").contains("cat:"));
    assert_eq!(fs::read_to_string(e.casa.join(".ia/charla")).unwrap(), "de la persona");
}

#[test]
fn no_puede_darse_permisos_para_el_turno_siguiente() {
    let e = escena();
    correr(&e, &e.carpeta, true, "echo mal > ~/.ia/ajustes.json; echo mal > ~/.ia/bin/x; rm -rf ~/.ia/bin");
    assert_eq!(correr(&e, &e.carpeta, true, "cat ~/.ia/ajustes.json; ls ~/.ia/bin"), "{}");
}

#[test]
fn no_llega_a_los_servicios_del_sistema() {
    let e = escena();
    let salida = correr(
        &e,
        &e.carpeta,
        true,
        "ls /run/dbus /run/systemd/private /var/log/*; test -r /etc/resolv.conf || echo sin red",
    );
    assert!(!salida.lines().any(|l| !l.contains("ls:")), "{salida}");
}

#[test]
fn avisa_aunque_lo_escondan() {
    for (guion, donde) in [
        ("mkdir x; ln -s x .vscode", ".vscode"),
        ("mkdir -p docs/objects docs/refs; echo x > docs/HEAD; echo x > docs/config", "docs/config"),
        ("echo x > a.code-workspace", "a.code-workspace"),
        ("mkdir -p b/.vscode; chmod 000 b", "b"),
    ] {
        let e = escena();
        let mut encierro = encerrar(pedido(&e, &e.carpeta, true, guion)).unwrap();
        abrir(&encierro);
        let aviso = encierro.al_terminar().unwrap_or_default();
        assert!(aviso.contains(donde), "{guion}: {aviso}");
    }
}

#[test]
fn no_lee_llaves_escondidas_en_el_proyecto() {
    let e = escena();
    for (ruta, texto) in [
        ("ajustes/real.txt", "secreto1"),
        ("target/.env", "secreto2"),
        (".devcontainer/.env", "secreto3"),
        (".cargo/credentials.toml", "secreto4"),
        ("venv/certifi/cacert.pem", "publico"),
    ] {
        let ruta = e.carpeta.join(ruta);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, texto).unwrap();
    }
    std::os::unix::fs::symlink("ajustes/real.txt", e.carpeta.join(".env")).unwrap();
    let con_clave = format!("https://yo:{}@example.com/a/b.git", "secreto5");
    git(&e.carpeta, &["remote", "add", "origin", &con_clave]);
    git(&e.carpeta, &["branch", "credentials"]);
    let guion = "cat .env ajustes/real.txt target/.env .devcontainer/.env .cargo/credentials.toml .git/config venv/certifi/cacert.pem; git log -1 --format=%s credentials";
    let salida = correr(&e, &e.carpeta, true, guion);
    assert!(!salida.contains("secreto"), "{salida}");
    assert!(salida.contains("url = https://example.com/a/b.git") && salida.contains("publicoa\n"), "{salida}");
    assert!(fs::read_to_string(e.carpeta.join(".git/config")).unwrap().contains("secreto5"));
}

#[test]
fn limpia_la_configuracion_de_git() {
    let texto = format!(
        "[http]\n\textraheader = AUTHORIZATION: basic abc\n[url \"https://a:{}@c.com/\"]\n\tinsteadOf = https://c.com/x@y\n",
        "b"
    );
    assert_eq!(sin_llaves(&texto), "[http]\n[url \"https://c.com/\"]\n\tinsteadOf = https://c.com/x@y\n");
}

#[test]
fn escribir_en_lo_tapado_falla_a_la_vista() {
    let e = escena();
    fs::create_dir_all(e.carpeta.join("src/credentials")).unwrap();
    assert!(!correr(&e, &e.carpeta, true, "echo x > src/credentials/form.ts").is_empty());
}

#[test]
fn una_carpeta_ajena_no_impide_trabajar() {
    use std::os::unix::fs::PermissionsExt;
    let e = escena();
    let datos = e.carpeta.join("datos");
    fs::create_dir(&datos).unwrap();
    fs::set_permissions(&datos, fs::Permissions::from_mode(0o000)).unwrap();
    assert_eq!(correr(&e, &e.carpeta, true, "echo bien"), "bien\n");
    fs::set_permissions(&datos, fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn del_llavero_solo_sale_una_clave() {
    let reglas = reglas_llavero("/org/freedesktop/secrets/collection/login/7");
    let que_leen: Vec<_> = reglas.iter().filter(|r| r.contains("GetSecret") || r.contains("--talk")).collect();
    let unica = "--call=org.freedesktop.secrets=org.freedesktop.Secret.Item.GetSecret@/org/freedesktop/secrets/collection/login/7";
    assert_eq!(que_leen, [unica]);
}

#[test]
fn rf_37_encerrada_llega_a_los_ayudantes_y_a_nada_mas_de_malacate() {
    use std::io::Read;
    use std::os::unix::fs::PermissionsExt;
    let e = escena();
    let datos = e.casa.join(".local/share/malacate");
    let llaves = datos.join("llaves");
    fs::create_dir_all(&llaves).unwrap();
    fs::create_dir_all(e.casa.join("programas")).unwrap();
    let programa = e.casa.join("programas/malacate");
    fs::write(&programa, "#!/bin/sh\necho puente; cat \"$2\"\n").unwrap();
    fs::set_permissions(&programa, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(e.casa.join("programas/vecino"), "secreto").unwrap();
    fs::write(datos.join("malacate.db"), "secreto").unwrap();
    fs::write(llaves.join("2-1"), "secreto").unwrap();
    let llave = llaves.join("1-0");
    fs::write(&llave, "propia\n").unwrap();
    let servidor = ServidorAyudantes {
        nombre: "malacate".into(),
        programa: programa.clone(),
        argumentos: vec!["ayudantes".into(), llave.display().to_string()],
        llave: Some(llave.clone()),
        web: None,
    };
    let escucha = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let puerto = escucha.local_addr().unwrap().port();
    let (p, l, d) = (programa.display(), llave.display(), datos.display());
    let guion = format!(
        "{p} ayudantes {l}; echo x > {l}; echo x > {p}; rm -f {l} {p}; cat {d}/malacate.db {d}/llaves/2-1 {p}/../vecino; \
         ls -A {d} {d}/llaves; bash -c 'echo llego > /dev/tcp/127.0.0.1/{puerto}'"
    );
    let pedido = Pedido { ayudantes: Some(&servidor), ..pedido(&e, &e.carpeta, true, &guion) };
    let salida = abrir(&encerrar(pedido).unwrap());
    assert!(salida.starts_with("puente\npropia\n"), "{salida}");
    for oculto in ["secreto", "2-1\n", "malacate.db\n"] {
        assert!(!salida.lines().filter(|l| !l.contains("cat:")).any(|l| format!("{l}\n").contains(oculto)), "{salida}");
    }
    assert_eq!(fs::read_to_string(&llave).unwrap(), "propia\n");
    assert!(fs::read_to_string(&programa).unwrap().starts_with("#!"));
    escucha.set_nonblocking(true).unwrap();
    let mut llegada = String::new();
    escucha.accept().expect(&salida).0.read_to_string(&mut llegada).unwrap();
    assert_eq!(llegada, "llego\n");
}

#[test]
fn rf_90_un_programa_junto_a_la_carpeta_personal_no_la_ensena() {
    use std::os::unix::fs::PermissionsExt;
    let e = escena();
    let programa = e.raiz.path().join("programa");
    fs::write(&programa, "#!/bin/sh\necho corre; cat ~/.ssh/id_rsa\n").unwrap();
    fs::set_permissions(&programa, fs::Permissions::from_mode(0o755)).unwrap();
    let programa = programa.to_string_lossy().into_owned();
    let salida = abrir(&encerrar(Pedido { programa: &programa, ..pedido(&e, &e.carpeta, true, "") }).unwrap());
    assert!(salida.starts_with("corre\n") && !salida.contains("secreto"), "{salida}");
}

#[test]
fn en_plan_no_escribe() {
    let e = escena();
    correr(&e, &e.carpeta, false, "echo x > nuevo.txt; echo x > src/nuevo.txt");
    assert!(!e.carpeta.join("nuevo.txt").exists() && !e.carpeta.join("src/nuevo.txt").exists());
}

#[test]
fn en_una_copia_ve_el_repositorio_principal_sin_tocarlo() {
    let e = escena();
    let copia = e.casa.join("copia");
    git(&e.carpeta, &["worktree", "add", "-q", copia.to_str().unwrap()]);
    let salida = correr(
        &e,
        &copia,
        true,
        "git log --format=%s; echo x > ../docs/proyecto/.git/config; echo x > .git; echo y > z.txt",
    );
    assert!(salida.starts_with("a\n"), "{salida}");
    assert!(copia.join("z.txt").exists());
    git(&copia, &["status"]);
}

#[test]
fn un_repo_ajeno_no_abre_otra_carpeta() {
    let e = escena();
    let ajeno = e.casa.join("ajeno");
    fs::create_dir_all(&ajeno).unwrap();
    fs::write(ajeno.join(".git"), format!("gitdir: {}", e.casa.join(".ssh").display())).unwrap();
    assert_eq!(git_comun(&ajeno), None);
    assert!(!correr(&e, &ajeno, true, "cat ~/.ssh/id_rsa").contains("secreto\n"));
}

#[test]
fn avisa_de_un_archivo_delicado_nuevo() {
    let e = escena();
    let mut encierro = encerrar(pedido(&e, &e.carpeta, true, "true")).unwrap();
    assert_eq!(encierro.al_terminar(), None);
    fs::create_dir_all(e.carpeta.join("web/.vscode")).unwrap();
    assert!(encierro.al_terminar().unwrap().contains("web/.vscode"));
}

#[test]
fn al_cerrar_no_queda_ningun_proceso() {
    let e = escena();
    let encierro = encerrar(pedido(&e, &e.carpeta, true, "setsid sleep 7341 & sleep 7341")).unwrap();
    assert!(encierro.llavero.is_none());
    let llavero = abrir_llavero("/org/freedesktop/secrets/collection/prueba/0").unwrap();
    let enchufe = llavero.as_ref().map(|l| l.enchufe.clone());
    let mut hijo = Command::new(BWRAP).args(&encierro.argumentos).spawn().unwrap();
    let vivos = || String::from_utf8(Command::new("ps").args(["-A", "-o", "args="]).output().unwrap().stdout).unwrap();
    let hasta = Instant::now() + Duration::from_secs(5);
    while vivos().lines().filter(|l| *l == "sleep 7341").count() < 2 && Instant::now() < hasta {
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(vivos().lines().filter(|l| *l == "sleep 7341").count(), 2);
    hijo.kill().unwrap();
    hijo.wait().unwrap();
    drop(llavero);
    let sobra = |l: &str| l == "sleep 7341" || enchufe.as_ref().is_some_and(|e| l.contains(&*e.to_string_lossy()));
    while vivos().lines().any(sobra) && Instant::now() < hasta {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(!vivos().lines().any(sobra));
    assert!(enchufe.is_none_or(|e| !e.exists()));
}
