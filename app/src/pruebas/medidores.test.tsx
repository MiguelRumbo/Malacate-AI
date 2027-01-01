import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { App } from "../App";
import type { Informe } from "../contratos";
import { delTope, leerTope } from "../modulos/motores/gasto";
import { textos } from "../textos/es";
import { hora } from "../ui/hora";
import { cuota, doble, informe, motor, suma } from "./doble";

const t = textos.motores;
const boton = (name: string) => screen.getByRole("button", { name });
afterEach(() => {
  localStorage.clear();
  vi.useRealTimers();
});

const futuro = () => Date.now() / 1000 + 900;
/** La de la barra: una por IA y, en palabras, la que va más cerca de su límite. */
const mini = (dice: string) => screen.findByRole("button", { name: new RegExp(`^${t.tusIas} ${dice}`) });
const deOpenCode = (mas = {}): Informe => {
  const suya = suma({ turnos: 3, sin_tokens: 0, entrada_nueva: 900_000, cache_leida: 80_000, cache_escrita: 0, salida: 20_000, equivalente: 0, ...mas });
  return informe({ total: suya, filas: [{ clave: "OpenCode", suma: suya }] });
};

test("RF-104: la barra dice la que está más cerca de acabarse; «Tus IAs», todas", async () => {
  const usuario = userEvent.setup();
  const ventanas = [300, 10080].map((minutos, i) => ({ grupo: null, minutos, usado: [12, 61][i]!, reinicio: futuro() }));
  const { puente } = doble({ cuotas: [cuota({ ventanas })] });
  render(<App puente={puente} vista="hilo" />);
  await usuario.click(await mini("Claude 61 %"));
  const nombres = () => within(screen.getByRole("main")).getAllByRole("meter").map((m) => m.getAttribute("aria-label"));
  await waitFor(() => expect(nombres()).toEqual(["Claude"]));
  // Abierta, cada límite por su lado.
  await usuario.click(within(screen.getByRole("main")).getByRole("button", { name: /^Claude/ }));
  expect(nombres()).toEqual(["Claude", "Claude, 5 horas", "Claude, Semana"]);
});

test("RF-104: la barra dice cuál está sin cuota y a qué hora vuelve", async () => {
  const { puente } = doble({ motores: [motor(), motor({ ia: "Codex" })], cuotas: [cuota({ ventanas: [{ grupo: null, minutos: 300, usado: 100, reinicio: futuro() }] })] });
  render(<App puente={puente} vista="hilo" />);
  expect(await mini(t.agotadaHasta("Claude", hora(futuro())))).toBeTruthy();
});

test("RF-105: OpenCode dice lo que lleva en el mes, y con un tope enseña cuánto falta", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ motores: [motor(), motor({ ia: "OpenCode" })], informes: () => deOpenCode() });
  render(<App puente={puente} vista="ias" />);
  const hoja = within(screen.getByRole("main"));
  expect(await hoja.findByText(t.gasto.esteMes("1.0 M"))).toBeTruthy();
  const filtro = puente.consumo.mock.calls[0]![0];
  expect(filtro).toMatchObject({ proyecto: null, hilo: null });
  expect(new Date(filtro.desde!).getDate()).toBe(1);

  // El tope se pone en Ajustes, en Avanzado.
  await usuario.click(boton(textos.ajustes.corto));
  await usuario.click(await screen.findByRole("button", { name: new RegExp(`^${textos.ajustes.avanzado}`) }));
  const campo = await hoja.findByRole("textbox", { name: new RegExp(`^${t.gasto.tope("OpenCode")}`) });
  await usuario.type(campo, "cuatro");
  expect(hoja.getByRole("alert").textContent).toBe(t.gasto.mal);
  expect(hoja.queryByRole("button", { name: t.gasto.guardar })).toBeNull();
  await usuario.clear(campo);
  await usuario.type(campo, "4");
  expect(hoja.queryByRole("alert")).toBeNull();
  await usuario.click(hoja.getByRole("button", { name: t.gasto.guardar }));
  await usuario.click(await mini("OpenCode 25 %"));
  expect(hoja.getByRole("meter", { name: "OpenCode" }).getAttribute("aria-valuenow")).toBe("25");
});

test("RF-105: lo gastado se vuelve a leer cuando termina un turno", async () => {
  const { puente, avisar } = doble({ motores: [motor({ ia: "OpenCode" })], informes: () => deOpenCode() });
  render(<App puente={puente} vista="ias" />);
  await screen.findByText(t.gasto.esteMes("1.0 M"));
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
