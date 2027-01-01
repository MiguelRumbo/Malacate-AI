import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App, type Vista } from "../App";
import type { Encadenado } from "../contratos";
import { textos } from "../textos/es";
import { doble, hiloAparte } from "./doble";
import { delMenu, llenarHilo } from "./manos";

const t = textos.encadenados;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const espera = (mas: Partial<Encadenado> = {}): Encadenado => ({ id: 5, proyecto: 1, titulo: "Correo", objetivo: "Avisar", tras: [{ tipo: "Hilo", dato: 30 }], propuesta: null, dirigido: false, parado: null, ...mas });
const pago = () => hiloAparte({ id: 30, titulo: "Pago", copia: "/casa/pago", estado: { tipo: "Trabajando" } });

async function abrir(encadenados: Encadenado[], vista: Vista = "hilo") {
  const usuario = userEvent.setup();
  const todo = doble({ hilos: [pago()], encadenados });
  render(<App puente={todo.puente} vista={vista} />);
  await screen.findByRole("button", { name: textos.ajustes.corto });
  return { usuario, ...todo };
}

test("RF-114: rf_114_se_ve_a_quien_espera_y_se_puede_abrir_antes_o_quitar", async () => {
  const { usuario, puente, avisar } = await abrir([espera(), espera({ id: 6, titulo: "Factura", tras: [{ tipo: "Encadenado", dato: 5 }] })]);
  await usuario.click(boton(new RegExp(`^${textos.inicio.titulo}`)));
  const lista = await screen.findByRole("list", { name: t.titulo });
  const [correo, factura] = [...lista.children] as HTMLElement[];
  expect(within(correo!).getByText(t.saleSolo(1))).toBeTruthy();
  expect(within(correo!).getByRole("list").textContent).toBe("Pago");
  expect(within(factura!).getByRole("list").textContent).toBe("Correo");
  await usuario.click(boton(t.abrirYa("Correo")));
  expect(puente.abrirEncadenado).toHaveBeenCalledWith(5);
  await usuario.click(boton(t.quitarlo("Factura")));
  expect(puente.quitarEncadenado).toHaveBeenCalledWith(6);
  puente.encadenados.mockResolvedValue([]);
  await act(async () => avisar({ tipo: "Encadenados", dato: { proyecto: 1 } }));
  expect(screen.queryByRole("list", { name: t.titulo })).toBeNull();
});

test("RF-114: rf_114_se_dice_por_que_no_empieza", async () => {
  const { usuario } = await abrir([espera({ parado: { tipo: "SeDetuvo", dato: 30 } }), espera({ id: 6, parado: { tipo: "Choca", dato: ["precios.txt"] } })]);
  await usuario.click(boton(new RegExp(`^${textos.inicio.titulo}`)));
  expect(await screen.findByText(t.seDetuvo("«Pago»"))).toBeTruthy();
  expect(screen.getByText(t.choca("precios.txt"))).toBeTruthy();
});

test("RF-114: rf_114_un_hilo_nuevo_se_deja_listo_para_despues_de_otro", async () => {
  const { usuario, puente } = await abrir([], "nuevo");
  puente.entorno.mockResolvedValue({ repositorio: null, carpeta: "/p/Uno", git: { rama: "main", cambios: 0 }, instalar: null });
  await llenarHilo("Avisar", "Correo");
  await delMenu(t.cuandoAcabe("Pago"), new RegExp(`^${t.cuando}`));
  await usuario.click(boton(t.encadenar));
  expect(puente.abrirHilo).not.toHaveBeenCalled();
  expect(puente.encadenarHilo.mock.calls[0]![1]).toMatchObject({ titulo: "Correo", despues_de: [{ tipo: "Hilo", dato: 30 }] });
});
