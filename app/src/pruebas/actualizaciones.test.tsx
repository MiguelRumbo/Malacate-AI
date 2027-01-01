import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { App } from "../App";
import type { Ajustes } from "../contratos";
import { textos } from "../textos/es";
import { doble } from "./doble";

const t = textos.actualizaciones;
const nueva = { version: "0.1.2", notas: "Arreglos **varios** <img src=x onerror=alert(1)>" };
const aviso = () => screen.findByRole("button", { name: textos.barra.version("0.1.2") });
const caja = () => screen.findByRole("textbox", { name: textos.caja.etiqueta });

async function abrir(preparar?: (puente: ReturnType<typeof doble>["puente"]) => void) {
  const usuario = userEvent.setup();
  const { puente } = doble();
  preparar?.(puente);
  render(<App puente={puente} vista="hilo" />);
  await caja();
  return { usuario, puente };
}

async function aVersion(usuario: ReturnType<typeof userEvent.setup>) {
  await usuario.click(screen.getByRole("button", { name: textos.ajustes.corto }));
  await usuario.click(screen.getByRole("button", { name: textos.ajustes.partes.datos }));
  await screen.findByText(textos.barra.version("0.1.1"));
}

test("RF-85: el aviso sale, se abre con el teclado, y las notas son solo texto", async () => {
  const { usuario, puente } = await abrir((p) => p.buscarVersion.mockResolvedValue(nueva));
  const boton = await aviso();
  boton.focus();
  await usuario.keyboard("{Enter}");
  const dialogo = screen.getByRole("dialog", { name: t.titulo("0.1.2") });
  expect(within(dialogo).getByText("varios").tagName).toBe("STRONG");
  expect(dialogo.querySelector("img")).toBeNull();
  expect(document.activeElement).toBe(within(dialogo).getByRole("button", { name: t.actualizar }));
  await usuario.keyboard("{Escape}");
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(document.activeElement).toBe(boton);
  await usuario.click(boton);
  await usuario.click(screen.getByRole("button", { name: t.ahoraNo }));
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(await aviso()).toBeTruthy();
  expect(puente.actualizar).not.toHaveBeenCalled();
});

test("RF-85: mientras baja no se repite, y si la persona se queda vuelve callada", async () => {
  let contestar!: (hecho: boolean) => void;
  const { usuario } = await abrir((p) => {
    p.buscarVersion.mockResolvedValue(nueva);
    p.actualizar.mockReturnValueOnce(new Promise((r) => (contestar = r)));
  });
  await usuario.click(await aviso());
  const boton = screen.getByRole<HTMLButtonElement>("button", { name: t.actualizar });
  await usuario.click(boton);
  const dialogo = screen.getByRole("dialog");
  expect(within(dialogo).getByRole("status").textContent).toBe(t.bajando);
  expect(boton.disabled).toBe(true);
  await act(async () => contestar(false));
  expect(boton.disabled).toBe(false);
  expect(screen.queryByRole("alert")).toBeNull();
  expect(within(dialogo).queryByRole("status")).toBeNull();
});

test("RF-85: una descarga con firma ajena se dice y no se instala", async () => {
  const { usuario } = await abrir((p) => {
    p.buscarVersion.mockResolvedValue(nueva);
    p.actualizar.mockRejectedValueOnce({ tipo: "Falsa" });
  });
  await usuario.click(await aviso());
  await usuario.click(screen.getByRole("button", { name: t.actualizar }));
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.Falsa);
  await usuario.keyboard("{Escape}");
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("RF-85: al abrir, un error no molesta", async () => {
  const { puente } = await abrir((p) => p.buscarVersion.mockRejectedValue({ tipo: "GitHub", dato: { tipo: "SinSesion" } }));
  await vi.waitFor(() => expect(puente.buscarVersion).toHaveBeenCalled());
  expect(screen.queryByRole("alert")).toBeNull();
  expect(screen.queryByText(textos.barra.version("0.1.2"))).toBeNull();
});

test.each(["buscar_versiones", "github"] as const)("RF-85: con %s apagado no se busca solo", async (cual) => {
  const { puente } = await abrir((p) => {
    const normales = p.ajustes.getMockImplementation()!;
    p.ajustes.mockImplementation(async () => ({ ...(await normales()), [cual]: false }) as Ajustes);
  });
  await act(async () => {});
  expect(puente.buscarVersion).not.toHaveBeenCalled();
});

test("RF-85: «Buscar ahora» dice lo que encontró, y el interruptor se guarda", async () => {
  const { usuario, puente } = await abrir();
  await aVersion(usuario);
  const buscar = () => usuario.click(screen.getByRole("button", { name: t.buscar }));
  await buscar();
  expect(await screen.findByText(t.alDia)).toBeTruthy();
  puente.buscarVersion.mockRejectedValueOnce({ tipo: "GitHub", dato: { tipo: "SinSesion" } });
  await buscar();
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.SinSesion);
  puente.buscarVersion.mockResolvedValueOnce(nueva);
  await buscar();
  expect(await screen.findByText(t.lista("0.1.2"))).toBeTruthy();
  expect(await aviso()).toBeTruthy();
  await usuario.click(screen.getByRole("button", { name: t.ver }));
  expect(screen.getByRole("dialog", { name: t.titulo("0.1.2") })).toBeTruthy();
  await usuario.click(screen.getByRole("switch", { name: t.sola }));
  expect(puente.cambiarAjustes).toHaveBeenLastCalledWith(expect.objectContaining({ buscar_versiones: false }));
});

test("RF-85: sin GitHub, Ajustes dice que hace falta", async () => {
  const { usuario } = await abrir((p) => {
    const normales = p.ajustes.getMockImplementation()!;
    p.ajustes.mockImplementation(async () => ({ ...(await normales()), github: false }));
  });
  await aVersion(usuario);
  expect(screen.getByRole<HTMLButtonElement>("button", { name: t.buscar }).disabled).toBe(true);
  expect(screen.getByText(t.sinGitHub)).toBeTruthy();
});
