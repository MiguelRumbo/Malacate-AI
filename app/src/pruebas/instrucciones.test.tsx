import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { ArchivoDeIa, DelProyecto, Lector, Propuesta, QueDice } from "../contratos";
import { textos } from "../textos/es";
import { doble, motor, proyecto } from "./doble";
import { delMenu } from "./manos";

const t = textos.instrucciones;
const lector = (mas: Partial<Lector> = {}): Lector => ({ ia: "Claude", carga: "Sola", solas: 0, abiertas: 0, entregadas: 0, ultima: null, ...mas });
const archivo = (mas: Partial<ArchivoDeIa> = {}): ArchivoDeIa => ({ repositorio: "/p/Uno", ruta: "CLAUDE.md", clase: "Instrucciones", bytes: 10, estado: "Nuevo", lectores: [lector()], ...mas });
const propuesta = (id: number, que: QueDice, mas: Partial<Propuesta> = {}): Propuesta => ({ id, proyecto: 1, repositorio: "/p/Uno", archivo: "CLAUDE.md", que, cita: "- cita", encendida: false, vieja: false, ...mas });
const trae = (mas: Partial<DelProyecto> = {}): DelProyecto => ({ manda: "Archivos", archivos: [archivo()], propuestas: [], por_interpretar: ["CLAUDE.md"], tokens: 1200, dijo_no: false, en_marcha: null, ...mas });

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: [proyecto(1, "Uno")], motores: [motor()], archivosDeIa: trae(), ...datos });
  render(<App puente={todo.puente} vista="contexto" />);
  await screen.findByRole("heading", { name: textos.contextoDelProyecto.dato });
  return { usuario, ...todo };
}

test("RF-86: rf_86_avisa_del_gasto_y_no_gasta_sin_un_si", async () => {
  const { usuario, puente } = await abrir();
  expect(await screen.findByText(t.gasto(1200))).toBeTruthy();
  expect(screen.getByText(t.promesa)).toBeTruthy();
  // Se nota desde cualquier parte del proyecto.
  expect(screen.getByRole("button", { name: new RegExp(`^${textos.pestanas.contexto}.*${t.hay}`) })).toBeTruthy();
  expect(puente.interpretarArchivos).not.toHaveBeenCalled();
  puente.archivosDeIa.mockResolvedValue(trae({ dijo_no: true }));
  await usuario.click(screen.getByRole("button", { name: t.no }));
  expect(puente.noInterpretar).toHaveBeenCalledWith(1, true);
  await waitFor(() => expect(screen.queryByText(t.promesa)).toBeNull());
  expect(puente.interpretarArchivos).not.toHaveBeenCalled();
  puente.archivosDeIa.mockResolvedValue(trae());
  await delMenu(t.siempreSi);
  await usuario.click(await screen.findByRole("button", { name: t.si }));
  expect(puente.interpretarArchivos).toHaveBeenCalledWith(1, "Claude");
});

test("RF-86: rf_86_mientras_lee_se_puede_detener_y_un_fallo_se_dice", async () => {
  const { usuario, puente } = await abrir();
  await screen.findByRole("button", { name: t.si });
  let falla = (_: unknown) => {};
  puente.interpretarArchivos.mockImplementationOnce(() => new Promise((_, no) => (falla = no)));
  puente.archivosDeIa.mockResolvedValue(trae({ en_marcha: "Claude" }));
  await usuario.click(screen.getByRole("button", { name: t.si }));
  expect(await screen.findByText(t.leyendo("Claude"))).toBeTruthy();
  await usuario.click(screen.getByRole("button", { name: t.detener }));
  expect(puente.detenerInterpretar).toHaveBeenCalledWith(1);
  puente.archivosDeIa.mockResolvedValue(trae());
  falla({ tipo: "Detenida" });
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.Detenida);
  expect(await screen.findByRole("button", { name: t.si })).toBeTruthy();
});

test("RF-86: rf_86_cada_cosa_se_enciende_aparte_y_dice_si_detiene_de_verdad", async () => {
  const propuestas = [
    propuesta(1, { tipo: "Instruccion", dato: { texto: "En español" } }),
    propuesta(2, { tipo: "Instruccion", dato: { texto: "Frases cortas" } }, { encendida: true, vieja: true }),
    propuesta(3, { tipo: "Bloqueo", dato: { texto: "No publiques", freno: "npm publish" } }),
    propuesta(4, { tipo: "Bloqueo", dato: { texto: "Cuida los precios", freno: null } }),
    propuesta(5, { tipo: "Permiso", dato: { comando: "npm run a" } }),
    propuesta(6, { tipo: "Permiso", dato: { comando: "npm run b" } }),
    propuesta(7, { tipo: "Agente", dato: { nombre: "Traduce", figura: "gota", instrucciones: "Al inglés", tarea: "Implementar", modo: "Auto", ia: null } }),
  ];
  const { usuario, puente } = await abrir({ archivosDeIa: trae({ propuestas, por_interpretar: [] }) });
  const ver = async (nombre: string) => usuario.click(await screen.findByRole("button", { name: new RegExp(`^${nombre}`) }));
  /** Cada una se abre y se enciende en su detalle. */
  const interruptor = async (nombre: string) => {
    await ver(nombre);
    return screen.findByRole("switch", { name: nombre });
  };
  await interruptor("En español");
  expect(screen.queryByRole("button", { name: t.si })).toBeNull();
  await ver("No publiques");
  expect(screen.getByText(t.conFreno("npm publish"))).toBeTruthy();
  await ver("Cuida los precios");
  expect(screen.getByText(t.soloTexto)).toBeTruthy();
  await ver("Frases cortas");
  expect(screen.getByText(t.vieja)).toBeTruthy();
  await usuario.click(await interruptor("npm run a"));
  expect(puente.encenderPropuesta).toHaveBeenLastCalledWith(5, true);
  await usuario.click(await interruptor("Frases cortas"));
  expect(puente.encenderPropuesta).toHaveBeenLastCalledWith(2, false);
  const leidos = puente.agentes.mock.calls.length;
  await usuario.click(await interruptor("Traduce"));
  await waitFor(() => expect(puente.agentes.mock.calls.length).toBeGreaterThan(leidos));
  // Los permisos y los agentes no se encienden en montón. Una que falla no deja a la otra sin encender.
  puente.encenderPropuesta.mockClear();
  puente.encenderPropuesta.mockRejectedValueOnce({ tipo: "MuyLargo" });
  await usuario.click(screen.getByRole("button", { name: textos.contextoDelProyecto.grupos.reglas(7) }));
  await usuario.click(screen.getByRole("button", { name: t.todas(3) }));
  expect(puente.encenderPropuesta.mock.calls).toEqual([[1, true], [3, true], [4, true]]);
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.MuyLargo);
});

test("RF-87: rf_87_lo_que_no_se_sabe_no_es_cero", async () => {
  const lectores = [lector({ solas: 3, abiertas: 1, ultima: 5 }), lector({ ia: "Codex", carga: "No", entregadas: 2, ultima: 5 }), lector({ ia: "Antigravity", solas: null })];
  await abrir({ archivosDeIa: trae({ archivos: [archivo({ lectores }), archivo({ ruta: "codex.md", lectores: [lector({ carga: "No" }), lector({ ia: "Codex", carga: "No" }), lector({ ia: "Antigravity", carga: "No", solas: null })] })] }) });
  await delMenu(t.titulo);
  const de = (archivo: string) => within(screen.getByRole("region", { name: archivo })).getAllByRole("listitem").map((c) => c.textContent);
  const [claude, codex, antigravity] = de("CLAUDE.md");
  expect(claude).toContain(`${t.solas(3)}. ${t.abiertas(1)}`);
  expect(codex).toContain(t.carga.No + t.entregadas(2));
  expect(antigravity).toContain(t.carga.Sola + t.noInforma);
  for (const fila of de("codex.md")) expect(fila).toContain(t.carga.No + t.nunca);
});

test("RF-86: rf_86_al_agregar_un_proyecto_con_archivos_se_ensenan", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ motores: [motor()], archivosDeIa: trae() });
  puente.elegirCarpeta.mockResolvedValue("/p/Uno");
  render(<App puente={puente} agregando />);
  await usuario.click(await screen.findByRole("button", { name: textos.proyectos.elegirCarpeta }));
  await usuario.click(screen.getByRole("button", { name: textos.proyectos.confio }));
  // Se nota en Contexto; ahí se pregunta.
  await usuario.click(await screen.findByRole("button", { name: new RegExp(`^${textos.pestanas.contexto}.*${t.hay}`) }));
  expect(await screen.findByRole("button", { name: t.si })).toBeTruthy();
  expect(puente.interpretarArchivos).not.toHaveBeenCalled();
});

test("RF-121: rf_121_se_ve_quien_la_lee_aunque_este_apagada_y_se_puede_cambiar", async () => {
  const lectores = [lector(), lector({ ia: "Codex", carga: "No" })];
  const apagada = propuesta(1, { tipo: "Instruccion", dato: { texto: "Responde en inglés" } });
  const encendida = propuesta(2, { tipo: "Instruccion", dato: { texto: "Usa pnpm" } }, { encendida: true });
  const suyo = { archivos: [archivo({ lectores })], propuestas: [apagada, encendida], por_interpretar: [] };
  const { usuario, puente } = await abrir({ archivosDeIa: trae(suyo) });
  expect(await screen.findByText(t.igualLaLee("Claude", "CLAUDE.md"))).toBeTruthy();
  expect(screen.getAllByText(/^Apagada, pero/)).toHaveLength(1);
  await delMenu(t.manda);
  const mando = within(await screen.findByRole("region", { name: t.manda }));
  expect(mando.getByRole<HTMLInputElement>("radio", { name: new RegExp(t.mandan.Archivos.titulo) }).checked).toBe(true);

  // Ya nadie carga el archivo: apagada es apagada.
  const sinCargar = lectores.map((l) => ({ ...l, carga: "No" as const }));
  puente.archivosDeIa.mockResolvedValue(trae({ ...suyo, manda: "Encendido", archivos: [archivo({ lectores: sinCargar })], propuestas: [apagada, { ...encendida, encendida: false }] }));
  await usuario.click(mando.getByRole("radio", { name: new RegExp(t.mandan.Encendido.titulo) }));
  expect(puente.mandarArchivos).toHaveBeenCalledWith(1, "Encendido");
  expect(await screen.findByText(t.nadaEncendido)).toBeTruthy();
  await usuario.click(screen.getByRole("button", { name: /^Responde en inglés/ }));
  expect(screen.queryByText(/^Apagada, pero/)).toBeNull();
});
