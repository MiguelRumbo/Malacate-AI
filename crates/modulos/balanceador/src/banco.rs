//! Las preguntas con que se prueban las IAs de la persona. Cada ronda inventa las suyas: ninguna IA las vio antes. La
//! respuesta se calcula aquí, así que nadie tiene que juzgarla ni se ejecuta nada de lo que conteste.

use contratos::balanceador::Nivel;
use std::collections::VecDeque;
use std::fmt::Write;

pub const ESQUEMA: &str = r#"{"type":"object","properties":{"respuesta":{"type":"string"}},"required":["respuesta"],"additionalProperties":false}"#;

pub struct Pregunta {
    pub nivel: Nivel,
    pub texto: String,
    pub respuesta: String,
}

/// Azar repetible: con la misma semilla salen las mismas preguntas.
pub struct Azar(u64);

impl Azar {
    pub fn nuevo(semilla: u64) -> Self {
        // `xorshift` no sale del cero.
        Self(semilla.wrapping_mul(0x2545_f491_4f6c_dd1d) | 1)
    }

    fn siguiente(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 >> 11
    }

    fn entre(&mut self, de: usize, a: usize) -> usize {
        de + (self.siguiente() % (a - de + 1) as u64) as usize
    }

    #[cfg(test)]
    pub fn uno(&mut self) -> f64 {
        self.siguiente() as f64 / (1u64 << 53) as f64
    }
}

/// Con el azar y si es difícil, el problema y su respuesta.
type Tipo = fn(&mut Azar, bool) -> (String, String);

/// `cuantas`, repartidas entre los tipos y los dos niveles.
pub fn preguntas(cuantas: usize, azar: &mut Azar) -> Vec<Pregunta> {
    let tipos: [Tipo; 6] = [salida, falla, orden, consulta, memoria, renombrar];
    let empieza = azar.entre(0, tipos.len() - 1);
    (0..cuantas)
        .map(|i| {
            let dificil = i % 2 == 1;
            let (problema, respuesta) = tipos[(empieza + i) % tipos.len()](azar, dificil);
            let nivel = if dificil { Nivel::Alto } else { Nivel::Medio };
            let texto = format!(
                "Contesta sin usar herramientas ni abrir archivos: todo lo que hace falta está aquí.\n\n{problema}\n\n\
                 Contesta solo con este JSON, sin nada más: {{\"respuesta\": \"…\"}}"
            );
            Pregunta { nivel, texto, respuesta }
        })
        .collect()
}

/// Lo que contestó, si trae la forma pedida. Con texto alrededor también vale: no se prueba si obedece el formato.
pub fn leer(dicho: &str) -> Option<String> {
    let desde = dicho.rfind("{\"respuesta\"").or_else(|| dicho.rfind('{'))?;
    let valor = serde_json::Deserializer::from_str(&dicho[desde..]).into_iter::<serde_json::Value>().next()?.ok()?;
    match &valor["respuesta"] {
        serde_json::Value::String(texto) => Some(texto.clone()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

pub fn acierta(dicho: &str, esperado: &str) -> bool {
    let limpio = |t: &str| t.chars().filter(|c| !c.is_whitespace() && !"[]\"'`".contains(*c)).collect::<String>();
    leer(dicho).is_some_and(|r| limpio(&r).eq_ignore_ascii_case(&limpio(esperado)))
}

fn salida(azar: &mut Azar, dificil: bool) -> (String, String) {
    let vueltas = if dificil { azar.entre(17, 23) } else { azar.entre(7, 10) };
    let (a, b, modulo) = (azar.entre(3, 9), azar.entre(2, 7), azar.entre(11, 19));
    let mut pila: Vec<usize> = Vec::new();
    let mut x = a;
    for i in 1..=vueltas {
        x = (x * b + i) % modulo;
        if x % 3 == 0 && !pila.is_empty() {
            x += pila.pop().unwrap_or(0);
        } else if x % 2 == 1 {
            pila.push(x);
        }
    }
    let texto = format!(
        "¿Qué imprime este programa de Python?\n\n```python\npila = []\nx = {a}\nfor i in range(1, {}):\n    x = (x * {b} + i) % {modulo}\n    \
         if x % 3 == 0 and pila:\n        x += pila.pop()\n    elif x % 2 == 1:\n        pila.append(x)\nprint(x, sum(pila), len(pila))\n```\n\n\
         La respuesta son los tres números separados por comas.",
        vueltas + 1
    );
    (texto, format!("{x},{},{}", pila.iter().sum::<usize>(), pila.len()))
}

/// Un programa con un solo error, puesto en uno de varios lugares.
fn falla(azar: &mut Azar, dificil: bool) -> (String, String) {
    let bien = [
        "def unir(intervalos):",
        "    \"\"\"Une los que se tocan o se enciman. Recibe pares (inicio, fin) en cualquier orden.\"\"\"",
        "    if not intervalos:",
        "        return []",
        "    ordenados = sorted(intervalos)",
        "    salida = [ordenados[0]]",
        "    for inicio, fin in ordenados[1:]:",
        "        ultimo_inicio, ultimo_fin = salida[-1]",
        "        if inicio <= ultimo_fin:",
        "            salida[-1] = (ultimo_inicio, max(ultimo_fin, fin))",
        "        else:",
        "            salida.append((inicio, fin))",
        "    return salida",
        "",
        "def huecos(intervalos, desde, hasta):",
        "    \"\"\"Los tramos libres entre desde y hasta.\"\"\"",
        "    libres = []",
        "    cursor = desde",
        "    for inicio, fin in unir(intervalos):",
        "        if fin <= desde:",
        "            continue",
        "        if inicio >= hasta:",
        "            break",
        "        if inicio > cursor:",
        "            libres.append((cursor, inicio))",
        "        cursor = max(cursor, fin)",
        "    if cursor < hasta:",
        "        libres.append((cursor, hasta))",
        "    return libres",
    ];
    let faciles = [
        (4, "    ordenados = sorted(intervalos, reverse=True)"),
        (12, "    return ordenados"),
        (24, "            libres.append((inicio, cursor))"),
    ];
    let dificiles = [
        (8, "        if inicio < ultimo_fin:"),
        (9, "            salida[-1] = (ultimo_inicio, fin)"),
        (25, "        cursor = fin if inicio > cursor else cursor"),
        (19, "        if inicio <= desde:"),
    ];
    let (donde, mal) =
        if dificil { dificiles[azar.entre(0, dificiles.len() - 1)] } else { faciles[azar.entre(0, faciles.len() - 1)] };
    // Líneas de relleno arriba: el número no se puede adivinar de una ronda a otra.
    let sobra = azar.entre(1, 9);
    let mut texto = String::from("Este archivo de Python tiene un solo error de lógica. ¿En qué línea está?\n\n");
    for n in 1..=sobra {
        let _ = writeln!(texto, "{n}: # nota {n}");
    }
    for (i, linea) in bien.iter().enumerate() {
        let _ = writeln!(texto, "{}: {}", i + 1 + sobra, if i == donde { mal } else { linea });
    }
    texto += "\nLa respuesta es solo el número de la línea.";
    (texto, (donde + 1 + sobra).to_string())
}

fn orden(azar: &mut Azar, dificil: bool) -> (String, String) {
    let cuantas = if dificil { 11 } else { 6 };
    let mut nombres: Vec<char> = ('A'..='Z').take(cuantas).collect();
    // Barajados: el orden de las letras no es el de las dependencias.
    for i in (1..nombres.len()).rev() {
        nombres.swap(i, azar.entre(0, i));
    }
    let mut antes: Vec<(char, Vec<char>)> = Vec::new();
    for (i, nombre) in nombres.iter().enumerate() {
        let mut suyas: Vec<char> = Vec::new();
        for _ in 0..azar.entre(0, 3).min(i) {
            let otra = nombres[azar.entre(0, i - 1)];
            if !suyas.contains(&otra) {
                suyas.push(otra);
            }
        }
        suyas.sort_unstable();
        antes.push((*nombre, suyas));
    }
    antes.sort_unstable();
    let mut hechas: Vec<char> = Vec::new();
    while hechas.len() < cuantas {
        let lista = |(n, de): &&(char, Vec<char>)| !hechas.contains(n) && de.iter().all(|d| hechas.contains(d));
        let Some((sigue, _)) = antes.iter().find(lista) else { break };
        hechas.push(*sigue);
    }
    let mut texto = String::from(
        "Estas partes de una compilación se hacen de una en una. Una parte puede empezar cuando ya terminaron las que \
         necesita; si hay varias que pueden empezar, va primero la de letra menor. ¿En qué orden se hacen todas?\n\n",
    );
    for (nombre, de) in &antes {
        let de: Vec<String> = de.iter().map(char::to_string).collect();
        let _ = writeln!(texto, "- {nombre} necesita: {}", if de.is_empty() { "nada".into() } else { de.join(", ") });
    }
    texto += "\nLa respuesta son las letras en orden, juntas y sin separadores.";
    (texto, hechas.into_iter().collect())
}

fn consulta(azar: &mut Azar, dificil: bool) -> (String, String) {
    let (clientes, pedidos) = if dificil { (7, 18) } else { (4, 9) };
    let ciudades = ["León", "Puebla", "Mérida"];
    let suyos: Vec<(usize, &str)> = (1..=clientes).map(|id| (id, ciudades[azar.entre(0, 2)])).collect();
    // Algunos pedidos son de un cliente que no existe, y algunos no tienen total.
    let lista: Vec<(usize, usize, Option<usize>)> = (1..=pedidos)
        .map(|id| (id, azar.entre(1, clientes + 1), (azar.entre(0, 5) > 0).then(|| azar.entre(1, 9) * 10)))
        .collect();
    let minimo = azar.entre(2, 3);
    let mut filas: Vec<(&str, usize, usize)> = Vec::new();
    for ciudad in ciudades {
        let de_ahi: Vec<_> =
            lista.iter().filter(|(_, c, _)| suyos.iter().any(|(id, donde)| id == c && *donde == ciudad)).collect();
        if de_ahi.len() >= minimo {
            filas.push((ciudad, de_ahi.len(), de_ahi.iter().filter_map(|p| p.2).sum()));
        }
    }
    let respuesta = filas.iter().map(|(_, n, total)| n * total).sum::<usize>();
    let mut texto = String::from("Hay dos tablas de SQL.\n\nclientes(id, ciudad):\n");
    for (id, ciudad) in &suyos {
        let _ = writeln!(texto, "{id}, {ciudad}");
    }
    texto += "\npedidos(id, cliente, total):\n";
    for (id, cliente, total) in &lista {
        let _ = writeln!(texto, "{id}, {cliente}, {}", total.map_or("NULL".into(), |t| t.to_string()));
    }
    let _ = write!(
        texto,
        "\n```sql\nSELECT SUM(n * suma) FROM (\n  SELECT c.ciudad, COUNT(*) AS n, COALESCE(SUM(p.total), 0) AS suma\n  FROM pedidos p \
         JOIN clientes c ON c.id = p.cliente\n  GROUP BY c.ciudad\n  HAVING COUNT(*) >= {minimo}\n) t\n```\n\n¿Qué número devuelve? Si no \
         hay filas, contesta 0."
    );
    (texto, respuesta.to_string())
}

fn memoria(azar: &mut Azar, dificil: bool) -> (String, String) {
    let (cabe, pasos, claves) = if dificil { (4, 26, 7) } else { (3, 12, 5) };
    let mut guardadas: VecDeque<usize> = VecDeque::new();
    let (mut pide, mut aciertos) = (Vec::new(), 0);
    for _ in 0..pasos {
        let clave = azar.entre(1, claves);
        // Un número con «!» borra esa clave.
        let borra = azar.entre(0, 5) == 0;
        pide.push(if borra { format!("!{clave}") } else { clave.to_string() });
        let estaba = guardadas.iter().position(|k| *k == clave);
        if let Some(i) = estaba {
            guardadas.remove(i);
        }
        if borra {
            continue;
        }
        aciertos += usize::from(estaba.is_some());
        guardadas.push_back(clave);
        if guardadas.len() > cabe {
            guardadas.pop_front();
        }
    }
    let quedan: Vec<String> = guardadas.iter().map(usize::to_string).collect();
    let texto = format!(
        "Una memoria LRU guarda {cabe} claves y empieza vacía. Leer una clave que está es un acierto y la vuelve la más \
         reciente; leer una que no está la guarda y, si ya no cabe, saca la que lleva más tiempo sin leerse. «!3» borra la 3 si \
         está, y no cuenta como lectura.\n\nOperaciones, en orden: {}\n\n¿Cuántos aciertos hubo y qué claves quedan, de la menos \
         reciente a la más reciente? La respuesta es: aciertos, dos puntos y las claves separadas por comas, como 4:1,2,3",
        pide.join(" ")
    );
    (texto, format!("{aciertos}:{}", quedan.join(",")))
}

/// En qué archivos hay que cambiar un nombre: algunos usan otro igual que no es ese.
fn renombrar(azar: &mut Azar, dificil: bool) -> (String, String) {
    let cuantos = if dificil { 9 } else { 5 };
    let mut texto = String::from(
        "Se va a renombrar la función `total` que exporta `precio.ts`; ahora se llamará `totalConIva`. No se permite importar \
         con alias nuevo para evitar el cambio.\n\n// precio.ts\nexport function total(x: number) { return x * 1.16; }\n",
    );
    let mut cambian = Vec::new();
    for n in 1..=cuantos {
        let formas: [(&str, bool); 6] = [
            ("import { total } from './precio';\nexport const a = (x: number) => total(x);", true),
            ("import { total as t } from './precio';\nexport const b = (x: number) => t(x);", true),
            ("import * as p from './precio';\nexport const c = (x: number) => p.total(x);", true),
            ("export function d(xs: number[]) { let total = 0; for (const x of xs) total += x; return total; }", false),
            ("import { total } from './carrito';\nexport const e = () => total();", false),
            ("import * as p from './precio';\nexport const f = Object.keys(p).length; // total de funciones", false),
        ];
        let (codigo, cambia) = formas[azar.entre(0, formas.len() - 1)];
        let _ = write!(texto, "\n// m{n}.ts\n{codigo}\n");
        if cambia {
            cambian.push(n.to_string());
        }
    }
    texto += "\nAdemás de precio.ts, ¿qué archivos dejan de compilar si no se cambian? La respuesta son sus números, de menor a \
              mayor y separados por comas, como 1,4. Si no es ninguno, contesta 0.";
    (texto, if cambian.is_empty() { "0".into() } else { cambian.join(",") })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_132_cada_ronda_inventa_preguntas_con_respuesta() {
        let ronda = |semilla| preguntas(12, &mut Azar::nuevo(semilla));
        let una = ronda(7);
        assert_eq!(una.len(), 12);
        assert_eq!(una.iter().filter(|p| p.nivel == Nivel::Alto).count(), 6);
        assert!(una.iter().all(|p| !p.respuesta.is_empty() && p.texto.len() < 4_000));
        assert!(ronda(7).iter().zip(&una).all(|(a, b)| a.texto == b.texto));
        assert!(ronda(8).iter().zip(&una).all(|(a, b)| a.texto != b.texto));
    }

    #[test]
    fn rf_132_entiende_la_respuesta_aunque_venga_adornada() {
        for dicho in [
            r#"{"respuesta":"1,4"}"#,
            "Claro:\n```json\n{\"respuesta\": \"1, 4\"}\n```",
            r#"Primero { pienso } y luego {"respuesta": "[1, 4]"} listo"#,
        ] {
            assert!(acierta(dicho, "1,4"), "{dicho}");
        }
        assert!(acierta(r#"{"respuesta": 12}"#, "12"));
        for dicho in ["1,4", "", r#"{"respuesta":"1,5"}"#, r#"{"otra":"1,4"}"#, "{"] {
            assert!(!acierta(dicho, "1,4"), "{dicho}");
        }
    }

    /// Para comprobar las respuestas con los programas de verdad: `BANCO=carpeta cargo test -p balanceador banco`.
    #[test]
    fn rf_132_escribe_el_banco_si_se_pide() {
        let Some(carpeta) = std::env::var_os("BANCO") else { return };
        let mut azar = Azar::nuevo(3);
        for (i, p) in preguntas(60, &mut azar).into_iter().enumerate() {
            let dato = serde_json::json!({"texto": p.texto, "respuesta": p.respuesta});
            std::fs::write(std::path::Path::new(&carpeta).join(format!("{i}.json")), dato.to_string()).unwrap();
        }
    }
}
