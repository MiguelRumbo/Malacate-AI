//! DynamoDB con la AWS CLI de la persona y la sesión que ya inició ahí. Malacate no lee ni pide ninguna clave.

use crate::{CELDA, Pedido, recortar};
use contratos::bases::*;
use nucleo::{NoCorrio, buscar_programa, correr_programa};
use serde_json::{Map, Value};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

const TOPE: u64 = 16 * 1024 * 1024;
/// Cada página lee, y se cobra, aunque no traiga nada que cumpla.
const PAGINAS: usize = 5;
const POR_PAGINA: usize = 100;
/// Con qué empieza una orden de PartiQL. También evita que la AWS CLI tome el texto por una opción o un archivo.
const ORDENES: &[&str] = &["select", "insert", "update", "delete"];

pub fn perfil_valido(perfil: &str) -> bool {
    let vale = |c: char| c.is_ascii_alphanumeric() || "._-+@/ ".contains(c);
    perfil.len() <= 100 && !perfil.starts_with('-') && perfil.chars().all(vale)
}

pub fn region_valida(region: &str) -> bool {
    let vale = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    region.len() <= 30 && !region.starts_with('-') && region.bytes().all(vale)
}

/// Solo de este equipo: con una dirección ajena, la CLI le mandaría una petición firmada a cualquiera.
pub fn local_valida(local: &str) -> bool {
    let Some(resto) = local.strip_prefix("http://") else { return local.is_empty() };
    let Some((equipo, puerto)) = resto.trim_end_matches('/').rsplit_once(':') else { return false };
    ["localhost", "127.0.0.1", "[::1]"].contains(&equipo) && puerto.parse::<u16>().is_ok_and(|p| p > 0)
}

fn correr(
    argumentos: &[&str],
    limite: Duration,
    detener: Option<&AtomicBool>,
    donde: Option<&DondeBase>,
) -> Result<Vec<u8>, ErrorBases> {
    let aws = buscar_programa("aws").ok_or(ErrorBases::SinPrograma)?;
    let mut orden = Command::new(aws);
    orden
        .args(argumentos)
        .current_dir(std::env::temp_dir())
        .env("AWS_PAGER", "")
        .env("AWS_CLI_AUTO_PROMPT", "off")
        .env("AWS_MAX_ATTEMPTS", "2")
        .env("NO_COLOR", "1");
    if let Some(DondeBase::Dynamo { perfil, region, local }) = donde {
        orden.args(["--output", "json", "--cli-connect-timeout", "10", "--cli-read-timeout", "60"]);
        if !local.is_empty() {
            // La de prueba acepta cualquier clave. La de verdad no debe llegarle.
            orden.args(["--endpoint-url", local]);
            orden.env("AWS_ACCESS_KEY_ID", "local").env("AWS_SECRET_ACCESS_KEY", "local");
            orden.env_remove("AWS_PROFILE").env_remove("AWS_SESSION_TOKEN");
            orden.args(["--region", if region.is_empty() { "us-east-1" } else { region }]);
        } else {
            if !perfil.is_empty() {
                orden.args(["--profile", perfil]);
            }
            if !region.is_empty() {
                orden.args(["--region", region]);
            }
        }
    }
    let dicho = correr_programa(&mut orden, false, limite, TOPE, detener).map_err(|e| match e {
        NoCorrio::Detenido => ErrorBases::Detenida,
        NoCorrio::Tarde => ErrorBases::Tarde,
        NoCorrio::Demasiado => ErrorBases::Fallo("AWS contestó demasiado. Pide menos columnas.".into()),
        NoCorrio::NoAbre(que) => ErrorBases::Fallo(que),
    })?;
    if dicho.codigo == 0 { Ok(dicho.salida) } else { Err(entender(&String::from_utf8_lossy(&dicho.errores))) }
}

fn entender(errores: &str) -> ErrorBases {
    let renglon =
        errores.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("La AWS CLI falló sin decir por qué.");
    let que = recortar(&nucleo::tapar(renglon), 400).0;
    let bajo = errores.to_lowercase();
    let sin_sesion = [
        "unable to locate credentials",
        "expired",
        "sso session",
        "unrecognizedclientexception",
        "invalidclienttokenid",
        "could not be found",
        "accessdenied",
    ];
    if sin_sesion.iter().any(|s| bajo.contains(s)) { ErrorBases::NoEntra(que) } else { ErrorBases::Fallo(que) }
}

fn json(salida: &[u8]) -> Result<Value, ErrorBases> {
    if salida.trim_ascii().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_slice(salida).map_err(|_| ErrorBases::Fallo("AWS contestó algo que no se entiende.".into()))
}

/// `{"S": "hola"}` es «hola». Una lista o un mapa quedan como JSON normal.
fn simple(valor: &Value) -> Value {
    let Some((clase, dentro)) = valor.as_object().and_then(|v| v.iter().next()) else { return valor.clone() };
    match (clase.as_str(), dentro) {
        ("NULL", _) => Value::Null,
        ("M", Value::Object(m)) => Value::Object(m.iter().map(|(k, v)| (k.clone(), simple(v))).collect::<Map<_, _>>()),
        ("L", Value::Array(l)) => l.iter().map(simple).collect(),
        // Un número llega como texto: se queda con todos sus dígitos.
        _ => dentro.clone(),
    }
}

pub fn consultar(donde: &DondeBase, pedido: &Pedido) -> Result<Filas, ErrorBases> {
    // `primera` se salta los comentarios; aquí el texto tiene que empezar con la orden misma.
    let texto = pedido.texto.trim().trim_end_matches(';').trim_end();
    let primera = texto.split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or_default().to_lowercase();
    if !ORDENES.contains(&primera.as_str()) {
        return Err(ErrorBases::Fallo(
            "DynamoDB entiende SELECT, INSERT, UPDATE y DELETE, al principio del texto.".into(),
        ));
    }
    let hasta = Instant::now() + pedido.limite;
    let cuantas = POR_PAGINA.min(pedido.tope).to_string();
    let mut objetos: Vec<Map<String, Value>> = Vec::new();
    let mut sigue: Option<String> = None;
    for _ in 0..PAGINAS {
        let mut argumentos = vec!["dynamodb", "execute-statement", "--statement", texto];
        if pedido.lee {
            argumentos.extend(["--limit", &cuantas]);
        }
        let ficha = sigue.as_ref().map(|s| format!("--next-token={s}"));
        argumentos.extend(ficha.as_deref());
        let queda = hasta.saturating_duration_since(Instant::now());
        let mut pagina = json(&correr(&argumentos, queda, Some(&pedido.detener), Some(donde))?)?;
        if let Value::Array(items) = pagina["Items"].take() {
            objetos.extend(items.into_iter().filter_map(|i| if let Value::Object(o) = i { Some(o) } else { None }));
        }
        sigue = pagina["NextToken"].as_str().map(String::from);
        if sigue.is_none() || !pedido.lee || objetos.len() >= pedido.tope {
            break;
        }
    }
    let mut salida = Filas { cortado: sigue.is_some() || objetos.len() > pedido.tope, ..Filas::default() };
    objetos.truncate(pedido.tope);
    // Cada fila trae lo suyo: las columnas son todas las que aparecieron.
    for nombre in objetos.iter().flat_map(Map::keys) {
        if !salida.columnas.contains(nombre) {
            salida.columnas.push(nombre.clone());
        }
    }
    for objeto in &objetos {
        let mut celda = |nombre: &String| {
            let texto = match simple(objeto.get(nombre)?) {
                Value::Null => return None,
                Value::String(s) => s,
                otro => otro.to_string(),
            };
            let (corta, cortada) = recortar(&texto, CELDA);
            salida.cortado |= cortada;
            Some(corta)
        };
        let fila = salida.columnas.iter().map(&mut celda).collect();
        salida.filas.push(fila);
    }
    // PartiQL cambia una fila por orden, y falla si no estaba.
    salida.cambiadas = (!pedido.lee).then_some(1);
    Ok(salida)
}

pub fn estructura(donde: &DondeBase) -> Result<Vec<Tabla>, ErrorBases> {
    let pide = ["dynamodb", "list-tables", "--max-items", "1000"];
    let lista = json(&correr(&pide, Duration::from_secs(40), None, Some(donde))?)?;
    let nombres = lista["TableNames"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let una = |n: &str| Tabla { esquema: String::new(), nombre: n.into(), vista: false, columnas: Vec::new() };
    Ok(nombres.map(una).collect())
}

/// En DynamoDB solo las llaves son fijas: es lo que hay que saber para no leer la tabla entera.
pub fn columnas(donde: &DondeBase, tabla: &str) -> Result<Vec<Columna>, ErrorBases> {
    let vale = |b: u8| b.is_ascii_alphanumeric() || b"_.-".contains(&b);
    if tabla.is_empty() || tabla.starts_with('-') || !tabla.bytes().all(vale) {
        return Err(ErrorBases::NoExiste);
    }
    let pide = ["dynamodb", "describe-table", "--table-name", tabla];
    let suya = json(&correr(&pide, Duration::from_secs(40), None, Some(donde))?)?;
    let suya = &suya["Table"];
    let texto = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let lista = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let clases = lista(&suya["AttributeDefinitions"]);
    let clase = |nombre: &str| {
        let suya = clases.iter().find(|c| c["AttributeName"] == nombre).map(|c| texto(&c["AttributeType"]));
        match suya.as_deref() {
            Some("S") => "texto",
            Some("N") => "número",
            _ => "binario",
        }
    };
    let llaves = |de: &Value| -> Vec<Columna> {
        let una = |l: &Value| {
            let nombre = texto(&l["AttributeName"]);
            let papel = if l["KeyType"] == "HASH" { "partición" } else { "orden" };
            Columna { tipo: format!("{}, llave de {papel}", clase(&nombre)), nombre }
        };
        lista(&de["KeySchema"]).iter().map(una).collect()
    };
    let mut columnas = llaves(suya);
    for indice in [&suya["GlobalSecondaryIndexes"], &suya["LocalSecondaryIndexes"]].into_iter().flat_map(lista) {
        let suyas: Vec<String> = llaves(&indice).into_iter().map(|c| c.nombre).collect();
        columnas
            .push(Columna { nombre: texto(&indice["IndexName"]), tipo: format!("índice por {}", suyas.join(", ")) });
    }
    Ok(columnas)
}

/// Pide una sola tabla: lo menos que dice si se puede entrar.
pub fn probar(donde: &DondeBase) -> Result<(), ErrorBases> {
    let pide = ["dynamodb", "list-tables", "--max-items", "1"];
    correr(&pide, Duration::from_secs(40), None, Some(donde)).map(drop)
}

pub fn perfiles() -> Result<Vec<String>, ErrorBases> {
    let salida = correr(&["configure", "list-profiles"], Duration::from_secs(20), None, None)?;
    let nombres = String::from_utf8_lossy(&salida).lines().map(|l| l.trim().to_string()).collect::<Vec<_>>();
    Ok(nombres.into_iter().filter(|n| !n.is_empty() && perfil_valido(n)).collect())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn rf_94_solo_se_habla_con_aws_o_con_este_equipo() {
        assert!(local_valida("") && local_valida("http://localhost:8000") && local_valida("http://127.0.0.1:8000/"));
        for mala in [
            "https://localhost:8000",
            "http://malo.com:80",
            "http://localhost",
            "http://localhost:x",
            "http://localhost:80@malo.com:1",
        ] {
            assert!(!local_valida(mala), "{mala}");
        }
        assert!(perfil_valido("volar-dev") && !perfil_valido("--endpoint-url") && !perfil_valido("a\nb"));
        assert!(region_valida("us-east-1") && !region_valida("-x") && !region_valida("us east"));
    }

    #[test]
    fn rf_94_los_datos_de_dynamo_se_leen_como_datos_normales() {
        let dato = json!({"M": {"total": {"N": "12.50"}, "tallas": {"L": [{"S": "M"}, {"NULL": true}]}, "vivo": {"BOOL": true}}});
        assert_eq!(simple(&dato), json!({"total": "12.50", "tallas": ["M", null], "vivo": true}));
    }

    #[test]
    fn rf_94_se_sabe_si_falta_iniciar_sesion() {
        assert!(matches!(entender("\nUnable to locate credentials. You can configure"), ErrorBases::NoEntra(_)));
        assert!(matches!(entender("Error loading SSO Token: Token for x has expired"), ErrorBases::NoEntra(_)));
        assert!(matches!(entender("An error occurred (ValidationException): x"), ErrorBases::Fallo(_)));
    }
}
