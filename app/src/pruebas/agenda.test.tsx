import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Entorno, Vez } from "../contratos";
import { enDias, semana } from "../modulos/agenda/cuando";
import { textos } from "../textos/es";
import { cita, doble, hiloAparte, motor, proyecto, receta } from "./doble";
import { delMenu } from "./manos";

const t = textos.agenda;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
/** Lunes 28 de diciembre de 2026, 12:00 en la hora de quien corre la prueba. */
const LUNES = new Date(2026, 11, 28, 12).getTime();
const a = (dia: number, hora: number) => new Date(2026, 11, dia, hora).getTime();

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")], motores: [motor()], ...datos });
  render(<App puente={todo.puente} vista="agenda" />);
  await screen.findByRole("button", { name: t.programar });
  return { usuario, ...todo };
}

test("RF-76: rf_76_los_dias_se_dicen_como_se_hablan", () => {
  expect(enDias([4, 2, 1, 3])).toBe("Lunes a jueves");
  expect(enDias([5, 1])).toBe("Lunes y viernes");
  expect(enDias([0, 1, 3])).toBe("Lunes, miércoles y domingo");
  expect(enDias([0])).toBe("Domingo");
  expect(enDias([0, 1, 2, 3, 4, 5, 6])).toBe(t.todos);
});

test("RF-76: rf_76_la_semana_junta_lo_que_paso_hoy_y_lo_que_falta", () => {
  const empezo: Vez = { cuando: a(28, 9), como: { tipo: "Empezo" }, hilo: 4 };
  const diaria = cita({ veces: [empezo, { ...empezo, cuando: a(25, 9) }] });
  const tarde = cita({ id: 6, programa: { ...diaria.programa, cuando: { tipo: "Fecha", dato: "2026-12-28" }, hora: 18 * 60 } });
  const apagada = cita({ id: 7, encendida: false });
  const dias = semana([tarde, diaria, apagada], LUNES);
  const ids = dias.map((d) => d.citas.map((o) => [o.cita.id, o.vez?.hilo ?? null]));
  expect(ids).toEqual([[[5, 4], [6, null]], [[5, null]], [[5, null]], [[5, null]], [[5, null]], [], []]);
  // Justo a su hora no desaparece mientras empieza.
  const enPunto = semana([cita({ sigue: a(29, 9) })], a(29, 9) + 5_000);
  expect(enPunto[0]!.citas).toHaveLength(1);
});

test("RF-76: rf_76_programar_dice_cuanto_puede_gastar_y_empieza_en_plan", async () => {
  const git = { rama: "main", cambios: 0 } as NonNullable<Entorno["git"]>;
  const { usuario, puente } = await abrir({ entorno: { repositorio: null, carpeta: "/p/Uno", git, instalar: null }, pipelines: [{ id: 3, proyecto: 1, receta, sin_parar: 7 }] });
  await screen.findByText(t.vacia);
  await usuario.click(boton(t.programar));
  expect(boton(t.programar).disabled).toBe(true);
  expect(screen.queryByRole("button", { name: textos.modos.SinFreno.nombre })).toBeNull();
  await usuario.type(screen.getByRole("textbox", { name: textos.abrirHilo.titulo }), "Pendientes");
  await usuario.type(screen.getByRole("textbox", { name: t.encargo }), "Mira qué falta");
  expect(screen.getByText(t.gasta(1), { exact: false })).toBeTruthy();
  await delMenu(receta.nombre, new RegExp(`^${textos.agentes.cual}`));
  expect(screen.getByText(t.gasta(7), { exact: false })).toBeTruthy();
  await usuario.click(boton("Viernes"));
  const hora = screen.getByRole("textbox", { name: t.hora });
  await usuario.clear(hora);
  await usuario.type(hora, "25:00");
  expect(screen.getByRole("alert").textContent).toBe(t.malaHora);
  expect(boton(t.programar).disabled).toBe(true);
  await usuario.clear(hora);
  await usuario.type(hora, "18:30");
  puente.crearCita.mockRejectedValueOnce({ tipo: "ConSecreto" });
  await usuario.click(boton(t.programar));
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.ConSecreto);
  await usuario.click(boton(t.programar));
  await screen.findByRole("heading", { level: 1, name: t.nadaProgramado });
  expect(puente.crearCita).toHaveBeenLastCalledWith(1, {
    titulo: "Pendientes",
    objetivo: "Mira qué falta",
    quien: { tipo: "Pipeline", dato: 3 },
    modo: "Plan",
    repositorio: null,
    cuando: { tipo: "Dias", dato: [1, 2, 3, 4] },
    hora: 1110,
  });
});

test("RF-76: rf_76_se_apaga_se_empieza_y_se_quita", async () => {
  const { usuario, puente, avisar } = await abrir({ agenda: [cita()] });
  const lista = (await screen.findByRole("switch", { name: t.encender("Revisar pendientes") })).closest("ul")!;
  expect(lista.textContent).toContain("Lunes a viernes, 9:00");
  puente.agenda.mockResolvedValue([cita({ encendida: false })]);
  await usuario.click(screen.getByRole("switch", { name: t.encender("Revisar pendientes") }));
  expect(puente.encenderCita).toHaveBeenCalledWith(5, false);
  await waitFor(() => expect(screen.getByRole("switch").getAttribute("aria-checked")).toBe("false"));
  // Lo que cambia en el motor se ve solo.
  puente.agenda.mockResolvedValue([cita()]);
  act(() => avisar({ tipo: "Agenda" }));
  await waitFor(() => expect(screen.getByRole("switch").getAttribute("aria-checked")).toBe("true"));

  await delMenu(t.cambiar, t.mas("Revisar pendientes"));
  puente.empezarCita.mockRejectedValueOnce({ tipo: "YaVa" });
  await delMenu(t.ahora);
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.YaVa);
  await delMenu(textos.agentes.quitar);
  expect(puente.quitarCita).not.toHaveBeenCalled();
  await usuario.click(boton(textos.agentes.si));
  expect(puente.quitarCita).toHaveBeenCalledWith(5);
});

test("RF-76: rf_76_dice_como_le_fue_y_lleva_a_su_hilo", async () => {
  const hoy = new Date().setHours(0, 0, 0, 0);
  const veces: Vez[] = [
    { cuando: hoy, como: { tipo: "Empezo" }, hilo: 2 },
    { cuando: hoy - 86_400_000, como: { tipo: "Cerrada" }, hilo: null },
  ];
  const sinAgente = cita({ id: 6, programa: { ...cita().programa, titulo: "Otra" }, veces: [{ cuando: hoy, como: { tipo: "Hilo", dato: { tipo: "SinAgente" } }, hilo: null }] });
  const { usuario } = await abrir({ hilos: [hiloAparte({ id: 2, estado: { tipo: "Interrumpido", dato: { tipo: "Detenido" } } })], agenda: [cita({ veces }), sinAgente] });
  const lista = (await screen.findByRole("switch", { name: t.encender("Revisar pendientes") })).closest("ul")!;
  expect(lista.textContent).toContain(textos.estados.detenido.Detenido);
  expect(lista.textContent).toContain(t.noPudo(textos.errores.SinAgente));
  await usuario.click(within(lista).getByRole("button", { name: t.verHilo("Revisar pendientes") }));
  expect(await screen.findByRole("navigation", { name: textos.vistaHilo.partes })).toBeTruthy();
});

test("RF-76: rf_76_apagada_en_ajustes_lo_dice", async () => {
  const ajustes = { apariencia: "Sistema" as const, fondo: "Sierra" as const, hora: null, vidrio: "Translucido" as const, vidrio_solo: true as const, hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: false, navegador: true, escritorio: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 };
  const { usuario } = await abrir({ ajustes, agenda: [cita()] });
  expect(await screen.findByText(t.apagada)).toBeTruthy();
  await usuario.click(boton(t.mas("Revisar pendientes")));
  expect(screen.queryByRole("menuitem", { name: new RegExp(t.ahora) })).toBeNull();
});
