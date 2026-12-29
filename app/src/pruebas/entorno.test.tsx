import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vitest";
import { App } from "../App";
import type { Resultado } from "../contratos";
import { textos } from "../textos/es";
import { Entorno } from "../modulos/hilos/Entorno";
import { adjunto, doble, ev, proyecto } from "./doble";

const t = textos.entorno;
const panel = async () => within(await screen.findByRole("complementary", { name: textos.panel.titulo }));
const caja = () => screen.findByRole("textbox", { name: textos.caja.etiqueta });
const resultado = (ruta: string, ia: Resultado["ia"]): Resultado => ({ hilo: 1, ia, ruta, cuando: 0 });
beforeEach(() => void (window.innerWidth = 1440));

test("RF-64: carpeta, rama, conectores y archivos con la IA que los hizo", async () => {
  const usuario = userEvent.setup();
  const resultados = [resultado("plan.md", "Claude"), resultado("foto.png", "Codex"), ...Array.from({ length: 6 }, (_, i) => resultado(`otro-${i}.txt`, "Claude"))];
  const { puente, avisar } = doble({ entorno: { repositorio: null, carpeta: "/p/Uno", git: { rama: "main", cambios: 2 }, instalar: null }, resultados, adjuntos: [adjunto(1, "a.md")] });
  render(<App puente={puente} />);
  await caja();
  const p = await panel();
  expect(await p.findByText("main")).toBeTruthy();
  for (const texto of ["/p/Uno", "2 archivos sin guardar", "1 archivo, 0 decisiones", t.sinConectores]) expect(await p.findByText(texto)).toBeTruthy();
  expect(p.getAllByRole("listitem").slice(0, 2).map((l) => l.textContent)).toEqual([expect.stringMatching(/^plan.md.*Claude/), expect.stringMatching(/^foto.png.*Codex/)]);
  expect(p.getAllByRole("listitem")).toHaveLength(6);
  await usuario.click(p.getByRole("button", { name: "Ver los 8" }));
  expect(p.getAllByRole("listitem")).toHaveLength(8);

  // Al cambiar el estado del hilo se vuelve a leer.
  const antes = puente.resultados.mock.calls.length;
  act(() => avisar({ tipo: "HiloEstado", dato: { hilo: 1, estado: { tipo: "Trabajando" } } }));
  expect(puente.resultados.mock.calls.length).toBe(antes + 1);
  await usuario.click(screen.getByRole("button", { name: textos.panel.ocultar }));
  expect(screen.queryByRole("complementary", { name: textos.panel.titulo })).toBeNull();
});

test("RF-64: sin Git lo dice, y en una ventana angosta empieza cerrado", async () => {
  window.innerWidth = 1000;
  const usuario = userEvent.setup();
  render(<App puente={doble({ eventos: [ev(1, { tipo: "Mensaje", dato: "hola" }), ev(2, { tipo: "Creados", dato: ["a", "b", "c", "d", "e", "f"] })] }).puente} />);
  await caja();
  expect(await screen.findByText("Archivos nuevos: a, b, c, d, e y 1 más")).toBeTruthy();
  expect(screen.queryByRole("complementary", { name: textos.panel.titulo })).toBeNull();
  await usuario.click(screen.getByRole("button", { name: textos.panel.ver }));
  const p = await panel();
  expect(await p.findByText(t.sinGit)).toBeTruthy();
  expect(await p.findByText(t.resultadosSinGit)).toBeTruthy();
});

test("RF-64: no culpa a la cuota cuando el proyecto solo tiene una IA", async () => {
  const { puente } = doble();
  const uno = proyecto(1, "Uno");
  const hilo = (await puente.hilos(1))[0]!;
  const ver = (relevos: { ia: "Claude" | "Codex"; conCuota: boolean }[]) => <Entorno puente={puente} proyecto={uno} hilo={{ ...hilo, ia: "Claude" }} relevos={relevos} alVerConsumo={() => {}} />;
  const { rerender } = render(ver([{ ia: "Claude", conCuota: true }]));
  expect(await screen.findByText(t.sigueSola)).toBeTruthy();
  rerender(ver([{ ia: "Claude", conCuota: true }, { ia: "Codex", conCuota: false }]));
  expect(screen.getByText(t.sigueEspera)).toBeTruthy();
  rerender(ver([{ ia: "Claude", conCuota: false }, { ia: "Codex", conCuota: true }]));
  expect(screen.queryByText(t.sigueEspera)).toBeNull();
  expect(screen.queryByText(t.sigueSola)).toBeNull();
});
