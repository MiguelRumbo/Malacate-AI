import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test, vi } from "vitest";
import type { Tramo } from "../contratos";
import { Consola } from "../modulos/terminal/Consola";
import { textos } from "../textos/es";
import { doble } from "./doble";

const t = textos.consola;
const boton = (nombre: string) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });

/** La consola de verdad necesita medir letras, y aquí no hay ventana. */
const pintada = vi.hoisted(() => ({ escrito: "", teclea: null as ((texto: string) => void) | null, cerradas: 0 }));
vi.mock("@xterm/xterm", () => ({
  Terminal: class {
    cols = 80;
    rows = 24;
    options = {};
    textarea = document.createElement("textarea");
    open() {}
    focus() {}
    resize() {}
    attachCustomKeyEventHandler() {}
    write(texto: string, listo: () => void) {
      pintada.escrito += texto;
      listo();
    }
    onData(alTeclear: (texto: string) => void) {
      pintada.teclea = alTeclear;
    }
    dispose() {
      pintada.cerradas++;
    }
  },
}));

beforeEach(() => {
  Object.assign(pintada, { escrito: "", teclea: null, cerradas: 0 });
  vi.stubGlobal("matchMedia", () => ({ addEventListener: () => {}, removeEventListener: () => {} }));
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
});

test("RF-75: rf_75_no_se_abre_sola_y_dice_de_quien_es", async () => {
  const { puente } = doble();
  render(<Consola puente={puente} hilo={3} />);
  const abre = await screen.findByRole("button", { name: t.abrir });
  expect(screen.getByText(t.detalle) && puente.abrirTerminal.mock.calls).toEqual([]);
  puente.leerTerminal.mockImplementation((_, desde) => (desde === 0 ? Promise.resolve({ texto: "$ ", hasta: 2, fin: false }) : new Promise(() => {})));
  await userEvent.click(abre);
  expect(await screen.findByRole("button", { name: t.cerrar })).toBeTruthy();
  expect(puente.abrirTerminal).toHaveBeenCalledWith(3, { columnas: 80, filas: 24 });
});

test("RF-75: rf_75_pinta_lo_que_sale_y_manda_lo_que_se_teclea_en_orden", async () => {
  const { puente } = doble();
  let suelta = (_: Tramo) => {};
  puente.leerTerminal.mockResolvedValueOnce({ texto: "$ ", hasta: 2, fin: false }).mockImplementation((_, desde) => (desde === 2 ? new Promise((r) => (suelta = r)) : Promise.resolve({ texto: "", hasta: desde, fin: true })));
  let primera = () => {};
  puente.escribirTerminal.mockImplementationOnce(() => new Promise((r) => (primera = r)));
  const { unmount } = render(<Consola puente={puente} hilo={3} />);
  await waitFor(() => expect(pintada.teclea).toBeTruthy());
  pintada.teclea!("l");
  pintada.teclea!("s");
  await waitFor(() => expect(puente.escribirTerminal).toHaveBeenCalledTimes(1));
  primera();
  await waitFor(() => expect(puente.escribirTerminal.mock.calls).toEqual([[3, "l"], [3, "s"]]));
  suelta({ texto: "hola", hasta: 6, fin: false });
  expect(await screen.findByText(t.acabo)).toBeTruthy();
  expect(pintada.escrito).toBe("$ hola");
  expect(boton(t.otra)).toBeTruthy();
  // Salir de la pantalla no la cierra.
  unmount();
  expect(puente.cerrarTerminal).not.toHaveBeenCalled();
  expect(pintada.cerradas).toBe(1);
});

test("RF-75: rf_75_si_no_abre_dice_por_que", async () => {
  const { puente } = doble();
  puente.abrirTerminal.mockRejectedValueOnce({ tipo: "NoAbrio", dato: "Su carpeta ya no está donde estaba" });
  render(<Consola puente={puente} hilo={3} />);
  await userEvent.click(await screen.findByRole("button", { name: t.abrir }));
  expect((await screen.findByRole("alert")).textContent).toContain("Su carpeta ya no está");
});
