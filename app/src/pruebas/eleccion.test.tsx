import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App, type Vista } from "../App";
import type { ReglaDeReparto } from "../contratos";
import { conSiempre } from "../modulos/reparto/Corregir";
import { sugerirTarea } from "../modulos/reparto/sugerir";
import { textos } from "../textos/es";
import { doble, ev, hiloAparte, motor, proyecto, texto } from "./doble";
import { cambiarQuien, llenarHilo } from "./manos";

const n = textos.abrirHilo;
const c = textos.corregir;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const opcion = (nombre: string | RegExp) => screen.getByRole("menuitemradio", { name: nombre });
const tipo = () => boton(new RegExp(`^${n.tarea}`));

const regla = (id: number, mas: Partial<ReglaDeReparto> = {}): ReglaDeReparto => ({
  id,
  texto: `Regla ${id}`,
  encendida: true,
  tareas: ["Implementar", "Depurar"],
  usa: [{ ia: "Claude", modelo: "opus", esfuerzo: null }],
  otra_empresa: false,
  origen: "Fabrica",
  ...mas,
});

async function abrir(datos: Parameters<typeof doble>[0] = {}, vista: Vista = "hilo") {
  const usuario = userEvent.setup();
  const uno = { ...proyecto(1, "Uno"), reglas: { ...proyecto(1, "").reglas, ias: ["Claude" as const, "Codex" as const], reparto: [regla(1)] } };
  const git = { repositorio: null, carpeta: "/p/Uno", git: { rama: "main", cambios: 0 }, instalar: null };
  const todo = doble({ proyectos: [uno], motores: [motor(), motor({ ia: "Codex", modelos: [{ id: "astra", nombre: "Astra", esfuerzos: [], local: false }] })], entorno: git, ...datos });
  render(<App puente={todo.puente} vista={vista} />);
  await screen.findByRole("button", { name: textos.ajustes.corto });
  return { usuario, ...todo };
}

test("RF-125: rf_125_propone_solo_lo_que_esta_claro", () => {
  const casos: [string, ReturnType<typeof sugerirTarea>][] = [
    ["Arreglar el CI. La compilación de Windows falla", "Depurar"],
    ["Pago con tarjeta. Agregar el cobro y avisar si el pago falla", "Implementar"],
    ["Rediseñar el inicio", "Diseno"],
    ["Corrige la ortografía del aviso", "Sencilla"],
    ["Compara SQLite contra Postgres", "Investigar"],
    ["Actualizar el README", "Documentar"],
    ["Escribe pruebas para el carrito", "Pruebas"],
    ["Pago con tarjeta", null],
    ["", null],
  ];
  for (const [dicho, esperado] of casos) expect(sugerirTarea(dicho), dicho).toBe(esperado);
});

test("RF-125: rf_125_al_abrir_se_propone_el_trabajo_y_se_dice_quien_lo_haria", async () => {
  const { usuario, puente } = await abrir({}, "nuevo");
  puente.ensayarReparto.mockResolvedValue({ tipo: "Trabaja", dato: { ia: "Claude", modelo: "opus", esfuerzo: null, regla: "Regla 1", releva: null } });
  await llenarHilo(" ", "Total malo");
  await cambiarQuien();
  expect(tipo().textContent).toContain(n.sinTarea);
  await usuario.type(screen.getByRole("textbox", { name: n.objetivo }), "Arregla el total");
  expect(tipo().textContent).toContain(textos.tareas.Depurar);
  expect(await screen.findByText(n.loHace("Claude", "Opus"))).toBeTruthy();
  expect(screen.getByText(new RegExp(n.parece(textos.tareas.Depurar, null)))).toBeTruthy();
  expect(puente.ensayarReparto).toHaveBeenLastCalledWith(1, "Depurar", null);
  await usuario.click(boton(n.empezar));
  expect(puente.abrirHilo.mock.calls[0]![1].envio).toMatchObject({ ia: null, tarea: "Depurar" });
});

test("RF-125: rf_125_lo_que_elige_la_persona_manda", async () => {
  const { usuario, puente } = await abrir({}, "nuevo");
  await llenarHilo(" ", "Total");
  await cambiarQuien();
  await usuario.type(screen.getByRole("textbox", { name: n.objetivo }), "Arregla el total");
  await usuario.click(tipo());
  await usuario.click(opcion(new RegExp(`^${n.sinTarea}`)));
  // Seguir escribiendo no lo cambia.
  await usuario.type(screen.getByRole("textbox", { name: n.objetivo }), " y corrige el error");
  expect(tipo().textContent).toContain(n.sinTarea);
  expect(screen.queryByText(/^Parece/)).toBeNull();
  await usuario.click(boton(n.empezar));
  expect(puente.abrirHilo.mock.calls[0]![1].envio.tarea).toBeUndefined();
});

const hecho = [ev(1, { tipo: "Mensaje", dato: "hazlo" }), ev(2, { tipo: "Inicio", dato: { ia: "Claude", modelo: "opus", esfuerzo: null, modo: "Auto", paquete: null, regla: "Regla 1", tarea: "Depurar" } }), texto(3, "Ya"), ev(4, { tipo: "Fin" })];

async function enHilo() {
  const todo = await abrir({ hilos: [hiloAparte()], eventos: hecho });
  await todo.usuario.click(await screen.findByRole("button", { name: /Pago con tarjeta/ }));
  await screen.findByText(c.como("Claude", textos.tareas.Depurar));
  return todo;
}

test("RF-126: rf_126_se_corrige_la_ia_y_se_guarda_para_siempre", async () => {
  const { usuario, puente } = await enHilo();
  await usuario.click(boton(c.etiqueta));
  await usuario.click(opcion("Codex"));
  expect(screen.getByText(c.sigue("Codex", null))).toBeTruthy();
  expect(puente.cambiarReglas).not.toHaveBeenCalled();
  await usuario.click(boton(c.siempre(textos.tareas.Depurar)));
  expect(await screen.findByText(new RegExp(c.guardada))).toBeTruthy();
  expect(puente.cambiarReglas.mock.calls[0]![1].reparto[0]).toEqual({
    id: 2,
    texto: c.regla(textos.tareas.Depurar, "Codex"),
    encendida: true,
    tareas: ["Depurar"],
    usa: [
      { ia: "Codex", modelo: null, esfuerzo: null },
      { ia: "Claude", modelo: "opus", esfuerzo: null },
    ],
    otra_empresa: false,
    origen: "Persona",
  });
  await usuario.type(screen.getByRole("textbox", { name: textos.caja.etiqueta }), "otra vez{Enter}");
  expect(puente.enviar.mock.calls[0]).toEqual([30, expect.objectContaining({ texto: "otra vez", ia: "Codex" })]);
});

test("RF-126: rf_126_se_corrige_el_trabajo_y_sigue_la_que_dice_la_regla", async () => {
  const { usuario, puente } = await enHilo();
  puente.ensayarReparto.mockResolvedValueOnce({ tipo: "Trabaja", dato: { ia: "Codex", modelo: "astra", esfuerzo: null, regla: "Diseño a Codex", releva: null } });
  await usuario.click(boton(c.etiqueta));
  await usuario.click(opcion(textos.tareas.Diseno));
  await waitFor(() => expect(screen.getByText(`${c.cuenta(textos.tareas.Diseno)} ${c.sigue("Codex", "Astra")}`)).toBeTruthy());
  await usuario.type(screen.getByRole("textbox", { name: textos.caja.etiqueta }), "así{Enter}");
  expect(puente.enviar.mock.calls[0]![1]).toMatchObject({ ia: "Codex", modelo: "astra", tarea: "Diseno" });
});

test("RF-126: rf_126_corregir_dos_veces_no_deja_dos_reglas", () => {
  const una = conSiempre([regla(1)], "Depurar", "Codex");
  const dos = conSiempre(una, "Depurar", "Claude");
  expect(dos.map((r) => r.texto)).toEqual([c.regla(textos.tareas.Depurar, "Claude"), "Regla 1"]);
  expect(dos[0]!.usa.map((u) => u.ia)).toEqual(["Claude", "Codex"]);
  expect(new Set(dos.map((r) => r.id)).size).toBe(2);
});

test("RF-126: rf_126_en_el_chat_principal_no_hay_nada_que_corregir", async () => {
  await abrir({ eventos: hecho });
  await screen.findByText("Ya");
  expect(screen.queryByRole("button", { name: c.etiqueta })).toBeNull();
});

test("RF-129: rf_129_al_abrir_se_propone_cuanto_pide_y_viaja_con_el_mensaje", async () => {
  const { usuario, puente } = await abrir({}, "nuevo");
  const cuanto = () => boton(new RegExp(`^${textos.balance.cuanto}`));
  await llenarHilo(" ", "Total");
  await cambiarQuien();
  await usuario.type(screen.getByRole("textbox", { name: n.objetivo }), "Arregla el total");
  expect(cuanto().textContent).toContain(textos.balance.normal);
  await usuario.type(screen.getByRole("textbox", { name: n.objetivo }), " de los pagos");
  expect(cuanto().textContent).toContain(textos.balance.niveles.Alto.nombre);
  await waitFor(() => expect(puente.ensayarReparto).toHaveBeenLastCalledWith(1, "Depurar", "Alto"));
  // Lo que elige la persona gana a lo que se propuso.
  await usuario.click(cuanto());
  await usuario.click(opcion(new RegExp(`^${textos.balance.niveles.Ligero.nombre}`)));
  await usuario.click(boton(n.empezar));
  expect(puente.abrirHilo.mock.calls[0]![1].envio).toMatchObject({ ia: null, tarea: "Depurar", nivel: "Ligero" });
});
