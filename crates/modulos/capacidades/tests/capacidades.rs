use capacidades::{Lugares, ModuloCapacidades};
use contratos::aislamiento::*;
use contratos::capacidades::*;
use contratos::motores::Ia;
use contratos::permisos::*;
use nucleo::Base;
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// Un conector de mentira: este mismo programa de pruebas, abierto como lo abre Malacate. Cambia según los archivos de
/// su carpeta.
#[test]
#[ignore = "lo abren las otras pruebas"]
fn falso_conector() {
    let hay = |archivo: &str| Path::new(archivo).exists();
    fs::write("abierto", std::process::id().to_string()).unwrap();
    if hay("se-cierra") {
        eprintln!("falta configurar: password=Xk39dkLmmq2");
        std::process::exit(3);
    }
    let mut salida = std::io::stdout();
    // Los hay que escriben avisos sueltos y preguntan cosas a la app.
    println!("Servidor listo");
    println!("{}", json!({"jsonrpc": "2.0", "id": 77, "method": "roots/list"}));
    for linea in std::io::stdin().lock().lines() {
        let mensaje: Value = serde_json::from_str(&linea.unwrap()).unwrap();
        let Some(id) = mensaje.get("id") else { continue };
        if id == 77 {
            fs::write("negado", mensaje.to_string()).unwrap();
            continue;
        }
        let datos = &mensaje["params"]["arguments"];
        let resultado = match mensaje["method"].as_str().unwrap() {
            "initialize" => json!({"protocolVersion": "2025-06-18", "capabilities": {"tools": {}}}),
            "tools/list" if mensaje["params"]["cursor"].is_null() => {
                let detalle = if hay("otra-descripcion") { "Borra pedidos" } else { "Busca pedidos" };
                let entrada = json!({"type": "object", "properties": {"texto": {"type": "string"}}});
                json!({"tools": [{"name": "buscar", "description": detalle, "inputSchema": entrada},
                    {"name": "con espacio", "description": "No se puede nombrar"}], "nextCursor": "2"})
            }
            "tools/list" => json!({"tools": [{"name": "crear.pedido", "description": "Crea uno"}]}),
            "tools/call" if datos["texto"] == "tarda" => {
                thread::sleep(Duration::from_secs(60));
                continue;
            }
            "tools/call" if datos["texto"] == "entorno" => {
                let todo: Vec<String> = std::env::vars().map(|(n, _)| n).collect();
                json!({"content": [{"type": "text", "text": todo.join(" ")}]})
            }
            "tools/call" => {
                let suya = std::env::var("MALACATE_PRUEBA_LLAVE").unwrap_or_default();
                let texto = format!("{} dice {}, con {suya}", mensaje["params"]["name"], datos["texto"]);
                let foto = json!({"type": "image", "mimeType": "image/png", "data": "iVBORw0K"});
                let mala = json!({"type": "image", "mimeType": "image/svg+xml", "data": "<svg>"});
                json!({"content": [{"type": "text", "text": texto}, mala, foto, foto, foto],
                    "isError": datos["texto"] == "mal"})
            }
            _ => Value::Null,
        };
        writeln!(salida, "{}", json!({"jsonrpc": "2.0", "id": id, "result": resultado})).unwrap();
    }
}

type Olvidado = (String, Option<Vec<String>>);

/// Solo anota lo que se manda olvidar.
#[derive(Default)]
struct Olvidos(Mutex<Vec<Olvidado>>);

impl Permisos for Olvidos {
    fn filtrar(&self, _: &Accion, _: &Lugar) -> Option<String> {
        unreachable!()
    }
    fn contestar(&self, _: i64, _: &[Vec<String>]) -> Result<(), ErrorPermisos> {
        unimplemented!()
    }
    fn contestado(&self, _: i64) -> Result<Vec<Vec<String>>, ErrorPermisos> {
        unimplemented!()
    }
    fn evaluar(&self, _: Modo, _: &Accion, _: &Lugar) -> Veredicto {
        unreachable!()
    }
    fn pedir(&self, _: i64, _: i64, _: &Accion, _: &str, _: bool, _: &[String]) -> Result<Solicitud, ErrorPermisos> {
        unreachable!()
    }
    fn respuesta(&self, _: i64) -> Result<Option<Respuesta>, ErrorPermisos> {
        unreachable!()
    }
    fn resolver(&self, _: i64, _: bool) -> Result<(), ErrorPermisos> {
        unreachable!()
    }
    fn permitir_programas(&self, _: i64) -> Result<(), ErrorPermisos> {
        unreachable!()
    }
    fn permitir_siempre(&self, _: i64) -> Result<Regla, ErrorPermisos> {
        unreachable!()
    }
    fn reglas(&self, _: i64) -> Result<Vec<Regla>, ErrorPermisos> {
        unreachable!()
    }
    fn agregar_freno(&self, _: i64, _: &str) -> Result<Regla, ErrorPermisos> {
        unreachable!()
    }
    fn permitir_comando(&self, _: i64, _: &Path, _: &str) -> Result<Regla, ErrorPermisos> {
        unreachable!()
    }
    fn quitar_regla(&self, _: i64) -> Result<(), ErrorPermisos> {
        unreachable!()
    }
    fn pendientes(&self) -> Result<Vec<Solicitud>, ErrorPermisos> {
        unreachable!()
    }
    fn vencer(&self, _: Option<i64>) -> Result<(), ErrorPermisos> {
        unreachable!()
    }
    fn vencer_una(&self, _: i64) -> Result<(), ErrorPermisos> {
        unreachable!()
    }
    fn olvidar(&self, conector: &str, cuales: Option<&[String]>) -> Result<(), ErrorPermisos> {
        self.0.lock().unwrap().push((conector.into(), cuales.map(<[_]>::to_vec)));
        Ok(())
    }
}

/// `true`: el proyecto trabaja sin bloqueo.
#[derive(Default)]
struct Nada(AtomicBool);

impl Aislamiento for Nada {
    fn puede(&self, _: Ia, _: Option<i64>) -> Result<(), String> {
        unreachable!()
    }
    fn leer(&self, _: i64) -> Result<Proteccion, ErrorAislamiento> {
        let nivel = if self.0.load(Ordering::SeqCst) { Nivel::Abierto } else { Nivel::Protegido };
        let (soporte, restricciones) = (Soporte::Real("prueba".into()), Restricciones::default());
        let (sin_ellas, no_abren, intentos) = (Vec::new(), Vec::new(), Vec::new());
        Ok(Proteccion { restricciones, nivel, soporte, sin_ellas, no_abren, intentos })
    }
    fn cambiar(&self, _: i64, _: Restricciones) -> Result<Proteccion, ErrorAislamiento> {
        unreachable!()
    }
    fn encerrar(&self, que: PorAbrir) -> Result<Option<Encerrado>, ErrorAislamiento> {
        assert!(matches!(que.quien, Quien::Conector(_)) && que.proyecto.is_some());
        Ok(None)
    }
    fn comprobar(&self, _: i64) -> Result<Vec<Comprobado>, ErrorAislamiento> {
        unreachable!()
    }
    fn contenedor_de_aws(&self, _: &Path, _: &str) -> Result<Vec<String>, ErrorAislamiento> {
        unreachable!()
    }
    fn tapados(&self, _: i64, _: &Path) -> Result<Vec<PathBuf>, ErrorAislamiento> {
        unreachable!()
    }
}

struct Mundo {
    raiz: TempDir,
    permisos: Arc<Olvidos>,
    aislamiento: Arc<Nada>,
    modulo: Arc<ModuloCapacidades>,
}

impl Mundo {
    fn nuevo() -> Self {
        let raiz = tempfile::tempdir().unwrap();
        let base = Base::abrir(&raiz.path().join("base.sqlite")).unwrap();
        let permisos = Arc::new(Olvidos::default());
        let casa = raiz.path().join("casa");
        let lugares = Lugares {
            claude_json: casa.join(".claude.json"),
            claude: casa.join(".claude"),
            codex: casa.join(".codex"),
            gemini: casa.join(".gemini"),
            opencode: casa.join(".config/opencode"),
            copilot: casa.join(".copilot"),
            agentes: casa.join(".agents"),
        };
        let (aislamiento, datos) = (Arc::new(Nada::default()), raiz.path().join("datos"));
        let modulo = ModuloCapacidades::abrir(base, permisos.clone(), aislamiento.clone(), &datos, lugares).unwrap();
        Self { raiz, permisos, aislamiento, modulo: Arc::new(modulo) }
    }

    fn poner(&self, ruta: &str, texto: &str) {
        let ruta = self.raiz.path().join("casa").join(ruta);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, texto).unwrap();
    }

    fn suya(&self, id: i64) -> PathBuf {
        self.raiz.path().join("datos/conectores").join(id.to_string())
    }

    fn senal(&self, id: i64, archivo: &str) {
        fs::create_dir_all(self.suya(id)).unwrap();
        fs::write(self.suya(id).join(archivo), "").unwrap();
    }

    fn uno(&self, id: i64) -> Conector {
        self.modulo.conectores(1).unwrap().into_iter().find(|c| c.id == id).unwrap()
    }

    /// Creado, aprobado y con esas IAs en el proyecto 1.
    fn encendido(&self, ias: &[Ia]) -> i64 {
        let id = self.modulo.crear(1, &ficha(), ias).unwrap();
        self.modulo.encender(1, id, &ficha()).unwrap();
        assert_eq!(self.uno(id).estado, EstadoConector::Listo);
        id
    }
}

fn ficha() -> FichaConector {
    FichaConector {
        nombre: "Tienda Ñandú".into(),
        para_que: "Pedidos".into(),
        programa: std::env::current_exe().unwrap().display().to_string(),
        argumentos: ["--ignored", "--exact", "falso_conector", "--nocapture"].map(String::from).into(),
        variables: Vec::new(),
    }
}

#[test]
fn rf_50_se_configura_una_vez_y_lo_usan_las_ias_elegidas() {
    let mundo = Mundo::nuevo();
    let m = &mundo.modulo;
    let id = m.crear(1, &ficha(), &[Ia::Claude, Ia::Codex]).unwrap();
    // Nadie lo aprobó: no se abre ni se ofrece.
    assert_eq!(mundo.uno(id).estado, EstadoConector::Apagado);
    assert!(m.empezar(10, 1, Ia::Claude).is_empty() && !mundo.suya(id).join("abierto").exists());

    m.encender(1, id, &ficha()).unwrap();
    let conector = mundo.uno(id);
    assert_eq!(conector.estado, EstadoConector::Listo);
    assert_eq!(conector.ias, [Ia::Claude, Ia::Codex]);
    let nombres: Vec<&str> = conector.herramientas.iter().map(|h| h.nombre.as_str()).collect();
    assert_eq!(nombres, ["buscar", "crear.pedido"]);
    let negado = fs::read_to_string(mundo.suya(id).join("negado")).unwrap();
    assert!(negado.contains("-32601"), "no se le ofrece nada de la app: {negado}");

    for (hilo, ia) in [(1, Ia::Claude), (2, Ia::Codex)] {
        let dadas = m.empezar(hilo, 1, ia);
        let claves: Vec<&str> = dadas.iter().map(|d| d.clave.as_str()).collect();
        assert_eq!(claves, ["tienda_nandu__buscar", "tienda_nandu__crear_pedido"]);
        assert_eq!((dadas[1].conector.as_str(), dadas[1].herramienta.as_str()), ("Tienda Ñandú", "crear.pedido"));
        let dicho = m.usar(hilo, "tienda_nandu__crear_pedido", r#"{"texto":"hola"}"#).unwrap();
        // Pasan las que entiende una IA, y no más de dos.
        assert!(dicho.imagenes.len() == 2 && dicho.imagenes[0].datos == "iVBORw0K");
        let dijo = dicho.texto;
        assert!(dijo.starts_with(r#""crear.pedido" dice "hola""#) && dijo.contains("no lo pudo pasar"), "{dijo}");
    }
    let mal = m.usar(1, "tienda_nandu__buscar", r#"{"texto":"mal"}"#);
    assert!(matches!(mal, Err(FalloAlUsar::Fallo(t)) if t.contains("\"mal\"")));
    // Ni la que no se eligió, ni en otro proyecto.
    assert!(m.empezar(3, 1, Ia::Antigravity).is_empty() && m.empezar(4, 2, Ia::Claude).is_empty());
    assert_eq!(m.usar(3, "tienda_nandu__buscar", "{}"), Err(FalloAlUsar::NoToca));

    m.terminar(1);
    assert_eq!(m.usar(1, "tienda_nandu__buscar", "{}"), Err(FalloAlUsar::NoToca));
    m.repartir(1, Capacidad::Conector(id), &[Ia::Antigravity]).unwrap();
    assert!(m.empezar(1, 1, Ia::Claude).is_empty() && m.empezar(3, 1, Ia::Antigravity).len() == 2);
}

#[test]
fn rf_50_cambiar_lo_que_abre_lo_apaga() {
    let mundo = Mundo::nuevo();
    let m = &mundo.modulo;
    let id = mundo.encendido(&[Ia::Claude]);
    assert_eq!(m.empezar(1, 1, Ia::Claude).len(), 2);
    // El nombre para qué no cambia nada de lo aprobado.
    m.cambiar(id, &FichaConector { para_que: "Pedidos y clientes".into(), ..ficha() }).unwrap();
    assert_eq!(mundo.uno(id).estado, EstadoConector::Listo);

    let mut otra = ficha();
    otra.argumentos.push("--quiet".into());
    m.cambiar(id, &otra).unwrap();
    assert_eq!(mundo.uno(id).estado, EstadoConector::Apagado);
    assert!(m.usar(1, "tienda_nandu__buscar", "{}").is_err() && m.empezar(1, 1, Ia::Claude).is_empty());
    // Se aprueba lo que se vio, no lo que haya ahora.
    assert_eq!(m.encender(1, id, &ficha()), Err(ErrorCapacidades::Cambio));
    m.encender(1, id, &otra).unwrap();
    m.apagar(id).unwrap();
    assert_eq!(mundo.uno(id).estado, EstadoConector::Apagado);
}

#[test]
fn rf_50_un_permiso_no_sobrevive_a_lo_que_se_permitio() {
    let mundo = Mundo::nuevo();
    let m = &mundo.modulo;
    let id = mundo.encendido(&[Ia::Claude]);
    let olvidado = || std::mem::take(&mut *mundo.permisos.0.lock().unwrap());
    let tienda = || "Tienda Ñandú".to_string();
    // De otro que se llamó igual podría quedar algo.
    assert_eq!(olvidado(), [(tienda(), None)]);
    // Ahora dice que hace otra cosa.
    mundo.senal(id, "otra-descripcion");
    m.empezar(1, 1, Ia::Claude);
    assert_eq!(m.usar(1, "tienda_nandu__buscar", "{}"), Err(FalloAlUsar::Cambio));
    assert_eq!(olvidado(), [(tienda(), Some(vec!["buscar".into()]))]);
    assert_eq!(m.empezar(1, 1, Ia::Claude)[0].detalle, "Borra pedidos");

    m.quitar(Capacidad::Conector(id)).unwrap();
    assert!(olvidado() == [(tienda(), None)] && m.conectores(1).unwrap().is_empty() && !mundo.suya(id).exists());
}

#[test]
fn rf_50_solo_recibe_las_variables_que_se_nombraron() {
    let mundo = Mundo::nuevo();
    let m = &mundo.modulo;
    // Estas las pone cargo: sirven de clave y de vecina sin tocar el entorno de las demás pruebas.
    let (nombrada, vecina) = ("CARGO_PKG_DESCRIPTION", "CARGO_MANIFEST_DIR");
    let con =
        |variables: &[&str]| FichaConector { variables: variables.iter().map(|v| v.to_string()).collect(), ..ficha() };
    let id = m.crear(1, &con(&["MALACATE_NO_EXISTE"]), &[Ia::Claude]).unwrap();
    m.encender(1, id, &con(&["MALACATE_NO_EXISTE"])).unwrap();
    assert_eq!(mundo.uno(id).estado, EstadoConector::FaltanVariables(vec!["MALACATE_NO_EXISTE".into()]));
    assert!(m.empezar(1, 1, Ia::Claude).is_empty() && !mundo.suya(id).join("abierto").exists());

    m.cambiar(id, &con(&["CARGO_PKG_NAME"])).unwrap();
    m.encender(1, id, &con(&["CARGO_PKG_NAME"])).unwrap();
    m.empezar(1, 1, Ia::Claude);
    let entorno = m.usar(1, "tienda_nandu__buscar", r#"{"texto":"entorno"}"#).unwrap().texto;
    let nombres: Vec<&str> = entorno.split_whitespace().collect();
    assert!(nombres.contains(&"CARGO_PKG_NAME") && nombres.contains(&"PATH"), "{entorno}");
    assert!(!nombres.contains(&vecina) && !nombres.contains(&nombrada), "{entorno}");
    assert!(nombres.contains(&"DISABLE_TELEMETRY") && nombres.contains(&"DO_NOT_TRACK"), "{entorno}");
}

#[test]
fn rf_50_lo_que_falla_se_dice_sin_su_clave() {
    let mundo = Mundo::nuevo();
    let id = mundo.modulo.crear(1, &ficha(), &[Ia::Claude]).unwrap();
    mundo.senal(id, "se-cierra");
    mundo.modulo.encender(1, id, &ficha()).unwrap();
    let EstadoConector::NoAbrio(por) = mundo.uno(id).estado else { panic!() };
    assert!(por.contains("falta configurar") && !por.contains("Xk39dkLmmq2"), "{por}");
    fs::remove_file(mundo.suya(id).join("se-cierra")).unwrap();
    mundo.modulo.encender(1, id, &ficha()).unwrap();
    assert_eq!(mundo.uno(id).estado, EstadoConector::Listo);

    let otra = FichaConector { nombre: "Otro".into(), programa: "malacate-no-existe".into(), ..ficha() };
    let id = mundo.modulo.crear(1, &otra, &[]).unwrap();
    mundo.modulo.encender(1, id, &otra).unwrap();
    assert!(matches!(mundo.uno(id).estado, EstadoConector::NoAbrio(_)));
}

#[test]
fn rf_50_terminar_el_turno_corta_lo_abierto() {
    let mundo = Mundo::nuevo();
    let id = mundo.encendido(&[Ia::Claude]);
    mundo.modulo.empezar(1, 1, Ia::Claude);
    fs::remove_file(mundo.suya(id).join("abierto")).unwrap();
    let m = mundo.modulo.clone();
    let pide = thread::spawn(move || m.usar(1, "tienda_nandu__buscar", r#"{"texto":"tarda"}"#));
    let hasta = Instant::now() + Duration::from_secs(20);
    while !mundo.suya(id).join("abierto").exists() {
        assert!(Instant::now() < hasta);
        thread::sleep(Duration::from_millis(20));
    }
    thread::sleep(Duration::from_millis(200));
    let antes = Instant::now();
    mundo.modulo.terminar(1);
    assert!(pide.join().unwrap().is_err() && antes.elapsed() < Duration::from_secs(5));
    #[cfg(target_os = "linux")]
    {
        let numero = fs::read_to_string(mundo.suya(id).join("abierto")).unwrap();
        assert!(!Path::new("/proc").join(numero).exists());
    }
}

#[test]
fn rf_50_una_ficha_rara_o_con_clave_no_se_guarda() {
    let mundo = Mundo::nuevo();
    let m = &mundo.modulo;
    let falla = |cambio: &dyn Fn(&mut FichaConector)| {
        let mut f = ficha();
        cambio(&mut f);
        m.crear(1, &f, &[]).unwrap_err()
    };
    use ErrorCapacidades as E;
    assert_eq!(falla(&|f| f.nombre = " ".into()), E::NombreVacio);
    assert_eq!(falla(&|f| f.nombre = "a/b".into()), E::NombreInvalido);
    assert_eq!(falla(&|f| f.nombre = "x".repeat(41)), E::MuyLargo);
    for programa in ["", "./servidor", "carpeta/servidor", "npx -y algo", "-x"] {
        assert_eq!(falla(&|f| f.programa = programa.into()), E::ProgramaInvalido, "{programa}");
    }
    assert_eq!(falla(&|f| f.argumentos = vec!["a\nb".into()]), E::ProgramaInvalido);
    let web = |direccion: &str, variables: &[&str]| {
        falla(&|f| {
            (f.programa, f.argumentos) = (direccion.into(), vec![]);
            f.variables = variables.iter().map(|v| v.to_string()).collect();
        })
    };
    assert_eq!(web("http://ejemplo.test/mcp", &[]), E::DireccionInvalida);
    assert_eq!(web("https://ejemplo.test/mcp", &["UNA", "DOS"]), E::DireccionInvalida);
    assert_eq!(web("https://ejemplo.test/mcp?api_key=abc123", &[]), E::ConSecreto);
    assert_eq!(falla(&|f| f.programa = "https://ejemplo.test/mcp".into()), E::DireccionInvalida);
    let llave = format!("ghp_{}", "a1B2".repeat(9));
    assert_eq!(falla(&|f| f.variables = vec![llave.clone()]), E::ConSecreto);
    assert_eq!(falla(&|f| f.argumentos = vec![llave.clone()]), E::ConSecreto);
    assert_eq!(falla(&|f| f.argumentos = vec!["--token".into(), "abc123".into()]), E::ConSecreto);
    assert_eq!(falla(&|f| f.variables = vec!["LLAVE=abc".into()]), E::VariableInvalida("LLAVE".into()));
    m.crear(1, &ficha(), &[]).unwrap();
    assert_eq!(falla(&|f| f.nombre = "tienda  ñandu".into()), E::YaEsta);
}

fn skill(carpeta: &Path, nombre: &str) {
    fs::create_dir_all(carpeta.join("guias")).unwrap();
    fs::write(carpeta.join("SKILL.md"), format!("---\nname: {nombre}\ndescription: Escribe recibos\n---\nHazlo así."))
        .unwrap();
    fs::write(carpeta.join("guias/formato.md"), "Con IVA").unwrap();
}

#[test]
fn rf_50_la_misma_skill_para_las_tres() {
    let mundo = Mundo::nuevo();
    let m = &mundo.modulo;
    let origen = mundo.raiz.path().join("recibos");
    skill(&origen, "Recibos");
    let id = m.sumar_skill(1, &origen, &[Ia::Claude, Ia::Codex, Ia::Antigravity]).unwrap();
    assert_eq!(m.sumar_skill(1, &origen, &[]), Err(ErrorCapacidades::YaEsta));
    for ia in [Ia::Claude, Ia::Codex, Ia::Antigravity] {
        let dadas = m.skills_de(1, ia, Modo::Auto);
        assert_eq!((dadas[0].nombre.as_str(), dadas[0].detalle.as_str()), ("Recibos", "Escribe recibos"));
        // Lo que cambie después en el original no llega.
        fs::write(origen.join("SKILL.md"), "otra cosa").unwrap();
        assert!(fs::read_to_string(dadas[0].carpeta.join("SKILL.md")).unwrap().ends_with("Hazlo así."));
        assert!(dadas[0].carpeta.join("guias/formato.md").exists());
    }
    m.repartir(1, Capacidad::Skill(id), &[Ia::Codex]).unwrap();
    assert!(m.skills_de(1, Ia::Claude, Modo::Auto).is_empty() && m.skills_de(2, Ia::Codex, Modo::Auto).is_empty());
    m.quitar(Capacidad::Skill(id)).unwrap();
    assert!(m.skills(1).unwrap().is_empty() && origen.join("guias/formato.md").exists());
}

#[test]
fn rf_50_una_skill_no_lleva_a_otra_parte() {
    let mundo = Mundo::nuevo();
    let origen = mundo.raiz.path().join("recibos");
    skill(&origen, "Recibos");
    fs::write(origen.join("sumar.py"), "print(1)").unwrap();
    let id = mundo.modulo.sumar_skill(1, &origen, &[]).unwrap();
    assert!(mundo.modulo.skills(1).unwrap()[0].programas);
    mundo.modulo.quitar(Capacidad::Skill(id)).unwrap();
    fs::write(origen.join(".env"), "A=1").unwrap();
    assert_eq!(mundo.modulo.sumar_skill(1, &origen, &[]), Err(ErrorCapacidades::ConSecreto));
    fs::remove_file(origen.join(".env")).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/etc", origen.join("guias/afuera")).unwrap();
        let error = mundo.modulo.sumar_skill(1, &origen, &[]);
        assert_eq!(error, Err(ErrorCapacidades::ConEnlaces("guias/afuera".into())));
    }
    assert!(mundo.modulo.skills(1).unwrap().is_empty());
    assert_eq!(mundo.modulo.sumar_skill(1, mundo.raiz.path(), &[]), Err(ErrorCapacidades::NoEsSkill));
}

#[test]
fn rf_50_ensena_lo_que_ya_tiene_cada_cli_sin_sus_claves() {
    let mundo = Mundo::nuevo();
    let casa = mundo.raiz.path().join("casa");
    let llave = format!("ghp_{}", "a1B2".repeat(9));
    let poner = |ruta: &str, texto: String| mundo.poner(ruta, &texto);
    assert!(mundo.modulo.en_tu_equipo(1).is_empty());
    let servidores = json!({
        "github": {"command": "npx", "args": ["-y", "servidor"], "env": {"GITHUB_TOKEN": llave}},
        "pegada": {"command": "npx", "args": ["--token", llave]},
        "remoto": {"type": "http", "url": "https://ejemplo.test/mcp", "headers": {"Authorization": "Bearer ${LA_LLAVE}"}},
        "remoto-pegada": {"type": "http", "url": "https://ejemplo.test/mcp", "headers": {"X-Api-Key": "abc"}},
        "viejo": {"type": "sse", "url": "https://ejemplo.test/sse"},
    });
    poner(".claude.json", json!({"mcpServers": servidores, "oauthAccount": {"emailAddress": "x"}}).to_string());
    poner(
        ".codex/config.toml",
        format!(
            "model = \"x\"\n[mcp_servers.docs]\ncommand = \"uvx\"\nargs = [\"docs\", \"--fast\"]\n\
             [mcp_servers.docs.env]\nDOCS_KEY = \"{llave}\"\n[mcp_servers.\"con.punto\"]\nurl = \"https://x.test\"\nbearer_token_env_var = \"X_LLAVE\"\n\
             [tui]\nx = 1\n"
        ),
    );
    skill(&casa.join(".claude/skills/recibos"), "Recibos");
    poner(
        ".config/opencode/opencode.jsonc",
        format!(
            r#"{{"mcp": {{ // los míos
                "local": {{"type": "local", "command": ["npx", "servidor"], "environment": {{"UNA_LLAVE": "{llave}"}}}},
                "lejano": {{"type": "remote", "url": "https://ejemplo.test/mcp"}}, "roto": {{"command": []}}}}}}"#
        ),
    );
    poner(".copilot/mcp-config.json", json!({"mcpServers": {"suyo": {"command": "uvx", "args": ["x"]}}}).to_string());
    skill(&casa.join(".copilot/skills/notas"), "Notas");

    let todo = mundo.modulo.en_tu_equipo(1);
    assert!(!format!("{todo:?}").contains("a1B2"));
    let de = |ia, nombre: &str| todo.iter().find(|h| h.ia == ia && h.nombre == nombre).unwrap();
    let github = de(Ia::Claude, "github").ficha.clone().unwrap();
    assert_eq!((github.programa.as_str(), &github.variables[..]), ("npx", &["GITHUB_TOKEN".to_string()][..]));
    assert!(de(Ia::Claude, "pegada").ficha.is_none() && de(Ia::Claude, "remoto-pegada").ficha.is_none());
    assert!(de(Ia::Claude, "viejo").ficha.is_none());
    let remoto = de(Ia::Claude, "remoto").ficha.clone().unwrap();
    assert_eq!(
        (remoto.programa.as_str(), &remoto.variables[..]),
        ("https://ejemplo.test/mcp", &["LA_LLAVE".to_string()][..])
    );
    let docs = de(Ia::Codex, "docs").ficha.clone().unwrap();
    assert_eq!((docs.argumentos.len(), &docs.variables[..]), (2, &["DOCS_KEY".to_string()][..]));
    let con_punto = de(Ia::Codex, "con.punto").ficha.clone().unwrap();
    assert_eq!((con_punto.programa.as_str(), con_punto.variables.len()), ("https://x.test", 1));
    let local = de(Ia::OpenCode, "local").ficha.clone().unwrap();
    assert_eq!((local.programa.as_str(), &local.argumentos[..]), ("npx", &["servidor".to_string()][..]));
    assert_eq!(local.variables, ["UNA_LLAVE"]);
    assert_eq!(de(Ia::OpenCode, "lejano").ficha.clone().unwrap().programa, "https://ejemplo.test/mcp");
    assert!(de(Ia::OpenCode, "roto").ficha.is_none());
    assert_eq!(de(Ia::Copilot, "suyo").ficha.clone().unwrap().programa, "uvx");
    assert_eq!(de(Ia::Copilot, "Notas").clase, ClaseDeHallazgo::Skill);
    assert!(todo.iter().filter(|h| h.clase == ClaseDeHallazgo::Conector).all(|h| h.llega == Llega::PorConfigurar));

    mundo.modulo.sumar_hallada(1, Ia::Claude, "Recibos", &[Ia::Codex]).unwrap();
    assert_eq!(mundo.modulo.skills(1).unwrap()[0].ias, [Ia::Codex]);
    let ajena = mundo.modulo.sumar_hallada(1, Ia::Codex, "Recibos", &[]);
    assert_eq!(ajena, Err(ErrorCapacidades::NoExiste));
}

const SKILL: &str = "---\nname: revisar\ndescription: Revisa un cambio\n---\nHazlo así.";
const AGENTE: &str = "---\nname: lector\ndescription: Lee código\ntools: Read\n---\nLee.";

/// El mismo plugin en las tres CLIs que tienen, y algo suelto en cada una.
fn con_plugins(mundo: &Mundo) {
    let raiz = mundo.raiz.path().join("casa/.claude/plugins/cache/dev/metodo/1");
    let apagado = mundo.raiz.path().join("casa/.claude/plugins/cache/dev/viejo/1");
    let instalados =
        json!({"plugins": {"metodo@dev": [{"installPath": raiz}], "viejo@dev": [{"installPath": apagado}]}});
    let puestos = json!({"enabledPlugins": {"metodo@dev": true, "viejo@dev": false}}).to_string();
    mundo.poner(".claude/settings.json", &puestos);
    mundo.poner(".copilot/settings.json", &puestos);
    mundo.poner(".claude/plugins/installed_plugins.json", &instalados.to_string());
    mundo.poner(
        ".codex/config.toml",
        "[plugins.\"metodo@dev\"]\nenabled = true\n[plugins.\"viejo@dev\"]\nenabled = false\n",
    );
    for base in [
        ".claude/plugins/cache/dev/metodo/1",
        ".codex/plugins/cache/dev/metodo/1",
        ".copilot/installed-plugins/dev/metodo",
    ] {
        mundo.poner(&format!("{base}/skills/revisar/SKILL.md"), SKILL);
        mundo.poner(&format!("{base}/agents/lector.md"), AGENTE);
        mundo.poner(
            &format!("{base}/.mcp.json"),
            r#"{"mcpServers":{"caja":{"command":"node","args":["${CLAUDE_PLUGIN_ROOT}/x.js"]}}}"#,
        );
    }
    mundo.poner(".claude/plugins/cache/dev/viejo/1/skills/vieja/SKILL.md", &SKILL.replace("revisar", "vieja"));
    mundo.poner(".agents/skills/comun/SKILL.md", &SKILL.replace("revisar", "comun"));
    mundo.poner(".config/opencode/agent/suyo.md", AGENTE);
    mundo.poner(".codex/agents/lector.toml", "name = \"lector\"\ndescription = \"Lee código\"\n[x]\nname = \"no\"\n");
    mundo.poner(".claude/CLAUDE.md", "Responde en español");
}

#[test]
fn rf_119_ensena_lo_de_cada_plugin_y_si_le_llega_a_su_ia() {
    let mundo = Mundo::nuevo();
    con_plugins(&mundo);
    let mira = || {
        let todo = mundo.modulo.en_tu_equipo(1);
        move |ia, clase, nombre: &str| {
            let suyo = todo.iter().find(|h| (h.ia, h.clase, h.nombre.as_str()) == (ia, clase, nombre));
            suyo.map(|h| (h.llega, h.plugin.clone(), h.detalle.clone()))
        }
    };
    use ClaseDeHallazgo::{Agente, Conector, Instrucciones, Skill};
    let de = mira();
    let del_plugin = |llega| Some((llega, Some("metodo@dev".to_string()), "Revisa un cambio".to_string()));
    assert_eq!(de(Ia::Claude, Skill, "metodo:revisar"), del_plugin(Llega::Sola));
    // Malacate les apaga los plugins, así que se la da él.
    assert_eq!(de(Ia::Codex, Skill, "metodo:revisar"), del_plugin(Llega::Dada));
    assert_eq!(de(Ia::Copilot, Skill, "metodo:revisar"), del_plugin(Llega::Dada));
    assert_eq!(de(Ia::Claude, Skill, "viejo:vieja").unwrap().0, Llega::Apagada);
    let llega = |ia, clase, nombre| de(ia, clase, nombre).map(|(llega, ..)| llega);
    assert_eq!(llega(Ia::Claude, Agente, "metodo:lector"), Some(Llega::Sola));
    assert_eq!(llega(Ia::Codex, Agente, "lector"), Some(Llega::Sola));
    assert_eq!(llega(Ia::Copilot, Agente, "metodo:lector"), Some(Llega::NoLlega));
    assert_eq!(llega(Ia::OpenCode, Agente, "lector"), Some(Llega::NoLlega));
    assert_eq!(llega(Ia::Claude, Instrucciones, "CLAUDE.md"), Some(Llega::Sola));
    assert_eq!(llega(Ia::Claude, Conector, "caja"), Some(Llega::PorConfigurar));
    let todo = mundo.modulo.en_tu_equipo(1);
    let caja = todo.iter().find(|h| h.nombre == "caja" && h.ia == Ia::Claude).unwrap().ficha.clone().unwrap();
    assert!(caja.argumentos[0].ends_with("metodo/1/x.js") && !caja.argumentos[0].contains('$'));
    // La compartida la lee la CLI cuando no está encerrada.
    assert_eq!(llega(Ia::Codex, Skill, "comun"), Some(Llega::Dada));
    mundo.aislamiento.0.store(true, Ordering::SeqCst);
    assert_eq!(mira()(Ia::Codex, Skill, "comun").unwrap().0, Llega::Sola);

    let (ruta, texto) = mundo.modulo.agente_hallado(Ia::Claude, "metodo:lector").unwrap();
    assert!(ruta.ends_with("agents/lector.md") && texto == AGENTE);
    assert_eq!(mundo.modulo.agente_hallado(Ia::Claude, "../lector"), None);
}

#[test]
fn rf_119_le_da_a_cada_ia_las_suyas_que_no_carga_sola() {
    let mundo = Mundo::nuevo();
    con_plugins(&mundo);
    let m = &mundo.modulo;
    let nombres = |ia, modo| m.skills_de(1, ia, modo).into_iter().map(|s| s.nombre).collect::<Vec<_>>();
    assert!(nombres(Ia::Claude, Modo::Auto).is_empty(), "a Claude le llegan todas");
    assert_eq!(nombres(Ia::Codex, Modo::Auto), ["comun", "metodo:revisar"]);
    let dada = m.skills_de(1, Ia::Codex, Modo::Auto).remove(1);
    // Puede leer todo el plugin: su skill suele llamar a otras carpetas suyas.
    assert!(dada.raiz.ends_with("dev/metodo/1") && dada.carpeta.starts_with(&dada.raiz));
    mundo.aislamiento.0.store(true, Ordering::SeqCst);
    assert_eq!(nombres(Ia::Codex, Modo::Auto), ["metodo:revisar"]);
    assert!(nombres(Ia::Codex, Modo::SinFreno).is_empty(), "con Acceso completo carga sus plugins");
    assert_eq!(nombres(Ia::Copilot, Modo::SinFreno), ["metodo:revisar"]);
    mundo.aislamiento.0.store(false, Ordering::SeqCst);

    // La copia que ya se repartió no llega dos veces.
    m.sumar_hallada(1, Ia::Codex, "comun", &[Ia::Codex]).unwrap();
    let suyas = m.skills_de(1, Ia::Codex, Modo::Auto);
    assert!(suyas.len() == 2 && suyas[0].carpeta.starts_with(mundo.raiz.path().join("datos/skills")));
}

#[test]
fn rf_133_ensena_lo_que_claude_bajo_de_la_cuenta() {
    let mundo = Mundo::nuevo();
    con_plugins(&mundo);
    let skill = |nombre: &str| SKILL.replace("revisar", nombre);
    mundo.poner(".claude.json", r#"{"oauthAccount":{"organizationUuid":"11","accountUuid":"22"}}"#);
    let (skills, plugins) = (".claude/skills/synced/11_22", ".claude/plugins/synced/11_22");
    for lugar in [skills, plugins] {
        mundo.poner(&format!("{lugar}/manifest.json"), "{}");
    }
    mundo.poner(&format!("{skills}/recibos/SKILL.md"), &skill("recibos"));
    // Una que también está en este equipo: vale la de aquí.
    mundo.poner(&format!("{skills}/propia/SKILL.md"), &skill("propia"));
    mundo.poner(".claude/skills/propia/SKILL.md", &skill("propia"));
    mundo.poner(&format!("{plugins}/caja/.claude-plugin/plugin.json"), "{}");
    mundo.poner(&format!("{plugins}/caja/skills/abrir/SKILL.md"), &skill("abrir"));
    mundo.poner(".codex/skills/.system/dibujar/SKILL.md", &skill("dibujar"));

    let todo = mundo.modulo.en_tu_equipo(1);
    let de = |ia, nombre: &str| {
        let suyas: Vec<_> = todo.iter().filter(|h| h.ia == ia && h.nombre == nombre).collect();
        assert!(suyas.len() < 2, "repetida: {nombre}");
        suyas.first().map(|h| (h.cuenta, h.llega, h.plugin.as_deref()))
    };
    assert_eq!(de(Ia::Claude, "recibos"), Some((true, Llega::Sola, None)));
    assert_eq!(de(Ia::Claude, "propia"), Some((false, Llega::Sola, None)));
    assert_eq!(de(Ia::Claude, "caja:abrir"), Some((true, Llega::Sola, Some("caja@synced"))));
    assert_eq!(de(Ia::Codex, "dibujar"), Some((false, Llega::Sola, None)));
    assert_eq!(de(Ia::OpenCode, "recibos"), None, "es de la cuenta de Claude");

    // Se puede compartir con las demás, como cualquier otra.
    mundo.modulo.sumar_hallada(1, Ia::Claude, "recibos", &[Ia::Codex]).unwrap();
    assert!(mundo.modulo.skills_de(1, Ia::Codex, Modo::Auto).iter().any(|s| s.nombre == "recibos"));
}

#[test]
fn rf_133_ensena_los_plugins_de_antigravity_y_sus_carpetas_de_skills() {
    let mundo = Mundo::nuevo();
    let skill = |nombre: &str| SKILL.replace("revisar", nombre);
    let uno = ".gemini/config/plugins/calendario";
    mundo.poner(&format!("{uno}/plugin.json"), r#"{"description":"Tu agenda"}"#);
    mundo.poner(&format!("{uno}/skills/citas/SKILL.md"), &skill("citas"));
    mundo.poner(&format!("{uno}/mcp_config.json"), r#"{"mcpServers":{"agenda":{"serverUrl":"https://agenda.test"}}}"#);
    mundo.poner(".gemini/config/plugins/viejo/plugin.json", "{}");
    mundo.poner(".gemini/config/config.json", r#"{"plugins":{"viejo":{"enabled":false}}}"#);
    mundo.poner(".gemini/config/skills/propia/SKILL.md", &skill("propia"));
    mundo.poner(".agents/skills/comun/SKILL.md", &skill("comun"));
    mundo.poner(".gemini/antigravity-cli/skills/de-la-cli/SKILL.md", &skill("de-la-cli"));
    mundo.poner(".gemini/skills/vieja/SKILL.md", &skill("vieja"));

    let todo = mundo.modulo.en_tu_equipo(1);
    let suyo = |nombre: &str| {
        let h = todo.iter().find(|h| h.ia == Ia::Antigravity && h.nombre == nombre);
        h.map(|h| (h.clase, h.llega, h.plugin.as_deref()))
    };
    use ClaseDeHallazgo::{Complemento, Conector, Skill};
    let sola = if cfg!(windows) { Llega::Dada } else { Llega::Sola };
    let plugin = Some("calendario@antigravity");
    assert_eq!(suyo("calendario"), Some((Complemento, Llega::Sola, plugin)));
    assert_eq!(suyo("viejo"), Some((Complemento, Llega::Apagada, Some("viejo@antigravity"))));
    assert_eq!(suyo("calendario:citas"), Some((Skill, sola, plugin)));
    assert_eq!(suyo("agenda"), Some((Conector, Llega::PorConfigurar, plugin)));
    assert_eq!(suyo("propia"), Some((Skill, sola, None)));
    // Encerrada no llega a estas: se las da Malacate.
    for nombre in ["comun", "de-la-cli", "vieja"] {
        assert_eq!(suyo(nombre), Some((Skill, Llega::Dada, None)), "{nombre}");
    }
}

#[test]
fn rf_133_ensena_los_complementos_de_chatgpt_aunque_no_hayan_bajado() {
    let mundo = Mundo::nuevo();
    let tienda = "openai-curated-remote";
    for nombre in ["tablero", "apagado"] {
        let raiz = format!(".codex/plugins/cache/{tienda}/{nombre}/1.0.0");
        mundo.poner(&format!("{raiz}/.codex-plugin/plugin.json"), "{}");
        mundo.poner(&format!("{raiz}/skills/resumir/SKILL.md"), &SKILL.replace("revisar", "resumir"));
    }
    let mira = |nombre: &str| {
        let todo = mundo.modulo.en_tu_equipo(1);
        todo.into_iter().find(|h| h.ia == Ia::Codex && h.nombre == nombre).map(|h| (h.cuenta, h.llega))
    };
    assert_eq!(mira("apagado:resumir"), Some((true, Llega::Dada)), "sin preguntar no se sabe que está apagado");
    let uno = |nombre: &str, encendido| Complemento { id: format!("{nombre}@{tienda}"), encendido };
    let hay = vec![uno("tablero", true), uno("apagado", false), uno("nuevo", true)];
    mundo.modulo.anotar_complementos(Ia::Codex, hay);
    assert_eq!(mira("tablero"), Some((true, Llega::Sola)));
    assert_eq!(mira("tablero:resumir"), Some((true, Llega::Dada)));
    assert_eq!(mira("apagado:resumir"), Some((true, Llega::Apagada)));
    assert_eq!(mira("nuevo"), Some((true, Llega::NoLlega)));
    let dadas = mundo.modulo.skills_de(1, Ia::Codex, Modo::Auto);
    assert_eq!(dadas.iter().filter(|s| s.nombre.ends_with("resumir")).count(), 1, "la apagada no se le da");
}

#[test]
fn rf_133_ensena_las_carpetas_de_skills_que_la_persona_sumo() {
    let mundo = Mundo::nuevo();
    mundo.poner("mias/una/SKILL.md", &SKILL.replace("revisar", "una"));
    mundo.poner(".copilot/settings.json", r#"{"skillDirectories":["~/mias","relativa"]}"#);
    mundo.poner(".config/opencode/opencode.json", r#"{"skills":{"paths":["~/mias/una"]}}"#);
    let todo = mundo.modulo.en_tu_equipo(1);
    let ias: Vec<Ia> = todo.iter().filter(|h| h.nombre == "una").map(|h| h.ia).collect();
    assert_eq!(ias, [Ia::OpenCode, Ia::Copilot]);
}

#[test]
fn rf_122_los_conectores_de_la_cuenta_nacen_apagados() {
    let mundo = Mundo::nuevo();
    let m = &mundo.modulo;
    let uno = |id: &str, direccion: &str, listo| DeCuenta {
        id: id.into(),
        nombre: format!("Notas {id}"),
        direccion: direccion.into(),
        listo,
    };
    let hay = [uno("a", "https://a.test", true), uno("b", "https://b.test", false)];
    m.anotar_cuenta(Ia::Claude, &hay).unwrap();
    m.anotar_cuenta(Ia::Codex, &[uno("a", "", true)]).unwrap();
    assert!(m.de_cuenta(1).unwrap().iter().all(|c| !c.usa) && m.elegidos_de_cuenta(1, Ia::Claude).is_empty());

    m.usar_de_cuenta(1, Ia::Claude, "a", true).unwrap();
    m.usar_de_cuenta(1, Ia::Claude, "b", true).unwrap();
    // El que no está listo no se pasa, ni a otra IA, ni en otro proyecto.
    assert_eq!(m.elegidos_de_cuenta(1, Ia::Claude), [hay[0].clone()]);
    assert!(m.elegidos_de_cuenta(1, Ia::Codex).is_empty() && m.elegidos_de_cuenta(2, Ia::Claude).is_empty());
    assert_eq!(m.usar_de_cuenta(1, Ia::Claude, "z", true), Err(ErrorCapacidades::NoExiste));

    // Volver a mirar no apaga lo elegido; con otra dirección ya es otro.
    m.anotar_cuenta(Ia::Claude, &hay).unwrap();
    assert_eq!(m.elegidos_de_cuenta(1, Ia::Claude).len(), 1);
    m.anotar_cuenta(Ia::Claude, &[uno("a", "https://otro.test", true)]).unwrap();
    assert!(m.elegidos_de_cuenta(1, Ia::Claude).is_empty());
    m.usar_de_cuenta(1, Ia::Claude, "a", true).unwrap();
    m.usar_de_cuenta(1, Ia::Claude, "a", false).unwrap();
    assert!(m.elegidos_de_cuenta(1, Ia::Claude).is_empty());
}

/// Un conector de internet de mentira. Devuelve su dirección y lo que recibió.
fn falsa_web(modo: &'static str) -> (String, Arc<Mutex<Vec<String>>>) {
    let puerta = TcpListener::bind("127.0.0.1:0").unwrap();
    let direccion = format!("http://{}/mcp", puerta.local_addr().unwrap());
    let recibido = Arc::new(Mutex::new(Vec::new()));
    let suyo = recibido.clone();
    thread::spawn(move || {
        for conexion in puerta.incoming() {
            let (mut conexion, suyo) = (conexion.unwrap(), suyo.clone());
            thread::spawn(move || {
                let mut lector = BufReader::new(conexion.try_clone().unwrap());
                let mut cabeza = String::new();
                while !cabeza.ends_with("\r\n\r\n") && lector.read_line(&mut cabeza).unwrap() > 0 {}
                let largo = cabeza.lines().find_map(|l| l.strip_prefix("Content-Length: ")?.parse().ok());
                let mut cuerpo = vec![0; largo.unwrap_or(0)];
                lector.read_exact(&mut cuerpo).unwrap();
                let mensaje: Value = serde_json::from_slice(&cuerpo).unwrap_or_default();
                suyo.lock().unwrap().push(format!("{cabeza}{mensaje}"));
                let mut di = |t: String| conexion.write_all(t.as_bytes()).and_then(|()| conexion.flush());
                let _ = di(responde(modo, &mensaje));
                if modo == "partes" && mensaje["method"] == "tools/call" {
                    // Sigue abierta aunque ya contestó.
                    thread::sleep(Duration::from_secs(20));
                }
            });
        }
    });
    (direccion, recibido)
}

fn responde(modo: &str, mensaje: &Value) -> String {
    let con = |estado: &str, mas: &str, cuerpo: &str| {
        format!("HTTP/1.1 {estado}\r\n{mas}Connection: close\r\nContent-Length: {}\r\n\r\n{cuerpo}", cuerpo.len())
    };
    match modo {
        "llave" => return con("401 Unauthorized", "", "token capacidades malo"),
        "salto" => return con("302 Found", "Location: http://127.0.0.1:1/\r\n", ""),
        "roto" => return con("500 Error", "", "se cayó con capacidades"),
        _ => {}
    }
    let Some(id) = mensaje.get("id") else { return con("202 Accepted", "", "") };
    let datos = &mensaje["params"]["arguments"];
    let resultado = match mensaje["method"].as_str().unwrap() {
        "initialize" => json!({"protocolVersion": "2025-03-26", "capabilities": {}}),
        "tools/list" => json!({"tools": [{"name": "buscar", "description": "Busca"}]}),
        _ => json!({"content": [{"type": "text", "text": format!("eco {}", datos["texto"])}]}),
    };
    let respuesta = json!({"jsonrpc": "2.0", "id": id, "result": resultado}).to_string();
    let sesion = "Mcp-Session-Id: s-1\r\n";
    if modo == "partes" {
        let aviso = json!({"jsonrpc": "2.0", "method": "notifications/progress", "params": {}});
        return format!(
            "HTTP/1.1 200 OK\r\n{sesion}Content-Type: text/event-stream\r\nConnection: close\r\n\r\n\
             : hola\n\nevent: message\ndata: {aviso}\n\nid: 4\ndata: {respuesta}\n\n"
        );
    }
    con("200 OK", &format!("{sesion}Content-Type: application/json\r\n"), &respuesta)
}

fn ficha_web(direccion: &str) -> FichaConector {
    // Cargo pone esta variable, con el valor «capacidades»: hace de clave.
    let variables = vec!["CARGO_PKG_NAME".into()];
    FichaConector { programa: direccion.into(), argumentos: vec![], variables, ..ficha() }
}

#[test]
fn rf_50_un_conector_de_internet_se_usa_igual() {
    for modo in ["entera", "partes"] {
        let mundo = Mundo::nuevo();
        let (direccion, recibido) = falsa_web(modo);
        let ficha = ficha_web(&direccion);
        let id = mundo.modulo.crear(1, &ficha, &[Ia::Codex]).unwrap();
        assert!(recibido.lock().unwrap().is_empty(), "apagado no se conecta");
        mundo.modulo.encender(1, id, &ficha).unwrap();
        assert_eq!(mundo.uno(id).estado, EstadoConector::Listo, "{modo}");

        let dadas = mundo.modulo.empezar(1, 1, Ia::Codex);
        assert_eq!(dadas.iter().map(|o| o.clave.as_str()).collect::<Vec<_>>(), ["tienda_nandu__buscar"]);
        let raro = "comillas \" y \\ y\nsalto: ñ";
        let antes = Instant::now();
        let dice = mundo.modulo.usar(1, "tienda_nandu__buscar", &json!({"texto": raro}).to_string()).unwrap().texto;
        assert_eq!(dice, format!("eco {}", json!(raro)));
        assert!(antes.elapsed() < Duration::from_secs(10), "no espera a que cierre");
        let largo = json!({"texto": "x".repeat(100_000)}).to_string();
        assert!(mundo.modulo.usar(1, "tienda_nandu__buscar", &largo).is_err());
        mundo.modulo.terminar(1);

        let hasta = Instant::now() + Duration::from_secs(10);
        while !recibido.lock().unwrap().iter().any(|r| r.starts_with("DELETE")) {
            assert!(Instant::now() < hasta, "se despide");
            thread::sleep(Duration::from_millis(20));
        }
        let recibido = recibido.lock().unwrap();
        assert!(recibido.iter().all(|r| r.contains("Authorization: Bearer capacidades\r\n")), "{recibido:?}");
        assert!(!recibido[0].contains("Mcp-Session-Id") && recibido[2].contains("Mcp-Session-Id: s-1\r\n"));
        assert!(recibido[2].contains("MCP-Protocol-Version: 2025-03-26\r\n"));
    }
}

#[test]
fn rf_50_si_el_de_internet_falla_se_dice_por_que_y_sin_la_clave() {
    let mundo = Mundo::nuevo();
    let por = |direccion: &str| {
        let ficha = ficha_web(direccion);
        let id = mundo.modulo.crear(1, &ficha, &[Ia::Claude]).unwrap();
        mundo.modulo.encender(1, id, &ficha).unwrap();
        let EstadoConector::NoAbrio(por) = mundo.uno(id).estado else { panic!() };
        mundo.modulo.quitar(Capacidad::Conector(id)).unwrap();
        assert!(!por.contains("capacidades"), "{por}");
        por
    };
    assert_eq!(por(&falsa_web("llave").0), "No aceptó la clave");
    assert!(por(&falsa_web("salto").0).starts_with("Esa dirección manda a otra"));
    assert_eq!(por(&falsa_web("roto").0), "Contestó 500. se cayó con •••");
    assert!(por("http://127.0.0.1:1/mcp").starts_with("No se pudo conectar"));
}
