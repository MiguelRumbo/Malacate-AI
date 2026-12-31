import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vitest";
import { App } from "../App";
import type { Recorrido } from "../contratos";
import { textos } from "../textos/es";
import { doble, ev, hiloAparte } from "./doble";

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
  render(<App puente={todo.puente} />);
  await usuario.click(await screen.findByRole("button", { name: /^Pago con tarjeta/ }));
  await usuario.click(await screen.findByRole("tab", { name: /^Cambios/ }));
  return { usuario, ...todo };
}

test("RF-117: rf_117_se_pide_con_un_boton_y_se_ve_por_pasos", async () => {
  const { usuario, puente, avisar } = await abrir();
  expect(await screen.findByText(t.gasta)).toBeTruthy();
  await usuario.click(boton(t.pedir));
  expect(puente.pedirRecorrido).toHaveBeenCalledWith(30);
  puente.recorrido.mockResolvedValue({ recorrido: dicho, viejo: true });
  await act(async () => avisar({ tipo: "HiloEstado", dato: { hilo: 30, estado: { tipo: "Trabajando" } } }));
  await act(async () => avisar({ tipo: "HiloEstado", dato: { hilo: 30, estado: { tipo: "Listo" } } }));
  const caja = await screen.findByRole("article", { name: t.titulo });
  for (const texto of [dicho.resumen, "El botón dice el total", "Paga algo", "No se probó con cien", "Inicio"]) expect(within(caja).getByText(texto)).toBeTruthy();
  expect(within(caja).getAllByText(t.antes)).toHaveLength(1);
  expect(within(caja).getAllByText(t.despues)).toHaveLength(2);
  expect(screen.getByText(t.viejo)).toBeTruthy();
  await usuario.click(boton(t.ocultar));
  expect(screen.queryByRole("article", { name: t.titulo })).toBeNull();
});

test("RF-117: rf_117_en_la_conversacion_tambien_se_lee", async () => {
  const { puente } = doble({ eventos: [ev(1, { tipo: "Mensaje", dato: "cuéntame" }), ev(2, { tipo: "Captura", dato: { nombre: "Pago", antes: true, imagen: 7 } }), ev(3, { tipo: "Recorrido", dato: dicho })] });
  render(<App puente={puente} />);
  expect(await screen.findByText(dicho.resumen)).toBeTruthy();
  expect(screen.getByText(t.tomada("Pago", true))).toBeTruthy();
});
