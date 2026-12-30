import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Contenido, Evento, Ia } from "../contratos";
import { textos } from "../textos/es";
import { eleccionValida } from "../modulos/motores/eleccion";
import { cuota, decision, doble, ev, motor, paquete, proyecto, texto } from "./doble";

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
  render(<App puente={puente} />);
  await caja();
  expect(await barra().findByText("No disponible")).toBeTruthy();
  expect(cuerpo()).not.toContain("0 %");
  expect(screen.queryByRole("meter")).toBeNull();
});

test("la barra enseña cada ventana y «Vuelve» cuando está al 100 %", async () => {
  const hasta = a(23, 59);
  const { puente, avisar } = doble({ cuotas: [cuota({ leida: Date.now(), ventanas: [{ grupo: null, minutos: 10080, usado: 61, reinicio: null }] })] });
  render(<App puente={puente} />);
  await caja();
  expect((await barra().findByRole("meter", { name: "Claude, Semana" })).getAttribute("aria-valuetext")).toBe("61 % usado");
  act(() => avisar({ tipo: "Cuota", dato: cuota({ leida: Date.now(), ventanas: [{ grupo: null, minutos: 300, usado: 100, reinicio: hasta }] }) }));
  expect(barra().getByText("Vuelve 23:59")).toBeTruthy();
  await userEvent.setup().click(barra().getByRole("button", { name: /^Claude/ }));
  expect(barra().getByRole("meter", { name: "Claude, 5 horas" }).getAttribute("aria-valuenow")).toBe("100");
});

test("un dato cuyo reinicio ya pasó no se enseña como actual", async () => {
  const { puente } = doble({ cuotas: [cuota({ leida: Date.now() - 3600_000, ventanas: [{ grupo: null, minutos: 300, usado: 87, reinicio: ahora() - 60 }] })] });
  render(<App puente={puente} />);
  await caja();
  expect(await barra().findByText("Se reinició, falta leerlo")).toBeTruthy();
  expect(cuerpo()).not.toContain("87 %");
  expect(screen.queryByRole("meter")).toBeNull();
});

test("Motores: versión, antigüedad del dato, problema y Actualizar", async () => {
  const usuario = userEvent.setup();
  const leida = Date.now() - 2 * 60_000;
  const { puente } = doble({ cuotas: [cuota({ leida, problema: "no respondió", ventanas: [{ grupo: "Modelos Gemini", minutos: 2880, usado: 12, reinicio: null }] })] });
  render(<App puente={puente} />);
  await caja();
  await usuario.click(boton("Motores"));
  const hoja = within(screen.getByRole("main"));
  for (const t of [/Versión 1/, /Dato informado por Claude hace 2 min/, /no respondió/]) expect(hoja.getByText(t)).toBeTruthy();
  expect(hoja.getByText("Modelos Gemini")).toBeTruthy();
  expect(hoja.getByText("2 días")).toBeTruthy();
  puente.cuotas.mockResolvedValue([cuota({ leida: Date.now(), ventanas: [{ grupo: null, minutos: 300, usado: 33, reinicio: null }] })]);
  await usuario.click(boton("Actualizar"));
  expect(puente.actualizarCuotas).toHaveBeenCalledOnce();
  expect((await hoja.findByRole("meter")).getAttribute("aria-valuenow")).toBe("33");
});

test("Relevo: la última IA encendida no se puede apagar y encender avisa qué recibirá", async () => {
  const usuario = userEvent.setup();
  const sinCli = motor({ ia: "Antigravity", version: null, problema: "Sin instalar", modos: [] });
  const { puente } = doble({ motores: [...dos, sinCli] });
  render(<App puente={puente} />);
  await caja();
  await usuario.click(boton("Motores"));
  const panel = within(screen.getByRole("region", { name: "Relevo en Uno" }));
  const claude = panel.getByRole<HTMLButtonElement>("switch", { name: "Claude" });
  expect(claude.disabled).toBe(true);
  expect(panel.getByText("Al menos una IA debe quedar encendida.")).toBeTruthy();
  expect(panel.getByText("Una IA apagada aquí nunca recibe nada de este proyecto.")).toBeTruthy();
  expect(panel.getByRole<HTMLButtonElement>("switch", { name: "Antigravity" }).disabled).toBe(true);
  expect(panel.getByText("Sin instalar")).toBeTruthy();
  expect(panel.getByText("Si la enciendes, recibirá la conversación de este proyecto.")).toBeTruthy();
  await usuario.click(panel.getByRole("switch", { name: "Codex" }));
  expect(puente.cambiarReglas.mock.lastCall![1].ias).toEqual(["Claude", "Codex"]);
  expect(await panel.findByText("Codex ya puede recibir la conversación de este proyecto.")).toBeTruthy();
  await usuario.click(panel.getByRole("button", { name: "Subir Codex" }));
  expect(puente.cambiarReglas.mock.lastCall![1].ias).toEqual(["Codex", "Claude"]);
});

test("Relevo: si no se guarda, se ve el error y el interruptor vuelve", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ motores: dos });
  puente.cambiarReglas.mockRejectedValueOnce({ tipo: "Base", dato: "disco" });
  render(<App puente={puente} />);
  await caja();
  await usuario.click(boton("Motores"));
  const volver = screen.getByRole("switch", { name: "Volver a la IA anterior" });
  await usuario.click(volver);
  expect(puente.cambiarReglas.mock.lastCall![1].relevo).toEqual({ solo: true, volver: true, esperar: true });
  expect((await screen.findByRole("alert")).textContent).toContain("No se pudo leer o guardar");
  expect(volver.getAttribute("aria-checked")).toBe("false");
});

test("el nudo dice quién siguió; el paquete se pide al abrir y se ve como texto", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: conDos(), motores: dos, eventos: relevado });
  const { container } = render(<App puente={puente} />);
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
  render(<App puente={puente} />);
  await usuario.click(await screen.findByRole("button", { name: /Recibió las novedades del proyecto/ }));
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
  render(<App puente={puente} />);
  expect(await screen.findByText("Esperó 2 h 10 min a que volviera la cuota")).toBeTruthy();
  expect(screen.queryByText("Interrumpido", { selector: ".hilo-nota" })).toBeNull();
});

test("esperando cuota: dice cuándo sigue, lo escrito va a la cola y se puede cancelar", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ estado: { tipo: "EsperaCuota", dato: { ia: "Claude", hasta: a(23, 59), desde: Date.now() } }, eventos: relevado.slice(0, 3) });
  render(<App puente={puente} />);
  expect(await screen.findByRole("heading", { name: "Seguirá solo a las 23:59" })).toBeTruthy();
  expect(barra().getByText(/^Vuelve /)).toBeTruthy();
  expect(screen.queryByText("Interrumpido", { selector: ".hilo-nota" })).toBeNull();
  await usuario.type(await caja(), "además{Enter}");
  expect(puente.enviar).toHaveBeenCalledOnce();
  expect(boton("Detener")).toBeTruthy();
  await usuario.click(boton("Cancelar"));
  expect(puente.detener).toHaveBeenCalledWith(1);
});

test("sin cuota, «Seguir con Codex» es el principal y continúa con él", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({
    proyectos: conDos(),
    motores: dos,
    estado: { tipo: "Interrumpido", dato: { tipo: "SinCuota", dato: { reinicio: null } } },
  });
  render(<App puente={puente} />);
  const seguir = await screen.findByRole("button", { name: "Seguir con Codex" });
  expect(seguir.className).toContain("boton-principal");
  expect(boton("Continuar").className).not.toContain("boton-principal");
  await usuario.click(seguir);
  expect(puente.continuar).toHaveBeenCalledWith(1, "Codex");
});

test("elegir un modelo de otra IA manda `ia`; un relevo automático olvida la elección y conserva el modo", async () => {
  const usuario = userEvent.setup();
  const { puente, avisar } = doble({ proyectos: conDos(), motores: dos });
  render(<App puente={puente} />);
  await caja();
  await usuario.click(boton(/^Modo/));
  await usuario.click(screen.getByRole("menuitemradio", { name: /Plan/ }));
  await usuario.click(boton(/^Modelo/));
  await usuario.click(screen.getByRole("menuitemradio", { name: "Codex, GPT" }));
  await usuario.type(await caja(), "uno{Enter}");
  expect(puente.enviar).toHaveBeenLastCalledWith(1, { texto: "uno", ia: "Codex", modelo: "gpt", esfuerzo: null, modo: "Plan" });
  act(() => avisar({ tipo: "HiloEvento", dato: { hilo: 1, evento: relevado[3]! } }));
  await usuario.type(await caja(), "dos{Enter}");
  expect(puente.enviar).toHaveBeenLastCalledWith(1, { texto: "dos", ia: null, modelo: null, esfuerzo: null, modo: "Plan" });
});

test("se puede volver a que elija Malacate", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: conDos(), motores: dos, eventos: relevado });
  render(<App puente={puente} />);
  await caja();
  expect(boton(/^Modelo/).textContent).toContain("Que elija Malacate");
  await usuario.click(boton(/^Modelo/));
  await usuario.click(screen.getByRole("menuitemradio", { name: "Codex, GPT" }));
  await usuario.click(boton(/^Modelo/));
  await usuario.click(screen.getByRole("menuitemradio", { name: /Que elija Malacate/ }));
  await usuario.type(await caja(), "uno{Enter}");
  expect(puente.enviar).toHaveBeenLastCalledWith(1, { texto: "uno", ia: null, modelo: null, esfuerzo: null, modo: "Auto" });
});

test("el modo nunca sube a uno con más libertad", () => {
  const solo = motor({ modos: ["Plan", "Auto"] });
  expect(eleccionValida([solo], ["Claude"], null, "Auto", { modo: "Preguntar" }).eleccion?.modo).toBe("Plan");
  expect(eleccionValida([solo], ["Claude"], null, "Preguntar").eleccion?.modo).toBe("Plan");
  expect(eleccionValida([motor({ modos: ["Auto"] })], ["Claude"], null, "Plan").eleccion).toBeNull();
});

test("el anillo de contexto no es la cuota y sin dato no inventa", async () => {
  const { puente, avisar } = doble({ eventos: [ev(1, inicio("Claude"))] });
  render(<App puente={puente} />);
  await caja();
  expect(screen.getByRole("button", { name: /Contexto.*No disponible.*no es la cuota/ })).toBeTruthy();
  const manda = (e: Evento) => act(() => avisar({ tipo: "HiloEvento", dato: { hilo: 1, evento: e } }));
  manda(ev(2, { tipo: "Contexto", dato: { usados: 84_000, ventana: 200_000 } }));
  expect(screen.getByRole("button", { name: /42 %/ })).toBeTruthy();
  manda(ev(3, { tipo: "Contexto", dato: { usados: 114_000, ventana: null } }));
  expect(screen.getByRole("button", { name: /114,000 tokens/ })).toBeTruthy();
});

test("RF-56: las partes se ven como estimadas, liberar vacía el anillo y no toca la conversación", async () => {
  const usuario = userEvent.setup();
  const eventos = [ev(1, { tipo: "Mensaje", dato: "hola" }), ev(2, inicio("Claude")), ev(3, { tipo: "Contexto", dato: { usados: 84_000, ventana: 200_000 } }), ev(4, { tipo: "Fin" })];
  const { puente, avisar } = doble({ eventos });
  puente.desglose.mockResolvedValue({ ia: "Claude", usados: 84_000, ventana: 200_000, partes: [{ que: "Mensajes", tokens: 30_000 }, { que: "Propio", tokens: 54_000 }] });
  render(<App puente={puente} />);
  await caja();
  await usuario.click(await screen.findByTitle(textos.contexto.abrir));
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
  render(<App puente={puente} />);
  await caja();
  await usuario.click(await screen.findByTitle(textos.contexto.abrir));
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
  render(<App puente={puente} />);
  await caja();
  await usuario.click(boton("Contexto"));
  await usuario.click(boton("Memoria"));
  expect(await screen.findByText("Precios con IVA")).toBeTruthy();
  expect(cuerpo()).toContain("Todas las IAs de este proyecto");
  puente.guardarDecision.mockRejectedValueOnce({ tipo: "MuyLargo" });
  await usuario.type(screen.getByRole("textbox", { name: "Nueva decisión" }), "Sin app móvil");
  await usuario.click(boton("Agregar"));
  expect((await screen.findByRole("alert")).textContent).toContain("demasiado larga");
  expect(screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Nueva decisión" }).value).toBe("Sin app móvil");
  await usuario.click(boton("Agregar"));
  expect(await screen.findByText("Sin app móvil")).toBeTruthy();
  await usuario.click(boton("Editar: Precios con IVA"));
  const campo = screen.getByRole("textbox", { name: "Decisión" });
  await usuario.clear(campo);
  await usuario.type(campo, "Precios sin IVA");
  await usuario.click(boton("Guardar"));
  expect(puente.cambiarDecision).toHaveBeenCalledWith(1, "Precios sin IVA");
  await usuario.click(boton("Quitar: Precios sin IVA"));
  await usuario.click(boton("Conservar"));
  expect(document.activeElement).toBe(boton("Quitar: Precios sin IVA"));
  await usuario.click(boton("Quitar: Precios sin IVA"));
  expect(puente.quitarDecision).not.toHaveBeenCalled();
  await usuario.click(boton("Sí, quitar"));
  expect(puente.quitarDecision).toHaveBeenCalledWith(1);
  expect(screen.queryByText("Precios sin IVA")).toBeNull();
});

test("RF-52: lo que propone una IA espera un sí, se puede corregir y buscar no distingue acentos", async () => {
  const usuario = userEvent.setup();
  const textosDe = ["Precios con IVA", "Usar pnpm", "Sin app móvil", "Montos en centavos", "Tú apruebas los envíos"];
  const recuerdo = { id: 4, proyecto: 1, texto: "El cobro usa Stripe\u202E", propuso: "Codex" as const, hilo: 1, creado: Date.now() };
  const { puente } = doble({ decisiones: textosDe.map((texto, i) => ({ ...decision, id: i + 1, texto })), recuerdos: [recuerdo, { ...recuerdo, id: 5, texto: "Borrar todo" }] });
  render(<App puente={puente} />);
  await caja();
  await usuario.click(await screen.findByRole("button", { name: /Contexto.*Hay propuestas/ }));
  // Con propuestas, abre directo la memoria.
  expect(await screen.findByRole("region", { name: textos.memoria.propuestos(2) })).toBeTruthy();
  await usuario.click(boton("Corregir: El cobro usa Stripe\\u{202E}"));
  const campo = screen.getByRole("textbox", { name: "Decisión" });
  await usuario.clear(campo);
  await usuario.type(campo, "El cobro usa la página de Stripe");
  puente.recuerdos.mockResolvedValue([{ ...recuerdo, id: 5, texto: "Borrar todo" }]);
  await usuario.click(boton(/^Aceptar: El cobro/));
  expect(puente.responderRecuerdo).toHaveBeenCalledWith(4, "El cobro usa la página de Stripe");
  expect(await screen.findByText("El cobro usa la página de Stripe")).toBeTruthy();
  puente.recuerdos.mockResolvedValue([]);
  await usuario.click(boton("Descartar: Borrar todo"));
  expect(puente.responderRecuerdo).toHaveBeenLastCalledWith(5, null);
  await waitFor(() => expect(screen.queryByText("Borrar todo")).toBeNull());

  await usuario.type(screen.getByRole("searchbox"), "ENVIOS");
  expect(screen.getByText("Tú apruebas los envíos")).toBeTruthy();
  expect(screen.queryByText("Usar pnpm")).toBeNull();
});

test("la barra enseña un solo grupo de cuota por IA", async () => {
  const ventana = (grupo: string, usado: number) => ({ grupo, minutos: 300, usado, reinicio: Date.now() / 1000 + 900 });
  const { puente } = doble({ cuotas: [cuota({ ventanas: [ventana("Otros", 0), ventana("Gemini", 12)] })] });
  render(<App puente={puente} />);
  const barra = within(await screen.findByRole("region", { name: "Motores" }));
  expect((await barra.findAllByRole("meter")).map((m) => m.getAttribute("aria-label"))).toEqual(["Claude, Gemini, 5 horas"]);
});
