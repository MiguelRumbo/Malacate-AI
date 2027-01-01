import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { App } from "../App";
import type { Ia } from "../contratos";
import { GUIA, MODELOS_DE_OPENCODE } from "../modulos/motores/guia";
import { textos } from "../textos/es";
import { doble, motor, proyecto } from "./doble";
import { delMenu } from "./manos";

const t = textos.guiaCli;
const boton = (nombre: string) => screen.findByRole("button", { name: nombre });
const ver = (ia: Ia) => screen.getByRole("button", { name: new RegExp(`^${textos.ias[ia]}`) });
const parte = (ia: Ia) => within(screen.getByRole("region", { name: textos.ias[ia] }));
afterEach(() => vi.restoreAllMocks());

test("RF-136: rf_136_cada_ia_trae_su_comando_para_instalar_y_para_entrar", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: [proyecto(1, "Uno")], motores: [motor(), { ...motor(), ia: "Codex", version: null }] });
  render(<App puente={puente} vista="ias" />);
  await delMenu(t.abrir);
  await waitFor(() => expect(ver("Codex").textContent).toContain(t.sinInstalar));
  expect(ver("Claude").textContent).toContain(t.lista);
  for (const [ia, { instalar, entrar, pagina }] of Object.entries(GUIA) as [Ia, (typeof GUIA)[Ia]][]) {
    await usuario.click(ver(ia));
    await usuario.click(await boton(t.sistemas.Windows));
    for (const dicho of [instalar.Windows, entrar ?? MODELOS_DE_OPENCODE, pagina]) expect(parte(ia).getByText(dicho)).toBeTruthy();
  }
  await usuario.click(ver("OpenCode"));
  expect(parte("OpenCode").getByText(t.necesita.OpenCode)).toBeTruthy();
  await usuario.click(ver("Claude"));
  await usuario.click(await boton(t.sistemas.Windows));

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
  await usuario.click(await boton(textos.proyectos.instalarOtra));
  expect(await screen.findByText(GUIA.Claude.instalar.Linux)).toBeTruthy();
  await usuario.click(await boton(textos.ajustes.volver));
  expect(await boton(textos.proyectos.elegirCarpeta)).toBeTruthy();
});
