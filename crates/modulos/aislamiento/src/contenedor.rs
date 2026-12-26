//! Un conector dentro de un contenedor ya trae su propio bloqueo, si se abre bien. Aquí se revisa que así sea.

use std::path::Path;

/// Si esto abre un contenedor. Los demás usos de Docker mandan sobre el equipo entero.
pub fn es_docker(programa: &str) -> bool {
    let nombre = Path::new(programa).file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    matches!(nombre.trim_end_matches(".exe"), "docker" | "podman")
}

/// Las que no llevan valor y no abren nada.
const SOLAS: &[&str] = &["--rm", "-i", "--interactive", "--init", "--read-only"];
/// Las que llevan un valor que no abre nada.
const CON_VALOR: &[&str] = &[
    "--name",
    "-e",
    "--env",
    "--env-file",
    "--tmpfs",
    "-w",
    "--workdir",
    "-u",
    "--user",
    "-m",
    "--memory",
    "--cpus",
    "--pids-limit",
    "--platform",
    "--pull",
    "--entrypoint",
    "--label",
    "-l",
    "--hostname",
    "-h",
    "--stop-timeout",
];

/// `docker run …`: solo lo que se conoce. Una opción nueva o que abra el equipo lo deja fuera.
pub fn revisar(argumentos: &[String], casa: &Path) -> Result<(), String> {
    let mut resto = argumentos.iter().map(String::as_str);
    if resto.next() == Some("container") {
        return revisar(&argumentos[1..], casa);
    }
    if argumentos.first().map(String::as_str) != Some("run") {
        return Err("solo se acepta «docker run»".into());
    }
    let mut imagen = None;
    while let Some(opcion) = resto.next() {
        if !opcion.starts_with('-') {
            imagen = Some(opcion);
            break;
        }
        if SOLAS.contains(&opcion) {
            continue;
        }
        let (nombre, junto) = match opcion.split_once('=').filter(|_| opcion.starts_with("--")) {
            Some((nombre, valor)) => (nombre, Some(valor)),
            None => (opcion, None),
        };
        let mut valor = || junto.or_else(|| resto.next()).ok_or(format!("a {nombre} le falta su valor"));
        match nombre {
            _ if CON_VALOR.contains(&nombre) => drop(valor()?),
            "--cap-drop" => drop(valor()?),
            "--security-opt" => {
                let dicho = valor()?;
                if !dicho.starts_with("no-new-privileges") || dicho.ends_with("false") {
                    return Err(format!("{nombre} {dicho} le quita su protección"));
                }
            }
            "--network" | "--net" => {
                let red = valor()?;
                if red == "host" || red.starts_with("container:") {
                    return Err("con la red del equipo alcanza todos tus programas".into());
                }
            }
            "-v" | "--volume" => volumen(valor()?, casa)?,
            "--mount" => montaje(valor()?, casa)?,
            _ => return Err(format!("no sé qué abre {nombre}")),
        }
    }
    imagen.map(drop).ok_or("falta la imagen".into())
}

/// Por cómo se llama, dentro de un proyecto también se tapa.
const CLAVES_DE_AWS: &str = "aws.env";

/// El conector oficial de AWS en un contenedor que no ve nada del equipo y recibe unas claves de solo lectura.
pub fn de_aws(claves: &Path, region: &str, casa: &Path) -> Result<Vec<String>, String> {
    let region_buena =
        region.len() <= 30 && region.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !region_buena || !region.contains('-') {
        return Err("esa región no se entiende; se escribe como us-east-1".into());
    }
    let real = nucleo::ruta_real(claves).map_err(|_| "esa carpeta no existe")?;
    if real == nucleo::ruta_real(casa).unwrap_or(casa.into()).join(".aws") {
        return Err("esas son tus claves de siempre. Crea unas de solo lectura en otra carpeta y elige esa".into());
    }
    let claves = real.join(CLAVES_DE_AWS);
    if !claves.is_file() {
        return Err(format!("en esa carpeta falta el archivo «{CLAVES_DE_AWS}» con las claves de solo lectura"));
    }
    let mut dichos: Vec<String> =
        ["run", "--rm", "-i", "--init", "--read-only", "--tmpfs", "/tmp"].map(String::from).into();
    dichos.extend(["--cap-drop", "ALL", "--security-opt", "no-new-privileges"].map(String::from));
    dichos.extend(["--memory", "1g", "--pids-limit", "256"].map(String::from));
    // Las lee `docker`, afuera: la imagen corre con su propio usuario y no podría abrir un archivo privado.
    dichos.extend(["--env-file".into(), claves.display().to_string()]);
    for variable in [
        "HOME=/tmp",
        "AWS_EC2_METADATA_DISABLED=true",
        "AWS_API_MCP_TELEMETRY=false",
        "READ_OPERATIONS_ONLY=true",
        &format!("AWS_REGION={region}"),
    ] {
        dichos.extend(["-e".into(), variable.into()]);
    }
    dichos.push("public.ecr.aws/awslabs-mcp/awslabs/aws-api-mcp-server:latest".into());
    revisar(&dichos, casa).map(|()| dichos)
}

fn volumen(dicho: &str, casa: &Path) -> Result<(), String> {
    // En Windows la primera parte puede empezar por `C:`.
    let corte = if dicho.as_bytes().get(1) == Some(&b':') { 2 } else { 0 };
    let (origen, resto) = dicho[corte..].split_once(':').ok_or("un -v sin destino")?;
    let origen = &dicho[..corte + origen.len()];
    if !origen.contains(['/', '\\', '.', '~']) {
        return Ok(()); // Uno que guarda Docker, no una carpeta del equipo.
    }
    let opciones = resto.rsplit_once(':').map(|(_, o)| o).unwrap_or_default();
    lectura(origen, opciones.split(',').any(|o| o == "ro" || o == "readonly"), casa)
}

fn montaje(dicho: &str, casa: &Path) -> Result<(), String> {
    let mut partes = std::collections::HashMap::new();
    for parte in dicho.split(',') {
        let (nombre, valor) = parte.split_once('=').unwrap_or((parte, "true"));
        partes.insert(nombre, valor);
    }
    match partes.get("type").copied() {
        Some("tmpfs" | "volume") if !partes.keys().any(|p| p.starts_with("volume-")) => Ok(()),
        Some("bind") | None => {
            let origen = partes.get("source").or(partes.get("src")).copied().unwrap_or_default();
            let fijo = ["readonly", "ro"].iter().any(|n| matches!(partes.get(n), Some(&"true" | &"1")));
            lectura(origen, fijo, casa)
        }
        _ => Err("un --mount que no conozco".into()),
    }
}

fn lectura(origen: &str, fijo: bool, casa: &Path) -> Result<(), String> {
    if !fijo {
        return Err(format!("{origen} entra para escribir: agrégale «:ro»"));
    }
    let ruta = Path::new(origen);
    if !ruta.is_absolute() {
        return Err(format!("{origen} no es una ruta completa"));
    }
    let real = nucleo::ruta_real(ruta).map_err(|_| format!("{origen} no existe"))?;
    let casa = nucleo::ruta_real(casa).unwrap_or(casa.into());
    let sistema = ["/proc", "/sys", "/dev", "/run", "/var/run", "/var/lib/docker", "/etc", "/root", "/boot"];
    if !real.is_dir() && !real.is_file() {
        return Err(format!(
            "{origen} es la conexión con otro programa, como la de Docker: con ella manda en tu equipo"
        ));
    }
    if real.parent().is_none()
        || casa.starts_with(&real)
        || !real.starts_with(&casa) && sistema.iter().any(|s| real.starts_with(s))
    {
        return Err(format!("{origen} abre de más"));
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod pruebas {
    use super::*;

    #[test]
    fn rf_90_el_de_aws_solo_ve_las_claves_que_le_dan() {
        let raiz = tempfile::tempdir().unwrap();
        let casa = raiz.path().join("casa");
        for c in ["solo-lectura", ".aws", "vacia"] {
            std::fs::create_dir_all(casa.join(c)).unwrap();
        }
        std::fs::write(casa.join("solo-lectura/aws.env"), "x").unwrap();
        std::fs::write(casa.join(".aws/credentials"), "x").unwrap();
        let dichos = de_aws(&casa.join("solo-lectura"), "us-east-1", &casa).unwrap();
        assert_eq!(revisar(&dichos, &casa), Ok(()));
        assert!(!dichos.iter().any(|d| d == "-v" || d.contains("/.aws")));
        for (carpeta, region) in [(".aws", "us-east-1"), ("vacia", "us-east-1"), ("solo-lectura", "x --privileged")] {
            assert!(de_aws(&casa.join(carpeta), region, &casa).is_err(), "{carpeta} {region}");
        }
    }

    #[test]
    fn rf_90_un_contenedor_que_abre_el_equipo_no_cuenta_como_bloqueo() {
        let raiz = tempfile::tempdir().unwrap();
        let casa = raiz.path().join("casa");
        std::fs::create_dir_all(casa.join("claves")).unwrap();
        let _enchufe = std::os::unix::net::UnixListener::bind(casa.join("docker.sock")).unwrap();
        let prueba = |dicho: &str| {
            let dicho = dicho.replace('~', &casa.to_string_lossy());
            revisar(&dicho.split(' ').map(String::from).collect::<Vec<_>>(), &casa)
        };
        for bueno in [
            "run --rm -i imagen",
            "run -i --rm --read-only --cap-drop ALL --security-opt no-new-privileges -v ~/claves:/k:ro -e A imagen --privileged",
            "run --mount type=bind,source=~/claves,target=/k,readonly --network=bridge imagen",
            "container run -v datos:/datos imagen",
        ] {
            assert_eq!(prueba(bueno), Ok(()), "{bueno}");
        }
        for malo in [
            "run --privileged imagen",
            "run -v /var/run/docker.sock:/var/run/docker.sock imagen",
            "run -v ~/docker.sock:/s:ro imagen",
            "run -v ~:/casa:ro imagen",
            "run -v /:/todo:ro imagen",
            "run -v ~/claves:/k imagen",
            "run -v /etc:/e:ro imagen",
            "run --network host imagen",
            "run --net=host imagen",
            "run --pid=host imagen",
            "run --cap-add ALL imagen",
            "run --device /dev/sda imagen",
            "run --security-opt seccomp=unconfined imagen",
            "run --mount type=bind,source=~/claves,target=/k imagen",
            "run -itv ~/claves:/k imagen",
            "run -p 1:1 imagen",
            "run --rm",
            "exec otro sh",
            "-H tcp://x run imagen",
        ] {
            assert!(prueba(malo).is_err(), "{malo}");
        }
    }
}
