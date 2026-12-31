import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Conector, ConectorDeCuenta, EnTuEquipo, Ia, Solicitud } from "../contratos";
import { textos } from "../textos/es";
import { doble, motor, proyecto } from "./doble";

const t = textos.integraciones;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const conector = (cambio: Partial<Conector> = {}): Conector => ({
  id: 8,
  ficha: { nombre: "Tienda", para_que: "Issues", programa: "npx", argumentos: ["-y", "servidor github"], variables: ["GITHUB_TOKEN"] },
  estado: { tipo: "Listo" },
  herramientas: [{ nombre: "buscar", detalle: "Busca issues" }],
  ias: ["Claude"],
  ...cambio,
});
const LAS_TRES: Ia[] = ["Claude", "Codex", "Antigravity"];

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const base = proyecto(1, "Uno");
  const todo = doble({ proyectos: [{ ...base, reglas: { ...base.reglas, ias: LAS_TRES } }], motores: [motor()], entorno: { repositorio: null, carpeta: "/p/Uno", git: null, instalar: null }, ...datos });
  render(<App puente={todo.puente} />);
  // Está en la barra, siempre a la vista.
  await usuario.click(await screen.findByRole("button", { name: textos.equipo.integraciones }));
  await screen.findByRole("heading", { name: t.titulo });
  return { usuario, ...todo };
}

test("RF-50: rf_50_se_elige_que_ias_usan_cada_cosa", async () => {
  const skill = { id: 3, nombre: "Recibos", detalle: "Con IVA", programas: true, ias: LAS_TRES };
  const { usuario, puente } = await abrir({ conectores: [conector()], skills: [skill] });
  const nudo = await screen.findByRole("button", { name: t.usa("Codex", "Tienda", t.sinUsar) });
  expect(nudo.getAttribute("aria-pressed")).toBe("false");
  await usuario.click(nudo);
  expect(puente.repartirCapacidad).toHaveBeenLastCalledWith(1, { tipo: "Conector", dato: 8 }, ["Claude", "Codex"]);
  await usuario.click(boton(t.usa("Codex", "Recibos", t.lista)));
  expect(puente.repartirCapacidad).toHaveBeenLastCalledWith(1, { tipo: "Skill", dato: 3 }, ["Claude", "Antigravity"]);
  await usuario.click(boton(/^Recibos/));
  expect(within(screen.getByRole("complementary", { name: "Recibos" })).getByText(t.conProgramas)).toBeTruthy();
});

test("RF-50: rf_50_se_ve_lo_que_abre_antes_de_encender", async () => {
  const { usuario, puente } = await abrir({ conectores: [conector({ estado: { tipo: "Apagado" }, herramientas: [] })] });
  await screen.findByRole("button", { name: t.usa("Claude", "Tienda", t.falta) });
  await usuario.click(boton(/^Tienda/));
  const detalle = screen.getByRole("complementary", { name: "Tienda" });
  // Un argumento con espacio no parece dos.
  expect(detalle.querySelector("pre")!.textContent).toBe("npx\n  -y\n  servidor github");
  expect(within(detalle).getByText("GITHUB_TOKEN")).toBeTruthy();
  await usuario.click(boton(t.encender));
  expect(puente.encenderConector).not.toHaveBeenCalled();
  expect(document.activeElement).toBe(boton(t.todaviaNo));
  puente.encenderConector.mockRejectedValueOnce({ tipo: "Cambio" });
  await usuario.click(boton(t.siEncender));
  expect(puente.encenderConector).toHaveBeenCalledWith(1, 8, conector().ficha);
  expect((await within(detalle).findByRole("alert")).textContent).toBe(t.errores.Cambio);
});

test("RF-50: rf_50_lo_que_falta_se_dice_con_palabras", async () => {
  const sinClave = conector({ estado: { tipo: "FaltanVariables", dato: ["GITHUB_TOKEN"] } });
  const roto = conector({ id: 9, ficha: { ...conector().ficha, nombre: "Pagos", variables: [] }, estado: { tipo: "NoAbrio", dato: "No encontré ese programa" } });
  const { usuario, puente } = await abrir({ conectores: [sinClave, roto] });
  await usuario.click(await screen.findByRole("button", { name: /^Tienda/ }));
  expect(screen.getByText(t.noEsta) && screen.getByText(t.comoPoner)).toBeTruthy();
  await usuario.click(boton(/^Pagos/));
  expect(screen.getByRole("alert").textContent).toContain("No encontré ese programa");
  await usuario.click(boton(t.quitar));
  expect(document.activeElement).toBe(boton(t.conservar));
  await usuario.click(boton(t.siQuitar));
  expect(puente.quitarCapacidad).toHaveBeenCalledWith({ tipo: "Conector", dato: 9 });
});

test("RF-50: rf_50_se_agrega_uno_y_un_error_no_borra_lo_escrito", async () => {
  const { usuario, puente } = await abrir();
  const region = within(screen.getByRole("region", { name: t.titulo }));
  await usuario.click(region.getByRole("button", { name: new RegExp(t.agregar) }));
  await usuario.click(await screen.findByText(t.conector));
  await usuario.type(screen.getByLabelText(t.nombre), "GitHub");
  await usuario.type(screen.getByLabelText(new RegExp(`^${t.programa}`)), "npx");
  await usuario.type(screen.getByLabelText(t.argumentos), "-y{enter}{enter}servidor");
  await usuario.type(screen.getByLabelText(new RegExp(`^${t.variables}`)), "LLAVE=1");
  puente.crearConector.mockRejectedValueOnce({ tipo: "VariableInvalida", dato: "LLAVE" });
  await usuario.click(boton(t.guardar));
  expect((await screen.findByRole("alert")).textContent).toBe(t.variableInvalida("LLAVE"));
  expect(screen.getByLabelText<HTMLInputElement>(t.nombre).value).toBe("GitHub");
  puente.conectores.mockResolvedValue([conector({ id: 80, estado: { tipo: "Apagado" } })]);
  await usuario.click(boton(t.guardar));
  expect(puente.crearConector).toHaveBeenLastCalledWith(1, { nombre: "GitHub", para_que: "", programa: "npx", argumentos: ["-y", "servidor"], variables: ["LLAVE=1"] }, LAS_TRES);
  // Al guardarlo se ve lo que falta aprobar.
  await screen.findByRole("button", { name: t.encender });
});

const suyo = (cambio: Partial<EnTuEquipo> = {}): EnTuEquipo => ({ ia: "Claude", clase: "Skill", nombre: "metodo:revisar", detalle: "Revisa un cambio", plugin: "metodo@dev", llega: "Sola", ficha: null, cuenta: false, ...cambio });

test("RF-119: rf_119_ensena_lo_que_ya_trae_cada_ia_y_de_donde", async () => {
  const enTuEquipo = [
    suyo({ clase: "Conector", nombre: "github", detalle: "", plugin: null, llega: "PorConfigurar", ficha: { ...conector().ficha, nombre: "github" } }),
    suyo({ clase: "Conector", nombre: "remoto", detalle: "", plugin: null, llega: "PorConfigurar" }),
    suyo(),
    suyo({ clase: "Agente", nombre: "metodo:lector", detalle: "Lee código" }),
    suyo({ nombre: "viejo:copiar", plugin: "viejo@dev", llega: "Apagada" }),
    suyo({ ia: "Codex", llega: "Dada" }),
  ];
  const { usuario, puente } = await abrir({ enTuEquipo });
  // Sin pedirlo: se lee al entrar.
  await usuario.click(await screen.findByRole("button", { name: /^Claude ?En este equipo: 1 skill, 1 agente y 2 conectores/ }));
  const panel = within(await screen.findByRole("complementary", { name: t.trae("Claude") }));
  expect(panel.getByText(`1 skill y 1 agente · ${t.llega.Sola}`)).toBeTruthy();
  expect(panel.getByText(`1 skill · ${t.llega.Apagada("Claude")}`)).toBeTruthy();
  expect(panel.getByText(t.soloNombre)).toBeTruthy();
  await usuario.click(panel.getByText("metodo"));
  await usuario.click(panel.getByRole("button", { name: `${t.traer}: metodo:lector` }));
  expect(puente.traerAgente).toHaveBeenCalledWith(1, "Claude", "metodo:lector");
  expect(await panel.findByText(t.yaEsta)).toBeTruthy();
  await usuario.click(panel.getByRole("button", { name: `${t.traer}: metodo:revisar` }));
  expect(puente.sumarHallada).toHaveBeenCalledWith(1, "Claude", "metodo:revisar", LAS_TRES);
  await waitFor(() => expect(panel.queryByRole("status")).toBeNull());
  await usuario.click(panel.getByRole("button", { name: `${t.configurar}: github` }));
  expect(screen.getByLabelText<HTMLInputElement>(t.nombre).value).toBe("github");

  await usuario.click(screen.getByRole("button", { name: /^Codex ?En este equipo: 1 skill/ }));
  expect(within(screen.getByRole("complementary", { name: t.trae("Codex") })).getByText(`1 skill · ${t.llega.Dada}`)).toBeTruthy();
});

test("RF-119: rf_119_se_busca_entre_muchas", async () => {
  const muchas = Array.from({ length: 12 }, (_, n) => suyo({ nombre: `metodo:s${n}`, detalle: n === 7 ? "Escribe la documentación" : "Otra" }));
  const { usuario } = await abrir({ enTuEquipo: muchas });
  await usuario.click(await screen.findByRole("button", { name: /^Claude ?En este equipo: 12 skills/ }));
  const panel = within(screen.getByRole("complementary", { name: t.trae("Claude") }));
  await usuario.type(panel.getByRole("searchbox"), "documentacion");
  expect(panel.getAllByRole("listitem").map((l) => l.querySelector("strong")!.textContent)).toEqual(["s7"]);
  await usuario.type(panel.getByRole("searchbox"), "zz");
  expect(panel.getByText(t.sinCoincidencias)).toBeTruthy();
});

const deCuenta = (cambio: Partial<ConectorDeCuenta> = {}): ConectorDeCuenta => ({ ia: "Codex", id: "a", nombre: "Notas", listo: true, usa: false, ...cambio });

test("RF-122: rf_122_los_de_la_cuenta_se_encienden_uno_por_uno", async () => {
  const { usuario, puente } = await abrir({ deCuenta: [deCuenta(), deCuenta({ id: "b", nombre: "Correo", listo: false })] });
  await usuario.click(await screen.findByRole("button", { name: /^Codex.*En tu cuenta de ChatGPT: 2 conectores/ }));
  const notas = await screen.findByRole("switch", { name: t.usarDeCuenta("Notas") });
  expect(notas.getAttribute("aria-checked")).toBe("false");
  // Al que le falta algo no se puede encender.
  expect(screen.getByRole<HTMLButtonElement>("switch", { name: t.usarDeCuenta("Correo") }).disabled).toBe(true);
  await usuario.click(notas);
  expect(puente.usarDeCuenta).toHaveBeenCalledWith(1, "Codex", "a", true);
});

test("RF-133: rf_133_al_entrar_se_pregunta_solo_a_las_cuentas_y_no_en_cada_visita", async () => {
  const { usuario, puente } = await abrir();
  await waitFor(() => expect(puente.buscarDeCuenta).toHaveBeenCalledTimes(1));
  // Lo que sus programas acaban de bajar se vuelve a leer.
  puente.enTuEquipo.mockResolvedValue([suyo({ nombre: "actas", plugin: null, cuenta: true })]);
  puente.deCuenta.mockResolvedValue([deCuenta({ ia: "Claude" })]);
  await usuario.click(boton(t.revisar));
  await usuario.click(await screen.findByRole("button", { name: /^Claude.*En tu cuenta de Claude: 1 skill y 1 conector/ }));
  const panel = within(screen.getByRole("complementary", { name: t.trae("Claude") }));
  expect(panel.getByRole("switch", { name: t.usarDeCuenta("Notas") })).toBeTruthy();
  expect(panel.getByText(t.skillsDeCuenta("Claude"))).toBeTruthy();
  expect(panel.getByText("actas")).toBeTruthy();
  expect(puente.buscarDeCuenta).toHaveBeenCalledTimes(2);

  await usuario.click(boton(textos.pestanas.contexto));
  await usuario.click(boton(textos.equipo.integraciones));
  await screen.findByRole("button", { name: /^Claude.*1 skill y 1 conector/ });
  expect(puente.buscarDeCuenta).toHaveBeenCalledTimes(2);
});

test("RF-133: rf_133_dice_que_falta_en_cada_cuenta", async () => {
  const todo = doble({ proyectos: [proyecto(1, "Uno")], motores: [motor()] });
  todo.puente.buscarDeCuenta.mockResolvedValue([["Claude", "SinSesion"]]);
  const usuario = userEvent.setup();
  render(<App puente={todo.puente} />);
  await usuario.click(await screen.findByRole("button", { name: textos.equipo.integraciones }));
  await usuario.click(await screen.findByRole("button", { name: new RegExp(`^Claude.*${t.faltan.SinSesion}`) }));
  expect((await screen.findByRole("alert")).textContent).toBe(t.noSePudo.SinSesion("Claude"));
  // De ahí se llega al comando para entrar.
  await usuario.click(boton(textos.guiaCli.abrir));
  expect(await screen.findByText("claude auth login")).toBeTruthy();
  // Al volver con la sesión abierta, se pregunta otra vez sin pulsar nada.
  todo.puente.buscarDeCuenta.mockResolvedValue([]);
  await usuario.click(boton(textos.equipo.integraciones));
  await screen.findByRole("button", { name: new RegExp(`^Claude.*${t.cuentaVacia}`) });
});

test("RF-133: rf_133_salen_todas_las_ias_del_equipo_aunque_no_trabajen_en_el_proyecto", async () => {
  const base = proyecto(1, "Uno");
  const { usuario } = await abrir({
    proyectos: [{ ...base, reglas: { ...base.reglas, ias: ["Claude"] } }],
    motores: [motor(), { ...motor(), ia: "Codex" }, { ...motor(), ia: "OpenCode" }, { ...motor(), ia: "Copilot", version: null }],
    deCuenta: [deCuenta()],
  });
  const codex = await screen.findByRole("button", { name: /^Codex.*1 conector/ });
  expect(codex.textContent).toContain(t.noTrabaja);
  expect(boton(/^OpenCode.*equipo/).textContent).toContain(t.noDice.OpenCode);
  expect(screen.queryByRole("button", { name: /^GitHub Copilot|^Copilot/ })).toBeNull();
  await usuario.click(codex);
  // Se ve, y no se enciende para quien no trabaja aquí.
  expect(screen.getByRole<HTMLButtonElement>("switch", { name: t.usarDeCuenta("Notas") }).disabled).toBe(true);
  expect(screen.getByText(t.loQueNoSeVe.Codex!)).toBeTruthy();
});

test("RF-133: rf_133_salen_los_complementos_de_chatgpt_y_de_antigravity", async () => {
  const uno = (ia: Ia, id: string, cambio: Partial<EnTuEquipo> = {}) => suyo({ ia, clase: "Complemento", nombre: id.split("@")[0]!, detalle: "", plugin: id, ...cambio });
  const { usuario } = await abrir({
    enTuEquipo: [
      uno("Codex", "tablero@remoto", { cuenta: true, detalle: "Lleva los pendientes" }),
      suyo({ ia: "Codex", nombre: "tablero:ordenar", plugin: "tablero@remoto", cuenta: true, llega: "Dada" }),
      uno("Codex", "facturas@remoto", { cuenta: true, llega: "NoLlega" }),
      uno("Codex", "correo@remoto", { cuenta: true }),
      uno("Antigravity", "calendario@antigravity"),
      suyo({ ia: "Antigravity", nombre: "calendario:citas", plugin: "calendario@antigravity" }),
    ],
    motores: [motor(), { ...motor(), ia: "Codex" }, { ...motor(), ia: "Antigravity" }],
  });
  await usuario.click(await screen.findByRole("button", { name: /^Codex.*En tu cuenta de ChatGPT: 3 complementos y 1 skill/ }));
  const codex = within(screen.getByRole("complementary", { name: t.trae("Codex") }));
  expect(codex.getByText("Lleva los pendientes")).toBeTruthy();
  expect(codex.getByText(t.porBajar("Codex"))).toBeTruthy();
  expect(codex.getByText(t.sinPartes)).toBeTruthy();
  // El complemento es el título de su grupo, no una fila más.
  expect(codex.getAllByText("tablero")).toHaveLength(1);
  await usuario.click(boton(/^Antigravity.*En este equipo: 1 complemento y 1 skill/));
  const antigravity = within(screen.getByRole("complementary", { name: t.trae("Antigravity") }));
  expect(antigravity.getByText("calendario")).toBeTruthy();
  expect(antigravity.getByText(t.noDice.Antigravity!)).toBeTruthy();
});

test("RF-133: rf_133_con_todo_apagado_no_pregunta", async () => {
  const ajustes = { ...(await doble().puente.ajustes()), capacidades: false };
  const { puente } = await abrir({ ajustes });
  await screen.findByText(t.apagadas);
  expect(boton(/^Claude/).textContent).toContain(t.sinRevisar);
  expect(puente.buscarDeCuenta).not.toHaveBeenCalled();
});

test("RF-50: rf_50_el_permiso_ensena_lo_que_se_manda", async () => {
  const pide: Solicitud = { id: 5, hilo: 1, accion: { tipo: "Conector", dato: { conector: "GitHub", herramienta: "crear_issue", datos: '{"titulo":"Hola\\u202e"}' } }, motivo: "Un conector", creada: 0, recordable: true, programas: [] };
  const { puente } = doble({ proyectos: [proyecto(1, "Uno")], motores: [motor()], pendientes: [pide] });
  const { container } = render(<App puente={puente} />);
  await screen.findByRole("heading", { name: textos.permiso.titulos.Conector });
  const dicho = container.querySelector(".grana pre")!.textContent!;
  expect(dicho).toContain("GitHub: crear_issue");
  expect(dicho).toContain("u202e");
  await userEvent.click(boton(textos.permiso.siempre.Conector.nombre));
  expect(puente.permitirSiempre).toHaveBeenCalledWith(5);
});

test("RF-50: rf_50_un_conector_de_internet_no_pide_argumentos_y_dice_a_donde_va", async () => {
  const web = { ...conector().ficha, programa: "https://ejemplo.test/mcp", argumentos: [], variables: ["UNA_LLAVE"] };
  const { usuario, puente } = await abrir({ conectores: [conector({ ficha: web, estado: { tipo: "Apagado" }, herramientas: [] })] });
  await usuario.click(await screen.findByRole("button", { name: /^Tienda/ }));
  await usuario.click(boton(t.encender));
  expect(screen.getByRole("group", { name: t.aprobarWeb })).toBeTruthy();
  expect(screen.getByText(t.conecta)).toBeTruthy();
  await usuario.click(boton(t.siConectar));
  expect(puente.encenderConector).toHaveBeenCalledWith(1, 8, web);
  await usuario.click(await screen.findByRole("button", { name: t.todaviaNo }));

  await usuario.click(boton(t.cambiar));
  expect(screen.queryByRole("textbox", { name: t.argumentos })).toBeNull();
  await usuario.clear(screen.getByRole("textbox", { name: new RegExp(t.programa) }));
  expect(screen.getByRole("textbox", { name: t.argumentos })).toBeTruthy();
});

test("RF-50: rf_50_el_de_blender_llena_la_ficha_y_no_la_guarda", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(within(screen.getByRole("region", { name: t.titulo })).getByRole("button", { name: new RegExp(t.agregar) }));
  await usuario.click(await screen.findByText(t.conector));
  await usuario.click(boton(t.deBlender));
  expect(screen.getByDisplayValue("uvx")).toBeTruthy();
  expect(screen.getByDisplayValue("mcp-for-blender@2.7.0")).toBeTruthy();
  expect(puente.crearConector).not.toHaveBeenCalled();
});
