import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Estado, Evento, Motivo } from "../contratos";
import { crearPuenteSimulado } from "../puente";
import { textos } from "../textos/es";
import { doble, ev, motor, proyecto, solicitud, texto } from "./doble";

const caja = () => screen.findByRole<HTMLTextAreaElement>("textbox", { name: textos.caja.etiqueta });
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const cuerpo = () => document.body.textContent ?? "";

test("enviar manda lo escrito con lo elegido y se ve la respuesta", async () => {
  const usuario = userEvent.setup();
  render(<App puente={crearPuenteSimulado()} vista="hilo" />);
  await usuario.type(await caja(), "hola{Enter}");
  expect(await screen.findByText(textos.simulado.contesta("hola"), {}, { timeout: 3000 })).toBeTruthy();
});

test("Enter en la caja nunca aprueba, y el permiso no toma el foco", async () => {
  const usuario = userEvent.setup();
  const { puente, avisar } = doble({ estado: { tipo: "EsperaPermiso" } });
  render(<App puente={puente} vista="hilo" />);
  const campo = await caja();
  campo.focus();
  act(() => avisar({ tipo: "Permiso", dato: solicitud("git push") }));
  await screen.findByRole("button", { name: textos.permiso.permitir });
  expect(document.activeElement).toBe(campo);
  expect(campo.placeholder).toBe(textos.caja.marcadorTrabajando);
  await usuario.keyboard("{Enter}otra cosa{Enter}");
  expect(puente.resolverPermiso).not.toHaveBeenCalled();
  expect(puente.enviar).toHaveBeenCalledOnce();
});

test("el permiso enseña el comando exacto con sus caracteres invisibles", async () => {
  const { puente } = doble({ pendientes: [solicitud("git push \u202Eorigin\u3164")] });
  const { container } = render(<App puente={puente} vista="hilo" />);
  await screen.findByRole("button", { name: textos.permiso.permitir });
  expect(container.querySelector("pre")?.textContent).toBe("git push \\u{202E}origin\\u{3164}");
  expect(cuerpo()).toContain("Publicar siempre pregunta");
});

test("aprobar uno vencido lo dice, relee y no deja botones", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ pendientes: [solicitud("git push")] });
  puente.resolverPermiso.mockImplementation(async () => {
    puente.permisosPendientes.mockResolvedValue([]);
    throw { tipo: "Vencida" };
  });
  render(<App puente={puente} vista="hilo" />);
  await usuario.click(await screen.findByRole("button", { name: textos.permiso.permitir }));
  expect(await screen.findByText(textos.permiso.yaNo)).toBeTruthy();
  expect(screen.queryByRole("button", { name: textos.permiso.permitir })).toBeNull();
});

test("mientras se resuelve, los dos botones se apagan; en la historia queda una línea", async () => {
  const usuario = userEvent.setup();
  const s = solicitud("git push");
  const { puente, avisar } = doble({ pendientes: [s], eventos: [ev(1, { tipo: "Permiso", dato: s })] });
  puente.resolverPermiso.mockImplementation(() => new Promise(() => {}));
  render(<App puente={puente} vista="hilo" />);
  await usuario.click(await screen.findByRole("button", { name: textos.permiso.negar }));
  expect(boton(textos.permiso.permitir).disabled).toBe(true);
  expect(boton(textos.permiso.negar).disabled).toBe(true);
  act(() => {
    avisar({ tipo: "PermisoResuelto", dato: { id: s.id, respuesta: "Negada" } });
    avisar({ tipo: "HiloEvento", dato: { hilo: 1, evento: ev(2, { tipo: "PermisoResuelto", dato: { solicitud: s.id, respuesta: "Negada" } }) } });
  });
  expect(screen.queryByRole("button", { name: textos.permiso.permitir })).toBeNull();
  expect(cuerpo()).toContain(textos.permiso.respuesta.Negada);
  expect(cuerpo()).toContain("git push");
});

test("un permiso de otro proyecto se ve como «Te necesita»", async () => {
  const { puente } = doble({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")], pendientes: [solicitud("ls", 2)] });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  expect(within(boton(/^Dos/)).getByText(textos.estados.pide(textos.estados.que.Ejecutar))).toBeTruthy();
  expect(screen.queryByRole("button", { name: textos.permiso.permitir })).toBeNull();
});

test("un mensaje en cola se puede retirar; si ya salió, no alarma", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ estado: { tipo: "Trabajando" } });
  const enCola = { id: 5, autor: "Persona" as const, envio: { texto: "luego esto", ia: null, modelo: null, esfuerzo: null, modo: "Auto" as const } };
  puente.cola.mockResolvedValue([enCola]);
  puente.retirar.mockImplementation(async () => {
    puente.cola.mockResolvedValue([]);
    throw { tipo: "YaEnviado" };
  });
  render(<App puente={puente} vista="hilo" />);
  await usuario.click(await screen.findByRole("button", { name: textos.cola.noEnviar }));
  expect(puente.retirar).toHaveBeenCalledWith(5);
  await waitFor(() => expect(screen.queryByText("luego esto")).toBeNull());
  expect(screen.queryByRole("alert")).toBeNull();
});

test("mientras trabaja: Detener siempre, y Enviar solo con texto", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ estado: { tipo: "Trabajando" } });
  render(<App puente={puente} vista="hilo" />);
  const campo = await caja();
  expect(screen.queryByRole("button", { name: textos.caja.enviar })).toBeNull();
  await usuario.type(campo, "además");
  await usuario.click(boton(textos.caja.enviar));
  expect(puente.enviar).toHaveBeenCalledOnce();
  await usuario.click(boton(textos.caja.detener));
  expect(puente.detener).toHaveBeenCalledWith(1);
});

const interrupciones: [string, Motivo, string[]][] = [
  ["app cerrada", { tipo: "AppCerrada" }, [textos.interrumpido.AppCerrada.titulo]],
  ["detenido", { tipo: "Detenido" }, [textos.interrumpido.Detenido.titulo]],
  ["sin cuota con hora", { tipo: "SinCuota", dato: { reinicio: new Date().setHours(18, 40, 0, 0) / 1000 } }, ["Claude llegó a su límite", "18:40"]],
  ["sin cuota sin hora", { tipo: "SinCuota", dato: { reinicio: null } }, [textos.interrumpido.sinHora]],
  ["sin sesión", { tipo: "SinSesion" }, ["necesita que inicies sesión", "«claude»"]],
  ["error", { tipo: "Error", dato: "se cayó\u200B" }, [textos.interrumpido.Error.titulo, "se cayó\\u{200B}"]],
];

test.each(interrupciones)("interrumpido, %s: dice qué pasó y deja continuar", async (_, motivo, esperado) => {
  const usuario = userEvent.setup();
  const { puente } = doble({ estado: { tipo: "Interrumpido", dato: motivo } });
  puente.cola.mockResolvedValue([{ id: 5, autor: "Persona", envio: { texto: "pendiente", ia: null, modelo: null, esfuerzo: null, modo: "Auto" } }]);
  render(<App puente={puente} vista="hilo" />);
  await screen.findByRole("button", { name: textos.interrumpido.continuar });
  await screen.findByText("pendiente");
  for (const parte of [...esperado, textos.interrumpido.colaGuardada]) expect(cuerpo()).toContain(parte);
  await usuario.click(boton(textos.interrumpido.continuar));
  expect(puente.continuar).toHaveBeenCalledWith(1, null);
});

test("eventos repetidos o desordenados no se duplican ni se descolocan", async () => {
  const { puente, avisar } = doble();
  let soltar!: (e: Evento[]) => void;
  puente.historia.mockReturnValue(new Promise((r) => (soltar = r)));
  render(<App puente={puente} vista="hilo" />);
  await waitFor(() => expect(puente.historia).toHaveBeenCalled());
  const manda = (e: Evento) => act(() => avisar({ tipo: "HiloEvento", dato: { hilo: 1, evento: e } }));
  manda(texto(3, "tres "));
  manda(texto(3, "tres "));
  manda(ev(5, { tipo: "Fin" }));
  act(() => avisar({ tipo: "HiloEvento", dato: { hilo: 2, evento: texto(4, "ajeno") } }));
  await act(async () => soltar([texto(1, "uno "), texto(2, "dos "), texto(3, "tres ")]));
  expect(document.querySelector(".respuesta")?.textContent).toBe("uno dos tres");
});

test("escucha antes de pedir la historia", async () => {
  const { puente } = doble();
  render(<App puente={puente} vista="hilo" />);
  await waitFor(() => expect(puente.historia).toHaveBeenCalled());
  const antes = (f: { mock: { invocationCallOrder: number[] } }) => f.mock.invocationCallOrder.at(-1)!;
  expect(antes(puente.escuchar)).toBeLessThan(antes(puente.historia));
});

test("cambiar de proyecto mientras carga ignora la respuesta vieja", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")] });
  let soltar!: (e: Evento[]) => void;
  puente.historia.mockImplementation((hilo) => (hilo === 1 ? new Promise((r) => (soltar = r)) : Promise.resolve([texto(2, "soy dos")])));
  render(<App puente={puente} vista="hilo" />);
  await waitFor(() => expect(puente.historia).toHaveBeenCalled());
  await usuario.click(boton(/^Dos/));
  await act(async () => soltar([texto(1, "soy uno")]));
  expect(cuerpo()).toContain("soy dos");
  expect(cuerpo()).not.toContain("soy uno");
});

test("las acciones se juntan por turno e id, y los textos seguidos en una respuesta", async () => {
  const { puente } = doble({
    eventos: [
      ev(1, { tipo: "Inicio", dato: { ia: "Codex", modelo: null, esfuerzo: null, modo: "Auto", paquete: null } }),
      texto(2, "Ho"),
      texto(3, "la"),
      ev(4, { tipo: "AccionInicia", dato: { id: "a", que: "Probó" } }),
      ev(5, { tipo: "AccionTermina", dato: { id: "a", bien: false, salida: "mal" } }),
      ev(6, { tipo: "AccionInicia", dato: { id: "a", que: "Leyó" } }, 2),
    ],
  });
  const { container } = render(<App puente={puente} vista="hilo" />);
  await caja();
  await screen.findByText("Hola");
  expect(container.querySelectorAll(".accion")).toHaveLength(2);
  expect(container.querySelectorAll(".riel.ia-Codex")).toHaveLength(1);
});

test("sin confirmar la confianza no se registra, y cambiar de carpeta la pide otra vez", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: [], motores: [motor(), motor({ ia: "Codex", modos: [] }), motor({ ia: "Antigravity", version: null })] });
  render(<App puente={puente} vista="hilo" />);
  await screen.findByRole("heading", { name: textos.proyectos.vacio.titulo });
  const form = screen.getByRole("form", { name: textos.proyectos.agregar });
  // Sin carpeta elegida no hay nada que confiar.
  fireEvent.submit(form);
  expect(puente.registrarProyecto).not.toHaveBeenCalled();
  expect(screen.queryByRole("button", { name: textos.proyectos.confio })).toBeNull();
  await usuario.click(boton(textos.proyectos.elegirCarpeta));
  const registrar = boton(textos.proyectos.confio);
  expect(within(form).getByRole<HTMLInputElement>("textbox", { name: textos.proyectos.nombre }).value).toBe("tienda");
  // Lo que se confía está a la vista, con su advertencia, y elegir otra no registra nada.
  expect(screen.getByRole("heading", { name: textos.proyectos.confias })).toBeTruthy();
  expect(within(form).getByText(textos.proyectos.confianza)).toBeTruthy();
  expect(screen.getAllByRole<HTMLInputElement>("radio").filter((r) => !r.disabled && r.getAttribute("aria-disabled") !== "true")).toHaveLength(1);
  await usuario.click(boton(textos.proyectos.otraCarpeta));
  expect(puente.registrarProyecto).not.toHaveBeenCalled();
  puente.registrarProyecto.mockRejectedValueOnce({ tipo: "CarpetaEnUso", dato: { proyecto: "Otro" } });
  await usuario.click(registrar);
  expect((await screen.findByRole("alert")).textContent).toContain("«Otro»");
  await usuario.click(registrar);
  expect(puente.registrarProyecto).toHaveBeenLastCalledWith("tienda", "Claude");
  expect(await screen.findByRole("heading", { name: textos.hilo.nuevo.titulo })).toBeTruthy();
});

test("la barra dice el estado de cada proyecto y de cada IA", async () => {
  const { puente, avisar } = doble({ motores: [motor(), motor({ ia: "Codex", version: null, problema: "Sin instalar" }), motor({ ia: "Antigravity", problema: "Falta bwrap" })] });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  const barra = within(screen.getByRole("complementary"));
  const estado = (e: Estado) => act(() => avisar({ tipo: "HiloEstado", dato: { hilo: 1, estado: e } }));
  estado({ tipo: "Trabajando" });
  expect(barra.getByText(textos.estados.trabajando)).toBeTruthy();
  estado({ tipo: "Interrumpido", dato: { tipo: "Detenido" } });
  expect(barra.getByText(textos.estados.detenido.Detenido)).toBeTruthy();
  await userEvent.click(barra.getByRole("button", { name: new RegExp(`^${textos.motores.tusIas}`) }));
  for (const t of ["Sin instalar", "Falta bwrap"]) expect(await screen.findByText(t)).toBeTruthy();
});

test("solo se ofrecen los modos del motor, los esfuerzos en español y la elección se conserva", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")] });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  const opciones = () => screen.getAllByRole("menuitemradio").map((o) => o.textContent);
  const modo = new RegExp(`^${textos.menus.modo}`);
  const quien = new RegExp(`^${textos.menus.quien}`);
  await usuario.click(boton(modo));
  expect(opciones()).toEqual([expect.stringContaining("Plan"), expect.stringContaining("Auto")]);
  await usuario.keyboard("{Escape}");
  const afinar = async () => {
    await usuario.click(boton(quien));
    await usuario.click(screen.getByRole("menuitem", { name: textos.menus.modeloYEsfuerzo }));
  };
  await afinar();
  // Sin un modelo elegido no hay esfuerzos que ofrecer.
  expect(opciones()).not.toContain("Bajo");
  await usuario.click(screen.getByRole("menuitemradio", { name: /Opus/ }));
  await afinar();
  expect(opciones().slice(-4)).toEqual([textos.esfuerzos.deSiempre, "Bajo", "Muy alto", "raro"]);
  await usuario.click(screen.getByRole("menuitemradio", { name: "Muy alto" }));

  await usuario.click(boton(/^Dos/));
  await caja();
  expect(boton(quien).textContent).toBe("Claude");
  await usuario.click(boton(/^Uno/));
  await usuario.type(await caja(), "va{Enter}");
  expect(puente.enviar).toHaveBeenLastCalledWith(1, { texto: "va", ia: "Claude", modelo: "opus", esfuerzo: "xhigh", modo: "Auto" });
});

test("carga 200 y pide los anteriores al acercarse arriba, sin mover lo que se lee", async () => {
  const { puente } = doble();
  const ultimos = Array.from({ length: 200 }, (_, i) => texto(101 + i, `${101 + i} `, 2));
  puente.historia.mockImplementation(async (_h, antes) => (antes === null ? ultimos : [texto(100, "lo más viejo")]));
  const { container } = render(<App puente={puente} vista="hilo" />);
  await waitFor(() => expect(cuerpo()).toContain("300"));
  expect(puente.historia).toHaveBeenCalledWith(1, null, 200);

  const vista = container.querySelector<HTMLElement>(".hilo-vista")!;
  Object.defineProperty(vista, "clientHeight", { value: 500 });
  Object.defineProperty(vista, "scrollHeight", { get: () => (cuerpo().includes("lo más viejo") ? 1300 : 1000) });
  vista.scrollTop = 100;
  fireEvent.scroll(vista);
  expect(boton(textos.hilo.irAlFinal)).toBeTruthy();
  await screen.findByText("lo más viejo");
  expect(puente.historia).toHaveBeenLastCalledWith(1, 101, 200);
  expect(vista.scrollTop).toBe(400);
  fireEvent.click(boton(textos.hilo.irAlFinal));
  expect(vista.scrollTop).toBe(1300);
});

test.each(["proyectos", "historia"] as const)("si falla %s, se dice y se puede reintentar", async (metodo) => {
  const usuario = userEvent.setup();
  const { puente } = doble({ eventos: [texto(1, "ya volvió")] });
  puente[metodo].mockRejectedValueOnce({ tipo: "Base", dato: "disco" });
  render(<App puente={puente} vista="hilo" />);
  await usuario.click(await screen.findByRole("button", { name: textos.fallo.reintentar }));
  expect(await screen.findByText("ya volvió")).toBeTruthy();
});

test("se puede leer y escribir mientras se revisan las IAs", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ eventos: [texto(1, "ya estaba")] });
  puente.motores.mockReturnValue(new Promise(() => {}));
  render(<App puente={puente} vista="hilo" />);
  expect(await screen.findByText("ya estaba")).toBeTruthy();
  expect(screen.getByText(textos.motores.revisandoCorto)).toBeTruthy();
  await usuario.type(await caja(), "hola{Enter}");
  expect(puente.enviar).toHaveBeenCalledWith(1, { texto: "hola", ia: null, modelo: null, esfuerzo: null, modo: "Auto" });
});

test("si la IA del proyecto no está disponible, se dice y no hay caja", async () => {
  const { puente } = doble({ motores: [motor({ version: null, problema: "No está instalado.", modos: [] })] });
  render(<App puente={puente} vista="hilo" />);
  expect(await screen.findByRole("heading", { name: textos.hilo.sinIa("Claude") })).toBeTruthy();
  expect(screen.queryByRole("textbox")).toBeNull();
});

test("Detener sigue a la mano aunque la IA deje de estar disponible", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ estado: { tipo: "Trabajando" }, motores: [motor({ version: null, problema: "no respondió" })] });
  render(<App puente={puente} vista="hilo" />);
  await screen.findByText(textos.hilo.sinIa("Claude"));
  await usuario.click(boton(textos.caja.detener));
  expect(puente.detener).toHaveBeenCalledWith(1);
});

test("lo que se escribe mientras sale un envío queda como borrador", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")] });
  let salio = () => {};
  puente.enviar.mockImplementation((_h, envio) => new Promise((r) => (salio = () => r({ id: 1, envio, autor: "Persona" }))));
  render(<App puente={puente} vista="hilo" />);
  await usuario.type(await caja(), "uno{Enter} y algo más");
  await act(async () => salio());
  await usuario.click(screen.getByRole("button", { name: /^Dos/ }));
  await usuario.click(screen.getByRole("button", { name: /^Uno/ }));
  expect((await caja()).value).toBe("uno y algo más");
});

test("lo escrito no se pierde al cambiar de proyecto ni pasa al otro", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")] });
  render(<App puente={puente} vista="hilo" />);
  await usuario.type(await caja(), "a medias");
  await usuario.click(boton(/^Dos/));
  expect((await caja()).value).toBe("");
  await usuario.click(boton(/^Uno/));
  expect((await caja()).value).toBe("a medias");
});

test("RF-27: sin ningún proyecto también se ve cuánto lleva cada IA", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ proyectos: [], hilos: [] });
  render(<App puente={puente} />);
  expect(await screen.findByRole("heading", { level: 1, name: "Elige una carpeta" })).toBeTruthy();
  await usuario.click(screen.getByRole("button", { name: new RegExp(`^${textos.motores.tusIas}`) }));
  expect(await screen.findByText(textos.motores.cuantoLlevas)).toBeTruthy();
});
