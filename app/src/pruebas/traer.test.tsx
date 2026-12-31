import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vitest";
import { App } from "../App";
import type { DeFuera, Hilo } from "../contratos";
import { textos } from "../textos/es";
import { doble, ev, hiloAparte } from "./doble";

const t = textos.traer;

const una = (id: string, titulo: string, cambios: Partial<DeFuera> = {}): DeFuera => ({ ia: "Codex", id, titulo, carpeta: "/casa/tienda", movida: Date.now() - 3_600_000, de: { tipo: "Este" }, traida: false, ...cambios });

const FUERA = {
  conversaciones: [
    una("a", "El recibo\u202E"),
    una("b", "El cobro", { ia: "Claude" }),
    una("c", "Ya traída", { traida: true }),
    una("d", "Suelta", { de: { tipo: "Nadie" }, carpeta: "/tmp/borrador" }),
    una("e", "En dos", { de: { tipo: "Varios", dato: ["Blog"] } }),
  ],
  ajenas: 4,
  sin_leer: [["Antigravity", null], ["Copilot", "No pude leer la base"]] as [Hilo["ia"] & string, string | null][],
};

beforeEach(() => {
  window.innerWidth = 1440;
  localStorage.clear();
});

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble(datos);
  todo.puente.deFuera.mockResolvedValue(FUERA);
  render(<App puente={todo.puente} />);
  await usuario.click(await screen.findByRole("button", { name: textos.pestanas.trabajo }));
  return { usuario, ...todo };
}

const casilla = (nombre: RegExp) => screen.getByRole<HTMLInputElement>("checkbox", { name: nombre });

test("rf_118_solo_se_leen_al_pedirlo_y_se_ve_de_quien_es_cada_una", async () => {
  const { usuario, puente } = await abrir();
  expect(await screen.findByRole("button", { name: t.boton })).toBeTruthy();
  expect(puente.deFuera).not.toHaveBeenCalled();
  await usuario.click(screen.getByRole("button", { name: t.boton }));
  const sinDuenio = within(await screen.findByRole("region", { name: t.sinDuenio }));
  expect(sinDuenio.getAllByRole("checkbox")).toHaveLength(2);
  expect(sinDuenio.getByText("/tmp/borrador")).toBeTruthy();
  expect(sinDuenio.getByText(t.tambien("Blog"))).toBeTruthy();
  expect(screen.getByText(t.ajenas(4))).toBeTruthy();
  expect(screen.getByText(t.noDeja("Antigravity"))).toBeTruthy();
  expect(screen.getByText(/No pude leer la base/)).toBeTruthy();
  expect(casilla(/^Ya traída/).disabled).toBe(true);
  // Un nombre con caracteres invisibles se ve como es.
  expect(screen.getByText("El recibo\\u{202E}")).toBeTruthy();
  // «Todas» marca las de este proyecto, no las que no se sabe de quién son.
  await usuario.click(casilla(new RegExp(`^${t.todas(2)}$`)));
  expect(screen.getAllByRole<HTMLInputElement>("checkbox").filter((c) => c.checked).length).toBe(3);
  expect(casilla(/^Suelta/).checked).toBe(false);
});

test("rf_118_se_ve_antes_de_traerla_y_lo_que_no_entro_dice_por_que", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(await screen.findByRole("button", { name: t.boton }));
  puente.asomarse.mockResolvedValue({ mensajes: 3, primero: "Arregla el cobro", ultimo: "Ya cobra" });
  await usuario.click(await screen.findByRole("button", { name: `${t.ver}: El cobro` }));
  expect(puente.asomarse).toHaveBeenCalledWith(1, { ia: "Claude", id: "b" });
  expect(await screen.findByText("Ya cobra")).toBeTruthy();
  await usuario.click(casilla(/^El cobro/));
  await usuario.click(casilla(/^Suelta/));
  puente.traer.mockResolvedValue({ hilos: [hiloAparte()], fallas: [[{ ia: "Codex", id: "d" }, { tipo: "NoSeLee", dato: "Ya no está" }]] });
  await usuario.click(screen.getByRole("button", { name: t.traer(2) }));
  expect(puente.traer).toHaveBeenCalledWith(1, [{ ia: "Claude", id: "b" }, { ia: "Codex", id: "d" }]);
  expect((await screen.findByRole("status", { name: "" })).textContent).toContain(t.hechas(1));
  expect(screen.getByText("Suelta: Ya no está")).toBeTruthy();
});

test("rf_118_la_traida_se_lee_como_un_hilo_y_solo_ofrece_lo_que_puede", async () => {
  const traido: Hilo = { ...hiloAparte(), situacion: "Traido", ia: "Codex" };
  const { usuario, puente } = await abrir({ hilos: [traido] });
  puente.historia.mockImplementation(async (hilo: number) => (hilo === 30 ? [ev(1, { tipo: "Mensaje", dato: "Arregla el cobro" }), ev(2, { tipo: "Texto", dato: "Ya cobra" }), ev(3, { tipo: "Traida", dato: { ia: "Codex", carpeta: "/casa/tienda", recortados: 2 } })] : []));
  await usuario.click(await screen.findByRole("button", { name: /^Pago con tarjeta/ }));
  expect(await screen.findByText(t.nota("Codex", "/casa/tienda", 2))).toBeTruthy();
  expect(screen.getByText(t.cabecera)).toBeTruthy();
  expect(screen.queryByRole("button", { name: textos.panel.ver })).toBeNull();
  expect(screen.queryByRole("button", { name: textos.abrirHilo.entregar })).toBeNull();
  await act(async () => usuario.click(screen.getByRole("button", { name: t.quitar })));
  expect(puente.borrarHilo).toHaveBeenCalledWith(30);
});
