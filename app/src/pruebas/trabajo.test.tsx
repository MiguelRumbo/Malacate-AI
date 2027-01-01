import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Copia } from "../contratos";
import { textos } from "../textos/es";
import { doble } from "./doble";
import { delMenu, llenarHilo } from "./manos";

const t = textos.trabajo;
const caja = () => screen.findByRole<HTMLTextAreaElement>("textbox", { name: textos.caja.etiqueta });
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const verCopias = async (usuario: ReturnType<typeof userEvent.setup>) => {
  await usuario.click(boton("Trabajo"));
  await delMenu(t.verCopias);
};
const copia = (rama: string, estado: Copia["estado"]): Copia => ({ carpeta: `/copias/${rama}`, rama, estado, movida: 0 });

const copias = [
  copia("limpia", { tipo: "Sana", dato: { cambios: 0, adelante: 0 } }),
  copia("buscador", { tipo: "Sana", dato: { cambios: 6, adelante: 1 } }),
  copia("correo", { tipo: "Borrada" }),
];

test("los trabajos a medias van primero, dicen qué falta y solo se retoma lo que existe", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ copias });
  const { container } = render(<App puente={puente} vista="hilo" />);
  await caja();
  await verCopias(usuario);
  await screen.findByText("buscador");
  expect([...container.querySelectorAll(".copias li strong")].map((e) => e.textContent)).toEqual(["buscador", "limpia", "correo"]);
  expect(screen.getByText("6 archivos sin guardar. 1 commit que el proyecto no tiene")).toBeTruthy();
  expect(screen.getByText(t.Borrada)).toBeTruthy();
  expect(screen.queryByRole("button", { name: /correo/ })).toBeNull();
});

test("retomar abre un hilo aparte con un pedido listo, y se puede volver al principal", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ copias });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  await verCopias(usuario);
  await usuario.click(await screen.findByRole("button", { name: "Retomar: buscador" }));
  expect(puente.retomarCopia).toHaveBeenCalledWith(1, "/copias/buscador");
  // Nada sale hasta que la persona pulsa Enviar.
  expect((await caja()).value).toBe(t.borrador);
  expect(puente.enviar).not.toHaveBeenCalled();
  await usuario.click(boton(textos.caja.enviar));
  expect(puente.enviar.mock.calls[0]![0]).toBe(40);
  await usuario.click(boton(/^Uno/));
  await usuario.type(await caja(), "hola{Enter}");
  expect(puente.enviar.mock.calls[1]![0]).toBe(1);

  await verCopias(usuario);
  expect(await screen.findByRole("button", { name: "Abrir el hilo: buscador" })).toBeTruthy();
});

test("una copia que cambió mientras tanto lo dice y se vuelve a leer", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ copias });
  puente.retomarCopia.mockRejectedValue({ tipo: "CopiaInvalida", dato: "Ya no es una copia" });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  await verCopias(usuario);
  await usuario.click(await screen.findByRole("button", { name: "Retomar: buscador" }));
  expect((await screen.findByRole("alert")).textContent).toContain("Ya no es una copia");
  expect(puente.copias).toHaveBeenCalledTimes(2);
});

test("RF-44: se suma un repositorio tras confirmar la confianza, y un hilo nuevo puede trabajar en él", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({});
  const r = textos.repositorios;
  render(<App puente={puente} vista="hilo" />);
  await caja();
  await usuario.click(boton("Trabajo"));
  await delMenu(t.repositorios);
  await usuario.click(boton(r.agregar));
  expect(await screen.findByText(r.confianza("Uno"))).toBeTruthy();
  expect(puente.agregarRepositorio).not.toHaveBeenCalled();
  await usuario.click(boton(r.confirmar));
  expect(puente.agregarRepositorio).toHaveBeenCalledWith(1);
  expect(await screen.findByRole("button", { name: `${r.quitar}: /casa/tienda` })).toBeTruthy();

  await usuario.click(boton(t.volverMapa));
  await usuario.click(screen.getAllByRole("button", { name: textos.abrirHilo.abrir })[0]!);
  await llenarHilo("Cobrar con tarjeta", "Cobro");
  await delMenu("tienda", new RegExp(`^${r.cual}`));
  await usuario.click(boton(textos.abrirHilo.empezar));
  expect(puente.abrirHilo.mock.calls[0]![1].repositorio).toBe("/casa/tienda");

  // Quitarlo no toca la carpeta: solo deja de ser del proyecto.
  await usuario.click(boton(/^Uno/));
  await usuario.click(boton("Trabajo"));
  await delMenu(t.repositorios);
  await usuario.click(boton(`${r.quitar}: /casa/tienda`));
  expect(puente.quitarRepositorio).toHaveBeenCalledWith(1, "/casa/tienda");
  await waitFor(() => expect(screen.queryByText("/casa/tienda")).toBeNull());
});
