// Arma `catalogo.json`: qué tan bueno es cada modelo en cada tipo de trabajo, según pruebas publicadas con licencia abierta.
//   node catalogo/armar.mjs --muestras   con lo guardado en `muestras/`, sin red
//   node catalogo/armar.mjs              baja lo de hoy; lo corre GitHub cada semana (`.github/workflows/catalogo.yml`)
// Cómo se calcula: docs/investigacion/2026-12-31-balanceador.md
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const AQUI = new URL("./", import.meta.url);
const DATOS = "https://datasets-server.huggingface.co/rows?dataset=lmarena-ai%2Fleaderboard-dataset&split=latest&length=100";
const AUTOR = "Arena (arena.ai), CC BY 4.0";
export const ESFUERZOS = ["low", "medium", "high", "xhigh", "max"];

/** De dónde sale cada columna. `agente` es la regla con que se miden las demás. */
export const PRUEBAS = {
  agente: { config: "agent_capability", categoria: "overall", nombre: "Agent Arena, general", mide: "Trabajos con herramientas que pidió gente real: si terminó y si quedó conforme", fuente: "https://arena.ai/leaderboard/agent" },
  codigo: { config: "agent_capability", categoria: "code", nombre: "Agent Arena, código", mide: "Lo mismo, solo en programación: escribir, depurar y probar", fuente: "https://arena.ai/leaderboard/agent/code" },
  web: { config: "webdev", categoria: "overall", nombre: "Code Arena, web", mide: "Cuál de dos páginas prefiere la gente", fuente: "https://arena.ai/leaderboard/code/webdev" },
  busqueda: { config: "search", categoria: "overall", nombre: "Search Arena", mide: "Cuál de dos respuestas con búsqueda en internet prefiere la gente", fuente: "https://arena.ai/leaderboard/search" },
};

/** Lo que baja la nota con menos esfuerzo, antes de mirar los datos: de arXiv 2610.34491 y de las propias pruebas. */
const CURVA = { low: -105, medium: -60, high: -35, xhigh: -12, max: 0 };
const CURVA_COSTO = { low: 0.12, medium: 0.25, high: 0.35, xhigh: 0.55, max: 1 };
/** Con cuántos pares de una misma prueba lo medido pesa igual que lo de arriba. */
const PESO_DE_ANTES = 3;

const media = (x) => x.reduce((a, b) => a + b, 0) / x.length;
const redondo = (x, d = 0) => Math.round(x * 10 ** d) / 10 ** d;

/** «Claude Opus 5.6 (High)» → familia `claude-opus`, versión [5, 6], esfuerzo `high`. Igual que `nombre.rs`. */
export function leerNombre(nombre) {
  const cola = nombre.match(/\(([^()]*)\)\s*$/);
  const dicho = cola?.[1].split(",").map((x) => x.trim().toLowerCase()) ?? [];
  const esfuerzo = dicho.find((x) => ESFUERZOS.includes(x)) ?? null;
  const base = nombre.replace(/\([^()]*\)\s*$/, "").trim();
  const trozos = base.toLowerCase().match(/[a-z]+|\d+/g) ?? [];
  const familia = trozos.filter((t) => /[a-z]/.test(t) && t !== "v").join("-");
  // Seis cifras o más son una fecha.
  const version = trozos.filter((t) => /^\d+$/.test(t) && t.length < 6).map(Number);
  return { nombre: base, familia, version, esfuerzo };
}

const clave = (m) => `${m.familia} ${m.version.join(".")}`;

/** Recta que lleva una prueba a la escala de `agente`, con los modelos que están en las dos. */
export function recta(pares) {
  if (pares.length < 4) return { por: 1, mas: pares.length ? media(pares.map(([x, y]) => y - x)) : 0, resto: 60, pares: pares.length };
  const [mx, my] = [media(pares.map((p) => p[0])), media(pares.map((p) => p[1]))];
  const sx = Math.sqrt(media(pares.map((p) => (p[0] - mx) ** 2)));
  const sy = Math.sqrt(media(pares.map((p) => (p[1] - my) ** 2)));
  const por = sx ? sy / sx : 1;
  const mas = my - por * mx;
  return { por, mas, resto: Math.sqrt(media(pares.map(([x, y]) => (mas + por * x - y) ** 2))), pares: pares.length };
}

function curvas(filas) {
  const suma = Object.fromEntries(ESFUERZOS.map((e) => [e, []]));
  for (const suyas of Object.values(Object.groupBy(filas.filter((f) => f.esfuerzo), clave))) {
    const tope = suyas.find((f) => f.esfuerzo === "max");
    if (tope) for (const f of suyas) if (f !== tope) suma[f.esfuerzo].push(f.valor - tope.valor);
  }
  return Object.fromEntries(
    ESFUERZOS.map((e) => {
      const n = suma[e].length;
      return [e, { puntos: redondo((CURVA[e] * PESO_DE_ANTES + suma[e].reduce((a, b) => a + b, 0)) / (PESO_DE_ANTES + n)), pares: n }];
    }),
  );
}

/** `tablas`: por prueba, `{ fecha, filas: [{ modelo, valor, abajo?, arriba?, costo? }] }`; `costo` es dólares por trabajo. */
export function armar(tablas, precios, hoy) {
  const leidas = Object.fromEntries(
    Object.entries(tablas).map(([id, t]) => [id, t.filas.map((f) => ({ ...f, ...leerNombre(f.modelo) }))]),
  );
  const agente = new Map(leidas.agente.map((f) => [`${clave(f)} ${f.esfuerzo}`, f]));
  const curva = curvas(leidas.agente);
  const modelos = new Map();
  const de = (f) => {
    const suyo = modelos.get(clave(f)) ?? { nombre: f.nombre, familia: f.familia, version: f.version, notas: [], costos: [] };
    modelos.set(clave(f), suyo);
    return suyo;
  };
  const pruebas = Object.entries(PRUEBAS).map(([id, p]) => {
    const filas = leidas[id];
    const pares = filas.flatMap((f) => (agente.has(`${clave(f)} ${f.esfuerzo}`) ? [[f.valor, agente.get(`${clave(f)} ${f.esfuerzo}`).valor]] : []));
    // El código ya se mide en esos puntos: solo cambian los trabajos.
    const r = id === "agente" || id === "codigo" ? { por: 1, mas: 0, resto: 0, pares: pares.length } : recta(pares);
    for (const f of filas) {
      const ancho = f.arriba == null ? 25 : (f.arriba - f.abajo) / 2 / 1.96;
      de(f).notas.push({ prueba: id, esfuerzo: f.esfuerzo, nota: redondo(r.mas + r.por * f.valor), duda: redondo(Math.max(4, ancho * r.por)), publicado: redondo(f.valor) });
    }
    return { id, nombre: p.nombre, mide: p.mide, fuente: p.fuente, autor: AUTOR, fecha: tablas[id].fecha, parecido: redondo(r.resto), pares: r.pares };
  });
  // Lo que suele sacar de más o de menos en código un modelo que solo tiene la nota general.
  const deCodigo = leidas.codigo.flatMap((f) => (agente.has(`${clave(f)} ${f.esfuerzo}`) ? [f.valor - agente.get(`${clave(f)} ${f.esfuerzo}`).valor] : []));

  const general = new Map(leidas.costo.filter((f) => f.costo).map((f) => [`${clave(f)} ${f.esfuerzo}`, f.costo]));
  const razones = leidas.codigo.filter((f) => f.costo && general.has(`${clave(f)} ${f.esfuerzo}`)).map((f) => general.get(`${clave(f)} ${f.esfuerzo}`) / f.costo).sort((a, b) => a - b);
  const razon = razones[Math.floor(razones.length / 2)] ?? 0.5;
  for (const f of leidas.costo) if (f.costo && modelos.has(clave(f))) de(f).costos.push({ esfuerzo: f.esfuerzo, dolares: f.costo, medido: true });
  for (const f of leidas.codigo) {
    if (f.costo && !de(f).costos.some((c) => c.medido)) de(f).costos.push({ esfuerzo: f.esfuerzo, dolares: redondo(f.costo * razon, 3), medido: true });
  }
  // Sin gasto medido: por el precio de su respuesta, comparado con los que sí lo tienen.
  const aTope = (m) => m.costos.map((c) => c.dolares / CURVA_COSTO[c.esfuerzo ?? "high"]);
  const precio = (m) => precios.find((p) => clave(leerNombre(p.modelo)) === clave(m))?.salida;
  const conPrecio = [...modelos.values()].filter((m) => m.costos.length && precio(m)).map((m) => Math.log(media(aTope(m)) / precio(m)));
  for (const m of modelos.values()) {
    if (!m.costos.length && precio(m) && conPrecio.length) m.costos.push({ esfuerzo: "max", dolares: redondo(Math.exp(media(conPrecio)) * precio(m), 3), medido: false });
  }
  return {
    version: 1,
    fecha: hoy,
    pruebas,
    curva,
    curva_costo: CURVA_COSTO,
    de_general_a_codigo: redondo(deCodigo.length ? media(deCodigo) : 0),
    modelos: [...modelos.values()].sort((a, b) => clave(a).localeCompare(clave(b), "en", { numeric: true })),
  };
}

/** Un dato raro no se publica: se queda el catálogo de antes. */
export function revisar(nuevo, antes) {
  const fallas = [];
  for (const p of nuevo.pruebas) if (nuevo.modelos.filter((m) => m.notas.some((n) => n.prueba === p.id)).length < 8) fallas.push(`«${p.id}» trae menos de 8 modelos`);
  for (const m of nuevo.modelos) {
    if (!/^[a-z-]{2,60}$/.test(m.familia)) fallas.push(`nombre raro: ${m.nombre}`);
    if (m.notas.some((n) => !(n.nota > 0 && n.nota < 4000))) fallas.push(`nota fuera de rango: ${m.nombre}`);
    if (m.costos.some((c) => !(c.dolares > 0 && c.dolares < 1000))) fallas.push(`costo fuera de rango: ${m.nombre}`);
  }
  for (const m of antes?.modelos ?? []) {
    const ahora = nuevo.modelos.find((x) => clave(x) === clave(m));
    for (const n of m.notas) {
      const otra = ahora?.notas.find((x) => x.prueba === n.prueba && x.esfuerzo === n.esfuerzo);
      if (otra && Math.abs(otra.nota - n.nota) > 200) fallas.push(`${m.nombre} cambió ${otra.nota - n.nota} puntos en «${n.prueba}»`);
    }
  }
  return fallas;
}

async function bajar(config, categoria) {
  const filas = [];
  for (let desde = 0, total = 1; desde < total && desde < 5000; desde += 100) {
    const r = await fetch(`${DATOS}&config=${config}&offset=${desde}`, { headers: { "user-agent": "catalogo-de-modelos" } });
    if (!r.ok) throw new Error(`${config}: ${r.status}`);
    const d = await r.json();
    total = d.num_rows_total;
    filas.push(...d.rows.map((x) => x.row).filter((x) => x.category === categoria));
  }
  return tabla(filas);
}

/** Las columnas se llaman distinto en cada subconjunto. */
export function tabla(filas) {
  return {
    fecha: filas.map((f) => f.leaderboard_publish_date).sort().at(-1),
    filas: filas.map((f) => ({
      modelo: f.model_name,
      valor: f.index_score ?? f.rating ?? f.score,
      abajo: f.index_score_ci_lower ?? f.rating_lower ?? f.score_ci_lower,
      arriba: f.index_score_ci_upper ?? f.rating_upper ?? f.score_ci_upper,
      costo: f.cost_per_task_p50 ?? null,
    })),
  };
}

const deMuestra = (id) => {
  const m = JSON.parse(readFileSync(new URL(`muestras/${id}.json`, AQUI), "utf8"));
  return { fecha: m.fecha, filas: m.filas.map((f) => Object.fromEntries(m.columnas.map((c, i) => [c, f[i]]))) };
};

async function principal() {
  const sinRed = process.argv.includes("--muestras");
  const destino = new URL("catalogo.json", AQUI);
  const tablas = {};
  for (const [id, p] of [...Object.entries(PRUEBAS), ["costo", { config: "agent", categoria: "overall" }]]) {
    tablas[id] = sinRed ? deMuestra(id) : await bajar(p.config, p.categoria);
  }
  const precios = JSON.parse(readFileSync(new URL("../crates/modulos/consumo/precios.json", AQUI), "utf8"));
  const antes = JSON.parse(readFileSync(process.env.ANTES || destino, "utf8"));
  const nuevo = armar(tablas, precios, sinRed ? "2026-12-31" : new Date().toISOString().slice(0, 10));
  const fallas = revisar(nuevo, antes);
  if (fallas.length) {
    console.error(`No se guardó:\n- ${fallas.join("\n- ")}`);
    process.exit(1);
  }
  writeFileSync(process.env.DESTINO || destino, `${JSON.stringify(nuevo, null, 1)}\n`);
  console.log(`${nuevo.modelos.length} modelos, ${nuevo.pruebas.map((p) => `${p.id} ${p.fecha}`).join(", ")}`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await principal();
