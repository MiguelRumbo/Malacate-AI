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
  expect(new Set(deModulos.map((ruta) => ruta.split("/")[1]))).toEqual(new Set(["agenda", "aislamiento", "agentes", "ajustes", "aprendizaje", "bases", "capacidades", "comparaciones", "consumo", "contexto", "credenciales", "delegacion", "escritorio", "docker", "extensiones", "git", "github", "hilos", "instrucciones", "motores", "navegador", "nube", "permisos", "pipelines", "proyectos", "reparto", "terminal"]));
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
  expect(filas).toHaveLength(19);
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

test("lo no elegido no parece elegido en oscuro", () => {
  // WebKit en Linux rellena lo no elegido con el color que contrasta con el acento: con el azul de fábrica, blanco.
  expect(leer("ui/tokens.css")).toMatch(/:root \{[^}]*accent-color: var\(--tinta\);/);
});
