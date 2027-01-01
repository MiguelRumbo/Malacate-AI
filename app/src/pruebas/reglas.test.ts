// @vitest-environment node
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { expect, test } from "vitest";

const src = join(import.meta.dirname, "..");
const leer = (ruta: string) => readFileSync(join(src, ruta), "utf8");
const archivos = readdirSync(src, { recursive: true, encoding: "utf8" })
  .map((ruta) => relative(src, join(src, ruta)).replaceAll("\\", "/"))
  .filter((ruta) => /\.(ts|tsx|css)$/.test(ruta) && !ruta.startsWith("pruebas"));

test("solo_el_puente_habla_con_tauri", () => {
  const culpables = archivos.filter((ruta) => /["']@tauri-apps\//.test(leer(ruta)));
  expect(culpables).toEqual(["puente.ts"]);
});

test("un módulo de pantalla no importa de otro", () => {
  const deModulos = archivos.filter((ruta) => ruta.startsWith("modulos/"));
  const culpables = deModulos.flatMap((ruta) =>
    [...leer(ruta).matchAll(/(?:from|import)\s*\(?\s*["'](\.[^"']+)["']/g)]
      .map((m) => join(ruta, "..", m[1]!).replaceAll("\\", "/"))
      .filter((destino) => destino.startsWith("modulos/") && destino.split("/")[1] !== ruta.split("/")[1])
      .map((destino) => `${ruta} -> ${destino}`),
  );
  expect(new Set(deModulos.map((ruta) => ruta.split("/")[1]))).toEqual(new Set(["agenda", "aislamiento", "agentes", "ajustes", "aprendizaje", "bases", "capacidades", "comparaciones", "consumo", "contexto", "credenciales", "delegacion", "escritorio", "docker", "git", "github", "hilos", "inicio", "instrucciones", "motores", "navegador", "permisos", "pipelines", "proyectos", "reparto", "terminal"]));
  expect(culpables).toEqual([]);
});

test("no_hay_colores_sueltos", () => {
  const color = /#[0-9a-f]{3,8}\b|\b(rgba?|hsla?|oklch|oklab)\(|:\s*(white|black|red|blue|green|gr[ae]y)\b/i;
  const culpables = archivos.filter((ruta) => ruta !== "ui/tokens.css" && color.test(leer(ruta)));
  expect(archivos.length).toBeGreaterThan(5);
  expect(culpables).toEqual([]);
});

test("los tokens son los colores del sistema, en claro y en oscuro", () => {
  const sistema = readFileSync(join(src, "../../.interface-design/system.md"), "utf8");
  const filas = [...sistema.matchAll(/^\| (\w+) \| `(#\w{6})` \| `(#\w{6})` \|/gm)];
  const [claro = "", oscuro = ""] = leer("ui/tokens.css").split("prefers-color-scheme: dark");
  expect(filas).toHaveLength(16);
  for (const [, nombre = "", enClaro, enOscuro] of filas) {
    const variable = "--" + nombre.replace(/(?<=[a-z])(?=[A-Z])/g, "-").toLowerCase();
    expect(claro).toContain(`${variable}: ${enClaro};`);
    expect(oscuro).toContain(`${variable}: ${enOscuro};`);
  }
});

test("rf_47_sin_movimiento", () => {
  let movimientos = 0;
  for (const ruta of archivos.filter((r) => r.endsWith(".css"))) {
    // Se quitan los bloques que solo valen cuando la persona no pidió reducir el movimiento.
    const fuera = leer(ruta).replace(
      /@media \(prefers-reduced-motion: no-preference\) \{(?:[^{}]|\{(?:[^{}]|\{[^{}]*\})*\})*\}/g,
      (bloque) => {
        movimientos += (bloque.match(/\b(animation|transition):/g) ?? []).length;
        return "";
      },
    );
    expect(fuera, ruta).not.toMatch(/\b(animation|transition)(-[a-z]+)?:/);
  }
  expect(movimientos).toBeGreaterThan(0);
  expect(leer("ui/Riel.css")).toMatch(/no-preference[\s\S]*animation:[^;]*latido[^;]*infinite/);
});

test("lo que se anima desde el código también respeta a quien pidió menos movimiento", () => {
  const culpables = archivos.filter((ruta) => /\.animate\(|setInterval\([^)]*Math\.random/.test(leer(ruta)) && !leer(ruta).includes("seMueve()"));
  expect(culpables).toEqual([]);
  // En WebKitGTK cierra la ventana (L-0041).
  expect(archivos.filter((ruta) => /document\.startViewTransition/.test(leer(ruta)))).toEqual([]);
});

test("todo espacio es múltiplo de 8", () => {
  // El borde cuenta en el espacio: 7 más 1, o 14 más 2. Solo quedan fuera el truco para lectores y el círculo de una opción, que va centrado en su renglón.
  const fuera = ["margin: -1px;", "margin: 4px 0;"];
  const culpables = archivos
    .filter((r) => r.endsWith(".css"))
    .flatMap((ruta) => [...leer(ruta).matchAll(/^\s*((?:padding|margin|gap|row-gap|column-gap)(?:-[a-z]+)*: [^;]+;)/gm)].map(([, regla = ""]) => ({ ruta, regla })))
    .filter(({ regla }) => !fuera.includes(regla) && [...regla.matchAll(/(-?[\d.]+)px/g)].some(([, n]) => ![0, 6, 7].includes(Math.abs(Number(n)) % 8)));
  expect(culpables).toEqual([]);
});

test("los íconos son de una sola familia, de 16 o de 24, y no hay emojis", () => {
  const medidas = archivos.flatMap((ruta) => [...leer(ruta).matchAll(/(?<=\s)size=\{(\d+)\}/g)].map((m) => `${m[1]} en ${ruta}`)).filter((m) => !/^(16|24) /.test(m));
  expect(medidas).toEqual([]);
  expect(archivos.filter((ruta) => /\p{Extended_Pictographic}/u.test(leer(ruta).replace(/[©®™]/g, "")))).toEqual([]);
});

test("el color de una IA solo se ve mientras trabaja", () => {
  const ias = ["claude", "codex", "antigravity", "opencode", "copilot"];
  const culpables = archivos.filter((ruta) => ruta.endsWith(".css") && ruta !== "ui/tokens.css" && ias.some((ia) => leer(ruta).includes(`var(--${ia})`)));
  expect(culpables).toEqual([]);
  const tokens = leer("ui/tokens.css");
  for (const ia of ias) expect(tokens).toContain(`--suya: var(--${ia});`);
  expect(tokens.match(/--ia: [^;]+;/g)).toEqual(["--ia: var(--callada);", "--ia: var(--suya, var(--tinta));"]);
});

test("lo no elegido no parece elegido en oscuro", () => {
  // WebKit en Linux rellena lo no elegido con el color que contrasta con el acento: con el azul de fábrica, blanco.
  expect(leer("ui/tokens.css")).toMatch(/:root \{[^}]*accent-color: var\(--tinta\);/);
});
