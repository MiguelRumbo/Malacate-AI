import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vitest";
import { App } from "../App";
import type { Recorrido } from "../contratos";
import { textos } from "../textos/es";
import { doble, ev, hiloAparte } from "./doble";
import { irA } from "./manos";

const t = textos.recorrido;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const dicho: Recorrido = {
  resumen: "Ya se paga con tarjeta.",
  pasos: [
    { titulo: "El botón dice el total", porque: "No se veía", archivos: [{ ruta: "pago.ts", desde: 1, hasta: 9 }], captura: "Pago" },
    { titulo: "Los precios en un lugar", porque: "Estaban repetidos", archivos: [], captura: null },
  ],
  probar: ["Paga algo"],
  cuidado: ["No se probó con cien"],
};

beforeEach(() => {
  URL.createObjectURL = () => "blob:x";
});

async function abrir() {
  window.innerWidth = 1440;
  const usuario = userEvent.setup();
  const todo = doble({ hilos: [hiloAparte()], cambios: { archivos: [{ ruta: "pago.ts", antes: null, clase: "Cambiado", mas: 2, menos: 1 }], total: 1 } });
  todo.puente.capturas.mockResolvedValue([
    { nombre: "pago", antes: true, imagen: 7 },
    { nombre: "Pago", antes: false, imagen: 8 },
    { nombre: "Inicio", antes: false, imagen: 9 },
  ]);
  render(<App puente={todo.puente} vista="hilo" />);
  await usuario.click(await screen.findByRole("button", { name: /^Pago con tarjeta/ }));
  await irA("cambios");
  return { usuario, ...todo };
}

test("RF-117: rf_117_se_pide_con_un_boton_y_se_ve_por_pasos", async () => {
  const { usuario, puente, avisar } = await abrir();
  await usuario.click(await screen.findByRole("button", { name: t.pedir }));
  expect(puente.pedirRecorrido).toHaveBeenCalledWith(30);
  puente.recorrido.mockResolvedValue({ recorrido: dicho, viejo: true });
  await act(async () => avisar({ tipo: "HiloEstado", dato: { hilo: 30, estado: { tipo: "Trabajando" } } }));
  await act(async () => avisar({ tipo: "HiloEstado", dato: { hilo: 30, estado: { tipo: "Listo" } } }));
  // Los pasos a un lado; al otro, el elegido con su porqué y cómo se veía.
  expect(await screen.findByText(t.viejo)).toBeTruthy();
  for (const dice of ["Paga algo", "No se probó con cien", "No se veía"]) expect(screen.getByText(dice)).toBeTruthy();
  expect(screen.getByRole("heading", { name: "El botón dice el total" })).toBeTruthy();
  expect(screen.getAllByText(t.antes)).toHaveLength(1);
  expect(screen.getAllByText(t.despues)).toHaveLength(1);
  await usuario.click(boton(/Los precios en un lugar$/));
  expect(screen.getByText("Estaban repetidos")).toBeTruthy();
  expect(screen.queryByText(t.antes)).toBeNull();
  await usuario.click(boton(textos.cambios.verTodos));
  expect(screen.getByRole("list", { name: textos.cambios.archivos })).toBeTruthy();
});

test("RF-117: rf_117_en_la_conversacion_tambien_se_lee", async () => {
  const { puente } = doble({ eventos: [ev(1, { tipo: "Mensaje", dato: "cuéntame" }), ev(2, { tipo: "Captura", dato: { nombre: "Pago", antes: true, imagen: 7 } }), ev(3, { tipo: "Recorrido", dato: dicho })] });
  render(<App puente={puente} vista="hilo" />);
  expect(await screen.findByText(dicho.resumen)).toBeTruthy();
  expect(screen.getByText(t.tomada("Pago", true))).toBeTruthy();
});
