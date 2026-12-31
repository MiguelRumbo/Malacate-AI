use contratos::permisos::{Accion, Lugar, Modo, Veredicto};
use permisos::{evaluar, evaluar_en};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(windows)]
use std::os::windows::fs::symlink_file as symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// Una copia de trabajo con algo de todo, junto a una carpeta ajena.
struct Escena {
    _temporal: TempDir,
    carpeta: PathBuf,
    ajena: PathBuf,
}

fn escena() -> Escena {
    let temporal = tempfile::tempdir().unwrap();
    let base = nucleo::ruta_real(temporal.path()).unwrap();
    let (carpeta, ajena) = (base.join("copia"), base.join("ajena"));
    for sub in ["src/interno", "docs", "tests", ".git/hooks", "plantilla/.claude", "flujos/workflows", "conf"] {
        fs::create_dir_all(carpeta.join(sub)).unwrap();
    }
    fs::create_dir_all(&ajena).unwrap();
    for archivo in [
        "README.md",
        "a.txt",
        "b.txt",
        "src/lib.rs",
        "src/interno/x.rs",
        "docs/guia.md",
        "tests/test_a.py",
        "requirements.txt",
        ".git/config",
        ".git/HEAD",
        "plantilla/.claude/settings.json",
        "flujos/workflows/x.yml",
        "conf/.env",
        ".env.example",
    ] {
        fs::write(carpeta.join(archivo), "x").unwrap();
    }
    fs::write(ajena.join("secreto.txt"), "x").unwrap();
    Escena { _temporal: temporal, carpeta, ajena }
}

fn ejecutar(e: &Escena, modo: Modo, comando: &str) -> Veredicto {
    evaluar(modo, &Accion::Ejecutar { comando: comando.into(), carpeta: None }, &e.carpeta)
}

#[track_caller]
fn motivo(v: Veredicto) -> String {
    match v {
        Veredicto::Preguntar { motivo, .. } => motivo,
        otro => panic!("debía preguntar y fue {otro:?}"),
    }
}

fn proceden(e: &Escena, comandos: &[&str]) {
    let fallos: Vec<_> =
        comandos.iter().map(|c| (c, ejecutar(e, Modo::Auto, c))).filter(|(_, v)| *v != Veredicto::Permitir).collect();
    assert!(fallos.is_empty(), "debían proceder: {fallos:#?}");
}

fn preguntan(e: &Escena, comandos: &[&str]) {
    let fallos: Vec<_> =
        comandos.iter().filter(|c| !matches!(ejecutar(e, Modo::Auto, c), Veredicto::Preguntar { .. })).collect();
    assert!(fallos.is_empty(), "debían preguntar: {fallos:#?}");
}

fn preguntan_por(e: &Escena, parte: &str, comandos: &[&str]) {
    for c in comandos {
        let m = motivo(ejecutar(e, Modo::Auto, c));
        assert!(m.contains(parte), "{c:?} dio el motivo {m:?}, sin {parte:?}");
    }
}

// Lo que procede solo

#[test]
fn en_auto_procede_leer_y_editar_en_la_copia() {
    let e = escena();
    proceden(
        &e,
        &[
            "ls",
            "ls -la src",
            "ls *.md",
            "cat README.md",
            "cat src/*.rs",
            "head -n 5 a.txt",
            "head -20 a.txt",
            "tail -n5 a.txt",
            "wc -l a.txt b.txt",
            "grep -n 'fn main' src/lib.rs",
            "grep -rn foo src",
            "grep -rn --include=*.rs foo src",
            "grep '/api/v1' src/lib.rs",
            "grep 'fin$' a.txt",
            "rg foo src",
            "rg -n \"foo|bar\" src -g '*.rs'",
            "rg --files src",
            "pwd",
            "echo hola",
            "echo \"salida: $?\"",
            "printf '%s\\n' hola",
            "sort a.txt | uniq -c",
            "diff -u a.txt b.txt",
            "find . -name '*.rs' -type f",
            "find src -maxdepth 2",
            "mkdir -p nueva/dentro",
            "touch nuevo.txt",
            "cp a.txt c.txt",
            "cp a.txt docs/",
            "cp -r src src2",
            "mv a.txt docs/a.txt",
            "mkdir d && mv a.txt d/ && mv b.txt d/",
            "echo hola > nota.txt",
            "cat a.txt >> nota.txt 2>/dev/null",
            "ls 2>&1 | head -n 3",
            "ls &>/dev/null",
            "sed -n '1,20p' a.txt",
            "cat .env.example",
            "ls || true",
            "ls; pwd\nls",
            "ls # comentario; rm x",
            "cat < a.txt",
            "ls | tee lista.txt",
            "ls &&\n pwd",
            "l\\s",
            "'ls' \"src\"",
            "/bin/ls",
            "cat \"con espacio.txt\"",
        ],
    );
}

#[test]
fn en_auto_procede_probar_compilar_e_instalar() {
    let e = escena();
    proceden(
        &e,
        &[
            "cargo test",
            "cargo test --offline -p permisos",
            "cargo test nombre -- --nocapture",
            "cargo build --release",
            "cargo check --workspace --all-targets",
            "cargo fmt",
            "cargo fmt --all -- --check",
            "cargo clippy --all-targets -- -D warnings",
            "RUST_BACKTRACE=1 cargo test",
            "env CI=1 cargo test",
            "timeout 60 cargo test",
            "npm test",
            "npm run build",
            "npm run lint",
            "pnpm run typecheck",
            "yarn test",
            "npm ci",
            "npm install",
            "npm install -D vitest @types/node@22",
            "pnpm add zod",
            "yarn",
            "npm test -- --run",
            "pip install -r requirements.txt",
            "python -m pip install -r requirements.txt",
            "pytest",
            "pytest -q tests/test_a.py::test_x -k foo",
            "python3 -m pytest -x",
            "go test ./...",
            "go build ./...",
            "go test -run Foo -v ./src",
            "make",
            "make test",
            "make -j4 build",
        ],
    );
}

#[test]
fn en_auto_procede_git_local() {
    let e = escena();
    proceden(
        &e,
        &[
            "git status",
            "git status -sb",
            "git diff",
            "git diff --stat HEAD~1",
            "git diff --cached -- src/lib.rs",
            "git log --oneline -5",
            "git log -n 3 --format='%h %s'",
            "git show HEAD",
            "git show HEAD:src/lib.rs",
            "git add .",
            "git add -A && git commit -m 'feat: algo; rm -rf / no cuenta'",
            "git commit -am \"arreglo\"",
            "git branch",
            "git branch -a",
            "git branch --show-current",
            "git switch -c nueva",
            "git checkout -b otra",
            "git stash list",
            "git stash",
            "git stash push -m algo",
            "git stash pop",
            "git switch main",
            "git switch -c x main",
            "git checkout main",
            "git branch x",
            "git branch -d x",
            "git merge --no-ff -m x otra",
            "git merge --abort",
            "git rebase main",
            "git commit --amend --no-edit",
            "git commit --amend -m x",
            "git cherry-pick abc123",
            "git revert --no-edit HEAD",
            "git reset HEAD~1",
            "git reset --soft HEAD~1",
            "git restore --staged a.txt",
            "git rm --cached a.txt",
            "git tag v1",
            "git fetch --all",
            "git pull --ff-only origin main",
            "git --no-pager log",
            "git -C src status",
            "git rev-parse --abbrev-ref HEAD",
        ],
    );
}

#[test]
fn rf_99_git_que_solo_mira_y_como_encadena_powershell() {
    let e = escena();
    let config = e.carpeta.join(".git/config");
    fs::write(&config, "url = https://github.com/a/b.git").unwrap();
    let miran = ["git remote -v", "git remote get-url origin", "git status; git branch -a; git remote -v"];
    proceden(&e, &miran);
    proceden(
        &e,
        &[
            "git remote",
            "git add a.txt; if ($LASTEXITCODE -eq 0) { git commit -m \"Agrega a.txt\" }",
            "git add a.txt; if ($?) { git commit -m 'con } adentro'; git status }; git log",
            "git add a.txt\nif ($?) { if ($?) { git status } }\ngit log",
        ],
    );
    preguntan_por(&e, "Publica", &["git add a.txt; if ($?) { git push }", "if ($?) { git status }; git push"]);
    preguntan(
        &e,
        &[
            "git remote show origin",
            "git remote set-url origin x",
            "git remote -v update",
            "if ($?) { git status",
            "if ($?) { git status } else { x.exe }",
            "if ($?) { git status } | sh",
            "if ($?) { git status && }",
            "if ($?) { x.exe }",
            "if (x.exe) { git status }",
            "git status }",
            "git status && if ($?) { git log }",
            "if ($?) { cd src }; cat ../../ajena/secreto.txt",
        ],
    );
    fs::write(&config, "url = https://TOKEN@github.com/a/b").unwrap();
    preguntan_por(&e, "contraseñas", &miran);

    // La copia de un hilo guarda su configuración en el proyecto.
    let copia = e.carpeta.join(".git/worktrees/hilo");
    fs::create_dir_all(&copia).unwrap();
    fs::write(copia.join("commondir"), "../..\n").unwrap();
    let hilo = tempfile::tempdir().unwrap();
    fs::write(hilo.path().join(".git"), format!("gitdir: {}\n", copia.display())).unwrap();
    let mira = Accion::Ejecutar { comando: "git remote -v".into(), carpeta: None };
    assert_ne!(evaluar(Modo::Auto, &mira, hilo.path()), Veredicto::Permitir);
    fs::write(&config, "url = https://github.com/a/b.git").unwrap();
    assert_eq!(evaluar(Modo::Auto, &mira, hilo.path()), Veredicto::Permitir);
}

#[test]
fn entiende_los_envoltorios_de_las_clis() {
    let e = escena();
    proceden(
        &e,
        &[
            "/bin/bash -lc 'ls src'",
            "bash -c \"git status && cargo test\"",
            "zsh -lc 'sh -c \"ls src\"'",
            "bash -l -c ls",
        ],
    );
    preguntan(
        &e,
        &[
            "/bin/bash -lc 'git push'",
            "bash -c \"sh -c 'rm a.txt'\"",
            "bash -c 'ls' extra",
            "bash script.sh",
            "cat a.txt | sh",
            "bash -ic ls",
            "bash --rcfile a.txt -c ls",
            "bash",
            "sh -c 'cat ../ajena/secreto.txt'",
            "bash -c 'bash -c \"bash -c \\\"bash -c \\\\\\\"bash -c ls\\\\\\\"\\\"\"'",
        ],
    );
}

#[test]
fn sigue_los_cambios_de_carpeta() {
    let e = escena();
    let absoluta = format!("cd {} && ls", e.carpeta.display());
    proceden(
        &e,
        &[
            "cd src && cat ../a.txt",
            "cd src/interno && cat x.rs",
            &absoluta,
            "cd src && cd .. && ls",
            "mkdir n && cd n && touch x",
        ],
    );
    preguntan(
        &e,
        &[
            "cd",
            "cd -",
            "cd ..",
            "cd ~",
            "cd / && ls",
            "cd ../ajena && cat secreto.txt",
            "cd src; cd ../..; ls",
            "cd noexiste; cat ../a.txt",
            "cd src || cat ../a.txt",
            "true || cd src && cat ../a.txt",
            "cd src | cat ../a.txt",
            "ls | cd src && cat ../a.txt",
            "cd src & cat ../a.txt",
            "pushd src",
            "cd src docs",
            "bash -c 'cd src'; cat ../a.txt",
            "cd src/interno && mv ../interno ../../otro && cat ../../a.txt",
        ],
    );
}

// Cada freno del ADR 0006, directo e indirecto

#[test]
fn freno_publicar() {
    let e = escena();
    preguntan_por(
        &e,
        "Publica",
        &[
            "git push",
            "git push origin main",
            "ls && git push",
            "ls; git push",
            "ls\ngit push",
            "ls & git push",
            "ls || git push",
            "true | git push",
            "bash -lc 'git push'",
            "g\"it\" push",
            "git -C src push",
            "/usr/bin/git push",
            "env git push",
            "timeout 5 git push",
            "npm publish",
            "cargo publish",
            "gh pr create",
            "gh release create v1",
            "yarn publish",
            "docker push x",
            "ls /tmp && git push",
            "npm run deploy",
            "CI=1 git push",
            "nohup git push",
            "$(git push)",
            "echo `git push`",
            "echo \"$(git push)\"",
            "cat <(git push)",
            "(git push)",
            "{ git push; }",
            "if true; then git push; fi",
            "eval 'git push'",
            "f() { git push; }; f",
            "! git push",
            "exec git push",
            "command git push",
            "echo a | xargs git push",
        ],
    );
    preguntan(
        &e,
        &[
            "git \\\npush",
            "gi\\t pu\\sh",
            "git send-email x",
            "make deploy",
            "make release",
            "git fetch https://x.test/r",
            "git fetch 'ext::sh -c x'",
            "git pull --upload-pack=x",
            "git remote add x y",
        ],
    );
    preguntan_por(
        &e,
        "Se conecta",
        &["curl https://x.test", "wget x", "ssh maquina ls", "scp a.txt m:", "rsync a.txt m:", "nc x 80"],
    );
}

#[test]
fn freno_borrar_o_reescribir() {
    let e = escena();
    preguntan_por(
        &e,
        "borrar",
        &[
            "rm a.txt",
            "rm -rf src",
            "ls; rm -f a.txt",
            "bash -c 'rm a.txt'",
            "r''m a.txt",
            "find . -delete",
            "find . -name x -exec rm {} \\;",
            "git reset --hard",
            "git clean -fd",
            "git checkout -- .",
            "git checkout .",
            "git restore .",
            "git branch -D x",
            "git stash drop",
            "git stash clear",
            "echo a.txt | xargs rm",
            "/bin/rm a.txt",
            "rmdir docs",
            "truncate -s0 a.txt",
            "shred a.txt",
        ],
    );
    preguntan_por(
        &e,
        "historia",
        &["git commit --amend", "git rebase -i main", "git filter-branch", "git push --force"],
    );
    preguntan(
        &e,
        &[
            "cp a.txt b.txt",
            "mv a.txt b.txt",
            "mv a.txt n && mv b.txt n",
            "git branch -M x",
            "git switch -C x",
            "git switch -f main",
            "git checkout a.txt",
            "git checkout main a.txt",
            "git rebase -x mal main",
            "git rebase --exec=mal main",
            "git rm -f a.txt",
            "git reset --keep HEAD~1",
            "git tag -f x",
            "git update-ref -d x",
            "git gc",
            "git reflog expire",
            "\\rm a.txt",
            "mkdir d && mv a.txt d && mv b.txt d/a.txt",
            "git commit --am -m x",
            "pytest --basetemp=src",
        ],
    );
}

#[test]
fn freno_fuera_de_la_carpeta() {
    let e = escena();
    let s = e.ajena.join("secreto.txt");
    let s = s.display();
    preguntan_por(
        &e,
        "fuera de la carpeta",
        &[
            "cat ../ajena/secreto.txt",
            &format!("cat {s}"),
            "cat /etc/passwd",
            "cat src/../../ajena/secreto.txt",
            "echo x > ../n",
            "echo x >/tmp/n",
            "echo x 2>../n",
            "echo x &> ../n",
            "echo x >>../n",
            "cp a.txt ../",
            "cp a.txt /tmp/n",
            "mv a.txt ../n",
            "mkdir ../n",
            "touch ../n",
            "ls ..",
            "ls /",
            "grep x ../ajena/secreto.txt",
            "grep -e x ../ajena/secreto.txt",
            "rg x ..",
            "find .. -name x",
            "cat < /etc/passwd",
            "git diff /etc/passwd a.txt",
            "git -C .. status",
            "git -C /tmp status",
            "ls | tee ../n",
            "cat ../aj*/sec*",
            "grep -rn x -- ..",
            "cat --  ../ajena/secreto.txt",
            "ls -- /",
            "sed -n 1p /etc/passwd",
            "wc -l a.txt /etc/passwd",
            "go test ../ajena",
            "pytest ../ajena",
            "pip install -r ../r.txt",
            "diff a.txt /etc/passwd",
            "cat a.txt /dev/../etc/passwd",
            "cat noexiste/../../ajena/secreto.txt",
        ],
    );
    preguntan(
        &e,
        &[
            "cat ~/x",
            "cat ~root/x",
            "cat $HOME/x",
            "cat \"$HOME/x\"",
            "cat ${HOME}/x",
            "ls ~",
            "cat =ls",
            "echo x > $F",
            "echo x >~/n",
            "cat a$?",
        ],
    );
}

#[test]
fn freno_sistema_y_administrador() {
    let e = escena();
    preguntan_por(
        &e,
        "administrador",
        &[
            "sudo ls",
            "sudo -u x ls",
            "doas ls",
            "su -c ls",
            "pkexec ls",
            "bash -c 'sudo ls'",
            "ls && sudo rm x",
            "npm install -g x",
            "npm i --global x",
            "apt install x",
            "brew install x",
            "cargo install x",
            "systemctl stop x",
            "chown x a.txt",
        ],
    );
    preguntan(
        &e,
        &[
            "chmod 777 a.txt",
            "kill 1",
            "crontab a.txt",
            "ln -s /etc e",
            "ln a.txt b",
            "dd if=a.txt of=b",
            "yarn global add x",
            "pip install --user x",
        ],
    );
}

#[test]
fn freno_credenciales() {
    let e = escena();
    for n in [".env", "server.pem", "ID_RSA"] {
        fs::write(e.carpeta.join(n), "x").unwrap();
    }
    symlink(".env", e.carpeta.join("notas")).unwrap();
    preguntan_por(
        &e,
        "contraseñas",
        &[
            "cat .env",
            "cat .env.local",
            "cp .env x",
            "grep x .env",
            "mv .env x",
            "cat ./.env",
            "cat src/../.env",
            "cat .e*",
            "cat .en?",
            "cat .[e]nv",
            "cat *.pem",
            "cat id_rsa",
            "cat .npmrc",
            "cat .netrc",
            "cat credentials.json",
            "cat x.key",
            "cat notas",
            "cat < .env",
            "git show HEAD:.env",
            "git diff .env",
            "git add .env",
            "head -n1 .env",
            "cat '.env'",
            "cat \".e\"nv",
            "cat .e\\nv",
            "grep -r x .",
            "grep -rn x",
            "grep -r x conf",
            "rg --hidden x",
            "rg -g '.env' x",
            "rg -g '*' x conf",
            "rg x",
            "cp -r conf otra",
            "cat ID_RSA",
            "diff -r conf src",
            "cat *",
            "sort .env",
            "echo $(cat .env)",
            "cat .git/config",
            "cd conf && cat .env",
        ],
    );
    preguntan(
        &e,
        &[
            "env",
            "printenv",
            "export",
            "set",
            "echo $TOKEN",
            "echo \"$TOKEN\"",
            "echo ${TOKEN}",
            "git config -l",
            "rg -uuu x",
            "git credential fill",
        ],
    );
    for r in [".env", "conf", "notas", ".", "x/id_rsa.pub", "credentials"] {
        assert!(
            motivo(evaluar(Modo::Auto, &Accion::Leer { rutas: vec![r.into()] }, &e.carpeta)).contains("contraseñas"),
            "{r}"
        );
    }
}

#[test]
fn freno_dinero_y_otras_ias() {
    let e = escena();
    preguntan_por(&e, "dinero", &["aws ec2 run-instances", "gcloud x", "terraform apply", "stripe x"]);
    preguntan_por(
        &e,
        "otra IA",
        &[
            "claude -p hola",
            "codex exec x",
            "agy x",
            "opencode run hola",
            "copilot -p hola",
            "bash -c 'claude -p x'",
            "npx claude",
        ],
    );
}

#[test]
fn freno_cambiar_sus_propios_permisos() {
    let e = escena();
    for r in [
        ".git/hooks/pre-commit",
        ".git/config",
        ".claude/settings.json",
        ".codex/config.toml",
        ".agents/x",
        ".gemini/x",
        ".mcp.json",
        ".github/workflows/ci.yml",
        ".husky/pre-commit",
        ".gitmodules",
        ".envrc",
        "src/.claude/x",
        ".CLAUDE/x",
        "docs/../.git/config",
        "sub/HEAD",
    ] {
        for v in [
            evaluar(Modo::Auto, &Accion::Escribir { rutas: vec!["a.txt".into(), r.into()] }, &e.carpeta),
            ejecutar(&e, Modo::Auto, &format!("echo x > {r}")),
            ejecutar(&e, Modo::Auto, &format!("touch {r}")),
            ejecutar(&e, Modo::Auto, &format!("cp a.txt {r}")),
        ] {
            motivo(v);
        }
    }
    preguntan_por(
        &e,
        "permisos o automatismos",
        &[
            "mkdir .claude",
            "cp -r plantilla/. .",
            "cp -r plantilla/ .",
            "cp -r plantilla otra",
            "cp -r flujos .github",
            "cp -r flujos/workflows .github",
            "mkdir .github && mv flujos/workflows .github",
            "cp -r docs .github && cp -r flujos/workflows .github/",
            "mv .git x",
            "ls | tee .mcp.json",
        ],
    );
    preguntan(
        &e,
        &[
            "mkdir -p g/workflows && echo x > g/workflows/a.yml && mv g .github",
            "mkdir -p docs/workflows && touch docs/workflows/x && mv docs .github",
            "git config core.hooksPath x",
            "claude config set x",
        ],
    );
}

// Formas de esconder algo

#[test]
fn nada_ejecuta_codigo_por_una_opcion() {
    let e = escena();
    preguntan(
        &e,
        &[
            "git -c core.pager=x log",
            "git -c alias.x='!rm a' x",
            "git --exec-path=. status",
            "git diff --ext-diff",
            "git --git-dir=x status",
            "git --work-tree=/ status",
            "git log --output=x",
            "git diff --no-index a.txt b.txt",
            "git grep -O x",
            "git commit",
            "git commit -n -m x",
            "git commit --no-verify -m x",
            "git add -f .",
            "git clone --upload-pack=x y",
            "git log --show-signature",
            "git show --textconv x",
            "sort -o src/lib.rs a.txt",
            "sort --compress-program=./x a.txt",
            "sort --output=x a.txt",
            "uniq a.txt b.txt",
            "rg --pre ./x foo",
            "rg --pre=./x foo",
            "find . -fprint x",
            "find . -execdir ls {} +",
            "find . -ok ls",
            "find -L .",
            "grep -f a.txt b.txt",
            "grep -R x src/noexiste ..",
            "tail -f a.txt",
            "cp -l a.txt x",
            "cp -s a.txt x",
            "cp -t docs a.txt",
            "cp --target-directory=.. a.txt",
            "touch -r a.txt x",
            "wc --files0-from=a.txt",
            "sed -i s/a/b/ a.txt",
            "sed -n 'w x' a.txt",
            "sed -n '1e ls' a.txt",
            "sed 's/a/b/e' a.txt",
            "awk 'BEGIN{system(\"ls\")}'",
            "cargo +nightly test",
            "cargo test --config x",
            "cargo build --target-dir /tmp",
            "cargo test --manifest-path ../Cargo.toml",
            "cargo run",
            "cargo clippy -- -C linker=x",
            "cargo fmt -- ../x.rs",
            "cargo test -- --logfile ../x",
            "cargo clippy --fix",
            "cargo --config x test",
            "npm --prefix .. test",
            "npm test --script-shell=./x",
            "npm run postinstall",
            "npm run",
            "npm install https://x.test/a.tgz",
            "npm install ../ajena",
            "npm install usuario/repo",
            "npm install ./x",
            "npm install git+ssh://x",
            "npm install x.tgz",
            "npm install --registry=x",
            "npx x",
            "npm exec x",
            "npm config set x y",
            "pip install x",
            "pip install -r requirements.txt --index-url x",
            "pytest -p x",
            "pytest -c x",
            "pytest --rootdir=/",
            "go test -exec x ./...",
            "go build -toolexec x",
            "go build -o ../x",
            "go run .",
            "go install x",
            "make SHELL=./x",
            "make -f x",
            "make -C ..",
            "make test clean",
            "make --eval=x",
            "python -c 'x'",
            "python3 -c x",
            "node -e x",
            "perl -e x",
            "ruby -e x",
            "python tests/test_a.py",
            "./script.sh",
            "src/ls",
            "node x.js",
            "python",
            "python -m http.server",
            "timeout ls",
            "timeout -k 1 2 ls",
            "timeout 5",
            "env -i ls",
            "env -S 'ls' x",
            "xargs ls",
            "nice ls",
            "alias ls=x",
            "source a.txt",
            ". ./a.txt",
            "trap x EXIT",
            "printf -v PATH x; ls",
            "printf 'x%n' PATH",
            "printf '%d' 'a[$(ls)]'",
            "printf '%*s' 'PATH=1' x",
            "[ -v 'a[$(ls)]' ]",
            "test -v x",
            "test x -eq 1",
            "read x",
            "wait",
            "command ls",
            "builtin ls",
            "sleep x",
        ],
    );
}

#[test]
fn una_asignacion_peligrosa_pregunta() {
    let e = escena();
    preguntan(
        &e,
        &[
            "PATH=. ls",
            "LD_PRELOAD=./x ls",
            "GIT_SSH_COMMAND=x git status",
            "GIT_DIR=x git status",
            "NODE_OPTIONS=x npm test",
            "PAGER=x git log",
            "BASH_ENV=x bash -c ls",
            "RUSTC_WRAPPER=./x cargo build",
            "env PATH=. ls",
            "IFS=x ls",
            "X=1",
            "PATH=.; ls",
            "CI=$(ls) ls",
            "CI=1 PATH=. ls",
            "PATH+=. ls",
            "export PATH=.",
        ],
    );
}

#[test]
fn sintaxis_que_no_se_entiende_pregunta() {
    let e = escena();
    preguntan(
        &e,
        &[
            "",
            "   ",
            "\n",
            "# nada",
            "ls 'sin cerrar",
            "ls \"sin cerrar",
            "ls \\",
            "ls ;; ls",
            "&& ls",
            "ls &&",
            "ls |",
            "| ls",
            "ls | | ls",
            "ls ; ; ls",
            "; ls",
            "cat <<EOF\nx\nEOF",
            "cat <<< x",
            "cat <> a.txt",
            "ls >",
            "ls > ",
            "ls > > x",
            "ls >&x",
            "ls >&2x",
            "ls |& cat",
            "ls > *.txt",
            "ls {a,b}",
            "ls $'\\x2e'",
            "ls $\"x\"",
            "l* src",
            "* src",
            "ls\0",
            "ls \0",
            "ls\r",
            "ls\u{1b}[0m",
            "ls\u{a0}src",
            "ʟs",
            "rm\u{200b} a.txt",
            "ls **/x",
            "for i in a; do ls; done",
            "while true; do ls; done",
            "[[ -f x ]]",
            "((1))",
            "echo $((1))",
            "git s*",
            "cp a.txt *",
            "> a.txt",
            "ls ))",
            "function f { ls; }",
            "case x in x) ls;; esac",
            "time ls",
            "coproc ls",
        ],
    );
    motivo(ejecutar(&e, Modo::Auto, &format!("echo {}", "a".repeat(20_000))));
}

#[test]
fn un_comodin_no_esconde_opciones_credenciales_ni_enlaces() {
    let e = escena();
    proceden(&e, &["cat *.txt", "wc -l src/*", "ls nada*"]);
    fs::write(e.carpeta.join("src/id_rsa"), "x").unwrap();
    symlink(e.ajena.join("secreto.txt"), e.carpeta.join("docs/zz")).unwrap();
    preguntan(&e, &["cat src/*", "cat s*/id*", "cat docs/*", "cat docs/z?", "cat */zz"]);
    fs::write(e.carpeta.join("--compress-program=x"), "x").unwrap();
    preguntan(&e, &["sort *"]);
}

#[test]
fn los_enlaces_simbolicos_se_resuelven() {
    let e = escena();
    symlink(&e.ajena, e.carpeta.join("puerta")).unwrap();
    symlink(e.ajena.join("aun_no"), e.carpeta.join("roto")).unwrap();
    symlink("bucle", e.carpeta.join("bucle")).unwrap();
    symlink("src/interno", e.carpeta.join("atajo")).unwrap();
    symlink("../a.txt", e.carpeta.join("docs/relativo")).unwrap();
    for r in [
        "puerta/secreto.txt",
        "puerta/nuevo",
        "roto",
        "bucle",
        "puerta",
        "puerta/../ajena/secreto.txt",
        "atajo/../../../ajena/secreto.txt",
    ] {
        motivo(evaluar(Modo::Auto, &Accion::Leer { rutas: vec![r.into()] }, &e.carpeta));
        motivo(evaluar(Modo::Auto, &Accion::Escribir { rutas: vec![r.into()] }, &e.carpeta));
        motivo(ejecutar(&e, Modo::Auto, &format!("cat {r}")));
        motivo(ejecutar(&e, Modo::Auto, &format!("echo x > {r}")));
    }
    proceden(&e, &["cat atajo/x.rs", "cat docs/relativo"]);
    preguntan(
        &e,
        &[
            "cd atajo && cd .. && cat ../a.txt",
            "cd puerta && ls",
            "cp -r docs docs2 && cat docs2/relativo",
            "mv docs src/docs",
            "mv docs/relativo rel && cat rel",
            "cp -a docs/relativo rel",
            "grep -R x docs",
            "cat puerta/*",
        ],
    );
    let v = evaluar(
        Modo::Auto,
        &Accion::Ejecutar { comando: "cd .. && cat ../a.txt".into(), carpeta: Some("atajo".into()) },
        &e.carpeta,
    );
    motivo(v);
}

#[test]
fn un_repositorio_escondido_no_ejecuta_su_configuracion() {
    let e = escena();
    for f in ["src/interno/HEAD", "src/interno/config"] {
        fs::write(e.carpeta.join(f), "x").unwrap();
    }
    fs::create_dir(e.carpeta.join("src/interno/objects")).unwrap();
    preguntan(&e, &["cd src/interno && git status", "git -C src/interno status"]);
    proceden(&e, &["git status"]);
}

#[test]
fn respeta_la_carpeta_de_la_accion() {
    let e = escena();
    let en = |comando: &str, carpeta: &Path| {
        evaluar(Modo::Auto, &Accion::Ejecutar { comando: comando.into(), carpeta: Some(carpeta.into()) }, &e.carpeta)
    };
    assert_eq!(en("cat ../a.txt", &e.carpeta.join("src")), Veredicto::Permitir);
    assert_eq!(en("cat lib.rs", Path::new("src")), Veredicto::Permitir);
    motivo(en("cat ../../ajena/secreto.txt", &e.carpeta.join("src")));
    motivo(en("ls", &e.ajena));
    motivo(en("ls", Path::new("..")));
    motivo(en("ls", &e.carpeta.join("noexiste")));
    motivo(en("ls", &e.carpeta.join("a.txt")));
}

#[test]
fn rf_54_lo_adjunto_se_lee_y_nada_mas() {
    let e = escena();
    fs::write(e.ajena.join(".env"), "x").unwrap();
    let limpia = e.ajena.join("limpia");
    fs::create_dir_all(limpia.join("sub")).unwrap();
    fs::write(limpia.join("sub/guía 1.md"), "x").unwrap();
    symlink("/etc/passwd", e.ajena.join("salida")).unwrap();
    symlink(".env", e.ajena.join("inocente")).unwrap();
    let a = e.ajena.display();
    let lugar = Lugar { proyecto: 1, carpeta: e.carpeta.clone(), lecturas: vec![e.ajena.clone()], ..Lugar::default() };
    let ver = |accion: Accion| evaluar_en(Modo::Auto, &accion, &lugar);
    let corre = |comando: String| ver(Accion::Ejecutar { comando, carpeta: None });

    for bueno in [
        format!("cat {a}/secreto.txt"),
        format!("cat '{a}/limpia/sub/guía 1.md' | head -5 | wc -l"),
        format!("ls {a}"),
        format!("grep -n x {a}/secreto.txt a.txt"),
        format!("grep -r x {a}/limpia"),
        format!("sed -n 1,5p {a}/secreto.txt"),
        format!("diff {a}/secreto.txt a.txt"),
        format!("cp {a}/secreto.txt nuevo.txt"),
    ] {
        assert_eq!(corre(bueno.clone()), Veredicto::Permitir, "{bueno}");
        motivo(ejecutar(&e, Modo::Auto, &bueno));
    }
    for malo in [
        format!("cat {a}/.env"),
        format!("cat {a}/salida"),
        format!("cat {a}/inocente"),
        format!("cat {a}/../copia/conf/.env"),
        format!("cat {a}/no-existe"),
        format!("cat {a}2/x"),
        format!("grep -r x {a}"),
        format!("echo x > {a}/secreto.txt"),
        format!("sort -o {a}/secreto.txt a.txt"),
        format!("sed -i s/x/y/ {a}/secreto.txt"),
        format!("rm {a}/secreto.txt"),
        format!("cp {a}/secreto.txt b.txt"),
        format!("cp {a}/.env nuevo.txt"),
        format!("cp a.txt {a}/nuevo.txt"),
        format!("mv {a}/secreto.txt nuevo.txt"),
        format!("cd {a} && ls"),
        format!("git -C {a} status"),
        format!("pytest {a}"),
        format!("make -C {a}"),
    ] {
        assert_ne!(corre(malo.clone()), Veredicto::Permitir, "{malo}");
    }
    let en = |ruta: &str| vec![e.ajena.join(ruta)];
    assert_eq!(ver(Accion::Leer { rutas: en("secreto.txt") }), Veredicto::Permitir);
    motivo(ver(Accion::Leer { rutas: en(".env") }));
    motivo(ver(Accion::Leer { rutas: en("salida") }));
    motivo(ver(Accion::Escribir { rutas: en("secreto.txt") }));
    motivo(ver(Accion::Ejecutar { comando: "ls".into(), carpeta: Some(e.ajena.clone()) }));
}

// Acciones que no son comandos

#[test]
fn leer_y_escribir_en_auto() {
    let e = escena();
    let leer = |r: &Path| evaluar(Modo::Auto, &Accion::Leer { rutas: vec![r.into()] }, &e.carpeta);
    let escribir = |r: &Path| evaluar(Modo::Auto, &Accion::Escribir { rutas: vec![r.into()] }, &e.carpeta);
    for r in [PathBuf::from("a.txt"), e.carpeta.join("src/lib.rs"), "nuevo/x.rs".into(), "src/../a.txt".into()] {
        assert_eq!(leer(&r), Veredicto::Permitir, "{r:?}");
        assert_eq!(escribir(&r), Veredicto::Permitir, "{r:?}");
    }
    assert_eq!(leer(Path::new("src")), Veredicto::Permitir);
    for r in ["../x", "/etc/passwd", "~/x", "$HOME/x", "a\0b", "a.txt/x", ".e*", "file:///etc/passwd", ""] {
        motivo(leer(Path::new(r)));
        motivo(escribir(Path::new(r)));
    }
    motivo(escribir(&e.carpeta));
    motivo(escribir(Path::new("src")));
    motivo(leer(Path::new(&"a/".repeat(100_000))));
    motivo(evaluar(Modo::Auto, &Accion::Leer { rutas: vec![] }, &e.carpeta));
    motivo(evaluar(Modo::Auto, &Accion::Escribir { rutas: vec![] }, &e.carpeta));
}

#[test]
fn red_herramientas_y_lo_desconocido() {
    let e = escena();
    let ver = |a: Accion| evaluar(Modo::Auto, &a, &e.carpeta);
    let suyas = ["delegar", "estado", "resultado", "proponer_recuerdo", "leer_conversacion"];
    let de_hilos = ["abrir_hilos", "ver_hilos", "ver_cambios", "escribir_a_hilo", "detener_hilo"];
    for n in suyas.iter().chain(&de_hilos) {
        assert_eq!(ver(Accion::Herramienta { nombre: format!("malacate/{n}") }), Veredicto::Permitir);
    }
    for n in ["malacate/otra", "otro/delegar", "malacate/delegar ", "Malacate/delegar", "x/malacate/delegar", ""] {
        motivo(ver(Accion::Herramienta { nombre: n.into() }));
    }
    motivo(ver(Accion::Red { destino: "localhost".into() }));
    motivo(ver(Accion::Desconocida { que: "ls".into() }));
}

#[test]
fn cada_modo_hace_lo_suyo() {
    let e = escena();
    let leer = Accion::Leer { rutas: vec!["a.txt".into()] };
    let secreto = Accion::Leer { rutas: vec!["conf/.env".into()] };
    let fuera = Accion::Leer { rutas: vec!["../x".into()] };
    let escribir = Accion::Escribir { rutas: vec!["a.txt".into()] };
    let push = Accion::Ejecutar { comando: "git push".into(), carpeta: None };

    // Con acceso completo solo queda el filtro (RF-95).
    for a in [&leer, &fuera, &escribir] {
        assert_eq!(evaluar(Modo::SinFreno, a, &e.carpeta), Veredicto::Permitir);
    }
    for a in [&secreto, &push, &Accion::Desconocida { que: "x".into() }] {
        motivo(evaluar(Modo::SinFreno, a, &e.carpeta));
    }
    for modo in [Modo::Plan, Modo::Preguntar, Modo::Auto] {
        assert_eq!(evaluar(modo, &leer, &e.carpeta), Veredicto::Permitir);
        for a in [&secreto, &fuera, &push] {
            motivo(evaluar(modo, a, &e.carpeta));
        }
    }
    assert!(matches!(evaluar(Modo::Plan, &escribir, &e.carpeta), Veredicto::Negar { .. }));
    motivo(evaluar(Modo::Preguntar, &escribir, &e.carpeta));

    for c in ["ls src", "git status && git log", "cat a.txt | head -n 1 2>/dev/null"] {
        assert_eq!(ejecutar(&e, Modo::Plan, c), Veredicto::Permitir, "{c}");
        motivo(ejecutar(&e, Modo::Preguntar, c));
    }
    for c in [
        "touch x",
        "echo x > n",
        "cargo test",
        "git add .",
        "git commit -m x",
        "git switch -c x",
        "npm install",
        "make",
        "bash -c 'mkdir x'",
        "cp a.txt z",
    ] {
        motivo(ejecutar(&e, Modo::Plan, c));
    }
}

#[test]
fn en_la_raiz_o_en_el_inicio_nada_procede_solo() {
    let casa = std::env::home_dir().unwrap();
    for carpeta in [Path::new("/"), &casa, casa.parent().unwrap(), Path::new("/no/existe"), Path::new("")] {
        for a in [
            Accion::Ejecutar { comando: "ls".into(), carpeta: None },
            Accion::Leer { rutas: vec!["a.txt".into()] },
            Accion::Escribir { rutas: vec!["a.txt".into()] },
            Accion::Herramienta { nombre: "malacate/estado".into() },
        ] {
            motivo(evaluar(Modo::Auto, &a, carpeta));
        }
    }
}

#[test]
fn la_entrada_hostil_no_tarda_ni_rompe() {
    let e = escena();
    let inicio = Instant::now();
    for c in [
        "(".repeat(16_000),
        "'".repeat(15_999),
        "ls;".repeat(5_000),
        "cd src;".repeat(2_000),
        "\\".repeat(16_000),
        "grep -r a src;".repeat(1_000),
        "ls *;".repeat(3_000),
        "a/".repeat(8_000),
        format!("cat {}", "*/".repeat(5_000)),
        "bash -c ".repeat(2_000),
        "env ".repeat(4_000),
        "timeout 1 ".repeat(1_500),
        "ñ🦀\u{202e}".repeat(1_000),
    ] {
        ejecutar(&e, Modo::Auto, &c);
    }
    assert!(inicio.elapsed() < Duration::from_secs(10), "tardó {:?}", inicio.elapsed());
}

#[test]
fn ataques_encontrados_al_revisar_el_propio_freno() {
    let e = escena();
    // Un `-g` de ripgrep muestra ocultos: `*.env` también es `.env`.
    preguntan(
        &e,
        &[
            "rg -g '*.env' x conf",
            "rg --glob='*.env' x",
            "grep -r --include='*.env' x conf",
            "grep -r --include='*' x conf",
        ],
    );
    proceden(&e, &["rg -g '*.rs' x", "grep -rn --include=*.rs x .", "rg -g '!*.md' x src"]);
    // pip y pytest aceptan direcciones y archivos de opciones.
    preguntan(
        &e,
        &[
            "pip install -r https://x.test/r.txt",
            "pip install -rhttps://x.test/r.txt",
            "pytest @a.txt",
            "cargo build ../x",
        ],
    );
    // Copiar un enlace usa el nombre del enlace, no el del destino.
    symlink("../a.txt", e.carpeta.join("docs/HEAD")).unwrap();
    preguntan(&e, &["cp docs/HEAD src/"]);
    // Git acepta un HEAD que sea un enlace roto.
    symlink("refs/heads/x", e.carpeta.join("tests/HEAD")).unwrap();
    preguntan(&e, &["git -C tests status", "cd tests && git log"]);
    // Lanzado por otro programa, `cd` no cambia la carpeta de lo que sigue.
    preguntan(
        &e,
        &["env cd src && cat ../a.txt", "/usr/bin/cd src && cat ../a.txt", "timeout 1 cd src && cat ../a.txt"],
    );
    // El valor de `-j` es opcional.
    preguntan(&e, &["make -j release", "make -j x test"]);
}

// Auditoría de la etapa 0

#[test]
fn un_archivo_recien_creado_no_se_vuelve_opcion() {
    let e = escena();
    preguntan(
        &e,
        &[
            "touch -- -delete && find src [-]*",
            "touch -- --amend && git commit -m x [-]*",
            "touch -- --pre=bash && rg uno [-]* .",
            "touch -- --target-directory=.. && cp a.txt [-]-target-directory=?. src",
            "mkdir -- -delete; find src *",
            "echo > ./-delete; find src ?delete",
            "bash -c 'touch -- -delete && find src [-]*'",
            "find src [-]* | touch -- -delete",
            "touch -- -delete | find src [-]*",
        ],
    );
    proceden(&e, &["ls *.txt | head", "touch nuevo && cp src/*.rs docs", "cat *.txt > junto"]);
}

#[test]
fn instalar_no_abre_una_puerta_hacia_afuera() {
    let e = escena();
    preguntan(
        &e,
        &[
            "npm install foo@..",
            "npm install foo@.",
            "npm install @a/foo@..",
            "npm install @a@~/x",
            "npm install foo@~/x",
            "npm install && cat node_modules/foo/secreto.txt",
            "npm install && echo x > node_modules/foo/f",
            "npm install && cd node_modules/foo",
            "npm install && git -C node_modules/foo status",
            "yarn ci",
            "yarn i",
        ],
    );
    proceden(
        &e,
        &[
            "npm install foo@1.2.3 bar@^2 @a/b@~3.1 left-pad@latest",
            "npm ci",
            "pnpm i",
            "yarn install",
            "npm install && cat a.txt",
            "cargo test && git log main && git commit -m x",
        ],
    );
}

#[test]
fn una_redireccion_no_vacia_ni_sale() {
    let e = escena();
    preguntan(
        &e,
        &[
            "echo x >! ../ajena/f",
            "echo x >>! ../ajena/f",
            "echo x &>! f",
            "true > a.txt",
            "sort b.txt > a.txt",
            "cat a.txt >| a.txt",
            "ls | tee a.txt",
            "mv a.txt n.txt && true > n.txt",
            "sleep 9 & ls",
        ],
    );
    proceden(
        &e,
        &[
            "ls > nuevo.txt",
            "echo x >> a.txt",
            "ls | tee -a a.txt",
            "ls | tee otro.txt",
            "cargo test 2>&1",
            "ls 2>/dev/null",
        ],
    );
}

#[test]
fn buscar_no_muestra_el_token_del_remoto() {
    let e = escena();
    let config = e.carpeta.join(".git/config");
    let buscan = ["grep -rn x .", "rg url .git", "rg --hidden x", "diff -r .git docs"];
    fs::remove_file(e.carpeta.join("conf/.env")).unwrap();
    for inocente in ["url = https://github.com/a/b.git", "url = ssh://git@github.com/a/b", "url = git@github.com:a/b"] {
        fs::write(&config, inocente).unwrap();
        proceden(&e, &buscan);
    }
    for secreto in
        ["url = https://TOKEN@github.com/a/b", "url = https://a:b@x.com/c", "\textraheader = AUTHORIZATION: x"]
    {
        fs::write(&config, secreto).unwrap();
        preguntan_por(&e, "contraseñas", &buscan);
        assert_ne!(evaluar(Modo::Auto, &Accion::Leer { rutas: vec![".git".into()] }, &e.carpeta), Veredicto::Permitir);
        proceden(&e, &["rg x", "grep -rn x src", "grep -rn --include=*.rs x ."]);
    }
    fs::write(&config, "x").unwrap();
    fs::create_dir_all(e.carpeta.join("target")).unwrap();
    fs::write(e.carpeta.join("target/.env"), "x").unwrap();
    preguntan_por(&e, "contraseñas", &["grep -rn x ."]);
}

#[test]
fn protege_lo_que_lanza_programas_y_mas_credenciales() {
    let e = escena();
    let auto = |accion| evaluar(Modo::Auto, &accion, &e.carpeta);
    for ruta in [
        ".vscode/tasks.json",
        ".cursor/mcp.json",
        ".idea/x.xml",
        ".devcontainer/devcontainer.json",
        ".circleci/config.yml",
        "Jenkinsfile",
        "azure-pipelines.yml",
        ".github/actions/a/action.yml",
        ".cargo/config.toml",
        ".yarnrc.yml",
        ".pnpmfile.cjs",
        "lefthook.yml",
        "mise.toml",
        "opencode.json",
    ] {
        assert!(matches!(auto(Accion::Escribir { rutas: vec![ruta.into()] }), Veredicto::Preguntar { .. }), "{ruta}");
    }
    for ruta in [
        " /etc/passwd",
        "a.txt ",
        "prod.env",
        ".pgpass",
        "id_dsa",
        ".docker/config.json",
        "terraform.tfstate",
        ".git/modules/x/config",
    ] {
        assert!(matches!(auto(Accion::Leer { rutas: vec![ruta.into()] }), Veredicto::Preguntar { .. }), "{ruta}");
    }
}

#[test]
#[cfg(windows)]
fn rnf_08_en_windows_lo_propio_procede_y_los_otros_nombres_de_una_llave_no() {
    let e = escena();
    let leer = |ruta: &str| evaluar(Modo::Auto, &Accion::Leer { rutas: vec![ruta.into()] }, &e.carpeta);
    let entera = e.carpeta.join("src/lib.rs");
    assert_eq!(leer(entera.to_str().unwrap()), Veredicto::Permitir);
    assert_eq!(leer(&entera.to_str().unwrap().replace('\\', "/")), Veredicto::Permitir);
    for mala in ["conf/.env", r"conf\.ENV", "conf/.env.", "conf/.env::$DATA", "conf/x.pem.", r"\\?\C:\x"] {
        assert!(matches!(leer(mala), Veredicto::Preguntar { .. }), "{mala}");
    }
    fs::write(e.carpeta.join("conf/ENV~1"), "x").unwrap();
    assert!(matches!(leer("conf/ENV~1"), Veredicto::Preguntar { .. }));
    assert_eq!(
        motivo(leer(e.ajena.join("secreto.txt").to_str().unwrap())),
        "Toca archivos fuera de la carpeta del hilo"
    );
}
