import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { armar, leerNombre, recta, revisar, tabla } from "./armar.mjs";

const de = (archivo) => JSON.parse(readFileSync(new URL(archivo, import.meta.url), "utf8"));
const muestra = (id) => {
  const { fecha, columnas, filas } = de(`muestras/${id}.json`);
  return { fecha, filas: filas.map((f) => Object.fromEntries(columnas.map((c, i) => [c, f[i]]))) };
};
const tablas = () => Object.fromEntries(["agente", "codigo", "web", "busqueda", "costo"].map((id) => [id, muestra(id)]));
const precios = de("../crates/modulos/consumo/precios.json");
const catalogo = de("catalogo.json");

test("rf_128_el_catalogo_guardado_es_el_que_dan_las_muestras", () => {
  assert.deepEqual(JSON.parse(JSON.stringify(armar(tablas(), precios, "2026-12-31"))), catalogo);
  assert.deepEqual(revisar(catalogo, catalogo), []);
});

test("rf_128_separa_familia_version_y_esfuerzo", () => {
  assert.deepEqual(leerNombre("Claude Opus 5.6 (High)"), { nombre: "Claude Opus 5.6", familia: "claude-opus", version: [5, 6], esfuerzo: "high" });
  assert.equal(leerNombre("GPT-6.3 Astra").esfuerzo, null);
});

test("rf_128_lo_raro_no_se_publica", () => {
  const con = (cambia) => {
    const otro = structuredClone(catalogo);
    cambia(otro);
    return revisar(otro, catalogo).length;
  };
  assert.ok(con((c) => (c.modelos.find((m) => m.notas.length).notas[0].nota += 500)));
  assert.ok(con((c) => (c.modelos[0].familia = "<script>")));
  assert.ok(con((c) => (c.modelos = c.modelos.slice(0, 3))));
});

test("rf_128_entiende_las_columnas_de_cada_tabla", () => {
  const fila = { model_name: "Uno (Low)", leaderboard_publish_date: "2026-12-01" };
  const { fecha, filas } = tabla([{ ...fila, rating: 1200, rating_lower: 1190, rating_upper: 1210 }, { ...fila, index_score: 7, leaderboard_publish_date: "2026-12-08", cost_per_task_p50: 0.4 }]);
  assert.equal(fecha, "2026-12-08");
  assert.deepEqual(filas[0], { modelo: "Uno (Low)", valor: 1200, abajo: 1190, arriba: 1210, costo: null });
  assert.equal(filas[1].costo, 0.4);
});

test("rf_128_una_escala_se_lleva_a_la_otra", () => {
  const r = recta([[1, 10], [2, 20], [3, 30], [4, 40]]);
  assert.ok(Math.abs(r.por - 10) < 1e-9 && Math.abs(r.mas) < 1e-9 && r.resto < 1e-9);
});
