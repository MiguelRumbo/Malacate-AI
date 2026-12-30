//! Con un `gh` de mentira, que apunta lo que le piden. Ninguna prueba sale a internet.
#![cfg(unix)]

use contratos::git::*;
use contratos::github::*;
use github::ModuloGitHub;
use nucleo::Base;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;

const GH: &str = r#"#!/bin/sh
cd "$(dirname "$0")"
{ echo "$@"; echo "preguntas=$GH_PROMPT_DISABLED repo=$GH_REPO"; } >> pedidos.txt
case "$*" in *--body-file*) cat >> escrito.txt;; esac
for caso in "$1-$2-$7" "$1-$2" "$1"; do
  if [ -f "$caso.falla" ]; then cat "$caso.falla" >&2; exit 1; fi
  if [ -f "$caso.json" ]; then cat "$caso.json"; exit 0; fi
done
echo "[]"
"#;

const CLAVE: &str = concat!("ghp", "_a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8");

struct GitDoble {
    remoto: Mutex<Option<String>>,
    salir: Mutex<PorSalir>,
    publicados: Mutex<Vec<Publicacion>>,
    traidas: Mutex<Vec<Traida>>,
}

fn no<T>() -> Result<T, ErrorGit> {
    Err(ErrorGit("no contesta".into()))
}

impl Git for GitDoble {
    fn estado(&self, _: &Path) -> Result<Option<EstadoGit>, ErrorGit> {
        no()
    }
    fn inventario(&self, _: &Path) -> Result<Option<Inventario>, ErrorGit> {
        no()
    }
    fn copias(&self, _: &Path) -> Result<Vec<Copia>, ErrorGit> {
        no()
    }
    fn reconoce(&self, _: &Path, _: &Path) -> bool {
        false
    }
    fn juntar(&self, _: &Path, _: &Path, _: &str) -> Result<Juntada, ErrorGit> {
        no()
    }
    fn aparte(&self, _: &Path, _: &Path, _: &str) -> Result<(), ErrorGit> {
        Err(ErrorGit("no contesta".into()))
    }
    fn traer(&self, _: &Path, que: &Traida) -> Result<(), ErrorGit> {
        self.traidas.lock().unwrap().push(que.clone());
        Ok(())
    }
    fn crear(&self, _: &Path, _: &Path, _: &str, _: Option<&str>) -> Result<Creada, ErrorGit> {
        no()
    }
    fn mover(&self, _: &Path, _: &Path, _: &Path) -> Result<(), ErrorGit> {
        no()
    }
    fn eliminar(&self, _: &Path, _: &Path, _: &Path) -> Result<(), ErrorGit> {
        no()
    }
    fn cambiados(&self, _: &Path, _: &str) -> Result<Vec<String>, ErrorGit> {
        no()
    }
    fn cambios(&self, _: &Path, desde: Option<&str>) -> Result<Cambios, ErrorGit> {
        assert_eq!(desde, Some("c0"));
        let uno = |ruta: &str| Cambio {
            ruta: ruta.into(),
            antes: None,
            clase: ClaseCambio::Nuevo,
            mas: Some(1),
            menos: Some(0),
        };
        Ok(Cambios { archivos: vec![uno("pago.ts"), uno(".env.copia")], total: 2 })
    }
    fn detalle(&self, _: &Path, _: Option<&str>, ruta: &str, _: Option<&str>) -> Result<Detalle, ErrorGit> {
        let texto = if ruta == ".env.copia" { format!("CLAVE={CLAVE}") } else { "cobrar()".into() };
        Ok(Detalle::Texto(vec![vec![Linea { clase: ClaseLinea::Mas, antes: None, ahora: Some(1), texto }]]))
    }
    fn archivo(&self, _: &Path, _: &str) -> Result<Detalle, ErrorGit> {
        no()
    }
    fn marcar(&self, _: &Path) -> Result<Option<String>, ErrorGit> {
        no()
    }
    fn poner(&self, _: &Path, _: &str) -> Result<(), ErrorGit> {
        no()
    }
    fn regresar(&self, _: &Path, _: &str, _: &str) -> Result<Vec<String>, ErrorGit> {
        no()
    }
    fn soltar_marcas(&self, _: &Path, _: &[String]) -> Result<(), ErrorGit> {
        no()
    }
    fn publicado(&self, _: &Path) -> Result<Option<Publicado>, ErrorGit> {
        no()
    }
    fn union(&self, _: &Path, _: &str, _: Option<&str>) -> Result<Union, ErrorGit> {
        no()
    }
    fn remoto(&self, _: &Path) -> Result<Option<String>, ErrorGit> {
        Ok(self.remoto.lock().unwrap().clone())
    }
    fn guardar(&self, _: &Path, _: &str) -> Result<String, ErrorGit> {
        Ok("c2".into())
    }
    fn por_salir(&self, _: &Path) -> Result<PorSalir, ErrorGit> {
        Ok(self.salir.lock().unwrap().clone())
    }
    fn publicar(&self, _: &Path, envio: &Publicacion) -> Result<(), ErrorGit> {
        self.publicados.lock().unwrap().push(envio.clone());
        Ok(())
    }
}

struct Mundo {
    carpeta: TempDir,
    base: Base,
    git: Arc<GitDoble>,
    github: ModuloGitHub,
}

impl Mundo {
    fn nuevo() -> Self {
        let carpeta = tempfile::tempdir().unwrap();
        let gh = carpeta.path().join("gh");
        fs::write(&gh, GH).unwrap();
        fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).unwrap();
        // Otra prueba pudo heredar el archivo todavía abierto para escribir: Linux no lo ejecuta hasta que lo suelte.
        while std::process::Command::new(&gh).output().is_err() {}
        fs::remove_file(carpeta.path().join("pedidos.txt")).unwrap();
        let base = Base::abrir(&carpeta.path().join("datos/malacate.db")).unwrap();
        let git = Arc::new(GitDoble {
            remoto: Mutex::new(Some("git@github.com:ana/tienda.git".into())),
            salir: Mutex::new(PorSalir {
                rama: "hilo/pago".into(),
                commit: "c1".into(),
                desde: Some("c0".into()),
                titulos: vec!["Cobra con tarjeta".into()],
                total: 1,
                sin_guardar: 0,
            }),
            publicados: Mutex::default(),
            traidas: Mutex::default(),
        });
        let github = ModuloGitHub::con_programa(base.clone(), git.clone(), gh);
        let mundo = Self { carpeta, base, git, github };
        mundo.contesta(
            "repo-view.json",
            r#"{"nameWithOwner":"ana/tienda","visibility":"PUBLIC","defaultBranchRef":{"name":"main"},"viewerPermission":"WRITE"}"#,
        );
        mundo
    }

    fn contesta(&self, archivo: &str, texto: &str) {
        fs::write(self.carpeta.path().join(archivo), texto).unwrap();
    }

    fn lee(&self, archivo: &str) -> String {
        fs::read_to_string(self.carpeta.path().join(archivo)).unwrap_or_default()
    }

    fn copia(&self) -> PathBuf {
        self.carpeta.path().join("copia")
    }
}

fn pull(cambio: &str) -> String {
    format!(
        r#"{{"number":15,"title":"Pago con tarjeta","author":{{"login":"ana"}},"headRefName":"hilo/pago","headRefOid":"c1",
        "baseRefName":"main","state":"OPEN","isDraft":false,"isCrossRepository":false,"updatedAt":"2026-12-24T09:05:07Z",
        "mergeable":"MERGEABLE","mergeStateStatus":"CLEAN","reviewDecision":"APPROVED",
        "statusCheckRollup":[{{"name":"Pruebas","workflowName":"Checks","status":"COMPLETED","conclusion":"SUCCESS"}}]{cambio}}}"#
    )
}

const RESTO: &str = r#","body":"Cobra","files":[{"path":"pago.ts","additions":3,"deletions":1}],
    "reviewRequests":[{"login":"luis"},{"name":"equipo"}],
    "comments":[{"author":{"login":"luis"},"body":"Falta una prueba","createdAt":"2026-12-24T10:00:00Z"}],
    "reviews":[{"author":{"login":"luis"},"body":"","state":"COMMENTED","submittedAt":"2026-12-24T08:00:00Z"},
        {"author":{"login":"luis"},"body":"","state":"APPROVED","submittedAt":"2026-12-24T11:00:00Z"}]"#;

#[test]
fn rf_45_un_pull_request_se_ve_completo() {
    let m = Mundo::nuevo();
    m.contesta("pr-view.json", &pull(RESTO));
    m.contesta(
        "api.json",
        r#"[{"user":{"login":"eva"},"body":"¿Y si falla?","created_at":"2026-12-24T09:00:00Z","path":"pago.ts","line":null,"original_line":7}]"#,
    );
    let d = m.github.pull(&m.copia(), 15).unwrap();
    assert!(d.pull.veredicto.listo);
    assert_eq!((d.pull.numero, d.pull.commit.as_str(), d.pull.movido), (15, "c1", 1_798_103_107_000));
    assert_eq!(d.revisores, ["luis", "equipo"]);
    assert_eq!(d.archivos, [ArchivoPull { ruta: "pago.ts".into(), mas: 3, menos: 1 }]);
    let clases: Vec<_> = d.comentarios.iter().map(|c| c.clase.clone()).collect();
    let en_linea = ClaseComentario::EnLinea { ruta: "pago.ts".into(), linea: Some(7) };
    assert_eq!(clases, [en_linea, ClaseComentario::Comentario, ClaseComentario::Aprobo], "en orden y sin la vacía");
    let pedidos = m.lee("pedidos.txt");
    assert!(pedidos.contains("pr view 15 --repo ana/tienda"), "{pedidos}");
    assert!(pedidos.contains("preguntas=1 repo=\n"), "{pedidos}");
}

#[test]
fn rf_110_distingue_lo_que_fallo_de_lo_que_github_no_empezo() {
    let m = Mundo::nuevo();
    let fallada = r#""conclusion":"FAILURE","detailsUrl":"https://github.com/ana/tienda/actions/runs/5/job/8""#;
    m.contesta("pr-view.json", &pull(RESTO).replace(r#""conclusion":"SUCCESS""#, fallada));
    let trabajos = "api-repos/ana/tienda/actions/jobs";
    fs::create_dir_all(m.carpeta.path().join(trabajos)).unwrap();
    let motivos = || m.github.pull(&m.copia(), 15).unwrap().pull.veredicto.motivos;
    let cual = || vec!["Pruebas".to_string()];
    m.contesta(&format!("{trabajos}/8.json"), r#"{"steps":[],"runner_id":0}"#);
    assert_eq!(motivos(), [MotivoPull::NoArrancaron(cual())]);
    m.contesta(&format!("{trabajos}/8.json"), r#"{"steps":[{"name":"npm test"}],"runner_id":3}"#);
    assert_eq!(motivos(), [MotivoPull::Fallo(cual())]);
    m.contesta(&format!("{trabajos}/8.falla"), "HTTP 500");
    assert_eq!(motivos(), [MotivoPull::Fallo(cual())], "sin saber, vale lo que dice GitHub");
}

#[test]
fn rf_71_trae_un_pull_request_propio_y_nunca_el_de_un_desconocido() {
    let m = Mundo::nuevo();
    m.contesta("pr-view.json", &pull(""));
    assert_eq!(m.github.traer(&m.copia(), 15).unwrap(), "c1");
    let traidas = m.git.traidas.lock().unwrap().clone();
    assert_eq!(traidas.len(), 1);
    assert_eq!(
        (traidas[0].url.as_str(), traidas[0].rama.as_str(), traidas[0].commit.as_str()),
        ("https://github.com/ana/tienda.git", "hilo/pago", "c1")
    );
    assert!(traidas[0].credencial.ends_with("auth git-credential"));
    m.contesta("pr-view.json", &pull("").replace("\"isCrossRepository\":false", "\"isCrossRepository\":true"));
    assert_eq!(m.github.traer(&m.copia(), 15), Err(ErrorGitHub::Ajeno));
    assert_eq!(m.git.traidas.lock().unwrap().len(), 1);
}

#[test]
fn rf_45_primero_los_abiertos_y_luego_los_que_se_unieron() {
    let m = Mundo::nuevo();
    m.contesta("pr-list.json", &format!("[{}]", pull("")));
    m.contesta(
        "issue-list.json",
        r#"[{"number":3,"title":"Falla el correo","author":{"login":"eva"},"updatedAt":""}]"#,
    );
    assert_eq!(m.github.pulls(&m.copia()).unwrap().len(), 2);
    let pedidos = m.lee("pedidos.txt");
    let (abiertos, cerrados) = (pedidos.find("--state open").unwrap(), pedidos.find("--state closed").unwrap());
    assert!(abiertos < cerrados);
    assert_eq!(m.github.issues(&m.copia()).unwrap()[0].titulo, "Falla el correo");
}

#[test]
fn rf_41_antes_de_publicar_se_ve_todo_lo_que_sale() {
    let m = Mundo::nuevo();
    m.contesta("pr-list.json", r#"[{"number":9,"isCrossRepository":true},{"number":15,"isCrossRepository":false}]"#);
    let s = m.github.salida(&m.copia()).unwrap();
    assert!(s.repositorio.publico && s.repositorio.puede_publicar);
    assert_eq!((s.rama.as_str(), s.commit.as_str(), s.total), ("hilo/pago", "c1", 1));
    assert_eq!(s.cambios.archivos.len(), 2);
    assert_eq!(s.con_secretos, [".env.copia"]);
    assert_eq!(s.pull, Some(15), "el de otra cuenta no es el suyo");
    assert!(m.git.publicados.lock().unwrap().is_empty());
}

#[test]
fn rf_41_publica_lo_que_se_vio_y_abre_el_pull_request() {
    let m = Mundo::nuevo();
    m.contesta("pr-create.json", "https://github.com/ana/tienda/pull/16\n");
    let nuevo = NuevoPull { titulo: "--web Pago".into(), cuerpo: "Cobra; $(rm -rf /)".into(), borrador: true };
    assert_eq!(m.github.publicar(&m.copia(), "c1", Some(nuevo)).unwrap(), Some(16));
    let publicados = m.git.publicados.lock().unwrap();
    let envio = &publicados[0];
    assert_eq!((envio.url.as_str(), envio.commit.as_str()), ("https://github.com/ana/tienda.git", "c1"));
    assert_eq!(envio.rama, "hilo/pago");
    let gh = m.carpeta.path().join("gh");
    assert_eq!(envio.credencial, format!("!'{}' auth git-credential", gh.display()));
    let pedidos = m.lee("pedidos.txt");
    let orden = "pr create --repo ana/tienda --head=hilo/pago --base=main --title=--web Pago --body-file - --draft";
    assert!(pedidos.contains(orden), "{pedidos}");
    assert_eq!(m.lee("escrito.txt"), "Cobra; $(rm -rf /)");
}

#[test]
fn rf_41_si_ya_hay_pull_request_no_abre_otro() {
    let m = Mundo::nuevo();
    m.contesta("pr-list.json", r#"[{"number":15,"isCrossRepository":false}]"#);
    let nuevo = NuevoPull { titulo: "Pago".into(), cuerpo: String::new(), borrador: false };
    assert_eq!(m.github.publicar(&m.copia(), "c1", Some(nuevo)).unwrap(), Some(15));
    assert!(!m.lee("pedidos.txt").contains("pr create"));
}

#[test]
fn rf_41_no_publica_lo_que_no_se_vio_ni_en_la_principal() {
    let m = Mundo::nuevo();
    let falla = |esperado: ErrorGitHub, commit: &str| {
        assert_eq!(m.github.publicar(&m.copia(), commit, None), Err(esperado));
        assert!(m.git.publicados.lock().unwrap().is_empty());
    };
    falla(ErrorGitHub::Cambio, "c0");
    m.git.salir.lock().unwrap().sin_guardar = 1;
    falla(ErrorGitHub::SinGuardar, "c1");
    m.git.salir.lock().unwrap().sin_guardar = 0;
    m.git.salir.lock().unwrap().rama = "main".into();
    falla(ErrorGitHub::RamaPrincipal, "c1");
    m.git.salir.lock().unwrap().rama = "hilo/pago".into();
    m.contesta("repo-view.json", r#"{"nameWithOwner":"ana/tienda","viewerPermission":"READ"}"#);
    falla(ErrorGitHub::SinPermiso, "c1");
    *m.git.remoto.lock().unwrap() = Some("https://github.com.malo.test/ana/tienda".into());
    falla(ErrorGitHub::SinRemoto, "c1");
}

#[test]
fn rf_45_une_solo_lo_que_se_vio_y_si_esta_listo() {
    let m = Mundo::nuevo();
    m.contesta("pr-view.json", &pull(RESTO));
    assert_eq!(m.github.unir(&m.copia(), 15, "c0"), Err(ErrorGitHub::Cambio));
    m.contesta("pr-view.json", &pull(RESTO).replace("\"isDraft\":false", "\"isDraft\":true"));
    assert!(m.github.unir(&m.copia(), 15, "c1").is_err());
    assert!(!m.lee("pedidos.txt").contains("pr merge"));
    m.contesta("pr-view.json", &pull(RESTO));
    m.github.unir(&m.copia(), 15, "c1").unwrap();
    assert!(m.lee("pedidos.txt").contains("pr merge 15 --repo ana/tienda --merge --match-head-commit c1"));
    m.contesta("repo-view.json", r#"{"mergeCommitAllowed":false,"squashMergeAllowed":true}"#);
    m.github.unir(&m.copia(), 15, "c1").unwrap();
    assert!(m.lee("pedidos.txt").contains("--squash --match-head-commit c1"), "como el repositorio deja");
    m.contesta("pr-merge.falla", "GraphQL: Head branch was modified. Review and try the merge again.");
    assert_eq!(m.github.unir(&m.copia(), 15, "c1"), Err(ErrorGitHub::Cambio));
}

#[test]
fn rf_45_comentar_y_pedir_revision() {
    let m = Mundo::nuevo();
    assert_eq!(m.github.comentar(&m.copia(), 15, "  \n"), Err(ErrorGitHub::TextoVacio));
    m.github.comentar(&m.copia(), 15, "Listo.\n--web").unwrap();
    assert_eq!(m.lee("escrito.txt"), "Listo.\n--web");
    assert_eq!(m.github.pedir_revision(&m.copia(), 15, "luis --body x"), Err(ErrorGitHub::NoExiste));
    m.github.pedir_revision(&m.copia(), 15, " @luis ").unwrap();
    assert!(m.lee("pedidos.txt").contains("pr edit 15 --repo ana/tienda --add-reviewer=luis"));
}

#[test]
fn rnf_06_apagado_no_abre_gh() {
    let m = Mundo::nuevo();
    let mut ajustes = nucleo::leer_ajustes(&m.base).unwrap();
    ajustes.github = false;
    nucleo::guardar_ajustes(&m.base, &ajustes).unwrap();
    assert_eq!(m.github.repositorio(&m.copia()), Err(ErrorGitHub::Apagado));
    assert_eq!(m.github.pulls(&m.copia()), Err(ErrorGitHub::Apagado));
    assert_eq!(m.github.publicar(&m.copia(), "c1", None), Err(ErrorGitHub::Apagado));
    assert_eq!(m.lee("pedidos.txt"), "");
}

#[test]
fn rf_41_sin_gh_o_sin_sesion_se_dice() {
    let m = Mundo::nuevo();
    m.contesta("repo-view.falla", "HTTP 401: Bad credentials (https://api.github.com/graphql)");
    assert_eq!(m.github.repositorio(&m.copia()), Err(ErrorGitHub::SinSesion));
    let sin = ModuloGitHub::con_programa(m.base.clone(), m.git.clone(), m.carpeta.path().join("no-hay"));
    assert_eq!(sin.repositorio(&m.copia()), Err(ErrorGitHub::SinPrograma));
    *m.git.remoto.lock().unwrap() = None;
    assert_eq!(m.github.repositorio(&m.copia()), Err(ErrorGitHub::SinRemoto));
}

#[test]
fn rf_85_hay_una_version_y_se_baja() {
    let m = Mundo::nuevo();
    m.contesta("release-download.json", r#"{"version":"9.9.9","notes":"Más rápida"}"#);
    assert_eq!(m.github.ultima_version().unwrap().as_deref(), Some(r#"{"version":"9.9.9","notes":"Más rápida"}"#));
    assert!(!m.github.bajar_de_version("9.9.9", "Malacate_9.9.9_amd64.deb").unwrap().is_empty());
    let pedidos = m.lee("pedidos.txt");
    assert!(pedidos.contains("release download --repo MiguelRumbo/Malacate-AI --pattern latest.json --output -"));
    assert!(pedidos.contains(
        "release download v9.9.9 --repo MiguelRumbo/Malacate-AI --pattern Malacate_9.9.9_amd64.deb --output -"
    ));
}

#[test]
fn rf_85_sin_version_sin_sesion_o_sin_permiso() {
    let m = Mundo::nuevo();
    m.contesta("release-download.falla", "no assets match the file pattern");
    assert_eq!(m.github.ultima_version(), Ok(None));
    m.contesta("release-download.falla", "release not found");
    assert_eq!(m.github.ultima_version(), Ok(None));
    m.contesta("api.falla", "gh: Not Found (HTTP 404)");
    assert_eq!(m.github.ultima_version(), Err(ErrorGitHub::SinPermiso));
    m.contesta("release-download.falla", "HTTP 401: Bad credentials");
    assert_eq!(m.github.ultima_version(), Err(ErrorGitHub::SinSesion));
}

#[test]
fn rf_85_un_nombre_raro_no_llega_a_gh() {
    let m = Mundo::nuevo();
    assert_eq!(m.github.bajar_de_version("-R", "a.exe"), Err(ErrorGitHub::NoExiste));
    assert_eq!(m.github.bajar_de_version("9.9.9", "*"), Err(ErrorGitHub::NoExiste));
    assert_eq!(m.lee("pedidos.txt"), "");
}
