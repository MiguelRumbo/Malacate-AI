import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Contenido, Evento, Ia } from "../contratos";
import { textos } from "../textos/es";
import { eleccionValida } from "../modulos/motores/eleccion";
import { cuota, decision, doble, ev, motor, paquete, proyecto, texto } from "./doble";
import { delMenu } from "./manos";

const caja = () => screen.findByRole<HTMLTextAreaElement>("textbox", { name: "Mensaje" });
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const cuerpo = () => document.body.textContent ?? "";
const barra = () => within(screen.getByRole("complementary"));
const ahora = () => Math.floor(Date.now() / 1000);
const a = (horas: number, minutos: number) => new Date().setHours(horas, minutos, 0, 0) / 1000;

const codex = motor({ ia: "Codex", modelos: [{ id: "gpt", nombre: "GPT", esfuerzos: [], local: false }] });
const dos = [motor(), codex];
const conDos = (ias: Ia[] = ["Claude", "Codex"]) => {
  const p = proyecto(1, "Uno");
  return [{ ...p, reglas: { ...p.reglas, ias } }];
};
const inicio = (ia: Ia, mas: { paquete?: number } = {}): Contenido => ({
  tipo: "Inicio",
  dato: { ia, modelo: null, esfuerzo: null, modo: "Auto", paquete: mas.paquete ?? null },
});
const relevado: Evento[] = [
  ev(1, { tipo: "Mensaje", dato: "cobra" }),
  ev(2, inicio("Claude")),
  ev(3, { tipo: "Interrumpido", dato: { tipo: "SinCuota", dato: { reinicio: null } } }),
  ev(4, { tipo: "Relevo", dato: { de: "Claude", a: "Codex", por_que: "SinCuota" } }, 2),
  ev(5, inicio("Codex", { paquete: 3 }), 2),
  texto(6, "ya pasa", 2),
];

test("sin dato de cuota dice «No disponible», nunca 0 %", async () => {
  const { puente } = doble({ cuotas: [cuota()] });
  render(<App puente={puente} vista="ias" />);
  const suya = await screen.findByRole("button", { name: /^Claude/ });
  expect(suya.textContent).toContain("No disponible");
  expect(cuerpo()).not.toContain("0 %");
  expect(screen.queryByRole("meter")).toBeNull();
});

test("la barra enseña cada ventana y «Vuelve» cuando está al 100 %", async () => {
  const hasta = a(23, 59);
  const { puente, avisar } = doble({ cuotas: [cuota({ leida: Date.now(), ventanas: [{ grupo: null, minutos: 10080, usado: 61, reinicio: null }] })] });
  render(<App puente={puente} vista="ias" />);
  await userEvent.setup().click(await screen.findByRole("button", { name: /^Claude/ }));
  expect(screen.getByRole("meter", { name: "Claude, Semana" }).getAttribute("aria-valuetext")).toBe("61 % usado");
  expect(barra().getByText("Claude 61 %")).toBeTruthy();
  act(() => avisar({ tipo: "Cuota", dato: cuota({ leida: Date.now(), ventanas: [{ grupo: null, minutos: 300, usado: 100, reinicio: hasta }] }) }));
  expect(barra().getByText(textos.motores.agotadaHasta("Claude", "23:59"))).toBeTruthy();
  expect(screen.getByText("Vuelve 23:59")).toBeTruthy();
  expect(screen.getByRole("meter", { name: "Claude, 5 horas" }).getAttribute("aria-valuenow")).toBe("100");
});

test("un dato cuyo reinicio ya pasó no se enseña como actual", async () => {
  const { puente } = doble({ cuotas: [cuota({ leida: Date.now() - 3600_000, ventanas: [{ grupo: null, minutos: 300, usado: 87, reinicio: ahora() - 60 }] })] });
  render(<App puente={puente} vista="ias" />);
  await userEvent.click(await screen.findByRole("button", { name: /^Claude/ }));
  expect(screen.getByText("Se reinició, falta leerlo")).toBeTruthy();
  expect(cuerpo()).not.toContain("87 %");
  expect(screen.queryByRole("meter")).toBeNull();
});

test("Tus IAs: versión, antigüedad del dato, problema y Actualizar", async () => {
  const usuario = userEvent.setup();
  const leida = Date.now() - 2 * 60_000;
  const { puente } = doble({ cuotas: [cuota({ leida, problema: "no respondió", ventanas: [{ grupo: "Modelos Gemini", minutos: 2880, usado: 12, reinicio: null }] })] });
  render(<App puente={puente} vista="ias" />);
  await usuario.click(await screen.findByRole("button", { name: /^Claude/ }));
  const hoja = within(screen.getByRole("main"));
  for (const t of [/Versión 1/, /Dato informado por Claude hace 2 min/, /no respondió/]) expect(hoja.getByText(t)).toBeTruthy();
  expect(hoja.getByText(/Modelos Gemini/)).toBeTruthy();
  expect(hoja.getByText("2 días")).toBeTruthy();
  puente.cuotas.mockResolvedValue([cuota({ leida: Date.now(), ventanas: [{ grupo: null, minutos: 300, usado: 33, reinicio: null }] })]);
  await usuario.click(boton(textos.motores.actualizar));
  expect(puente.actualizarCuotas).toHaveBeenCalledOnce();
  await waitFor(() => expect(hoja.getByRole("meter", { name: "Claude" }).getAttribute("aria-valuenow")).toBe("33"));
});

test("Relevo: la última IA no se puede quitar y agregar otra avisa qué recibirá", async () => {
  const sinCli = motor({ ia: "Antigravity", version: null, problema: "Sin instalar", modos: [] });
  const { puente } = doble({ motores: [...dos, sinCli] });
  render(<App puente={puente} vista="reparto" />);
  const panel = within(await screen.findByRole("region", { name: textos.relevo.titulo }));
  const lugar = (ia: string, n: number) => panel.getByRole("button", { name: textos.relevo.lugar(ia, n) });
  expect(panel.getByText(textos.relevo.nunca)).toBeTruthy();
  await userEvent.click(lugar("Claude", 1));
  expect(panel.getByRole<HTMLButtonElement>("menuitemradio", { name: /^Quitarla/ }).disabled).toBe(true);
  expect(panel.getByText(textos.relevo.ultima)).toBeTruthy();
  await userEvent.keyboard("{Escape}");
  await userEvent.click(panel.getByRole("button", { name: textos.relevo.agregar }));
  expect(panel.getByRole<HTMLButtonElement>("menuitemradio", { name: /^Antigravity/ }).disabled).toBe(true);
  const suya = panel.getByRole("menuitemradio", { name: /^Codex/ });
  expect(suya.textContent).toContain(textos.relevo.alEncender);
  await userEvent.click(suya);
  expect(puente.cambiarReglas.mock.lastCall![1].ias).toEqual(["Claude", "Codex"]);
  expect(await panel.findByText(textos.relevo.encendida("Codex"))).toBeTruthy();
  await userEvent.click(lugar("Codex", 2));
  await userEvent.click(panel.getByRole("menuitemradio", { name: textos.relevo.antes }));
  expect(puente.cambiarReglas.mock.lastCall![1].ias).toEqual(["Codex", "Claude"]);
});

test("Relevo: si no se guarda, se ve el error y el interruptor vuelve", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ motores: dos });
  puente.cambiarReglas.mockRejectedValueOnce({ tipo: "Base", dato: "disco" });
  render(<App puente={puente} vista="reparto" />);
  const volver = await screen.findByRole("switch", { name: textos.relevo.opciones.volver.nombre });
  await usuario.click(volver);
  expect(puente.cambiarReglas.mock.lastCall![1].relevo).toEqual({ solo: true, volver: true, esperar: true });
  expect((await screen.findByRole("alert")).textContent).toContain("No se pudo leer o guardar");
  expect(volver.getAttribute("aria-checked")).toBe("false");
});

test("Relevo: «Seguir solo» sigue apagado donde la persona lo apagó, y solo ahí se enseña", async () => {
  const nombre = textos.relevo.opciones.esperar.nombre;
  const p = proyecto(1, "Uno");
  const { puente } = doble({ proyectos: [{ ...p, reglas: { ...p.reglas, relevo: { ...p.reglas.relevo, esperar: false } } }] });
  const { unmount } = render(<App puente={puente} vista="reparto" />);
  expect((await screen.findByRole("switch", { name: nombre })).getAttribute("aria-checked")).toBe("false");
  unmount();
  render(<App puente={doble().puente} vista="reparto" />);
  await screen.findByRole("switch", { name: textos.relevo.opciones.volver.nombre });
  expect(screen.queryByRole("switch", { name: nombre })).toBeNull();
});

test("el nudo dice quién siguió; el paquete se pide al abrir y se ve como texto", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: conDos(), motores: dos, eventos: relevado });
  const { container } = render(<App puente={puente} vista="hilo" />);
  const nudo = await screen.findByRole("button", { name: /Claude llegó a su límite\. Siguió Codex\./ });
  expect(nudo.getAttribute("aria-expanded")).toBe("false");
  expect(puente.paquete).not.toHaveBeenCalled();
  expect(screen.queryByText("Interrumpido", { selector: ".hilo-nota" })).toBeNull();
  await usuario.click(nudo);
  expect(puente.paquete).toHaveBeenCalledWith(3);
  for (const t of ["Cobrar con tarjeta", "4 del proyecto", "6 archivos cambiados", "Los últimos 12 turnos completos"])
    expect(await screen.findByText(t)).toBeTruthy();
  expect(cuerpo()).toContain("31 turnos anteriores");
  await usuario.click(boton("Abrir el texto exacto"));
  expect(container.querySelector(".recibido pre")?.textContent).toBe("Contexto <b>del proyecto</b>\\u{200B}");
  expect(container.querySelector(".recibido b")).toBeNull();
  expect(cuerpo()).toContain("Después de este texto va tu mensaje.");
  expect([...container.querySelectorAll(".riel")].map((r) => r.className)).toContain("riel ia-Codex");
});

test("sin Git dice «No disponible» y un paquete sin relevo se anuncia discreto", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ eventos: [ev(1, inicio("Claude", { paquete: 8 }))] });
  puente.paquete.mockResolvedValue(paquete({ archivos: null }));
  render(<App puente={puente} vista="hilo" />);
  await usuario.click(await screen.findByRole("button", { name: /Recibió lo que le faltaba saber/ }));
  expect(await screen.findByText("No disponible", { selector: ".recibido dd" })).toBeTruthy();
});

test("un turno sin mensaje que esperó dice cuánto, sin parecer un fallo", async () => {
  const { puente } = doble({
    eventos: [
      relevado[0]!,
      relevado[1]!,
      relevado[2]!,
      { ...ev(4, { tipo: "Espero", dato: { desde: 1000 } }, 2), cuando: 1000 + 130 * 60_000 },
      ev(5, inicio("Claude"), 2),
    ],
  });
  render(<App puente={puente} vista="hilo" />);
  expect(await screen.findByText("Esperó 2 h 10 min a que volviera la cuota")).toBeTruthy();
  expect(screen.queryByText("Interrumpido", { selector: ".hilo-nota" })).toBeNull();
});

test("esperando cuota: dice cuándo sigue, lo escrito va a la cola y se puede cancelar", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ estado: { tipo: "EsperaCuota", dato: { ia: "Claude", hasta: a(23, 59), desde: Date.now() } }, eventos: relevado.slice(0, 3) });
  render(<App puente={puente} vista="hilo" />);
  expect((await screen.findAllByRole("heading", { name: "Sigo solo a las 23:59" })).length).toBe(2);
  expect(barra().getByText(/^Vuelve /)).toBeTruthy();
  expect(screen.queryByText("Interrumpido", { selector: ".hilo-nota" })).toBeNull();
  await usuario.type(await caja(), "además{Enter}");
  expect(puente.enviar).toHaveBeenCalledOnce();
  expect(boton("Detener")).toBeTruthy();
  await usuario.click(boton(textos.espera.cancelar));
  expect(puente.detener).toHaveBeenCalledWith(1);
});

test("sin cuota, «Seguir con Codex» es el principal y continúa con él", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({
    proyectos: conDos(),
    motores: dos,
    estado: { tipo: "Interrumpido", dato: { tipo: "SinCuota", dato: { reinicio: null } } },
  });
  render(<App puente={puente} vista="hilo" />);
  const seguir = await screen.findByRole("button", { name: "Seguir con Codex" });
  expect(seguir.className).toContain("boton-principal");
  expect(boton("Continuar").className).not.toContain("boton-principal");
  await usuario.click(seguir);
  expect(puente.continuar).toHaveBeenCalledWith(1, "Codex");
});

test("elegir un modelo de otra IA manda `ia`; un relevo automático olvida la elección y conserva el modo", async () => {
  const usuario = userEvent.setup();
  const { puente, avisar } = doble({ proyectos: conDos(), motores: dos });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  await delMenu("Plan", /^Cuánto puede/);
  await delMenu(textos.menus.modeloYEsfuerzo, /^Quién lo hace/);
  await usuario.click(screen.getByRole("menuitemradio", { name: "GPT" }));
  await usuario.type(await caja(), "uno{Enter}");
  expect(puente.enviar).toHaveBeenLastCalledWith(1, { texto: "uno", ia: "Codex", modelo: "gpt", esfuerzo: null, modo: "Plan" });
  act(() => avisar({ tipo: "HiloEvento", dato: { hilo: 1, evento: relevado[3]! } }));
  await usuario.type(await caja(), "dos{Enter}");
  expect(puente.enviar).toHaveBeenLastCalledWith(1, { texto: "dos", ia: null, modelo: null, esfuerzo: null, modo: "Plan" });
});

test("se puede volver a que elija Malacate", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: conDos(), motores: dos, eventos: relevado });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  expect(boton(/^Quién lo hace/).textContent).toContain("Que elija Malacate");
  await delMenu("Codex", /^Quién lo hace/);
  expect(boton(/^Quién lo hace/).textContent).toContain("Codex");
  await delMenu("Que elija Malacate", /^Quién lo hace/);
  await usuario.type(await caja(), "uno{Enter}");
  expect(puente.enviar).toHaveBeenLastCalledWith(1, { texto: "uno", ia: null, modelo: null, esfuerzo: null, modo: "Auto" });
});

test("el modo nunca sube a uno con más libertad", () => {
  const solo = motor({ modos: ["Plan", "Auto"] });
  expect(eleccionValida([solo], ["Claude"], null, "Auto", { modo: "Preguntar" }).eleccion?.modo).toBe("Plan");
  expect(eleccionValida([solo], ["Claude"], null, "Preguntar").eleccion?.modo).toBe("Plan");
  expect(eleccionValida([motor({ modos: ["Auto"] })], ["Claude"], null, "Plan").eleccion).toBeNull();
});

test("lo que ocupa la conversación no es la cuota y sin dato no inventa", async () => {
  const { puente, avisar } = doble({ eventos: [ev(1, inicio("Claude"))] });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  const abrir = () => userEvent.click(boton(textos.menus.mas));
  const suya = () => within(screen.getByRole("complementary", { name: textos.menus.mas })).getByRole("button", { name: new RegExp(`^${textos.vistaHilo.loQueOcupa}`) });
  await abrir();
  expect(suya().textContent).not.toMatch(/\d/);
  act(() => avisar({ tipo: "HiloEvento", dato: { hilo: 1, evento: ev(2, { tipo: "Contexto", dato: { usados: 84_000, ventana: 200_000 } }) } }));
  expect(suya().textContent).toContain("42 %");
});

test("RF-56: las partes se ven como estimadas, liberar vacía el anillo y no toca la conversación", async () => {
  const usuario = userEvent.setup();
  const eventos = [ev(1, { tipo: "Mensaje", dato: "hola" }), ev(2, inicio("Claude")), ev(3, { tipo: "Contexto", dato: { usados: 84_000, ventana: 200_000 } }), ev(4, { tipo: "Fin" })];
  const { puente, avisar } = doble({ eventos });
  puente.desglose.mockResolvedValue({ ia: "Claude", usados: 84_000, ventana: 200_000, partes: [{ que: "Mensajes", tokens: 30_000 }, { que: "Propio", tokens: 54_000 }] });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  await delMenu(textos.vistaHilo.loQueOcupa);
  const panel = within(await screen.findByRole("dialog"));
  expect(await panel.findByText("84,000 de 200,000 tokens")).toBeTruthy();
  expect(panel.getByText(/las partes son estimadas/)).toBeTruthy();
  expect(panel.getAllByRole("listitem").map((f) => f.textContent)).toEqual(["Mensajes30,00015 %", "Lo que la IA carga por su cuenta54,00027 %", "Espacio libre116,00058 %"]);
  await usuario.click(panel.getByRole("button", { name: textos.contexto.liberar }));
  expect(puente.liberar).toHaveBeenCalledWith(1, "Claude");
  act(() => avisar({ tipo: "HiloEvento", dato: { hilo: 1, evento: ev(5, { tipo: "EspacioLiberado", dato: { ia: "Claude" } }) } }));
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(screen.queryByRole("button", { name: /42 %/ })).toBeNull();
  expect(cuerpo()).toContain("Liberaste espacio en Claude");
  expect(screen.getByText("hola")).toBeTruthy();
});

test("RF-56: sin desglose solo se ve el total, y no se libera a media tarea", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ estado: { tipo: "Trabajando" }, eventos: [ev(1, { tipo: "Mensaje", dato: "hola" }), ev(2, inicio("Claude"))] });
  puente.desglose.mockResolvedValue({ ia: "Claude", usados: 9_000, ventana: null, partes: [] });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  await delMenu(textos.vistaHilo.loQueOcupa);
  const panel = within(await screen.findByRole("dialog"));
  expect(await panel.findByText("9,000 tokens")).toBeTruthy();
  expect(panel.queryAllByRole("listitem")).toEqual([]);
  await usuario.click(panel.getByRole("button", { name: textos.contexto.liberar }));
  expect(puente.liberar).not.toHaveBeenCalled();
  await usuario.keyboard("{Escape}");
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("Memoria: agregar, editar, quitar con confirmación y errores explicados", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ decisiones: [{ ...decision, texto: "Precios con IVA" }] });
  render(<App puente={puente} vista="contexto" />);
  const t = textos.memoria;
  const fila = (nombre: string) => screen.findByRole("button", { name: new RegExp(`^${nombre}`) });
  expect(await fila("Precios con IVA")).toBeTruthy();
  expect(cuerpo()).toContain(t.reciben);
  puente.guardarDecision.mockRejectedValueOnce({ tipo: "MuyLargo" });
  await delMenu(textos.contextoDelProyecto.nuevos.decision, textos.contextoDelProyecto.agregar);
  const nueva = within(screen.getByRole("region", { name: t.nueva }));
  await usuario.type(nueva.getByRole("textbox"), "Sin app móvil");
  await usuario.click(nueva.getByRole("button", { name: t.agregar }));
  expect((await screen.findByRole("alert")).textContent).toContain("demasiado larga");
  expect(nueva.getByRole<HTMLTextAreaElement>("textbox").value).toBe("Sin app móvil");
  await usuario.click(nueva.getByRole("button", { name: t.agregar }));
  expect(await fila("Sin app móvil")).toBeTruthy();
  await usuario.click(await fila("Precios con IVA"));
  await usuario.click(boton(t.editar));
  const campo = screen.getByRole("textbox", { name: t.campo });
  await usuario.clear(campo);
  await usuario.type(campo, "Precios sin IVA");
  await usuario.click(boton(t.deAcuerdo));
  expect(puente.cambiarDecision).toHaveBeenCalledWith(1, "Precios sin IVA");
  const suya = within(screen.getByRole("region", { name: t.campo }));
  await delMenu(t.quitar, undefined, suya);
  await usuario.click(boton(t.no));
  await delMenu(t.quitar, undefined, suya);
  expect(puente.quitarDecision).not.toHaveBeenCalled();
  await usuario.click(boton(t.si));
  expect(puente.quitarDecision).toHaveBeenCalledWith(1);
  await waitFor(() => expect(screen.queryByText("Precios sin IVA")).toBeNull());
});

test("RF-52: lo que propone una IA espera un sí, se puede corregir y buscar no distingue acentos", async () => {
  const usuario = userEvent.setup();
  const textosDe = ["Precios con IVA", "Usar pnpm", "Sin app móvil", "Montos en centavos", "Tú apruebas los envíos"];
  const recuerdo = { id: 4, proyecto: 1, texto: "El cobro usa Stripe\u202E", propuso: "Codex" as const, hilo: 1, creado: Date.now() };
  const { puente } = doble({ decisiones: textosDe.map((texto, i) => ({ ...decision, id: i + 1, texto })), recuerdos: [recuerdo, { ...recuerdo, id: 5, texto: "Borrar todo" }] });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  await usuario.click(await screen.findByRole("button", { name: /Contexto.*Hay propuestas/ }));
  // Con propuestas, abre directo la memoria.
  expect(await screen.findByRole("region", { name: textos.memoria.propuestos(2) })).toBeTruthy();
  await usuario.click(boton(`${textos.memoria.corregir}: El cobro usa Stripe\\u{202E}`));
  const campo = screen.getByRole("textbox", { name: "Decisión" });
  await usuario.clear(campo);
  await usuario.type(campo, "El cobro usa la página de Stripe");
  puente.recuerdos.mockResolvedValue([{ ...recuerdo, id: 5, texto: "Borrar todo" }]);
  await usuario.click(boton(new RegExp(`^${textos.memoria.aceptar}: El cobro`)));
  expect(puente.responderRecuerdo).toHaveBeenCalledWith(4, "El cobro usa la página de Stripe");
  expect((await screen.findAllByText("El cobro usa la página de Stripe")).length).toBeGreaterThan(0);
  puente.recuerdos.mockResolvedValue([]);
  await usuario.click(boton(`${textos.memoria.descartar}: Borrar todo`));
  expect(puente.responderRecuerdo).toHaveBeenLastCalledWith(5, null);
  await waitFor(() => expect(screen.queryByText("Borrar todo")).toBeNull());

  await usuario.click(boton(textos.contextoDelProyecto.buscar));
  await usuario.type(screen.getByRole("searchbox"), "ENVIOS");
  expect(screen.getAllByText("Tú apruebas los envíos").length).toBeGreaterThan(0);
  expect(screen.queryByText("Usar pnpm")).toBeNull();
});

test("la barra enseña un solo grupo de cuota por IA", async () => {
  const ventana = (grupo: string, usado: number) => ({ grupo, minutos: 300, usado, reinicio: Date.now() / 1000 + 900 });
  const { puente } = doble({ cuotas: [cuota({ ventanas: [ventana("Otros", 0), ventana("Gemini", 12)] })] });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  expect(barra().getByText("Claude 12 %")).toBeTruthy();
});
