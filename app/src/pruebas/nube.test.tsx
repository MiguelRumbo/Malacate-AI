import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Ajustes } from "../contratos";
import { textos } from "../textos/es";
import { doble, hiloAparte, motor, proyecto } from "./doble";

const t = textos.nube;
const boton = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
const ajustes = (nube: boolean): Ajustes => ({ apariencia: "Sistema", fondo: "Tejido", hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, nube, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 });

async function abrir(nube: boolean) {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: [proyecto(1, "Uno")], motores: [motor()], hilos: [hiloAparte()], ajustes: ajustes(nube) });
  render(<App puente={todo.puente} />);
  await usuario.click(await screen.findByRole("button", { name: /^Pago con tarjeta/ }));
  await screen.findByRole("button", { name: textos.publicar.boton });
  return { usuario, ...todo };
}

test("rf_71_viene_apagada_y_no_se_ofrece", async () => {
  await abrir(false);
  expect(screen.queryByRole("button", { name: t.boton })).toBeNull();
});

test("rf_71_se_ve_que_va_y_a_quien_y_pide_permiso_antes_de_mandar", async () => {
  const { usuario, puente } = await abrir(true);
  await usuario.click(await screen.findByRole("button", { name: t.boton }));
  expect(await screen.findByText("ana/tienda")).toBeTruthy();
  expect(screen.getByText(t.empresa("Claude", "Anthropic"))).toBeTruthy();
  // Sin permiso ni siquiera hay dónde escribir.
  expect(screen.queryByRole("textbox", { name: t.encargo })).toBeNull();

  const va = await puente.nubeRevisar(1, 30);
  puente.nubeRevisar.mockResolvedValue({ ...va, permitidas: ["Codex"] });
  await usuario.click(boton("Codex"));
  await usuario.click(boton(t.permitir));
  expect(puente.nubePermitir).toHaveBeenCalledWith(1, "Codex", true);
  await usuario.type(await screen.findByRole("textbox", { name: t.encargo }), "Arregla el pago");
  puente.nubeMandar.mockRejectedValueOnce({ tipo: "SinPublicar" });
  await usuario.click(boton(t.mandar("Codex")));
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.SinPublicar);
  await usuario.click(boton(t.mandar("Codex")));
  expect(puente.nubeMandar).toHaveBeenLastCalledWith(1, 30, { ia: "Codex", commit: "c1", encargo: "Arregla el pago" }, { columnas: 80, filas: 24 });
  // Queda a la vista la terminal donde corre.
  expect((await screen.findByRole("tab", { name: textos.panel.partes.terminal })).getAttribute("aria-selected")).toBe("true");
});
