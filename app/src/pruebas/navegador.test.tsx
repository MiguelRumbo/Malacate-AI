import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vitest";
import { App } from "../App";
import type { Vista } from "../contratos";
import { textos } from "../textos/es";
import { doble, hiloAparte } from "./doble";

const t = textos.navegador;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const pagina = "http://localhost:5173/";
const vista = (mas: Partial<Vista> = {}): Vista => ({ pagina, senalando: false, senalado: null, detenida: null, ...mas });

beforeEach(() => {
  window.innerWidth = 1440;
  localStorage.clear();
});

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble({ hilos: [hiloAparte()], ...datos });
  render(<App puente={todo.puente} />);
  await usuario.click(await screen.findByRole("button", { name: /^Pago con tarjeta/ }));
  return { usuario, ...todo };
}

test("rf_46_se_senala_algo_y_la_nota_llega_al_hilo", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(screen.getByRole("tab", { name: "Navegador" }));
  puente.vistaLeer.mockResolvedValue(vista());
  await usuario.click(await screen.findByRole("button", { name: "localhost:5173" }));
  expect(puente.vistaAbrir).toHaveBeenCalledWith("5173");
  const senalado = { pagina, selector: "#pagar", nombre: "button Pagar\u202E", html: "<button>" };
  await usuario.click(await screen.findByRole("button", { name: t.senalar }));
  expect(puente.vistaSenalar).toHaveBeenCalledWith(true);
  puente.vistaLeer.mockResolvedValueOnce(vista({ senalado }));
  // Lo que dice la página se ve como es.
  expect(await screen.findByText("button Pagar\\u{202E}")).toBeTruthy();
  expect(puente.anotar).not.toHaveBeenCalled();
  await usuario.type(screen.getByRole("textbox", { name: t.nota }), "Más grande");
  await usuario.click(boton(t.agregar));
  expect(puente.anotar).toHaveBeenCalledWith(30, { tipo: "Elemento", dato: senalado }, "Más grande");
  await waitFor(() => expect(puente.notas).toHaveBeenCalledTimes(2));
  expect(puente.enviarNotas).not.toHaveBeenCalled();
});

test("rf_46_una_direccion_de_fuera_no_se_abre_y_una_salida_se_dice", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(screen.getByRole("tab", { name: "Navegador" }));
  puente.vistaAbrir.mockRejectedValueOnce({ tipo: "Afuera" });
  await usuario.type(await screen.findByRole("textbox", { name: t.direccion }), "ejemplo.test");
  await usuario.click(boton(t.abrir));
  expect(await screen.findByText(t.errores.Afuera)).toBeTruthy();
  puente.vistaLeer.mockResolvedValue(vista());
  puente.vistaLeer.mockResolvedValueOnce(vista({ detenida: "https://ejemplo.test" }));
  await usuario.click(boton(t.abrir));
  expect(await screen.findByText(t.detenida("https://ejemplo.test"))).toBeTruthy();
});

test("rnf_06_apagada_no_hay_pestana_ni_con_el_teclado", async () => {
  localStorage.setItem("malacate.pestana.1", '"navegador"');
  const { puente } = await abrir({ ajustes: { apariencia: "Sistema", fondo: "Tejido", hilos_a_la_vez: 3, ayudantes: true, github: true, vista: false, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true } });
  await waitFor(() => expect(screen.queryByRole("tab", { name: "Navegador" })).toBeNull());
  fireEvent.keyDown(window, { code: "Digit5", key: "5", altKey: true });
  expect(screen.getByRole("tab", { name: "Detalles" }).getAttribute("aria-selected")).toBe("true");
  expect(puente.vistaServidores).not.toHaveBeenCalled();
});
