import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vitest";
import { App } from "../App";
import type { Evento, Pregunta, Solicitud } from "../contratos";
import { textos } from "../textos/es";
import { doble } from "./doble";

const t = textos.permiso.preguntas;
const boton = (nombre: string) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const pregunta = (texto: string, varias = false): Pregunta => ({ titulo: texto, texto, varias, opciones: [{ nombre: "Rojo", detalle: "El de siempre" }, { nombre: "Azul\u202E", detalle: "" }] });
const pide = (preguntas: Pregunta[]): Solicitud => ({ id: 5, hilo: 1, accion: { tipo: "Preguntar", dato: { preguntas } }, motivo: "x", creada: 0, recordable: false, programas: [] });

beforeEach(() => localStorage.clear());

test("rf_77_una_sola_pregunta_se_contesta_con_un_boton", async () => {
  const { puente } = doble({ pendientes: [pide([pregunta("¿Qué color?")])] });
  render(<App puente={puente} vista="hilo" />);
  // Un carácter que voltea el texto se ve, y vuelve como llegó.
  await userEvent.click(await screen.findByRole("button", { name: "Azul\\u{202E}" }));
  expect(puente.contestarPregunta).toHaveBeenCalledWith(5, [["Azul\u202E"]]);
  expect(puente.resolverPermiso).not.toHaveBeenCalled();
});

test("rf_77_varias_preguntas_se_contestan_completas_o_decide_la_ia", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ pendientes: [pide([pregunta("¿Colores?", true), pregunta("¿Botón?")])] });
  render(<App puente={puente} vista="hilo" />);
  await screen.findByRole("heading", { name: t.titulo(2) });
  const una = within(screen.getByRole("group", { name: "¿Colores?" }));
  await usuario.click(una.getAllByRole("checkbox", { name: /^Rojo/ })[0]!);
  expect(boton(t.enviar).disabled).toBe(true);
  await usuario.click(screen.getByRole("radio", { name: /^Rojo/ }));
  await usuario.type(screen.getByRole("textbox", { name: `${t.otra}: ¿Botón?` }), "Verde");
  expect(screen.getByRole("radio", { name: /^Rojo/ }).getAttribute("aria-checked")).toBe("false");
  await usuario.click(boton(t.enviar));
  expect(puente.contestarPregunta).toHaveBeenCalledWith(5, [["Rojo"], ["Verde"]]);
});

test("rf_77_puede_decidir_la_ia", async () => {
  const { puente } = doble({ pendientes: [pide([pregunta("¿Botón?")])] });
  render(<App puente={puente} vista="hilo" />);
  await userEvent.click(await screen.findByRole("button", { name: t.queDecida }));
  expect(puente.resolverPermiso).toHaveBeenCalledWith(5, false);
});

test("rf_77_lo_contestado_queda_en_la_conversacion", async () => {
  const ev = (numero: number, contenido: Evento["contenido"]): Evento => ({ numero, turno: 1, cuando: 0, contenido });
  const { puente } = doble({
    eventos: [
      ev(1, { tipo: "Mensaje", dato: "hazlo" }),
      ev(2, { tipo: "Permiso", dato: pide([pregunta("¿Qué color?")]) }),
      ev(3, { tipo: "Contestado", dato: { solicitud: 5, respuestas: [["Rojo"]] } }),
      ev(4, { tipo: "PermisoResuelto", dato: { solicitud: 5, respuesta: "Permitida" } }),
      ev(5, { tipo: "Fin" }),
    ],
  });
  render(<App puente={puente} vista="hilo" />);
  expect(await screen.findByText(t.contestaste)).toBeTruthy();
  expect(screen.getByText("Rojo")).toBeTruthy();
});
