//! Lo de antes de Malacate, con registros inventados.

use consumo::{ModuloConsumo, Registros};
use contratos::consumo::{Consumos, Filtro, Medicion, Por};
use contratos::motores::{Consumo, Ia};
use contratos::permisos::Modo;
use nucleo::Base;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// 2026-12-20 10:00 UTC.
const ENTONCES: i64 = 1_797_760_800_000;
const DIA: i64 = 86_400_000;
const SECRETO: &str = concat!("sk", "-ant-api03-clave-inventada-para-esta-prueba");

struct Mundo {
    carpeta: TempDir,
    consumo: ModuloConsumo,
}

impl Mundo {
    fn nuevo() -> Self {
        let carpeta = TempDir::new().unwrap();
        let en = |r: &str| Some(carpeta.path().join(r));
        let registros = Registros { claude: en("claude"), codex: en("codex") };
        let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
        let consumo = ModuloConsumo::con_registros(base, registros).unwrap();
        Self { carpeta, consumo }
    }

    fn proyecto(&self) -> PathBuf {
        PathBuf::from("/casa/ana/tienda.web")
    }

    fn escribe(&self, ruta: &str, lineas: &[String]) {
        let ruta = self.carpeta.path().join(ruta);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, lineas.join("\n") + "\n").unwrap();
    }

    fn buscar(&self) -> contratos::consumo::Hallazgo {
        self.consumo.buscar_anterior(1, &[self.proyecto()], ENTONCES + 30 * DIA).unwrap()
    }

    fn sumar(&self) -> contratos::consumo::Hallazgo {
        self.consumo.sumar_anterior(1, &[self.proyecto()], ENTONCES + 30 * DIA).unwrap()
    }

    fn total(&self) -> contratos::consumo::Suma {
        self.consumo.informe(Filtro { proyecto: Some(1), ..Filtro::default() }, Por::Ia).unwrap().total
    }
}

fn pide(cwd: &str) -> String {
    format!(
        r#"{{"type":"user","sessionId":"s1","cwd":"{cwd}","timestamp":"2026-12-20T10:00:00.000Z","message":{{"role":"user","content":"mi clave es {SECRETO}"}}}}"#
    )
}

fn herramienta(cwd: &str) -> String {
    format!(
        r#"{{"type":"user","sessionId":"s1","cwd":"{cwd}","timestamp":"2026-12-20T10:00:05.000Z","toolUseResult":{{"stdout":"{SECRETO}"}},"message":{{"role":"user","content":[]}}}}"#
    )
}

fn responde(cwd: &str, id: &str, salida: u64) -> String {
    format!(
        r#"{{"type":"assistant","sessionId":"s1","cwd":"{cwd}","timestamp":"2026-12-20T10:00:09.000Z","effort":"high","requestId":"r-{id}","message":{{"id":"{id}","model":"claude-opus-4-8","content":[{{"type":"text","text":"{SECRETO}"}}],"usage":{{"input_tokens":10,"cache_read_input_tokens":100,"cache_creation_input_tokens":5,"output_tokens":{salida},"service_tier":"standard"}}}}}}"#
    )
}

const DENTRO: &str = "/casa/ana/tienda.web";

#[test]
fn rf_65_claude_cuenta_cada_respuesta_una_vez_con_su_ultima_cifra() {
    let m = Mundo::nuevo();
    let uno = [
        pide(DENTRO),
        responde(DENTRO, "a", 1),
        responde(DENTRO, "a", 20),
        herramienta(DENTRO),
        responde(DENTRO, "b", 7),
        pide(DENTRO),
        responde("/casa/ana/tienda.web/app", "c", 3),
        "esto no es json \"user\"".into(),
    ];
    m.escribe("claude/-casa-ana-tienda-web/s1.jsonl", &uno);
    // La misma sesión, bifurcada: repite respuestas.
    m.escribe("claude/-casa-ana-tienda-web/s2.jsonl", &[pide(DENTRO), responde(DENTRO, "a", 20)]);
    let h = m.buscar();
    assert_eq!((h.anteriores.len(), h.saltados, h.sumados), (1, 1, 0));
    let a = &h.anteriores[0];
    assert_eq!((a.ia, a.turnos, a.tokens), (Ia::Claude, 2, 3 * 115 + 30));
    assert_eq!((a.desde, a.hasta), (ENTONCES + 9_000, ENTONCES + 9_000));
    assert_eq!(m.total().turnos, 0, "buscar no guarda nada");
}

fn codex(cwd: &str, mas: &[&str]) -> Vec<String> {
    let mut lineas = vec![format!(
        r#"{{"timestamp":"2026-12-21T10:00:00Z","type":"session_meta","payload":{{"id":"x1","cwd":"{cwd}","instructions":"{SECRETO}"}}}}"#
    )];
    lineas.extend(mas.iter().map(|l| l.to_string()));
    lineas
}

const CONTEXTO: &str = r#"{"timestamp":"2026-12-21T10:00:01Z","type":"turn_context","payload":{"cwd":"/casa/ana/tienda.web","model":"gpt-6","effort":"medium"}}"#;

fn acumulado(entrada: u64, cache: u64, salida: u64) -> String {
    format!(
        r#"{{"timestamp":"2026-12-21T10:01:00Z","type":"event_msg","payload":{{"type":"token_count","info":{{"total_token_usage":{{"input_tokens":{entrada},"cached_input_tokens":{cache},"output_tokens":{salida},"reasoning_output_tokens":1,"total_tokens":0}}}},"rate_limits":null}}}}"#
    )
}

#[test]
fn rf_65_codex_resta_los_acumulados_y_la_cache_va_dentro_de_la_entrada() {
    let m = Mundo::nuevo();
    let (a, b, c) = (acumulado(100, 40, 10), acumulado(300, 200, 25), acumulado(50, 0, 5));
    // `b` repetido no suma; `c` bajó: la cuenta empezó de nuevo.
    m.escribe("codex/2026/12/21/rollout-1.jsonl", &codex(DENTRO, &[CONTEXTO, &a, CONTEXTO, &b, &b, &c]));
    m.escribe("codex/2026/12/21/rollout-2.jsonl", &codex("/casa/ana/otra", &[CONTEXTO, &a]));
    let h = m.sumar();
    assert_eq!((h.anteriores[0].ia, h.anteriores[0].turnos, h.sumados), (Ia::Codex, 2, 2));
    let t = m.total();
    assert_eq!((t.entrada_nueva, t.cache_leida, t.salida), (Some(60 + 40 + 50), Some(200), Some(30)));
    assert_eq!((t.turnos, t.anteriores, t.trabajo, t.reloj), (2, 2, 0, 0));
}

#[test]
fn rf_65_codex_prefiere_el_registro_por_respuesta() {
    let m = Mundo::nuevo();
    let uso = r#"{"timestamp":"2026-12-21T10:01:00Z","type":"event_msg","payload":{"type":"token_usage_record","response_id":"r1","model":"gpt-6","usage":{"input_tokens":100,"cached_input_tokens":40,"output_tokens":9}}}"#;
    let total = acumulado(100, 40, 9);
    m.escribe("codex/a.jsonl", &codex(DENTRO, &[CONTEXTO, uso, &total]));
    m.escribe("codex/b.jsonl", &codex(DENTRO, &[CONTEXTO, uso]));
    assert_eq!(m.buscar().anteriores[0].tokens, 109, "ni dos veces, ni de dos archivos");
    // Bifurcada y sin registro por respuesta: no se sabe qué repite.
    let bifurcada =
        codex(DENTRO, &[CONTEXTO, &total]).join("\n").replace(r#""id":"x1""#, r#""id":"x1","forked_from_id":"x0""#);
    m.escribe("codex/c.jsonl", &[bifurcada]);
    let h = m.buscar();
    assert_eq!((h.anteriores[0].tokens, h.saltados), (109, 1));
}

#[test]
fn rf_65_solo_lee_numeros() {
    let m = Mundo::nuevo();
    m.escribe("claude/-casa-ana-tienda-web/s1.jsonl", &[pide(DENTRO), responde(DENTRO, "a", 1), herramienta(DENTRO)]);
    m.escribe(
        "codex/a.jsonl",
        &codex(DENTRO, &[CONTEXTO, &acumulado(9, 0, 1), &format!("{{\"token_count\" {SECRETO}")]),
    );
    let h = m.sumar();
    assert!(!format!("{h:?}").contains(SECRETO));
    assert!(!m.consumo.exportar(Filtro::default()).unwrap().contains(SECRETO));
    for archivo in fs::read_dir(m.carpeta.path()).unwrap().flatten().filter(|e| e.path().is_file()) {
        let crudo = fs::read(archivo.path()).unwrap();
        assert!(!crudo.windows(SECRETO.len()).any(|v| v == SECRETO.as_bytes()), "{:?}", archivo.path());
    }
}

#[test]
fn rf_65_no_cuenta_dos_veces_lo_que_abrio_malacate() {
    let m = Mundo::nuevo();
    m.escribe("claude/-casa-ana-tienda-web/s1.jsonl", &[pide(DENTRO), responde(DENTRO, "a", 1)]);
    // Malacate empezó antes de esa respuesta: ya la midió.
    let antes = m.consumo.sumar_anterior(1, &[m.proyecto()], ENTONCES).unwrap();
    assert!(antes.anteriores.is_empty());
    m.sumar();
    m.sumar();
    assert_eq!(m.total().turnos, 1, "repetir no suma otra vez");

    let propio = Medicion {
        turno: 4,
        hilo: 2,
        proyecto: 1,
        ia: Ia::Claude,
        modelo: None,
        esfuerzo: None,
        modo: Modo::Auto,
        tarea: None,
        inicio: ENTONCES + 40 * DIA,
        fin: ENTONCES + 40 * DIA + 10,
        primer_texto: None,
        espera_permiso: 0,
        espera_cuota: 0,
        tokens: vec![Consumo::default()],
        usos: None,
    };
    m.consumo.anotar(&propio).unwrap();
    assert_eq!((m.total().turnos, m.total().anteriores), (2, 1));
    assert_eq!(m.consumo.mediciones(1).unwrap(), [propio], "el aprendizaje no ve lo anterior");
    m.consumo.quitar_anterior(1).unwrap();
    assert_eq!((m.total().turnos, m.total().anteriores), (1, 0));
}

#[test]
fn rf_65_un_proyecto_no_elegido_no_se_lee() {
    let m = Mundo::nuevo();
    let otra = "/casa/ana/tienda.web-vieja";
    // Su carpeta empieza igual, pero es otra.
    m.escribe("claude/-casa-ana-tienda-web-vieja/s1.jsonl", &[pide(otra), responde(otra, "a", 1)]);
    // Ni se abre: si se abriera, sus líneas rotas se contarían.
    m.escribe("claude/-casa-ana-diario/s1.jsonl", &["\"user\" rota".into()]);
    m.escribe("codex/a.jsonl", &codex("/casa/ana/diario", &["\"token_count\" rota"]));
    #[cfg(unix)]
    std::os::unix::fs::symlink(
        m.carpeta.path().join("claude/-casa-ana-diario"),
        m.carpeta.path().join("claude/-casa-ana-tienda-web"),
    )
    .unwrap();
    let h = m.buscar();
    assert_eq!((h.anteriores.len(), h.saltados), (0, 0));
}

#[test]
fn rf_65_en_pausa_no_suma_y_borrar_se_lo_lleva() {
    let m = Mundo::nuevo();
    m.escribe("claude/-casa-ana-tienda-web/s1.jsonl", &[pide(DENTRO), responde(DENTRO, "a", 1)]);
    m.consumo.pausar(1, true).unwrap();
    assert!(m.consumo.sumar_anterior(1, &[m.proyecto()], ENTONCES + DIA).is_err());
    m.consumo.pausar(1, false).unwrap();
    m.sumar();
    let por_hilo = m.consumo.informe(Filtro { proyecto: Some(1), ..Filtro::default() }, Por::Hilo).unwrap();
    assert_eq!(por_hilo.filas[0].clave, None);
    assert!(m.consumo.exportar(Filtro::default()).unwrap().trim_end().ends_with(",,,,,sí"));
    m.consumo.borrar(Some(1)).unwrap();
    assert_eq!((m.total().turnos, m.buscar().sumados), (0, 0));
}
