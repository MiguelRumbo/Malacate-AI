import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { App } from "../App";
import type { Hilo } from "../contratos";
import { textos } from "../textos/es";
import { marcaDe, ordenar } from "../ui/estados";
import { hace } from "../ui/hora";
import { doble, ev, hiloAparte, proyecto, solicitud } from "./doble";

const e = textos.estados;
const lista = () => screen.getByRole("list", { name: textos.proyectos.hilos("Uno") });
const nombres = () => [...lista().querySelectorAll(".proyectos-nombre")].map((n) => n.textContent);
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const h = (id: number, titulo: string, mas: Partial<Hilo> = {}) => hiloAparte({ id, titulo, copia: `/c/${id}`, movido: id, ...mas });

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble(datos);
  const vista = render(<App puente={todo.puente} vista="hilo" />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  return { usuario, ...vista, ...todo };
}

test("rf_67_cada_hilo_dice_como_va_con_marca_y_palabras", () => {
  const de = (mas: Partial<Hilo>, pide?: ReturnType<typeof solicitud>) => marcaDe(h(1, "x", mas), pide);
  expect(de({ estado: { tipo: "EsperaPermiso" } }, solicitud("git push"))).toEqual({ marca: "teNecesita", texto: "Te necesita: un comando" });
  expect(de({ sin_ver: true })).toEqual({ marca: "sinVer", texto: e.sinVer });
  // Si volvió a trabajar, eso manda sobre lo que falta ver.
  expect(de({ sin_ver: true, estado: { tipo: "Trabajando" } }).marca).toBe("trabajando");
  expect(de({ estado: { tipo: "EsperaLugar" } })).toEqual({ marca: "pausa", texto: e.enFila });
  expect(de({ estado: { tipo: "Interrumpido", dato: { tipo: "SinCuota", dato: { reinicio: null } } } })).toEqual({ marca: "detenido", texto: e.detenido.SinCuota });
  expect(de({ situacion: "Terminado" }).marca).toBe("terminado");
  expect(de({ ia: null })).toEqual({ marca: "quieto", texto: e.nuevo });
});

test("rf_67_primero_lo_que_urge_y_despues_lo_mas_reciente", () => {
  const uno = (id: number, mas: Partial<Hilo>) => ({ hilo: h(id, "x", mas), ...marcaDe(h(id, "x", mas)) });
  const orden = ordenar([uno(1, {}), uno(2, { estado: { tipo: "Trabajando" } }), uno(3, {}), uno(4, { sin_ver: true }), uno(5, { estado: { tipo: "EsperaPermiso" } })]);
  expect(orden.map((o) => o.hilo.id)).toEqual([5, 4, 2, 3, 1]);
});

test("rf_67_nada_se_mueve_bajo_el_cursor", async () => {
  const { avisar } = await abrir({ hilos: [h(31, "Fotos"), h(32, "Pago")] });
  expect(nombres()).toEqual(["Pago", "Fotos"]);
  const barra = screen.getByRole("navigation", { name: textos.barra.proyectos });
  fireEvent.pointerEnter(barra);
  act(() => avisar({ tipo: "HiloEstado", dato: { hilo: 31, estado: { tipo: "EsperaPermiso" } } }));
  expect(within(lista()).getByText(e.teNecesita)).toBeTruthy();
  expect(nombres()).toEqual(["Pago", "Fotos"]);
  fireEvent.pointerLeave(barra);
  expect(nombres()).toEqual(["Fotos", "Pago"]);
});

test("rf_67_abrir_un_hilo_lo_da_por_visto_y_los_terminados_se_pliegan", async () => {
  const { usuario, puente } = await abrir({ hilos: [h(31, "Fotos", { sin_ver: true }), h(32, "Recibo", { situacion: "Terminado" })] });
  expect(puente.visto).not.toHaveBeenCalled();
  expect(nombres()).toEqual(["Fotos"]);
  await usuario.click(within(lista()).getByRole("button", { name: textos.proyectos.terminados(1) }));
  expect(nombres()).toEqual(["Fotos", "Recibo"]);
  await usuario.click(within(lista()).getByRole("button", { name: /Fotos/ }));
  await waitFor(() => expect(puente.visto).toHaveBeenCalledWith(31));
});

test("RF-102: rf_102_lo_que_entrego_solo_no_se_esconde_hasta_verlo", async () => {
  await abrir({ hilos: [h(31, "Fotos", { situacion: "Terminado", sin_ver: true }), h(32, "Recibo", { situacion: "Terminado" })] });
  expect(nombres()).toEqual(["Fotos"]);
});

test("rf_67_un_proyecto_plegado_dice_lo_que_mas_urge", async () => {
  const { usuario } = await abrir({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")], hilos: [h(40, "Correo", { proyecto: 2, estado: { tipo: "Trabajando" } })] });
  expect(within(boton(/^Dos/)).getByText(e.trabajando)).toBeTruthy();
  await usuario.click(boton(textos.proyectos.hilos("Dos")));
  expect(screen.getByText("Correo")).toBeTruthy();
  // Abierto, lo dice el hilo; el proyecto ya no lo repite.
  expect(within(boton(/^Dos/)).queryByText(e.trabajando)).toBeNull();
});

test("rf_67_inicio_junta_lo_que_trabaja_o_espera_de_todos_los_proyectos", async () => {
  const { usuario } = await abrir({
    proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")],
    hilos: [h(31, "Fotos"), h(32, "Pago", { estado: { tipo: "Trabajando" } }), h(40, "Correo", { proyecto: 2, estado: { tipo: "EsperaLugar" } })],
  });
  await usuario.click(boton(new RegExp(`^${textos.inicio.titulo}`)));
  expect(await screen.findByRole("heading", { level: 1, name: textos.inicio.trabajan(2) })).toBeTruthy();
  const solos = within(screen.getByRole("region", { name: textos.inicio.solos }));
  expect(solos.getAllByRole("button").flatMap((b) => b.querySelector("strong")?.textContent ?? [])).toEqual(["Pago", "Correo"]);
  await usuario.click(solos.getByRole("button", { name: /Correo/ }));
  expect(await screen.findByRole("heading", { level: 1, name: textos.vistaHilo.suTurno })).toBeTruthy();
});

test("rf_67_avisa_una_vez_que_un_hilo_termino_y_se_va_solo", async () => {
  const { avisar, puente } = await abrir({ hilos: [h(31, "Fotos")] });
  vi.useFakeTimers();
  try {
    const listo = h(31, "Fotos", { sin_ver: true });
    act(() => avisar({ tipo: "Hilo", dato: listo }));
    expect(screen.getByText(textos.avisoListo.titulo("Fotos"))).toBeTruthy();
    act(() => vi.advanceTimersByTime(6000));
    expect(screen.queryByText(textos.avisoListo.titulo("Fotos"))).toBeNull();
    act(() => avisar({ tipo: "Hilo", dato: { ...listo } }));
    expect(screen.queryByText(textos.avisoListo.titulo("Fotos"))).toBeNull();
    expect(puente.visto).not.toHaveBeenCalled();
  } finally {
    vi.useRealTimers();
  }
});

test("rf_67_el_que_se_esta_viendo_no_avisa_y_queda_visto", async () => {
  const { avisar, puente } = await abrir();
  const principal: Hilo = { id: 1, proyecto: 1, copia: null, titulo: null, ia: "Claude", padre: null, situacion: "Abierto", estado: { tipo: "Listo" }, sin_ver: true, movido: 1, antes: null, agente: null, propuesta: null, dirigido: false };
  act(() => avisar({ tipo: "Hilo", dato: principal }));
  expect(screen.queryByText(textos.avisoListo.titulo("Uno"))).toBeNull();
  await waitFor(() => expect(puente.visto).toHaveBeenCalledWith(1));
});

test("el tiempo se dice corto", () => {
  const ahora = new Date(2026, 11, 24, 10, 0).getTime();
  expect([0, 9, 200, 60 * 20, 60 * 24 * 8].map((min) => hace(ahora - min * 60_000, ahora))).toEqual(["ahora", "9 min", "3 h", "ayer", "16 dic"]);
});

test("un turno que quedó atrás pliega sus acciones y dice cuánto hizo", async () => {
  const min = 60_000;
  const en = (numero: number, cuando: number, contenido: Parameters<typeof ev>[1], turno = 1) => ({ ...ev(numero, contenido, turno), cuando });
  const inicio = { tipo: "Inicio" as const, dato: { ia: "Claude" as const, modelo: null, esfuerzo: null, modo: "Auto" as const, paquete: null } };
  const accion = (n: number, que: string) => [en(n, n * min, { tipo: "AccionInicia", dato: { id: `${n}`, que } }), en(n + 1, n * min, { tipo: "AccionTermina", dato: { id: `${n}`, bien: true, salida: "" } })];
  await abrir({
    eventos: [en(1, 0, inicio), ...accion(2, "Edit: a.ts"), ...accion(4, "archivos: update b.ts, add c.ts"), ...accion(6, "Bash: npm test"), en(8, 13 * min, { tipo: "Fin" }), en(9, 14 * min, { tipo: "Mensaje", dato: "otra" }, 2)],
  });
  const resumen = await screen.findByText("Trabajó 13 min, cambió 3 archivos y corrió 1 comando");
  expect(resumen.closest("details")!.open).toBe(false);
  expect(within(resumen.closest("details")!).getByText("Bash: npm test")).toBeTruthy();
});
