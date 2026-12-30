import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { App } from "../App";
import type { Informe } from "../contratos";
import { delTope, leerTope } from "../modulos/motores/gasto";
import { textos } from "../textos/es";
import { cuota, doble, informe, motor, suma } from "./doble";

const t = textos.motores;
const boton = (name: string) => screen.getByRole("button", { name });
afterEach(() => {
  localStorage.clear();
  vi.useRealTimers();
});

const futuro = () => Date.now() / 1000 + 900;
const barra = async () => within(await screen.findByRole("region", { name: "Motores" }));
const deOpenCode = (mas = {}): Informe => {
  const suya = suma({ turnos: 3, sin_tokens: 0, entrada_nueva: 900_000, cache_leida: 80_000, cache_escrita: 0, salida: 20_000, equivalente: 0, ...mas });
  return informe({ total: suya, filas: [{ clave: "OpenCode", suma: suya }] });
};

test("RF-104: plegada enseña la que está más cerca de acabarse; abierta, todas, y se recuerda", async () => {
  const usuario = userEvent.setup();
  const ventanas = [300, 10080].map((minutos, i) => ({ grupo: null, minutos, usado: [12, 61][i]!, reinicio: futuro() }));
  const { puente } = doble({ cuotas: [cuota({ ventanas })] });
  const { unmount } = render(<App puente={puente} />);
  const nombres = async () => (await (await barra()).findAllByRole("meter")).map((m) => m.getAttribute("aria-label"));
  expect(await nombres()).toEqual(["Claude, Semana"]);
  await usuario.click((await barra()).getByRole("button", { name: /^Claude/ }));
  expect(await nombres()).toEqual(["Claude, 5 horas", "Claude, Semana"]);
  unmount();
  render(<App puente={puente} />);
  expect(await nombres()).toHaveLength(2);
});

test("RF-104: con toda la lista plegada todavía dice cuántas están sin cuota", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ cuotas: [cuota({ ventanas: [{ grupo: null, minutos: 300, usado: 100, reinicio: futuro() }] })] });
  render(<App puente={puente} />);
  const b = await barra();
  await b.findByText(/^Vuelve/);
  await usuario.click(b.getByRole("button", { name: t.verLista }));
  expect(b.queryByText("Claude")).toBeNull();
  expect(b.getByText(t.agotadas(1))).toBeTruthy();
});

test("RF-105: OpenCode dice lo que lleva en el mes, y con un tope enseña cuánto falta", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ motores: [motor(), motor({ ia: "OpenCode" })], informes: () => deOpenCode() });
  render(<App puente={puente} />);
  const b = await barra();
  expect(await b.findByText(t.gasto.corto("1.0 M"))).toBeTruthy();
  const filtro = puente.consumo.mock.calls[0]![0];
  expect(filtro).toMatchObject({ proyecto: null, hilo: null });
  expect(new Date(filtro.desde!).getDate()).toBe(1);

  await usuario.click(boton("Motores"));
  const hoja = within(within(screen.getByRole("main")).getByRole("region", { name: "OpenCode" }));
  await usuario.type(hoja.getByRole("textbox"), "cuatro");
  await usuario.click(hoja.getByRole("button", { name: t.gasto.guardar }));
  expect(hoja.getByRole("alert").textContent).toBe(t.gasto.mal);
  await usuario.clear(hoja.getByRole("textbox"));
  await usuario.type(hoja.getByRole("textbox"), "4");
  await usuario.click(hoja.getByRole("button", { name: t.gasto.guardar }));
  expect(hoja.getByRole("meter", { name: "OpenCode, Tu tope" }).getAttribute("aria-valuenow")).toBe("25");
  expect(b.getByRole("meter", { name: "OpenCode, Tu tope" })).toBeTruthy();
  expect(hoja.queryByRole("alert")).toBeNull();
});

test("RF-105: lo gastado se vuelve a leer cuando termina un turno", async () => {
  const { puente, avisar } = doble({ motores: [motor({ ia: "OpenCode" })], informes: () => deOpenCode() });
  render(<App puente={puente} />);
  await (await barra()).findByText(t.gasto.corto("1.0 M"));
  vi.useFakeTimers();
  const antes = puente.consumo.mock.calls.length;
  act(() => avisar({ tipo: "HiloEstado", dato: { hilo: 1, estado: { tipo: "Trabajando" } } }));
  act(() => vi.advanceTimersByTime(2000));
  expect(puente.consumo.mock.calls.length).toBe(antes + 1);
});

test("RF-105: sin saber el gasto no hay medidor, y nunca pasa de 100 %", () => {
  const con = (mas: object, tope: number | null) => delTope({ suma: deOpenCode(mas).total, tope });
  expect(delTope({ suma: null, tope: 5 })).toBeNull();
  expect(con({}, null)).toBeNull();
  expect(con({ sin_tokens: 3 }, 5)).toBeNull();
  expect(con({}, 10)!.usado).toBe(100);
  expect([leerTope(" 2,5 "), leerTope(""), leerTope("0"), leerTope("-1"), leerTope("x")]).toEqual([2_500_000, null, undefined, undefined, undefined]);
});
