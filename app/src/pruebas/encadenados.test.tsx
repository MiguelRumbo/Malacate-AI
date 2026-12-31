import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Encadenado } from "../contratos";
import { textos } from "../textos/es";
import { doble, hiloAparte } from "./doble";

const t = textos.encadenados;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const espera = (mas: Partial<Encadenado> = {}): Encadenado => ({ id: 5, proyecto: 1, titulo: "Correo", objetivo: "Avisar", tras: [{ tipo: "Hilo", dato: 30 }], propuesta: null, dirigido: false, parado: null, ...mas });
const pago = () => hiloAparte({ id: 30, titulo: "Pago", copia: "/casa/pago", estado: { tipo: "Trabajando" } });

async function abrir(encadenados: Encadenado[]) {
  const usuario = userEvent.setup();
  const todo = doble({ hilos: [pago()], encadenados });
  render(<App puente={todo.puente} />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  return { usuario, ...todo };
}

test("RF-114: rf_114_se_ve_a_quien_espera_y_se_puede_abrir_antes_o_quitar", async () => {
  const { usuario, puente, avisar } = await abrir([espera(), espera({ id: 6, titulo: "Factura", tras: [{ tipo: "Encadenado", dato: 5 }] })]);
  await usuario.click(boton(/^En marcha/));
  const lista = await screen.findByRole("list", { name: t.titulo });
  expect(within(lista).getByText(t.despues("«Pago»"))).toBeTruthy();
  expect(within(lista).getByText(t.despues("«Correo»"))).toBeTruthy();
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
  await usuario.click(boton(/^En marcha/));
  expect(await screen.findByText(t.seDetuvo("«Pago»"))).toBeTruthy();
  expect(screen.getByText(t.choca("precios.txt"))).toBeTruthy();
});

test("RF-114: rf_114_un_hilo_nuevo_se_deja_listo_para_despues_de_otro", async () => {
  const { usuario, puente } = await abrir([]);
  puente.entorno.mockResolvedValue({ repositorio: null, carpeta: "/p/Uno", git: { rama: "main", cambios: 0 }, instalar: null });
  await usuario.click(boton(textos.abrirHilo.abrir));
  await usuario.type(screen.getByRole("textbox", { name: textos.abrirHilo.titulo }), "Correo");
  await usuario.type(screen.getByRole("textbox", { name: textos.abrirHilo.objetivo }), "Avisar");
  await usuario.click(boton(new RegExp(`^${t.cuando}`)));
  await usuario.click(screen.getByRole("menuitemradio", { name: new RegExp(t.cuandoAcabe("Pago")) }));
  await usuario.click(boton(t.encadenar));
  expect(puente.abrirHilo).not.toHaveBeenCalled();
  expect(puente.encadenarHilo.mock.calls[0]![1]).toMatchObject({ titulo: "Correo", despues_de: [{ tipo: "Hilo", dato: 30 }] });
});
