import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App, type Vista } from "../App";
import type { Ajuste, Aprendido } from "../contratos";
import { crearPuenteSimulado } from "../puente";
import { textos } from "../textos/es";
import { doble, informe, motor, proyecto, suma } from "./doble";
import { cambiarQuien, delMenu, llenarHilo } from "./manos";

const t = textos.aprendizaje;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });

const desde = new Date(2026, 11, 9, 12).getTime();
const pregunta: Ajuste = { id: 1, que: { tipo: "Programa", dato: { ia: "Codex", cansada: "Claude" } }, situacion: "Pregunta", casos: 3, desde };
const documenta: Ajuste = { id: 2, que: { tipo: "Documenta", dato: { ia: "Antigravity" } }, situacion: "Activo", casos: 20, desde };
const prefiere: Ajuste = { id: 3, que: { tipo: "Prefiere", dato: { ia: "Codex", modelo: "gpt", esfuerzo: "high" } }, situacion: "Activo", casos: 3, desde };
const apagado: Ajuste = { id: 4, que: { tipo: "Documenta", dato: { ia: "Claude" } }, situacion: "Apagado", casos: 9, desde };
const datos = (mas: Partial<Aprendido> = {}): Aprendido => ({
  pausa: false,
  ajustes: [pregunta, documenta, prefiere, apagado],
  por_saber: [{ ia: "Claude", modelo: "opus", casos: 7 }],
  hacen_falta: 30,
  a_ciegas: [],
  ...mas,
});

const codex = motor({ ia: "Codex", modelos: [{ id: "gpt", nombre: "GPT", esfuerzos: ["medium", "high"], local: false }] });
const dos = (id: number, nombre: string) => ({ ...proyecto(id, nombre), reglas: { ...proyecto(id, "").reglas, ias: ["Claude" as const, "Codex" as const] } });

async function montar(leido: Aprendido = datos(), extra: Parameters<typeof doble>[0] = {}, vista: Vista = "hilo") {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: [dos(1, "Uno"), dos(2, "Dos")], motores: [motor(), codex], ...extra });
  todo.puente.aprendido.mockResolvedValue(leido);
  render(<App puente={todo.puente} vista={vista} />);
  await screen.findByRole("button", { name: textos.ajustes.corto });
  return { usuario, ...todo };
}

async function abrir(leido?: Aprendido, extra?: Parameters<typeof doble>[0]) {
  const todo = await montar(leido, extra, "aprendido");
  await screen.findByRole("switch", { name: t.continuo });
  return todo;
}

test("RF-49: rf_49_la_pregunta_avisa_en_las_pestanas_y_sin_responder_no_llama_a_nada", async () => {
  const { puente } = await abrir();
  expect(boton(`${textos.pestanas.equipo}${t.hayPregunta}`)).toBeTruthy();
  expect(screen.getByRole("region", { name: t.pregunta("Codex") }).textContent).toContain(t.porqueProgramaSi("Claude", 3));
  expect(puente.responderAjuste).not.toHaveBeenCalled();
  expect(puente.deshacerAjuste).not.toHaveBeenCalled();
  expect(puente.pausarAprendizaje).not.toHaveBeenCalled();
  expect(puente.borrarAprendizaje).not.toHaveBeenCalled();
});

test.each([
  [t.si, true],
  [t.no, false],
])("RF-49: rf_49_la_respuesta_%s_llega_una_sola_vez", async (nombre, si) => {
  const { usuario, puente } = await abrir();
  let acabar = () => {};
  puente.responderAjuste.mockImplementation(() => new Promise<void>((r) => (acabar = r)));
  await usuario.click(boton(nombre));
  await usuario.click(boton(nombre));
  expect(puente.responderAjuste.mock.calls).toEqual([[1, si]]);
  expect(boton(nombre).getAttribute("aria-disabled")).toBe("true");
  puente.aprendido.mockResolvedValue(datos({ ajustes: [documenta] }));
  await act(async () => acabar());
  expect(screen.queryByRole("region", { name: t.pregunta("Codex") })).toBeNull();
  expect(boton(textos.pestanas.equipo)).toBeTruthy();
});

test("RF-49: rf_49_si_ya_estaba_resuelta_vuelve_a_leer_sin_asustar", async () => {
  const { usuario, puente } = await abrir();
  puente.responderAjuste.mockRejectedValueOnce({ tipo: "YaResuelto" });
  puente.aprendido.mockResolvedValue(datos({ ajustes: [] }));
  await usuario.click(boton(t.si));
  await screen.findByText(t.sinAjustes);
  expect(screen.queryByRole("alert")).toBeNull();
});

test("RF-48: rf_48_cada_ajuste_dice_que_hace_y_su_porque", async () => {
  await abrir();
  const lista = screen.getByRole("region", { name: t.ajustados });
  const [uno, otro, fuera] = within(lista).getAllByRole("listitem");
  expect(uno!.textContent).toContain(t.documenta("Antigravity"));
  expect(uno!.textContent).toContain(t.porqueDocumenta);
  expect(uno!.textContent).toContain(t.desde("9 dic"));
  expect(otro!.textContent).toContain(t.prefiere("Codex, GPT, esfuerzo Alto"));
  expect(otro!.textContent).toContain(t.porquePrefiere(3));
  expect(fuera!.textContent).toContain(t.apagado);
  const saber = screen.getByRole("region", { name: t.porSaber });
  expect(saber.textContent).toContain(t.casos(7, 30));
  expect(within(saber).getByRole("meter").getAttribute("aria-valuenow")).toBe("7");
});

test("RF-48: rf_48_la_columna_cuenta_turnos_de_14_dias_por_ia", async () => {
  const { puente } = await abrir(datos(), { informes: () => informe({ filas: [{ clave: "Claude", suma: suma({ turnos: 3 }) }] }) });
  const columna = screen.getByRole("region", { name: t.como });
  await waitFor(() => expect(columna.textContent).toContain(t.turnos(3)));
  const [filtro, por] = puente.consumo.mock.calls.at(-1)!;
  const hoy = new Date();
  expect(filtro).toEqual({ proyecto: 1, hilo: null, desde: new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() - 13).getTime(), hasta: null });
  expect(por).toBe("Ia");
});

test("RF-53: rf_53_deshacer_y_pausar", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(boton(t.deshacerDe(t.documenta("Antigravity"))));
  expect(puente.deshacerAjuste.mock.calls).toEqual([[2]]);
  puente.aprendido.mockResolvedValue(datos({ pausa: true }));
  const interruptor = screen.getByRole("switch", { name: t.continuo });
  expect(interruptor.getAttribute("aria-checked")).toBe("true");
  await usuario.click(interruptor);
  expect(puente.pausarAprendizaje.mock.calls).toEqual([[1, true]]);
  expect(await screen.findByText(t.enPausa)).toBeTruthy();
  expect(interruptor.getAttribute("aria-checked")).toBe("false");
});

test("RF-53: rf_53_borrar_lo_aprendido_pide_confirmacion", async () => {
  const { usuario, puente } = await abrir();
  await delMenu(t.borrar);
  expect(puente.borrarAprendizaje).not.toHaveBeenCalled();
  await usuario.click(boton(t.borrarNo));
  expect(screen.queryByRole("alertdialog")).toBeNull();
  await delMenu(t.borrar);
  puente.aprendido.mockResolvedValue(datos({ ajustes: [], por_saber: [] }));
  await usuario.click(boton(t.borrarSi));
  expect(puente.borrarAprendizaje.mock.calls).toEqual([[1]]);
  await screen.findByText(t.sinAjustes);
});

test("RF-48: rf_48_si_no_se_puede_leer_lo_dice_y_se_reintenta", async () => {
  const { usuario, puente } = await abrir();
  puente.aprendido.mockRejectedValue({ tipo: "Fallo", dato: "sin\u202Ebase" });
  await usuario.click(screen.getByRole("switch", { name: t.continuo }));
  expect((await screen.findByRole("alert")).textContent).toContain("sin\\u{202E}base");
  puente.aprendido.mockResolvedValue(datos());
  await usuario.click(boton(textos.fallo.reintentar));
  await screen.findByRole("region", { name: t.ajustados });
  expect(screen.queryByRole("alert")).toBeNull();
});

test("RF-48: rf_48_relee_cuando_aprende_del_proyecto", async () => {
  const { puente, avisar } = await abrir(datos({ ajustes: [] }));
  puente.aprendido.mockResolvedValue(datos());
  const leidas = puente.aprendido.mock.calls.length;
  act(() => avisar({ tipo: "Aprendido", dato: { proyecto: 2 } }));
  expect(puente.aprendido.mock.calls.length).toBe(leidas);
  await act(async () => avisar({ tipo: "Aprendido", dato: { proyecto: 1 } }));
  expect(screen.getByRole("region", { name: t.pregunta("Codex") })).toBeTruthy();
});

test("RF-48: rf_48_una_respuesta_tardia_de_otro_proyecto_no_se_ensena", async () => {
  const { usuario, puente, avisar } = await abrir(datos({ ajustes: [] }));
  let tarde = (_: Aprendido) => {};
  puente.aprendido.mockImplementation((id) => (id === 1 ? new Promise((r) => (tarde = r)) : Promise.resolve(datos({ ajustes: [] }))));
  act(() => avisar({ tipo: "Aprendido", dato: { proyecto: 1 } }));
  await usuario.click(boton(/^Dos/));
  await usuario.click(boton(new RegExp(`^${textos.pestanas.equipo}`)));
  await act(async () => tarde(datos()));
  expect(boton(textos.pestanas.equipo)).toBeTruthy();
});

async function nuevoHilo(leido: Aprendido, extra?: Parameters<typeof doble>[0]) {
  const todo = await montar(leido, { entorno: { repositorio: null, carpeta: "/p/Uno", git: { rama: "main", cambios: 0 }, instalar: null }, ...extra }, "nuevo");
  await llenarHilo("Cobrar");
  const enviado = async () => {
    await todo.usuario.click(boton(textos.abrirHilo.empezar));
    return todo.puente.abrirHilo.mock.calls[0]![1].envio;
  };
  return { ...todo, enviado };
}

test("RF-48: rf_48_el_hilo_nuevo_empieza_con_lo_que_siempre_se_elige", async () => {
  const { enviado } = await nuevoHilo(datos());
  expect(screen.getByText(textos.abrirHilo.puesto)).toBeTruthy();
  expect(await enviado()).toMatchObject({ ia: "Codex", modelo: "gpt", esfuerzo: "high" });
});

test("RF-48: rf_48_si_la_persona_cambia_el_esfuerzo_su_eleccion_manda", async () => {
  const { usuario, enviado } = await nuevoHilo(datos());
  await cambiarQuien();
  await delMenu(textos.menus.modeloYEsfuerzo, new RegExp(`^${textos.menus.quien}`));
  await usuario.click(screen.getByRole("menuitemradio", { name: textos.esfuerzos.nombres.medium }));
  expect(screen.queryByText(textos.abrirHilo.puesto)).toBeNull();
  expect(await enviado()).toMatchObject({ ia: "Codex", modelo: "gpt", esfuerzo: "medium" });
});

test.each([
  ["sin_preferencia", datos({ ajustes: [] }), undefined],
  ["en_pausa", datos({ pausa: true }), undefined],
  ["con_la_ia_sin_instalar", datos(), { motores: [motor(), { ...codex, version: null }] }],
])("RF-48: rf_48_el_hilo_nuevo_queda_como_siempre_%s", async (_caso, leido, extra) => {
  const { enviado } = await nuevoHilo(leido, extra);
  expect(screen.queryByText(textos.abrirHilo.puesto)).toBeNull();
  expect(await enviado()).toMatchObject({ ia: null, modelo: null, esfuerzo: null });
});

test("RF-53: rf_53_el_puente_de_navegador_responde_de_verdad", async () => {
  const puente = crearPuenteSimulado("aprendizaje");
  const situaciones = async () => (await puente.aprendido(1)).ajustes.map((a) => a.situacion);
  expect(await situaciones()).toEqual(["Pregunta", "Activo", "Activo", "Apagado"]);
  const [uno, otro] = (await puente.aprendido(1)).ajustes;
  await puente.responderAjuste(uno!.id, true);
  await expect(puente.responderAjuste(uno!.id, true)).rejects.toEqual({ tipo: "YaResuelto" });
  await puente.deshacerAjuste(otro!.id);
  expect(await situaciones()).toEqual(["Activo", "Activo", "Apagado"]);
  await puente.pausarAprendizaje(1, true);
  await puente.borrarAprendizaje(1);
  expect(await puente.aprendido(1)).toMatchObject({ pausa: true, ajustes: [], por_saber: [] });
});
