import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { App } from "../App";
import type { Modelo } from "../contratos";
import { Controles } from "../modulos/motores/Controles";
import { textos } from "../textos/es";
import { doble, motor } from "./doble";

afterEach(cleanup);

const local: Modelo = { id: "ollama/qwen3", nombre: "qwen3 · Ollama", esfuerzos: [], local: true };
const lejano = (n: number): Modelo => ({ id: `openrouter/m${n}`, nombre: `Modelo ${n} · openrouter`, esfuerzos: [], local: false });

function controles(modelos: Modelo[], alElegir = vi.fn()) {
  const opencode = motor({ ia: "OpenCode", modelos });
  render(<Controles motores={[motor(), opencode]} ias={["Claude", "OpenCode"]} motor={opencode} uso={() => undefined} eleccion={{ ia: "OpenCode", modelo: null, esfuerzo: null, modo: "Auto" }} alElegir={alElegir} />);
  return alElegir;
}

const abrir = async (usuario: ReturnType<typeof userEvent.setup>) => {
  await usuario.click(screen.getByRole("button", { name: new RegExp(`^${textos.menus.quien}`) }));
  await usuario.click(screen.getByRole("menuitem", { name: textos.menus.modeloYEsfuerzo }));
};

test("RF-96: cada modelo de OpenCode dice si trabaja en este equipo o sale a internet", async () => {
  const usuario = userEvent.setup();
  controles([local, lejano(1)]);
  await abrir(usuario);
  const menu = within(screen.getByRole("menu"));
  expect(menu.getByRole("menuitemradio", { name: /qwen3/ }).textContent).toContain(textos.menus.enEsteEquipo);
  expect(menu.getByRole("menuitemradio", { name: /Modelo 1/ }).textContent).toContain(textos.menus.porInternet);
  expect(menu.getByRole("menuitemradio", { name: /Opus/ }).textContent).not.toContain(textos.menus.porInternet);
});

test("RF-96: con muchos modelos se busca, y con pocos no estorba", async () => {
  const usuario = userEvent.setup();
  const alElegir = controles([local, ...Array.from({ length: 40 }, (_, i) => lejano(i))]);
  await abrir(usuario);
  const campo = screen.getByRole("searchbox", { name: /Buscar/ });
  expect(document.activeElement).toBe(campo);
  await usuario.type(campo, "QWEN");
  expect(screen.getAllByRole("menuitemradio")).toHaveLength(1);
  await usuario.keyboard("{ArrowDown}{Enter}");
  expect(alElegir).toHaveBeenCalledWith({ ia: "OpenCode", modelo: "ollama/qwen3" });
  await abrir(usuario);
  await usuario.type(screen.getByRole("searchbox"), "nada así");
  expect(screen.getByRole("status").textContent).toBe(textos.menus.sinResultados);
  cleanup();
  controles([local]);
  await abrir(usuario);
  expect(screen.queryByRole("searchbox")).toBeNull();
});

test("RF-98: la que no tiene límite propio explica por qué, sin mostrarlo como una falla", async () => {
  const { puente } = doble({ motores: [motor({ ia: "OpenCode" })], cuotas: [{ ia: "OpenCode", ventanas: [], leida: null, limite: null, problema: "no informa cuotas" }] });
  render(<App puente={puente} vista="ias" />);
  const hoja = screen.getByRole("main");
  await userEvent.click(await within(hoja).findByRole("button", { name: /^OpenCode/ }));
  expect(hoja.textContent).toContain(textos.motores.noInforma.OpenCode);
  expect(hoja.textContent).not.toContain(textos.motores.problema);
});
