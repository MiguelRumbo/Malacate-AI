// Reúne en LICENCIAS-DE-TERCEROS.txt las licencias de lo que viaja en los instaladores, y falla si alguna no deja
// reservar la venta de Malacate (ADR 0047). Uso, con `npm --prefix app ci --ignore-scripts` hecho: node .github/licencias.mjs
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const raiz = fileURLToPath(new URL("..", import.meta.url));
const SISTEMAS = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"];
// MPL-2.0 solo obliga con sus propios archivos, que se usan sin cambios.
const SIRVEN = new Set(["0BSD", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause", "BSL-1.0", "CC0-1.0", "CDLA-Permissive-2.0", "ISC", "MIT", "MIT-0", "MPL-2.0", "OFL-1.1", "Unicode-3.0", "Unlicense", "Zlib"]);

const sirve = (licencia) =>
  licencia
    .replace(/[()]/g, "")
    .split(" AND ")
    .every((parte) => parte.split(/ OR |\s*\/\s*/).some((l) => SIRVEN.has(l.trim())));

const textosDe = (carpeta, nombre, licencia) => {
  let archivos = readdirSync(carpeta)
    .filter((a) => /^(licen[cs]e|copying|copyright|notice|unlicense)/i.test(a))
    .flatMap((a) => (statSync(join(carpeta, a)).isDirectory() ? readdirSync(join(carpeta, a)).map((b) => join(a, b)) : [a]));
  // Si deja elegir, se toma MIT.
  if (!licencia.includes(" AND ")) archivos = archivos.filter((a) => /mit/i.test(a)).length ? archivos.filter((a) => /mit|notice|third/i.test(a)) : archivos;
  const rutas = archivos.sort().map((a) => join(carpeta, a));
  const aparte = join(raiz, ".github/licencias", `${nombre}.txt`);
  return (rutas.length ? rutas : existsSync(aparte) ? [aparte] : []).map((r) => readFileSync(r, "utf8").replace(/\r\n/g, "\n").trim());
};

const piezas = new Map();
const poner = (nombre, version, licencia, carpeta, origen) => piezas.set(`${nombre} ${version}`, { nombre, version, licencia, origen, textos: textosDe(carpeta, nombre, licencia) });

for (const sistema of SISTEMAS) {
  const datos = JSON.parse(execFileSync("cargo", ["metadata", "--locked", "--format-version", "1", "--filter-platform", sistema], { cwd: raiz, maxBuffer: 1e9 }));
  const paquetes = new Map(datos.packages.map((p) => [p.id, p]));
  const nodos = new Map(datos.resolve.nodes.map((n) => [n.id, n]));
  const pendientes = [datos.packages.find((p) => p.name === "malacate").id];
  const vistos = new Set();
  while (pendientes.length) {
    const id = pendientes.pop();
    const p = paquetes.get(id);
    // Lo que solo sirve para compilar no viaja.
    if (vistos.has(id) || p.targets.some((t) => t.kind.includes("proc-macro"))) continue;
    vistos.add(id);
    if (p.source) poner(p.name, p.version, p.license ?? "sin declarar", dirname(p.manifest_path), `https://crates.io/crates/${p.name}/${p.version}`);
    pendientes.push(...nodos.get(id).deps.filter((d) => d.dep_kinds.some((k) => k.kind === null)).map((d) => d.pkg));
  }
}

const npm = JSON.parse(readFileSync(join(raiz, "app/package-lock.json"), "utf8")).packages;
for (const [ruta, p] of Object.entries(npm)) {
  if (!ruta || p.dev) continue;
  const nombre = ruta.replace(/.*node_modules\//, "");
  poner(nombre, p.version, p.license ?? "sin declarar", join(raiz, "app", ruta), `https://www.npmjs.com/package/${nombre}/v/${p.version}`);
}

// Va dentro de `webview2-com-sys`, con licencia propia.
piezas.set("WebView2Loader", { nombre: "WebView2Loader", version: "(Windows)", licencia: "BSD-3-Clause", origen: "https://www.nuget.org/packages/Microsoft.Web.WebView2", textos: [readFileSync(join(raiz, ".github/licencias/webview2-loader.txt"), "utf8").trim()] });
// Solo sus mapas de la Tierra, que son de la NASA: con ellos se calculó el fondo «Tierra».
piezas.set("three-globe", { nombre: "three-globe", version: "2.45.7 (mapas de la Tierra, de la NASA)", licencia: "MIT", origen: "https://www.npmjs.com/package/three-globe/v/2.45.7", textos: [readFileSync(join(raiz, ".github/licencias/three-globe.txt"), "utf8").trim()] });

const lista = [...piezas.values()].sort((a, b) => (`${a.nombre} ${a.version}` < `${b.nombre} ${b.version}` ? -1 : 1));
const malas = lista.filter((p) => !sirve(p.licencia) || !p.textos.length);
for (const p of malas) console.error(`::error::${p.nombre} ${p.version}: ${p.textos.length ? `licencia «${p.licencia}» sin revisar` : "no trae el texto de su licencia; ponlo en .github/licencias/"}`);
if (malas.length) process.exit(1);

const grupos = new Map();
for (const p of lista)
  for (const texto of p.textos) {
    const huella = createHash("sha256").update(texto.replace(/\s+/g, " ")).digest("hex");
    if (!grupos.has(huella)) grupos.set(huella, { texto, de: [] });
    grupos.get(huella).de.push(`${p.nombre} ${p.version}`);
  }

const raya = "=".repeat(80);
writeFileSync(
  join(raiz, "LICENCIAS-DE-TERCEROS.txt"),
  `Malacate AI incluye el trabajo de otras personas. Cada pieza conserva su propia licencia,
y la de Malacate no la cambia. El código de cada una, sin modificar, está en su dirección.
Este archivo lo escribe .github/licencias.mjs: no se edita a mano.

SQLite también viene incluido y es de dominio público (https://sqlite.org/copyright.html).
Las imágenes de la Tierra son de la NASA (Blue Marble y Black Marble). La NASA no respalda a Malacate.

${lista.map((p) => `- ${p.nombre} ${p.version}: ${p.licencia}\n  ${p.origen}`).join("\n")}

${[...grupos.values()].map((g) => `${raya}\n${g.de.join(", ")}\n${raya}\n\n${g.texto}\n`).join("\n")}`,
);
console.log(`${lista.length} piezas, ${grupos.size} textos`);
