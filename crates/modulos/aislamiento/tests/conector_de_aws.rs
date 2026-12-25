//! El contenedor que Malacate propone para AWS, con Docker de verdad y claves de mentira.

use aislamiento::ModuloAislamiento;
use contratos::aislamiento::Aislamiento;
use nucleo::Base;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
#[ignore = "necesita Docker y bajar la imagen de AWS"]
fn rf_90_el_conector_de_aws_abre_y_solo_ve_sus_claves() {
    let raiz = tempfile::tempdir().unwrap();
    let claves = raiz.path().join("solo-lectura");
    fs::create_dir(&claves).unwrap();
    fs::write(claves.join("aws.env"), format!("AWS_ACCESS_KEY_ID={0}\nAWS_SECRET_ACCESS_KEY={0}\n", "mentira"))
        .unwrap();
    let base = Base::abrir(&raiz.path().join("malacate.db")).unwrap();
    let modulo = ModuloAislamiento::abrir(base, raiz.path(), raiz.path(), "malacate".into()).unwrap();
    let argumentos = modulo.contenedor_de_aws(&claves, "us-east-1").unwrap();

    let mut hijo =
        Command::new("docker").args(&argumentos).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut entrada = hijo.stdin.take().unwrap();
    let mut dice = BufReader::new(hijo.stdout.take().unwrap()).lines().map_while(Result::ok);
    for mensaje in [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"malacate","version":"0"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"call_aws","arguments":{"cli_command":"aws s3 mb s3://malacate-mentira"}}}"#,
    ] {
        writeln!(entrada, "{mensaje}").unwrap();
    }
    let herramientas = dice.find(|l| l.contains(r#""id":2"#)).unwrap();
    assert!(herramientas.contains("call_aws"), "{herramientas}");
    // Crear algo no pasa ni de la puerta: el servidor solo acepta operaciones de lectura.
    let respuesta = dice.find(|l| l.contains(r#""id":3"#)).unwrap();
    assert!(respuesta.contains("denied by security policy"), "{respuesta}");
    drop(entrada);
    let _ = hijo.kill();
    let _ = hijo.wait();
}
