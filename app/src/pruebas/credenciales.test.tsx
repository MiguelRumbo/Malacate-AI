import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Credencial, Solicitud } from "../contratos";
import { textos } from "../textos/es";
import { doble } from "./doble";
import { delMenu } from "./manos";

const t = textos.banco;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const una = (id: string, sitio: string, usuario: string): Credencial => ({ id, sitio, usuario, nota: "", cambiada: 0 });
const pide: Solicitud = {
  id: 7,
  hilo: 1,
  accion: { tipo: "Navegar", dato: { paso: "Entrar", sitio: "ejemplo.com", propio: false, que: "Usuario, en «Correo»\nContraseña" } },
  motivo: "Usa una de tus contraseñas guardadas",
  creada: 0,
  recordable: false, programas: [],
};

async function ajustes(datos: Parameters<typeof doble>[0]) {
  const usuario = userEvent.setup();
  const { puente } = doble(datos);
  render(<App puente={puente} vista="hilo" />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  await usuario.click(boton(textos.ajustes.corto));
  await usuario.click(boton(textos.ajustes.partes.contrasenas));
  return { usuario, puente };
}

test("RF-84: el banco se crea escribiendo la maestra dos veces", async () => {
  const { usuario, puente } = await ajustes({ banco: "SinCrear" });
  await usuario.type(await screen.findByLabelText(t.maestra), "caballo grapa pila");
  expect(boton(t.crear).disabled).toBe(true);
  await usuario.type(screen.getByLabelText(t.maestraOtra), "caballo grapa pilA");
  expect(screen.getByText(t.distintas)).toBeTruthy();
  await usuario.clear(screen.getByLabelText(t.maestraOtra));
  await usuario.type(screen.getByLabelText(t.maestraOtra), "caballo grapa pila");
  await usuario.click(boton(t.crear));
  expect(puente.crearBanco).toHaveBeenCalledWith("caballo grapa pila");
  expect(screen.getByLabelText<HTMLInputElement>(t.maestra).value).toBe("");
});

test("RF-84: cerrado no enseña nada, y olvidar la maestra se confirma", async () => {
  const { usuario, puente } = await ajustes({ banco: "Cerrado", credenciales: [una("a", "ejemplo.com", "yo")] });
  const maestra = await screen.findByLabelText<HTMLInputElement>(t.maestra);
  expect(maestra.type).toBe("password");
  expect(screen.queryByText("ejemplo.com")).toBeNull();
  expect(puente.credenciales).not.toHaveBeenCalled();
  puente.abrirBanco.mockRejectedValueOnce({ tipo: "NoAbre" });
  await usuario.type(maestra, "no era esta{Enter}");
  expect((await screen.findByRole("alert")).textContent).toBe(textos.errores.NoAbre);
  expect(maestra.value).toBe("");
  await usuario.click(boton(t.olvidada));
  expect(puente.borrarBanco).not.toHaveBeenCalled();
  await usuario.click(boton(t.olvidadaSi));
  expect(puente.borrarBanco).toHaveBeenCalled();
});

test("RF-84: al editar sin escribir otra, la contraseña se queda; al cambiar de sitio, no", async () => {
  const { usuario, puente } = await ajustes({ banco: "Abierto", credenciales: [una("a", "ejemplo.com", "yo")] });
  await delMenu(t.editar, new RegExp(`^${textos.menus.mas}: ejemplo.com`));
  await usuario.type(screen.getByLabelText(t.sitio), ".mx");
  expect(boton(t.guardar).disabled).toBe(true);
  await usuario.type(screen.getByLabelText(t.clave), "nueva");
  await usuario.click(boton(t.guardar));
  expect(puente.guardarCredencial).toHaveBeenCalledWith({ id: "a", sitio: "ejemplo.com.mx", usuario: "yo", nota: "", clave: "nueva" });
});

test("RF-84: la persona elige con cuál entrar, y solo ve las de ese sitio exacto", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ pendientes: [pide], banco: "Abierto", credenciales: [una("a", "ejemplo.com", "yo"), una("b", "ejemplo.com", "ella"), una("c", "www.ejemplo.com", "falsa")] });
  render(<App puente={puente} vista="hilo" />);
  const bloque = await screen.findByRole("region", { name: t.entrar.titulo });
  const dentro = within(bloque);
  expect(await dentro.findByRole("radio", { name: "yo" })).toBeTruthy();
  expect(dentro.queryByRole("radio", { name: "falsa" })).toBeNull();
  expect(dentro.queryByRole("button", { name: textos.permiso.permitir })).toBeNull();
  const si = dentro.getByRole<HTMLButtonElement>("button", { name: t.entrar.si });
  expect(si.disabled).toBe(true);
  await usuario.click(dentro.getByRole("radio", { name: "ella" }));
  await usuario.click(si);
  expect(puente.entrarCon).toHaveBeenCalledWith(7, "b");
  expect(puente.resolverPermiso).not.toHaveBeenCalled();
});

test("RF-84: con el banco cerrado se abre ahí mismo, y se puede negar sin abrirlo", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ pendientes: [pide], banco: "Cerrado" });
  render(<App puente={puente} vista="hilo" />);
  const dentro = within(await screen.findByRole("region", { name: t.entrar.titulo }));
  expect(await dentro.findByLabelText(t.maestra)).toBeTruthy();
  expect(dentro.queryByRole("button", { name: t.entrar.si })).toBeNull();
  await usuario.click(dentro.getByRole("button", { name: textos.permiso.negar }));
  expect(puente.resolverPermiso).toHaveBeenCalledWith(7, false);
});
