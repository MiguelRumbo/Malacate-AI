import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Candidato } from "../contratos";
import { textos } from "../textos/es";
import { adjunto, doble, proyecto } from "./doble";
import { delMenu } from "./manos";

const t = textos.archivos;
const c = textos.contextoDelProyecto;
const ver = (usuario: ReturnType<typeof userEvent.setup>, nombre: string) => usuario.click(screen.getByRole("button", { name: new RegExp(`^${nombre}`) }));
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const candidato = (nombre: string, mas: Partial<Candidato> = {}): Candidato => ({ nombre, carpeta: false, tokens: 4_200, secretos: [], problema: null, ...mas });

async function abrir(datos: Parameters<typeof doble>[0]) {
  const usuario = userEvent.setup();
  const uno = proyecto(1, "Uno");
  const { puente } = doble({ proyectos: [{ ...uno, reglas: { ...uno.reglas, ias: ["Claude", "Codex"] } }], ...datos });
  render(<App puente={puente} vista="contexto" />);
  await screen.findByRole("heading", { level: 1, name: c.dato });
  return { usuario, puente };
}

test("RF-54: se ve el tamaño antes de agregar, y lo que tiene una contraseña queda fuera hasta taparla", async () => {
  const candidatos = [candidato("manual.md"), candidato("claves.txt", { secretos: [3] }), candidato(".env", { problema: "Por su nombre, guarda contraseñas o llaves." })];
  const { usuario, puente } = await abrir({ candidatos });
  await delMenu(c.nuevos.archivo, c.agregar);
  const nuevos = within(await screen.findByRole("region", { name: t.porAgregar }));
  expect(nuevos.getByText(t.tokens("4,200"), { exact: false })).toBeTruthy();
  expect(nuevos.getByText(/La línea 3 se ve como una llave/)).toBeTruthy();
  expect(boton("Agregar 1")).toBeTruthy();
  await usuario.click(boton(t.tapar));
  await usuario.click(nuevos.getByRole("switch", { name: t.recibe("Codex", t.porAgregar) }));
  await usuario.click(boton("Agregar 2"));
  expect(puente.adjuntar.mock.calls).toEqual([
    [1, 0, false, ["Codex"]],
    [1, 1, true, ["Codex"]],
  ]);
  expect(screen.queryByRole("region", { name: t.porAgregar })).toBeNull();
  await ver(usuario, "manual.md");
  expect(screen.getByRole("switch", { name: t.recibe("Codex", "manual.md") }).getAttribute("aria-checked")).toBe("false");
});

test("RF-54: apagar una IA, y quitar pide confirmación", async () => {
  const { usuario, puente } = await abrir({ adjuntos: [adjunto(1, "política.md"), adjunto(2, "fotos", { origen: { tipo: "Carpeta", dato: { ruta: "/d/fotos" } }, tokens: null, falta: true })] });
  expect(await screen.findByText(t.falta)).toBeTruthy();
  await ver(usuario, "política.md");
  await usuario.click(screen.getByRole("switch", { name: t.recibe("Codex", "política.md") }));
  expect(puente.cambiarAdjunto).toHaveBeenCalledWith(1, false, ["Codex"]);
  await ver(usuario, "política.md");
  await delMenu(t.quitar, textos.menus.mas, within(screen.getByRole("region", { name: "política.md" })));
  expect(puente.quitarAdjunto).not.toHaveBeenCalled();
  await usuario.click(boton(t.si));
  expect(puente.quitarAdjunto).toHaveBeenCalledWith(1);
  expect(screen.queryByText("política.md")).toBeNull();
});

test("RF-55: solo se fija el texto, se dice cuánto ocupa y si no cabe se explica", async () => {
  const { usuario, puente } = await abrir({ adjuntos: [adjunto(1, "guía.md", { fijado: true, tokens: 1_800 }), adjunto(2, "plan.md"), adjunto(3, "foto.png", { tokens: null })] });
  const fijar = (nombre: string) => screen.getByRole("switch", { name: `${t.fijar}: ${nombre}` });
  await screen.findByRole("button", { name: /^guía.md/ });
  await ver(usuario, "guía.md");
  expect(await screen.findByText(t.ayudaFijar("1,800"))).toBeTruthy();
  await ver(usuario, "foto.png");
  expect(screen.queryByRole("switch", { name: `${t.fijar}: foto.png` })).toBeNull();
  await ver(usuario, "plan.md");
  expect(screen.getByText(t.ayudaFijar("100"))).toBeTruthy();
  puente.cambiarAdjunto.mockRejectedValueOnce({ tipo: "NoCabe" });
  await usuario.click(fijar("plan.md"));
  expect((await screen.findByRole("alert")).textContent).toContain("64 KB");
  await ver(usuario, "guía.md");
  await usuario.click(fijar("guía.md"));
  expect(puente.cambiarAdjunto).toHaveBeenLastCalledWith(1, false, []);
});

test("un enlace que no sirve se explica y no se pierde", async () => {
  const { usuario, puente } = await abrir({});
  puente.adjuntarEnlace.mockRejectedValueOnce({ tipo: "NoSePuede", dato: "Pega una dirección que empiece con https://" });
  await delMenu(c.nuevos.enlace, c.agregar);
  await usuario.type(screen.getByRole("textbox", { name: t.campoEnlace }), "ejemplo{Enter}");
  expect((await screen.findByRole("alert")).textContent).toContain("empiece con https://");
  expect(screen.getByRole<HTMLInputElement>("textbox", { name: t.campoEnlace }).value).toBe("ejemplo");
});
