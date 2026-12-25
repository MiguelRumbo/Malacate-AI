import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vitest";
import { App } from "../App";
import type { Recuerdo } from "../contratos";
import { textos } from "../textos/es";
import { comparacion, doble, motor, proyecto } from "./doble";

const t = textos.ensayo;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const dos = [{ ...proyecto(1, "Uno"), reglas: { ...proyecto(1, "Uno").reglas, ias: ["Claude" as const, "Codex" as const] } }];
const recuerdo: Recuerdo = { id: 5, proyecto: 1, texto: "Botones verdes", propuso: "Codex", hilo: 1, creado: 0 };

beforeEach(() => {
  window.innerWidth = 1440;
  localStorage.clear();
});

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: dos, motores: [motor(), motor({ ia: "Codex" })], entorno: { repositorio: null, carpeta: "/p/Uno", git: { rama: "main", cambios: 0 }, instalar: null }, ...datos });
  render(<App puente={todo.puente} />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  return { usuario, ...todo };
}

test("RF-74: rf_74_una_propuesta_se_ensaya_con_la_misma_ia_y_dice_lo_que_cuesta", async () => {
  const { usuario, puente } = await abrir({ recuerdos: [recuerdo] });
  await usuario.click(boton(new RegExp(`^${textos.pestanas.contexto}($|Hay)`)));
  await usuario.click(await screen.findByRole("button", { name: `${t.ensayar}: Botones verdes` }));
  expect(screen.getByText(t.cuesta) && screen.getByText("Botones verdes")).toBeTruthy();
  expect(boton(t.empezar).disabled).toBe(true);
  await usuario.type(screen.getByLabelText(t.objetivo), "Agrega un botón");
  await usuario.click(boton(t.empezar));
  const [, que] = puente.comparar.mock.calls[0]!;
  expect([que.ias.map((i) => i.ia), que.ensaya, que.titulo]).toEqual([["Claude", "Claude"], { regla: "Botones verdes", propuesta: 5 }, t.nombre("Agrega un botón")]);
  expect(puente.guardarLeccion).not.toHaveBeenCalled();
});

test("RF-74: rf_74_al_elegir_se_dice_cual_la_llevaba_y_nada_se_guarda_solo", async () => {
  const ensayada = comparacion({ ensaya: { regla: "Botones verdes", propuesta: 5 } });
  const { usuario, puente } = await abrir({ comparaciones: [ensayada] });
  await usuario.click(await screen.findByRole("button", { name: /Buscar por color/ }));
  expect(screen.queryByText(new RegExp(t.con))).toBeNull();
  expect(screen.queryByRole("region", { name: new RegExp("regla te sirvió") })).toBeNull();
  await usuario.click(boton(textos.comparar.elegir("A")));
  expect(await screen.findByRole("heading", { name: t.elegiste("A", true) })).toBeTruthy();
  const leccion = within(screen.getByRole("region", { name: textos.leccion.gano }));
  expect(leccion.getByText(textos.leccion.orienta) && puente.guardarLeccion.mock.calls).toEqual([]);
  await usuario.click(leccion.getByRole("button", { name: textos.leccion.fijar }));
  expect(puente.guardarLeccion).toHaveBeenCalledWith(1, "Botones verdes", { visto: textos.leccion.vistoCon("Buscar por color"), comparacion: 7 }, 5);
  expect(await leccion.findByText(textos.leccion.guardada)).toBeTruthy();
});

test("RF-74: rf_74_si_pierde_se_puede_descartar", async () => {
  const { usuario, puente } = await abrir({ comparaciones: [comparacion({ ensaya: { regla: "Botones verdes", propuesta: 5 } })] });
  await usuario.click(await screen.findByRole("button", { name: /Buscar por color/ }));
  await usuario.click(boton(textos.comparar.elegir("B")));
  expect(await screen.findByRole("heading", { name: textos.leccion.perdio })).toBeTruthy();
  await usuario.click(boton(textos.leccion.descartar));
  expect(puente.responderRecuerdo).toHaveBeenCalledWith(5, null);
});

test("RF-73: rf_73_una_leccion_lleva_lo_que_se_vio", async () => {
  const { usuario, puente } = await abrir({ comparaciones: [comparacion()] });
  await usuario.click(await screen.findByRole("button", { name: /Buscar por color/ }));
  await usuario.click(boton(textos.comparar.elegir("A")));
  await usuario.click(await screen.findByRole("button", { name: textos.leccion.escribir }));
  await usuario.type(screen.getByLabelText(textos.leccion.campos.cuando), "En el catálogo:");
  await usuario.type(screen.getByLabelText(textos.leccion.campos.hacer), "Usar botones");
  const visto = screen.getByLabelText<HTMLTextAreaElement>(textos.leccion.campos.visto);
  expect(visto.value).toBe(textos.leccion.visto("Buscar por color", "Codex", "Claude"));
  await usuario.clear(visto);
  expect(boton(textos.leccion.guardar).disabled).toBe(true);
  await usuario.type(visto, "Se entendió mejor");
  await usuario.click(boton(textos.leccion.guardar));
  expect(puente.guardarLeccion).toHaveBeenCalledWith(1, "En el catálogo: Usar botones", { visto: "Se entendió mejor", comparacion: 7 }, null);
});

test("RF-73: rf_73_la_memoria_ensena_la_prueba_y_lleva_a_ella", async () => {
  const { usuario, puente } = await abrir({ decisiones: [{ id: 1, proyecto: 1, texto: "Usar botones", propuso: null, hilo: null, guardada: 0, prueba: { visto: "Se entendió mejor", comparacion: 7 } }] });
  await usuario.click(boton(new RegExp(`^${textos.pestanas.contexto}($|Hay)`)));
  await usuario.click(boton(textos.partesContexto.memoria));
  expect(await screen.findByText(/Se entendió mejor/)).toBeTruthy();
  await usuario.click(boton(textos.leccion.verla));
  expect(puente.unaComparacion).toHaveBeenCalledWith(7);
  expect(await screen.findByRole("blockquote")).toBeTruthy();
});
