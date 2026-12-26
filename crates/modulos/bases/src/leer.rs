//! ¿Esta consulta solo lee? Decide qué se pregunta. No es el candado: ese lo pone la propia base, que corre lo que
//! «solo lee» de forma que no pueda cambiar nada (ADR 0044). Ante la duda, no lee.

/// Con qué empieza algo que solo lee.
const LEEN: &[&str] = &["select", "with", "values", "table", "show", "explain", "describe", "desc", "pragma"];

/// Palabras que en una consulta de lectura escriben archivos, hablan con otra base o tocan al servidor. La base las
/// deja pasar aunque la transacción sea solo para leer.
const PELIGROSAS: &[&str] = &[
    "into",
    "outfile",
    "dumpfile",
    "load_file",
    "load_extension",
    "set_config",
    "setval",
    "nextval",
    "get_lock",
    "writable_schema",
    "sys_exec",
    "sys_eval",
    "xp_cmdshell",
    "benchmark",
];
const FAMILIAS: &[&str] = &["dblink", "lo_", "pg_read_", "pg_ls_", "pg_write_", "pg_file_"];
/// De las funciones `pg_…`, las que no solo cuentan algo.
const DE_SERVIDOR: &[&str] = &[
    "terminate",
    "cancel",
    "reload",
    "rotate",
    "promote",
    "reset",
    "create",
    "drop",
    "switch",
    "backup",
    "notify",
    "logical",
    "replication",
    "restore",
    "sleep",
    "signal",
    "import",
    "execute",
];

/// El texto sin lo que va entre comillas ni comentarios. `None` si algo quedó sin cerrar.
fn sin_comillas(texto: &str) -> Option<String> {
    let mut salida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(letra) = resto.chars().next() {
        let (salta, cierre) = if resto.starts_with("--") {
            (2, "\n")
        } else if resto.starts_with("/*") {
            (2, "*/")
        } else if ['\'', '"', '`'].contains(&letra) {
            (1, &resto[..1])
        } else {
            salida.push(letra);
            resto = &resto[letra.len_utf8()..];
            continue;
        };
        salida.push(' ');
        let dentro = &resto[salta..];
        resto = match dentro.find(cierre) {
            Some(fin) => &dentro[fin + cierre.len()..],
            None if cierre == "\n" => "",
            None => return None,
        };
    }
    Some(salida)
}

fn palabras(texto: &str) -> impl Iterator<Item = String> {
    let partes = texto.split(|c: char| !(c.is_alphanumeric() || c == '_'));
    partes.filter(|p| !p.is_empty()).map(str::to_lowercase)
}

/// La primera palabra, sin comentarios ni paréntesis.
pub fn primera(texto: &str) -> String {
    sin_comillas(texto).and_then(|t| palabras(&t).next()).unwrap_or_default()
}

/// Lleva más de una orden, o no se sabe.
pub fn varias(texto: &str) -> bool {
    sin_comillas(texto).is_none_or(|t| t.trim_end().trim_end_matches(';').contains(';'))
}

pub fn solo_lee(texto: &str) -> bool {
    let primera = primera(texto);
    // En el texto entero, con comillas y comentarios: MySQL ejecuta los que empiezan con `/*!`.
    let peligrosa = |p: String| {
        PELIGROSAS.contains(&p.as_str())
            || FAMILIAS.iter().any(|f| p.starts_with(f))
            || p.starts_with("pg_") && DE_SERVIDOR.iter().any(|s| p.contains(s))
    };
    LEEN.contains(&primera.as_str())
        && !varias(texto)
        && !(primera == "pragma" && texto.contains('='))
        && !palabras(texto).any(peligrosa)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_94_se_reconoce_lo_que_solo_lee() {
        for lee in [
            "SELECT * FROM pedidos",
            "  select 1;  ",
            "-- los de hoy\nSELECT * FROM pedidos WHERE nota = 'a;b'",
            "(SELECT 1) UNION (SELECT 2)",
            "WITH x AS (SELECT 1) SELECT * FROM x",
            "SHOW TABLES",
            "EXPLAIN SELECT 1",
            "PRAGMA table_info(pedidos)",
            "SELECT pg_size_pretty(pg_database_size('x'))",
            "SELECT * FROM pg_stat_activity",
        ] {
            assert!(solo_lee(lee), "{lee}");
        }
    }

    #[test]
    fn rf_94_ante_la_duda_no_lee() {
        for cambia in [
            "",
            "DELETE FROM pedidos",
            "/* SELECT */ DROP TABLE pedidos",
            "SELECT 1; DROP TABLE pedidos",
            "SELECT 1;\n--\nDROP TABLE pedidos",
            "SELECT 'sin cerrar",
            "SELECT * INTO copia FROM pedidos",
            "SELECT * FROM t INTO OUTFILE '/tmp/x'",
            "SELECT 1 /*!50000 INTO OUTFILE '/tmp/x' */",
            "SELECT LOAD_FILE('/etc/passwd')",
            "SELECT pg_read_file('/etc/passwd')",
            "SELECT pg_terminate_backend(1)",
            "SELECT dblink_exec('x', 'DROP TABLE y')",
            "SELECT lo_export(1, '/tmp/x')",
            "SELECT nextval('pedidos_id_seq')",
            "PRAGMA journal_mode=DELETE",
            "COPY pedidos TO PROGRAM 'sh'",
            "CALL borrar()",
            "DO $$ BEGIN END $$",
            "VACUUM INTO '/tmp/x'",
            "ATTACH '/tmp/x' AS y",
            "BEGIN",
            "SET x = 1",
        ] {
            assert!(!solo_lee(cambia), "{cambia}");
        }
    }
}
