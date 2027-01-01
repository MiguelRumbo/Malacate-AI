import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { App } from "../App";
import type { Encontrado } from "../contratos";
import { textos } from "../textos/es";
import { doble, ev, hiloAparte, proyecto } from "./doble";

const t = textos.buscar;
const dicho = (mas: Partial<Encontrado> = {}): Encontrado => ({ hilo: 5, proyecto: 1, turno: 3, quien: "Claude", cuando: Date.now(), antes: "Arregla la ", hallado: "Función", despues: " de pago", ...mas });

test("RF-108: Ctrl+K busca por nombre y en lo que se dijo, y lleva hasta ese turno", async () => {
  const { puente } = doble({
    proyectos: [proyecto(1, "banco"), proyecto(2, "tienda")],
    hilos: [hiloAparte({ id: 5 })],
  });
  puente.buscar.mockResolvedValue([dicho(), dicho({ hilo: 99, antes: "de uno que ya no está " })]);
  // El turno buscado está en la página de antes.
  puente.historia.mockImplementation(async (_, antes) =>
    antes === null ? Array.from({ length: 200 }, (_, i) => ev(300 + i, { tipo: "Texto", dato: "x" }, 9)) : [ev(3, { tipo: "Mensaje", dato: "Arregla la Función de pago" }, 3)],
  );
  render(<App puente={puente} vista="hilo" />);
  await screen.findAllByRole("button", { name: /tienda/i });
  fireEvent.keyDown(window, { key: "k", ctrlKey: true });
  const ventana = within(await screen.findByRole("dialog", { name: t.titulo }));
  const campo = ventana.getByRole("textbox");
  expect(document.activeElement).toBe(campo);
  await userEvent.type(campo, "funcion");
  await userEvent.click(await ventana.findByRole("button", { name: /Función/ }));
  expect(puente.buscar).toHaveBeenCalledTimes(1);
  expect(ventana.queryByText(/ya no está/)).toBeNull();
  expect(screen.queryByRole("dialog", { name: t.titulo })).toBeNull();
  await waitFor(() => expect(puente.historia).toHaveBeenCalledWith(5, 300, 200));
  expect(await screen.findByText("Arregla la Función de pago")).toBeTruthy();
});

test("RF-108: se maneja con el teclado y por nombre no hace falta esperar", async () => {
  const { puente } = doble({ proyectos: [proyecto(1, "banco"), proyecto(2, "Cajón")] });
  puente.buscar.mockImplementation(() => new Promise(vi.fn()));
  render(<App puente={puente} vista="hilo" />);
  await userEvent.click(await screen.findByRole("button", { name: new RegExp(t.boton) }));
  await userEvent.keyboard("cajon");
  const uno = within(screen.getByRole("dialog", { name: t.titulo })).getAllByRole("button", { name: /Cajón/ })[0];
  await userEvent.keyboard("{ArrowDown}");
  expect(document.activeElement).toBe(uno);
  await userEvent.keyboard("{Escape}");
  expect(screen.queryByRole("dialog", { name: t.titulo })).toBeNull();
});
