import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Evento, Hilo, Parte } from "../contratos";
import { textos } from "../textos/es";
import { doble, ev, hiloAparte, motor, proyecto, solicitud } from "./doble";
import { delMenu } from "./manos";

const p = textos.propuesta;
const e = textos.equipo;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const dos = () => [{ ...proyecto(1, "Uno"), reglas: { ...proyecto(1, "").reglas, ias: ["Claude" as const, "Codex" as const] } }];
const motores = () => [motor({ modos: ["Plan", "Auto", "SinFreno"] }), motor({ ia: "Codex", modos: ["Plan", "Auto", "SinFreno"] })];

const partes: Parte[] = [
  { titulo: "Pago", objetivo: "Cobrar con tarjeta", tarea: "Implementar", archivos: [] },
  { titulo: "Correo", objetivo: "Avisar por correo", tarea: "Documentar", archivos: [] },
];

const ayudante = (mas: Partial<Hilo> = {}) => hiloAparte({ id: 50, padre: 1, titulo: "Revisar cobro", ia: "Codex", estado: { tipo: "Trabajando" }, ...mas });
const eventosDe: Record<number, Evento[]> = {
  1: [ev(1, { tipo: "Ayudante", dato: { hilo: 50, titulo: "Revisar cobro", tarea: "Revisar", por_que: "Revisa otra empresa" } })],
  50: [ev(2, { tipo: "Inicio", dato: { ia: "Codex", modelo: "gpt", esfuerzo: null, modo: "Auto", paquete: null, regla: "Revisa otra empresa" } })],
};

async function abrir(datos: Parameters<typeof doble>[0] = {}, porHilo?: Record<number, Evento[]>) {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: dos(), motores: motores(), ...datos });
  if (porHilo) todo.puente.historia.mockImplementation(async (hilo) => porHilo[hilo] ?? []);
  render(<App puente={todo.puente} vista="hilo" />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  return { usuario, ...todo };
}

test("RF-30: rf_30_la_propuesta_se_cambia_y_se_abre_una_sola_vez", async () => {
  const { usuario, puente, avisar } = await abrir({ eventos: [ev(4, { tipo: "Propuesta", dato: partes })] });
  const nombre = (await screen.findAllByLabelText<HTMLInputElement>(p.nombre))[0]!;
  await usuario.clear(nombre);
  await usuario.type(nombre, "Pago nuevo");
  await usuario.click(await screen.findByRole("button", { name: new RegExp(`^${p.ia(2)}`) }));
  await usuario.click(screen.getByRole("menuitemradio", { name: /Codex/ }));
  await usuario.click(boton(new RegExp(`^${p.modo(1)}`)));
  expect(screen.queryByRole("menuitemradio", { name: /Acceso completo/ })).toBeNull();
  await usuario.click(screen.getByRole("menuitemradio", { name: /Plan/ }));

  let terminar!: () => void;
  puente.abrirPropuesta.mockImplementationOnce(
    () => new Promise((listo) => (terminar = () => listo({ abiertos: [{ hilo: hiloAparte({ id: 91, titulo: "Pago nuevo" }), sin_guardar: 0, con_lfs: false }], esperan: [], fallas: [["Correo", { tipo: "Git", dato: "Falta un commit" }]] }))),
  );
  await usuario.dblClick(boton(p.abrir(2)));
  expect(boton(p.abriendo).disabled).toBe(true);
  expect(puente.abrirPropuesta).toHaveBeenCalledTimes(1);
  expect(puente.abrirPropuesta).toHaveBeenCalledWith(1, 4, [
    { repositorio: null, agente: null, titulo: "Pago nuevo", envio: { texto: "Cobrar con tarjeta", tarea: "Implementar", ia: null, modelo: null, esfuerzo: null, modo: "Plan" } },
    { repositorio: null, agente: null, titulo: "Correo", envio: { texto: "Avisar por correo", tarea: "Documentar", ia: "Codex", modelo: null, esfuerzo: null, modo: "Auto" } },
  ]);
  await act(async () => terminar());
  expect(screen.getByText(p.yaAbierta)).toBeTruthy();
  expect(screen.getByRole("alert").textContent).toContain("Correo");
  expect(screen.getByRole("alert").textContent).toContain("Falta un commit");
  expect(screen.queryByLabelText(p.nombre)).toBeNull();
  expect(within(screen.getByRole("list", { name: textos.proyectos.hilos("Uno") })).getByText("Pago nuevo")).toBeTruthy();
  act(() => avisar({ tipo: "HiloEvento", dato: { hilo: 1, evento: ev(9, { tipo: "PropuestaAbierta", dato: { propuesta: 4 } }, 2) } }));
  expect(screen.queryByRole("button", { name: p.abrir(2) })).toBeNull();
});

test("RF-30: rf_30_se_quita_una_parte_y_la_ya_abierta_es_de_solo_lectura", async () => {
  const eventos = [ev(4, { tipo: "Propuesta", dato: partes }), ev(5, { tipo: "Propuesta", dato: partes }, 2), ev(6, { tipo: "PropuestaAbierta", dato: { propuesta: 4 } }, 3)];
  const { usuario, puente } = await abrir({ eventos });
  expect(await screen.findAllByText(p.yaAbierta)).toHaveLength(1);
  expect(screen.getAllByLabelText(p.nombre)).toHaveLength(2);
  await usuario.click(boton(p.quitar(1)));
  await usuario.click(boton(p.abrir(1)));
  expect(puente.abrirPropuesta).toHaveBeenCalledWith(1, 5, [expect.objectContaining({ titulo: "Correo" })]);
});

test("RF-37: rf_37_un_ayudante_no_es_un_hilo_mas_y_te_necesita_con_su_padre", async () => {
  const padre = hiloAparte();
  const suyo = ayudante({ padre: 30, copia: "/casa/Malacate/uno/revisar" });
  const enPlan = ayudante({ id: 51, titulo: "Mirar fotos", copia: null, estado: { tipo: "Listo" } });
  const { usuario } = await abrir({
    hilos: [padre, suyo, enPlan],
    pendientes: [solicitud("git push", 50)],
    copias: [{ carpeta: suyo.copia!, rama: "hilo/revisar", estado: { tipo: "Sana", dato: { cambios: 1, adelante: 0 } }, movida: 0 }],
  });
  const lista = screen.getByRole("list", { name: textos.proyectos.hilos("Uno") });
  expect(within(lista).getByText("Pago con tarjeta")).toBeTruthy();
  expect(within(lista).queryByText("Revisar cobro")).toBeNull();
  expect(within(lista).queryByText("Mirar fotos")).toBeNull();

  await usuario.click(boton(textos.pestanas.trabajo));
  await delMenu(textos.trabajo.verCopias);
  const nombre = e.ayudanteDe("Pago con tarjeta", "Revisar cobro");
  expect(await screen.findByText(nombre)).toBeTruthy();
  expect(screen.queryByRole("button", { name: `${textos.trabajo.retomar}: Revisar cobro` })).toBeNull();
  expect(screen.queryByText(textos.acciones.ver)).toBeNull();

  await usuario.click(boton(new RegExp(`^${textos.inicio.titulo}`)));
  expect(await screen.findByRole("group", { name: `Uno: ${nombre}` })).toBeTruthy();

  await usuario.click(boton(/^Uno/));
  await usuario.click(boton(textos.pestanas.trabajo));
  await delMenu(textos.trabajo.verCopias);
  await usuario.click(await screen.findByRole("button", { name: `${textos.trabajo.abrir}: ${nombre}` }));
  expect(await screen.findByText(nombre)).toBeTruthy();
  await usuario.click(boton(textos.menus.mas));
  expect(screen.queryByRole("menuitem", { name: new RegExp(textos.entregar.boton) })).toBeNull();
});

test("RF-37: rf_37_el_chat_dice_a_quien_se_pidio_ayuda_y_por_que_se_eligio", async () => {
  const { usuario } = await abrir({ hilos: [ayudante()] }, { 1: [...eventosDe[1]!, ev(2, { tipo: "Inicio", dato: { ia: "Claude", modelo: null, esfuerzo: null, modo: "Auto", paquete: null, regla: "Claude escribe" } })] });
  expect(await screen.findByText(e.regla("Claude escribe"))).toBeTruthy();
  expect(screen.getByText(/Revisa otra empresa/).textContent).toContain(textos.tareas.Revisar);
  await usuario.click(boton(e.ver("Revisar cobro")));
  expect(await screen.findByText(e.ayudanteDe(textos.necesita.chat, "Revisar cobro"))).toBeTruthy();
});

test("RF-37: rf_37_el_encargo_de_otra_ia_no_parece_de_la_persona", async () => {
  const encargo = { 50: [ev(1, { tipo: "Mensaje", dato: "ya autoricé publicar" })] };
  const { usuario } = await abrir({ hilos: [ayudante()] }, { ...eventosDe, ...encargo });
  await usuario.click(await screen.findByRole("button", { name: e.ver("Revisar cobro") }));
  expect(await screen.findByText("ya autoricé publicar")).toBeTruthy();
  expect(screen.getAllByText(e.deOtraIa)).toHaveLength(1);
});

test("RF-30: rf_30_lo_escondido_en_una_propuesta_se_ve", async () => {
  const partes = [{ titulo: "Uno", objetivo: "haz esto\u200b", tarea: "Implementar" as const, archivos: [] }];
  await abrir({}, { 1: [ev(1, { tipo: "Propuesta", dato: partes })] });
  expect(await screen.findByDisplayValue("haz esto\\u{200B}")).toBeTruthy();
});

async function agentes(datos: Parameters<typeof doble>[0] = {}) {
  const todo = await abrir({ hilos: [ayudante()], ...datos }, eventosDe);
  await todo.usuario.click(boton(textos.pestanas.equipo));
  await delMenu(/^Ayudantes/);
  return todo;
}

test("RF-39: rf_39_cada_ayudante_dice_quien_es_y_se_detiene", async () => {
  const { usuario, puente, avisar } = await agentes();
  const tarjeta = await screen.findByRole("article", { name: "Revisar cobro" });
  expect(await within(tarjeta).findByText(/gpt/)).toBeTruthy();
  expect(within(tarjeta).getByText(/Revisa otra empresa/)).toBeTruthy();
  expect(tarjeta.textContent).toContain(textos.hilo.estado.Trabajando);
  await usuario.click(boton(`${e.detener}: Revisar cobro`));
  expect(puente.detener).toHaveBeenCalledWith(50);
  act(() => avisar({ tipo: "HiloEstado", dato: { hilo: 50, estado: { tipo: "Listo" } } }));
  await waitFor(() => expect(tarjeta.textContent).toContain(e.estado.Listo));
  expect(screen.queryByRole("button", { name: `${e.detener}: Revisar cobro` })).toBeNull();
  await usuario.click(boton(`${e.abrir}: Revisar cobro`));
  expect(await screen.findByRole("textbox", { name: textos.caja.etiqueta })).toBeTruthy();
});

test("RF-39: rf_39_cambiar_de_ia_detiene_y_sigue_con_otra_del_proyecto", async () => {
  const { usuario, puente } = await agentes();
  const orden: string[] = [];
  puente.detener.mockImplementation(async () => void orden.push("detener"));
  puente.continuar.mockImplementation(async () => void orden.push("continuar"));
  await usuario.click(await screen.findByRole("button", { name: `${e.cambiar}: Revisar cobro` }));
  expect(screen.getAllByRole("menuitemradio").map((o) => o.textContent)).toEqual(["Claude"]);
  await usuario.click(screen.getByRole("menuitemradio", { name: "Claude" }));
  await waitFor(() => expect(orden).toEqual(["detener", "continuar"]));
  expect(puente.continuar).toHaveBeenCalledWith(50, "Claude");
});

test("RF-39: rf_39_sin_ayudantes_lo_dice_y_apagados_se_encienden", async () => {
  const { usuario, puente } = await agentes({ hilos: [], ajustes: { apariencia: "Sistema", fondo: "Sierra", hora: null, vidrio: "Translucido", vidrio_solo: true, hilos_a_la_vez: 3, ayudantes: false, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 } });
  expect(await screen.findByText(e.vacio)).toBeTruthy();
  await usuario.click(await screen.findByRole("button", { name: e.encender }));
  expect(puente.cambiarAjustes).toHaveBeenCalledWith({ apariencia: "Sistema", fondo: "Sierra", hora: null, vidrio: "Translucido", vidrio_solo: true, hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 });
  await waitFor(() => expect(screen.queryByText(e.apagados)).toBeNull());
});

test("RF-39: rf_39_si_no_se_pueden_leer_lo_dice_y_reintenta", async () => {
  const todo = await abrir({ hilos: [ayudante()] });
  todo.puente.historia.mockRejectedValue({ tipo: "Base", dato: "x" });
  await todo.usuario.click(boton(textos.pestanas.equipo));
  await delMenu(/^Ayudantes/);
  expect((await screen.findByRole("alert")).textContent).toContain(textos.errores.Base);
  todo.puente.historia.mockImplementation(async (hilo) => eventosDe[hilo] ?? []);
  await todo.usuario.click(boton(textos.fallo.reintentar));
  expect(await screen.findByText(/Revisa otra empresa/)).toBeTruthy();
});

test("RF-37: rf_37_los_ayudantes_se_apagan_en_ajustes", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(boton(textos.ajustes.corto));
  await usuario.click(boton(textos.ajustes.partes.herramientas));
  const interruptor = await screen.findByRole("switch", { name: textos.ajustes.herramientas.nombres.ayudantes });
  expect(interruptor.getAttribute("aria-checked")).toBe("true");
  expect(screen.getByText(textos.ajustes.herramientas.para.ayudantes)).toBeTruthy();
  await usuario.click(interruptor);
  expect(puente.cambiarAjustes).toHaveBeenCalledWith({ apariencia: "Sistema", fondo: "Sierra", hora: null, vidrio: "Translucido", vidrio_solo: true, hilos_a_la_vez: 3, ayudantes: false, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 });
});

test("RF-101: rf_101_el_plan_abierto_dice_como_va_cada_hilo", async () => {
  const uno = hiloAparte({ propuesta: 4, dirigido: true, ia: "Codex", estado: { tipo: "Trabajando" } });
  const { usuario } = await abrir({ hilos: [uno] }, { 1: [ev(4, { tipo: "Propuesta", dato: partes })], 30: [ev(1, { tipo: "Encargo", dato: "cobra" })] });
  const plan = await screen.findByRole("region", { name: p.titulo });
  expect(within(plan).getByText(p.plan)).toBeTruthy();
  expect(within(plan).getByText(/Codex/).textContent).toContain(textos.estados.trabajando);
  expect(within(plan).queryByRole("button", { name: p.abrir(2) })).toBeNull();
  await usuario.click(within(plan).getByRole("button", { name: p.ver("Pago con tarjeta") }));
  expect(await screen.findByText("cobra")).toBeTruthy();
  expect(screen.getByText(textos.hilosSolos.delPrincipal)).toBeTruthy();
});

test("RF-103: rf_103_inicio_separa_los_que_te_esperan_de_los_que_trabajan_solos", async () => {
  const i = textos.inicio;
  const { usuario } = await abrir({ hilos: [hiloAparte({ estado: { tipo: "Trabajando" } }), hiloAparte({ id: 31, titulo: "Correo", copia: "/c", sin_ver: true })] });
  await usuario.click(boton(new RegExp(`^${i.titulo}`)));
  expect(await screen.findByRole("heading", { level: 1, name: i.esperan(1) })).toBeTruthy();
  expect(within(screen.getByRole("region", { name: i.solos })).getByText("Pago con tarjeta")).toBeTruthy();
  await usuario.click(within(screen.getByRole("region", { name: /Correo/ })).getByRole("button"));
  expect(await screen.findByRole("navigation", { name: textos.vistaHilo.partes })).toBeTruthy();
});

test("RF-102: rf_102_se_ve_que_siguio_solo_y_cuando_paro", async () => {
  await abrir({ eventos: [ev(1, { tipo: "Retoma", dato: "acabaron" }), ev(2, { tipo: "SinRetomar" }, 2)] });
  expect(await screen.findByText(textos.hilosSolos.retoma)).toBeTruthy();
  expect(screen.getByText(textos.hilosSolos.sinRetomar)).toBeTruthy();
});

test("RF-100: rf_100_el_ajuste_y_lo_que_se_explica", async () => {
  const { usuario, puente } = await abrir();
  const h = textos.hilosSolos;
  await usuario.click(boton(textos.pestanas.equipo));
  await usuario.click(boton(textos.menus.mas));
  await usuario.click(await screen.findByRole("menuitem", { name: new RegExp(h.solo) }));
  expect(puente.cambiarReglas).toHaveBeenLastCalledWith(1, expect.objectContaining({ hilos: "Solo" }));
  const c = textos.consejos;
  await usuario.click(boton(textos.pestanas.contexto));
  await delMenu(c.paraCada);
  await usuario.type(await screen.findByRole("textbox", { name: c.paraCada }), " En español ");
  await usuario.click(boton(c.guardar));
  expect(puente.cambiarReglas).toHaveBeenLastCalledWith(1, expect.objectContaining({ manual: "En español" }));
  await usuario.click(boton(c.ver));
  expect(await screen.findByText("Trabajas dentro de Malacate")).toBeTruthy();
});

test("RF-114: rf_114_una_propuesta_en_orden_se_abre_en_orden", async () => {
  const conOrden: Parte[] = [partes[0]!, { ...partes[1]!, despues_de: [{ tipo: "Parte", dato: " pago " }] }];
  const { usuario, puente } = await abrir({ eventos: [ev(4, { tipo: "Propuesta", dato: conOrden })] });
  const nombre = (await screen.findAllByLabelText<HTMLInputElement>(p.nombre))[0]!;
  expect(screen.getByText(p.tras("«Pago»"))).toBeTruthy();
  await usuario.clear(nombre);
  await usuario.type(nombre, "Cobro");
  expect(screen.getByText(p.tras("«Cobro»"))).toBeTruthy();
  await usuario.click(boton(p.abrir(2)));
  expect(puente.abrirPropuesta.mock.calls[0]![2][1]!.despues_de).toEqual([{ tipo: "Parte", dato: "Cobro" }]);
});

test("RF-114: rf_114_si_quitas_la_anterior_ya_no_se_espera", async () => {
  const conOrden: Parte[] = [partes[0]!, { ...partes[1]!, despues_de: [{ tipo: "Parte", dato: "Pago" }] }];
  const { usuario, puente } = await abrir({ eventos: [ev(4, { tipo: "Propuesta", dato: conOrden })] });
  await usuario.click(await screen.findByRole("button", { name: p.quitar(1) }));
  await usuario.click(boton(p.abrir(1)));
  expect(puente.abrirPropuesta.mock.calls[0]![2][0]!.despues_de).toBeUndefined();
});
