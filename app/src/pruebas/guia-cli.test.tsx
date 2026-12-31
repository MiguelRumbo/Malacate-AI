import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { App } from "../App";
import type { Ia } from "../contratos";
import { GUIA, MODELOS_DE_OPENCODE } from "../modulos/motores/guia";
import { textos } from "../textos/es";
import { doble, motor, proyecto } from "./doble";

const t = textos.guiaCli;
const boton = (nombre: string) => screen.findByRole("button", { name: nombre });
const parte = (ia: Ia) => within(screen.getByRole("region", { name: textos.ias[ia] }));
afterEach(() => vi.restoreAllMocks());

test("RF-136: rf_136_cada_ia_trae_su_comando_para_instalar_y_para_entrar", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: [proyecto(1, "Uno")], motores: [motor(), { ...motor(), ia: "Codex", version: null }] });
  render(<App puente={puente} />);
  await usuario.click(await boton(textos.ajustes.titulo));
  await usuario.click(await boton(textos.ajustes.partes.ias));
  await usuario.click(await boton(t.sistemas.Windows));
  for (const [ia, { instalar, entrar, pagina }] of Object.entries(GUIA) as [Ia, (typeof GUIA)[Ia]][]) {
    for (const dicho of [instalar.Windows, entrar ?? MODELOS_DE_OPENCODE, pagina]) expect(parte(ia).getByText(dicho)).toBeTruthy();
  }
  expect(parte("OpenCode").getByText(t.necesita.OpenCode)).toBeTruthy();
  expect(parte("Codex").getByText(t.sinInstalar)).toBeTruthy();
  expect(parte("Claude").getByText(t.instalada(motor().version!))).toBeTruthy();

  await usuario.click(parte("Claude").getByRole("button", { name: `${textos.copiar.copiar}: ${t.comandoDeInstalar("Claude")}` }));
  expect(await navigator.clipboard.readText()).toBe("irm https://claude.ai/install.ps1 | iex");
  expect(parte("Claude").getByText(textos.copiar.copiado)).toBeTruthy();

  await usuario.click(await boton(t.sistemas.Linux));
  expect(parte("Claude").getByText(GUIA.Claude.instalar.Linux)).toBeTruthy();
  // Lo copiado era el otro comando.
  expect(parte("Claude").queryByText(textos.copiar.copiado)).toBeNull();
});

test("RF-136: rf_136_se_llega_a_la_guia_sin_ninguna_ia_y_se_vuelve", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: [], motores: [] });
  render(<App puente={puente} agregando />);
  await usuario.click(await boton(t.abrir));
  expect(await screen.findByText(GUIA.Codex.instalar.Linux)).toBeTruthy();
  await usuario.click(await boton(textos.motores.volver));
  expect(await screen.findByRole("heading", { name: textos.proyectos.agregar })).toBeTruthy();
});
