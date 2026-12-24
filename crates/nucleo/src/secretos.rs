//! Tapa los secretos con forma reconocible antes de guardar o enviar un texto.
//! Un secreto sin forma conocida puede pasar (ADR 0013).

use std::ops::Range;

const MARCA: &str = "[secreto tapado]";

/// Cambia cada secreto por una marca. Aplicarla dos veces no cambia nada más.
pub fn tapar(texto: &str) -> String {
    let t = texto.as_bytes();
    let mut rangos = Vec::new();
    let mut i = 0;
    // Lo ya cubierto no se vuelve a leer: así «sk-sk-…» o «password=password=…» no cuestan el cuadrado.
    let (mut con_forma, mut asignado) = (0, 0);
    while i < t.len() {
        if let Some(bloque) = llave_privada(t, i) {
            i = bloque.end;
            rangos.push(bloque);
            continue;
        }
        if i >= con_forma
            && let Some(r) = con_prefijo(t, i)
        {
            con_forma = r.end;
            rangos.push(r);
        }
        rangos.extend(jwt(t, i));
        rangos.extend(clave_en_url(t, i));
        rangos.extend(bearer(t, i));
        if i >= asignado
            && let Some(r) = asignacion(t, i)
        {
            asignado = r.end;
            rangos.push(r);
        }
        i += 1;
    }

    rangos.sort_by_key(|r| r.start);
    let mut unidos: Vec<Range<usize>> = Vec::new();
    for r in rangos {
        match unidos.last_mut() {
            Some(anterior) if r.start < anterior.end => anterior.end = anterior.end.max(r.end),
            _ => unidos.push(r),
        }
    }

    // Todos los extremos caen junto a un byte ASCII o al final: nunca a media letra.
    let mut salida = String::with_capacity(texto.len());
    let mut desde = 0;
    for r in unidos {
        salida.push_str(&texto[desde..r.start]);
        salida.push_str(MARCA);
        desde = r.end;
    }
    salida.push_str(&texto[desde..]);
    salida
}

/// Cuántos bytes seguidos desde `i` cumplen.
fn corrida(t: &[u8], i: usize, vale: impl Fn(u8) -> bool) -> usize {
    t.get(i..).map_or(0, |resto| resto.iter().take_while(|b| vale(**b)).count())
}

fn alfanumerico(b: u8) -> bool {
    b.is_ascii_alphanumeric()
}

fn base64url(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn empieza(t: &[u8], i: usize, prefijo: &str) -> bool {
    t.get(i..).is_some_and(|resto| resto.starts_with(prefijo.as_bytes()))
}

/// La letra de un «\n» escrito tal cual no cuenta como palabra.
fn tras_salto_escrito(t: &[u8], i: usize) -> bool {
    i > 1 && t[i - 2] == b'\\' && b"nrt".contains(&t[i - 1])
}

fn con_prefijo(t: &[u8], i: usize) -> Option<Range<usize>> {
    // «task-…» y «disk-…» llevan «sk-» a media palabra.
    if i > 0 && alfanumerico(t[i - 1]) && !tras_salto_escrito(t, i) {
        return None;
    }
    type Alfabeto = fn(u8) -> bool;
    const FORMAS: &[(&str, usize, Alfabeto)] = &[
        ("ghp_", 20, alfanumerico),
        ("gho_", 20, alfanumerico),
        ("ghu_", 20, alfanumerico),
        ("ghs_", 20, alfanumerico),
        ("ghr_", 20, alfanumerico),
        ("github_pat_", 20, base64url),
        ("glpat-", 16, base64url),
        ("sk-ant-", 16, base64url),
        ("sk-proj-", 16, base64url),
        ("sk-", 20, base64url),
        ("sk_live_", 16, alfanumerico),
        ("rk_live_", 16, alfanumerico),
        ("sk_test_", 16, alfanumerico),
        ("whsec_", 16, alfanumerico),
        ("SG.", 40, |b| base64url(b) || b == b'.'),
        ("ya29.", 20, base64url),
        ("GOCSPX-", 20, base64url),
        ("xapp-", 16, base64url),
        ("xoxb-", 16, base64url),
        ("xoxp-", 16, base64url),
        ("xoxa-", 16, base64url),
        ("xoxs-", 16, base64url),
        ("AIza", 35, base64url),
        ("npm_", 30, alfanumerico),
        ("pypi-", 40, base64url),
        ("hf_", 30, alfanumerico),
    ];
    for &(prefijo, minimo, alfabeto) in FORMAS {
        if empieza(t, i, prefijo) {
            let n = corrida(t, i + prefijo.len(), alfabeto);
            if n >= minimo {
                return Some(i..i + prefijo.len() + n);
            }
        }
    }
    let aws = (empieza(t, i, "AKIA") || empieza(t, i, "ASIA"))
        && corrida(t, i + 4, |b| b.is_ascii_uppercase() || b.is_ascii_digit()) == 16;
    aws.then(|| i..i + 20)
}

fn jwt(t: &[u8], i: usize) -> Option<Range<usize>> {
    // Exigir que no venga a media palabra evita releer lo mismo desde cada «eyJ».
    if !empieza(t, i, "eyJ") || (i > 0 && base64url(t[i - 1]) && !tras_salto_escrito(t, i)) {
        return None;
    }
    let mut fin = i;
    for parte in 0..3 {
        if parte > 0 {
            if t.get(fin) != Some(&b'.') {
                return None;
            }
            fin += 1;
        }
        let n = corrida(t, fin, base64url);
        if n < 4 {
            return None;
        }
        fin += n;
    }
    Some(i..fin)
}

fn buscar(t: &[u8], desde: usize, que: &str) -> Option<usize> {
    t.get(desde..)?.windows(que.len()).position(|v| v == que.as_bytes()).map(|p| p + desde)
}

fn llave_privada(t: &[u8], i: usize) -> Option<Range<usize>> {
    const INICIO: &str = "-----BEGIN ";
    if !empieza(t, i, INICIO) {
        return None;
    }
    let desde = i + INICIO.len();
    let cabecera = &t[desde..t.len().min(desde + 60)];
    let tipo = &cabecera[..buscar(cabecera, 0, "-----")?];
    buscar(tipo, 0, "PRIVATE KEY")?;
    let cuerpo = desde + tipo.len() + 5;
    // Una llave cabe de sobra en 16 KB; un cierre más lejano es de otra cosa.
    let cerca = &t[..t.len().min(cuerpo + 16 * 1024)];
    let cierre = buscar(cerca, cuerpo, "-----END ").and_then(|fin| buscar(cerca, fin + "-----END ".len(), "-----"));
    if let Some(cierre) = cierre {
        return Some(i..cierre + 5);
    }
    // Cortada, o solo mencionada: se tapa mientras parezca una llave, para no perder lo que se dijo después.
    let (mut fin, mut p) = (cuerpo, cuerpo);
    while p < t.len() {
        let linea = &t[p..p + corrida(t, p, |b| b != b'\n')];
        if !de_llave(linea) {
            break;
        }
        p += linea.len() + 1;
        if !linea.trim_ascii().is_empty() {
            fin = p - 1;
        }
    }
    Some(i..fin)
}

fn de_llave(linea: &[u8]) -> bool {
    let linea = linea.trim_ascii();
    let base64 = |b: &u8| alfanumerico(*b) || b"+/=".contains(b);
    !linea.contains(&b' ')
        || linea.starts_with(b"Proc-Type:")
        || linea.starts_with(b"DEK-Info:")
        || linea.split(|b| !base64(b)).any(|tramo| tramo.len() >= 20)
}

fn clave_en_url(t: &[u8], i: usize) -> Option<Range<usize>> {
    if !empieza(t, i, "://") {
        return None;
    }
    let desde = i + 3;
    let n = corrida(t, desde, |b| !b.is_ascii_whitespace() && !b"/?#\"'`<>".contains(&b));
    let autoridad = &t[desde..desde + n];
    let arroba = autoridad.iter().rposition(|&b| b == b'@')?;
    let clave = autoridad[..arroba].iter().position(|&b| b == b':')? + 1;
    let valor = &autoridad[clave..arroba];
    (!valor.is_empty() && !es_variable(valor)).then(|| desde + clave..desde + arroba)
}

fn bearer(t: &[u8], i: usize) -> Option<Range<usize>> {
    let largo = [&b"bearer "[..], b"basic "]
        .iter()
        .find(|p| t.get(i..i + p.len()).is_some_and(|v| v.eq_ignore_ascii_case(p)))?
        .len();
    if i > 0 && alfanumerico(t[i - 1]) && !tras_salto_escrito(t, i) {
        return None;
    }
    let desde = i + largo + corrida(t, i + largo, |b| b == b' ');
    let n = corrida(t, desde, |b| alfanumerico(b) || b"._~+/=-".contains(&b));
    (n >= 16).then(|| desde..desde + n)
}

// Lo no ASCII cuenta como parte del nombre por «contraseña».
fn de_nombre(b: u8) -> bool {
    base64url(b) || !b.is_ascii()
}

fn asignacion(t: &[u8], i: usize) -> Option<Range<usize>> {
    const NOMBRES: &[&str] = &[
        "password",
        "passwd",
        "contraseña",
        // La «Ñ» no la iguala la comparación sin mayúsculas, que es solo ASCII.
        "contraseÑa",
        "secret",
        "token",
        "api_key",
        "apikey",
        "api-key",
        "access_key",
        "private_key",
        "accountkey",
        "passphrase",
        "pwd",
    ];
    // Se mira cada nombre una sola vez, desde su principio: así el recorrido es lineal.
    if !de_nombre(t[i]) || (i > 0 && de_nombre(t[i - 1])) {
        return None;
    }
    let mut p = i + corrida(t, i, de_nombre);
    let nombre = &t[i..p];
    if !NOMBRES.iter().any(|n| nombre.windows(n.len()).any(|v| v.eq_ignore_ascii_case(n.as_bytes()))) {
        return None;
    }

    let termina_en_nombre = NOMBRES
        .iter()
        .any(|n| nombre.len() >= n.len() && nombre[nombre.len() - n.len()..].eq_ignore_ascii_case(n.as_bytes()));

    // Las barras son de un JSON escrito dentro de otro texto.
    let comilla = |b: u8| b"\"'`\\".contains(&b);
    let espacio = |b: u8| b == b' ' || b == b'\t';
    p += corrida(t, p, comilla);
    p += corrida(t, p, espacio);
    match t.get(p)? {
        b'=' => p += 1 + corrida(t, p + 1, |b| b == b'=' || b == b'>'),
        // «::» es una ruta de Rust, no una asignación.
        b':' if t.get(p + 1) != Some(&b':') => p += 1 + corrida(t, p + 1, |b| b == b'='),
        // «--password valor»
        _ if nombre.starts_with(b"--") && espacio(t[p - 1]) && termina_en_nombre => {}
        _ => return None,
    }
    p += corrida(t, p, espacio);
    let barras = corrida(t, p, |b| b == b'\\');
    let citado = t.get(p + barras).copied().filter(|b| b"\"'`".contains(b));
    if citado.is_some() {
        p += barras + 1;
    }

    // Lo que es código se ve en el principio; mirar solo ahí evita releer un valor largo que no se va a tapar.
    let cabeza = &t[p..t.len().min(p + 80)];
    let cabeza = &cabeza[..corrida(cabeza, 0, |b| !b.is_ascii_whitespace() && Some(b) != citado)];
    if es_codigo(cabeza) {
        return None;
    }

    let mut fin = p;
    while let Some(&b) = t.get(fin) {
        let corta = b.is_ascii_whitespace()
            || match citado {
                Some(c) => b == c || (b == b'\\' && t.get(fin + 1) == Some(&c)),
                None => b"\"'`,;&".contains(&b),
            };
        // Parar en una marca ya puesta evita volver a tapar en la segunda pasada.
        if corta || empieza(t, fin, MARCA) {
            break;
        }
        fin += 1;
    }
    let valor = &t[p..fin];
    let letras = valor.iter().filter(|&&b| b & 0xC0 != 0x80).count();
    (letras >= 8 && !es_variable(valor)).then_some(p..fin)
}

fn es_variable(valor: &[u8]) -> bool {
    match valor.strip_prefix(b"$") {
        Some([b'{' | b'(', ..]) => true,
        Some(nombre) => nombre.iter().all(|&b| alfanumerico(b) || b == b'_'),
        None => false,
    }
}

/// Una llamada, un índice, un tipo o una variable de entorno: ahí no hay secreto escrito.
fn es_codigo(valor: &[u8]) -> bool {
    let ruta = corrida(valor, 0, |b| alfanumerico(b) || b"_.:?!&".contains(&b));
    let llamada = ruta > 0 && matches!(valor.get(ruta), Some(b'(' | b'[' | b'<'));
    llamada
        || buscar(valor, 0, "::").is_some()
        || ["${", "$(", "process.env.", "import.meta.env.", "undefined"].iter().any(|p| valor.starts_with(p.as_bytes()))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const MARCA: &str = "[secreto tapado]";

    // Los ejemplos se arman por partes: un secreto escrito entero haría saltar al escáner del repositorio.
    fn largo(n: usize) -> String {
        "a1B2c3D4".chars().cycle().take(n).collect()
    }

    fn comprueba(entrada: &str, esperado: &str) {
        let salida = tapar(entrada);
        assert_eq!(salida, esperado, "{entrada}");
        assert_eq!(tapar(&salida), salida, "no es idempotente: {entrada}");
    }

    #[test]
    fn claves_con_prefijo_conocido() {
        let mayusculas = "AB12".repeat(4);
        let claves = [
            ("ghp_", largo(36)),
            ("gho_", largo(36)),
            ("ghu_", largo(36)),
            ("ghs_", largo(36)),
            ("ghr_", largo(36)),
            ("github_pat_", format!("{}_{}", largo(22), largo(59))),
            ("glpat-", largo(20)),
            ("sk-ant-", format!("api03-{}", largo(40))),
            ("sk-proj-", largo(40)),
            ("sk-", largo(20)),
            ("sk_live_", largo(24)),
            ("rk_live_", largo(24)),
            ("xoxb-", format!("123-456-{}", largo(24))),
            ("xoxp-", largo(24)),
            ("xoxa-", largo(24)),
            ("xoxs-", largo(24)),
            ("AKIA", mayusculas.clone()),
            ("ASIA", mayusculas),
            ("AIza", largo(35)),
            ("npm_", largo(36)),
            ("pypi-", largo(60)),
            ("hf_", largo(34)),
            ("sk_test_", largo(24)),
            ("whsec_", largo(32)),
            ("SG.", format!("{}.{}", largo(22), largo(43))),
            ("ya29.", largo(60)),
            ("GOCSPX-", largo(28)),
            ("xapp-", format!("1-{}", largo(24))),
        ];
        for (prefijo, resto) in claves {
            comprueba(&format!("usa «{prefijo}{resto}», por favor"), &format!("usa «{MARCA}», por favor"));
        }
    }

    #[test]
    fn una_clave_tras_un_salto_escrito_tambien_se_tapa() {
        let clave = format!("ghp_{}", largo(36));
        for salto in ["\\n", "\\t", "\\r"] {
            comprueba(&format!("linea{salto}{clave}"), &format!("linea{salto}{MARCA}"));
        }
    }

    #[test]
    fn jwt_llave_privada_url_y_bearer() {
        let jwt = format!("eyJ{}.eyJ{}.{}", largo(20), largo(30), largo(43));
        comprueba(&format!("cookie {jwt};"), &format!("cookie {MARCA};"));

        let linea = |que: &str, tipo: &str| format!("-----{que} {tipo}PRIVATE KEY-----");
        for tipo in ["", "RSA ", "OPENSSH "] {
            let llave = format!("{}\n{}\n{}", linea("BEGIN", tipo), largo(64), linea("END", tipo));
            comprueba(&format!("antes\n{llave}\ndespués"), &format!("antes\n{MARCA}\ndespués"));
        }
        comprueba(&format!("ñ {}\n{}\nAb1=", linea("BEGIN", ""), largo(64)), &format!("ñ {MARCA}"));
        // Mencionarla no borra lo que sigue.
        let mencion = format!("empieza con `{}` y ya.\n\nNo publiques nada.", linea("BEGIN", ""));
        comprueba(&mencion, &format!("empieza con `{MARCA}` y ya.\n\nNo publiques nada."));

        let clave = largo(12);
        comprueba(&format!("postgres://ana:{clave}@db:5432/x"), &format!("postgres://ana:{MARCA}@db:5432/x"));
        comprueba(&format!("redis://:{clave}@cache"), &format!("redis://:{MARCA}@cache"));
        comprueba(&format!("Authorization: Bearer {}", largo(30)), &format!("Authorization: Bearer {MARCA}"));
    }

    #[test]
    fn asignaciones_tapan_solo_el_valor() {
        let v = largo(12);
        for (antes, despues) in [
            ("password=", ""),
            ("DB_PASSWORD = \"", "\""),
            ("passwd: '", "'"),
            ("la contraseña: ", " ya"),
            ("CONTRASEÑA=", ""),
            ("client_secret=", "&otro=1"),
            ("GITHUB_TOKEN=", "\nsigue"),
            ("api_key := \"", "\""),
            ("apiKey: \"", "\","),
            ("x-api-key: ", ""),
            ("AWS_SECRET_ACCESS_KEY=", ""),
            ("access_key => '", "'"),
            ("private_key=`", "`"),
            ("{\"password\": \"", "\"}"),
            ("{\\\"token\\\": \\\"", "\\\"}"),
        ] {
            comprueba(&format!("{antes}{v}{despues}"), &format!("{antes}{MARCA}{despues}"));
        }
        comprueba("password=Pá55wörd🔑x fin", &format!("password={MARCA} fin"));
        comprueba(&format!("token={v}(x)!"), &format!("token={v}(x)!"));
        comprueba(&format!("token=\"ghp_{}\"", largo(36)), &format!("token=\"{MARCA}\""));
    }

    #[test]
    fn el_codigo_de_al_lado_no_destapa_un_secreto() {
        let clave = largo(20);
        for (antes, despues) in [
            ("DB_PASSWORD=", "\nDB_HOST=::1"),
            ("DB_PASSWORD=", "\nuse std::env;"),
            ("password: \"", "\", // std::env"),
            ("--password ", " y luego a::b"),
        ] {
            comprueba(&format!("{antes}{clave}{despues}"), &format!("{antes}{MARCA}{despues}"));
        }
    }

    #[test]
    fn tras_un_salto_escrito_tal_cual() {
        let jwt = format!("eyJ{}.eyJ{}.{}", largo(20), largo(20), largo(20));
        comprueba(&format!("a\\n{jwt}"), &format!("a\\n{MARCA}"));
        comprueba(&format!("a\\nBearer {}", largo(20)), &format!("a\\nBearer {MARCA}"));
    }

    #[test]
    fn opciones_de_consola_y_cabeceras() {
        let clave = largo(20);
        for antes in ["mysql --password ", "Authorization: Basic ", "AccountKey=", "PWD=", "passphrase: "] {
            comprueba(&format!("{antes}{clave}"), &format!("{antes}{MARCA}"));
        }
        for intacto in ["usa --token-file ajustes.json", "a basic explanation", "--password"] {
            comprueba(intacto, intacto);
        }
    }

    #[test]
    fn no_tapa_lo_que_no_es_secreto() {
        for texto in [
            "token: string",
            "password: str",
            "password: Option<String>,",
            "token: std::string::String",
            "password=${DB_PASSWORD}",
            "token: $GITHUB_TOKEN",
            "api_key = process.env.API_KEY",
            "secret = os.environ[\"SECRET\"]",
            "token = getToken()",
            "const token = await auth.getToken();",
            "token: undefined",
            "use token::Analizador;",
            "la tarea task-aaaaaaaaaaaaaaaaaaaaaaaaaaaa y disk-bbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "npm_config_registry_para_publicar_paquetes",
            "hf_hub_download_con_un_nombre_bastante_largo",
            "AKIA corto y AIza corto",
            "https://ejemplo.com:8080/ruta@v2",
            "git@github.com:ana/repo.git",
            "Bearer authentication",
            "-----BEGIN PUBLIC KEY-----",
            "el secreto [secreto tapado] ya estaba",
            "contraseñas y tokens sin valor: ñ é 🔑",
        ] {
            comprueba(texto, texto);
        }
        // Un valor de menos de 8 letras.
        let corto = format!("password: {}", largo(5));
        comprueba(&corto, &corto);
    }

    // Con un recorrido cuadrático esto no termina en un tiempo razonable.
    #[test]
    fn aguanta_textos_hostiles() {
        for trozo in ["eyJ-", "token", "sk-", "://", "a:", "-----BEGIN ", "password=", "ñ🔑\"\\"] {
            let texto = trozo.repeat(200_000);
            let salida = tapar(&texto);
            assert_eq!(tapar(&salida), salida);
        }
    }
}
