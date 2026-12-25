import { expect, test } from "vitest";

test("RNF-08: ningún archivo se confunde con otro en Windows, que no distingue mayúsculas", () => {
  const rutas = Object.keys(import.meta.glob("../**/*.{ts,tsx}")).map((r) => r.replace(/\.tsx?$/, "").toLowerCase());
  expect(rutas.filter((r, i) => rutas.indexOf(r) !== i)).toEqual([]);
});
