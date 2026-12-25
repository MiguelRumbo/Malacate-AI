import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Copia, Hilo } from "../contratos";
import { textos } from "../textos/es";
import { doble, ev, hiloAparte, motor, proyecto, solicitud } from "./doble";

const n = textos.abrirHilo;
const a = textos.acciones;
const conGit = (cambios: number) => ({ repositorio: null, carpeta: "/p/Uno", git: { rama: "main", cambios }, instalar: null });
const copia = (hilo: Hilo): Copia => ({ carpeta: hilo.copia!, rama: "hilo/pago", estado: { tipo: "Sana", dato: { cambios: 0, adelante: 0 } }, movida: 0 });
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble(datos);
  const vista = render(<App puente={todo.puente} />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  return { usuario, ...vista, ...todo };
}

test("RF-31: se abre un hilo solo con teclado y avisa lo que no viaja", async () => {
  const { usuario, puente } = await abrir({ entorno: conGit(2), motores: [motor()] });
  boton(n.abrir).focus();
  await usuario.keyboard("{Enter}");
  expect(await screen.findByText(n.sinGuardar(2))).toBeTruthy();
  expect(boton(n.empezar).disabled).toBe(true);
  await usuario.type(screen.getByLabelText(n.titulo), "Pago con tarjeta");
  await usuario.type(screen.getByLabelText(n.objetivo), "Cobrar con tarjeta");
  await usuario.type(screen.getByLabelText(n.titulo), "{Enter}");
  expect(puente.abrirHilo).toHaveBeenCalledWith(1, {
    repositorio: null,
    agente: null,
    titulo: "Pago con tarjeta",
    envio: expect.objectContaining({ texto: "Cobrar con tarjeta", modo: "Auto" }),
  });
  // Queda abierto y en la barra.
  expect(await within(screen.getByRole("list", { name: textos.proyectos.hilos("Uno") })).findByText("Pago con tarjeta")).toBeTruthy();
  await usuario.type(await screen.findByRole("textbox", { name: textos.caja.etiqueta }), "sigue{Enter}");
  expect(puente.enviar.mock.calls[0]![0]).toBe(41);
});

test("RF-31: sin Git lo explica y no ofrece abrir; si falla, no pierde lo escrito", async () => {
  const sin = await abrir();
  await sin.usuario.click(boton(n.abrir));
  expect(await screen.findByRole("heading", { name: n.sinGit })).toBeTruthy();
  expect(screen.queryByLabelText(n.titulo)).toBeNull();
  sin.unmount();

  const { usuario, puente } = await abrir({ entorno: conGit(0) });
  puente.abrirHilo.mockRejectedValue({ tipo: "Git", dato: "Falta un commit" });
  await usuario.click(boton(n.abrir));
  await usuario.type(await screen.findByLabelText(n.titulo), "Pago");
  await usuario.type(screen.getByLabelText(n.objetivo), "Cobrar");
  await usuario.click(boton(n.empezar));
  expect((await screen.findByRole("alert")).textContent).toContain("Falta un commit");
  expect(screen.getByLabelText<HTMLTextAreaElement>(n.objetivo).value).toBe("Cobrar");
});

test("RF-34: el hilo entrega y su resumen se lee en el chat del proyecto como texto", async () => {
  const hilo = hiloAparte();
  const entrega = { hilo: 30, titulo: "Pago con tarjeta", ia: "Claude" as const, resumen: "Ya **cobra**.", archivos: ["pago.ts", "banco.ts"], total: 7, rama: "hilo/pago" };
  const { usuario, puente, avisar } = await abrir({ hilos: [hilo], eventos: [ev(1, { tipo: "Entrega", dato: entrega }, 0)] });
  expect((await screen.findByText("cobra")).tagName).toBe("STRONG");
  expect(screen.getByText(textos.hilo.entregaArchivos(7))).toBeTruthy();
  expect(screen.getByText("pago.ts")).toBeTruthy();
  expect(screen.getByText("hilo/pago")).toBeTruthy();

  await usuario.click(boton(/^Pago con tarjeta/));
  await usuario.click(await screen.findByRole("button", { name: n.entregar }));
  await usuario.click(await screen.findByRole("button", { name: textos.juntar.solo }));
  expect(puente.juntarHilo).not.toHaveBeenCalled();
  expect(puente.terminarHilo).toHaveBeenCalledWith(30);
  act(() => avisar({ tipo: "Hilo", dato: { ...hilo, situacion: "Terminado" } }));
  expect(await screen.findByText(n.entregado)).toBeTruthy();
  // Sale de la barra, no de Trabajo.
  expect(within(screen.getByRole("list", { name: textos.proyectos.hilos("Uno") })).queryByText("Pago con tarjeta")).toBeNull();
});

test("RF-36: cada acción dice su efecto, y con la IA en marcha solo se puede pausar", async () => {
  const hilo = hiloAparte({ estado: { tipo: "Trabajando" } });
  const { usuario, puente, avisar } = await abrir({ hilos: [hilo], copias: [copia(hilo)] });
  await usuario.click(boton("Trabajo"));
  await usuario.click(await screen.findByText(a.ver));
  expect(screen.getByText(a.pausar.efecto)).toBeTruthy();
  expect(screen.queryByRole("button", { name: /^Borrar/ })).toBeNull();
  await usuario.click(boton("Pausar: Pago con tarjeta"));
  expect(puente.detener).toHaveBeenCalledWith(30);

  act(() => avisar({ tipo: "HiloEstado", dato: { hilo: 30, estado: { tipo: "Listo" } } }));
  expect(screen.getByText(a.archivar.efecto)).toBeTruthy();
  puente.borrarHilo.mockRejectedValueOnce({ tipo: "Ocupado" });
  await usuario.click(boton("Borrar: Pago con tarjeta"));
  expect((await screen.findByRole("alert")).textContent).toBe(textos.errores.Ocupado);
  await usuario.click(boton("Borrar: Pago con tarjeta"));
  expect(puente.borrarHilo).toHaveBeenCalledTimes(2);
});

test("RF-43: de la papelera se restaura, y borrar para siempre pregunta con nombre y número", async () => {
  const hilo = hiloAparte({ situacion: "EnPapelera" });
  const { usuario, puente, avisar } = await abrir({ hilos: [hilo], entorno: conGit(3) });
  await usuario.click(boton("Trabajo"));
  await usuario.click(await screen.findByRole("button", { name: `${a.restaurar.nombre}: Pago con tarjeta` }));
  expect(puente.restaurarHilo).toHaveBeenCalledWith(30);

  await usuario.click(boton(`${a.vaciar.nombre}: Pago con tarjeta`));
  expect(await screen.findByText(a.vaciar.pregunta("Pago con tarjeta"))).toBeTruthy();
  expect(screen.getByText(/Hay 3 archivos sin guardar/)).toBeTruthy();
  expect(puente.vaciarHilo).not.toHaveBeenCalled();
  // El foco empieza en lo que no borra.
  expect(document.activeElement).toBe(boton(a.vaciar.no));
  await usuario.keyboard("{Enter}");
  expect(puente.vaciarHilo).not.toHaveBeenCalled();
  await usuario.click(boton(`${a.vaciar.nombre}: Pago con tarjeta`));
  await usuario.click(await screen.findByRole("button", { name: a.vaciar.si }));
  expect(puente.vaciarHilo).toHaveBeenCalledWith(30);
  act(() => avisar({ tipo: "Hilo", dato: { ...hilo, situacion: "Vaciado" } }));
  expect(screen.queryByText("Pago con tarjeta")).toBeNull();
});

test("RF-35: una lista junta lo que espera de todos los proyectos", async () => {
  const roto = hiloAparte({ id: 31, proyecto: 2, titulo: "Correo", estado: { tipo: "Interrumpido", dato: { tipo: "Error", dato: "x" } } });
  const detenido = hiloAparte({ id: 32, proyecto: 2, titulo: "Fotos", estado: { tipo: "Interrumpido", dato: { tipo: "Detenido" } } });
  const { usuario, puente, avisar } = await abrir({
    proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")],
    hilos: [hiloAparte(), roto, detenido],
    pendientes: [solicitud("git push", 30)],
  });
  await usuario.click(await screen.findByRole("button", { name: /^Te necesita/ }));
  expect(screen.getByLabelText(textos.necesita.cuantos(2))).toBeTruthy();
  expect(screen.getAllByRole("region", { name: /: / }).map((r) => r.getAttribute("aria-label"))).toEqual(["Uno: Pago con tarjeta", "Dos: Correo"]);
  // Se responde ahí mismo.
  await usuario.click(within(screen.getByRole("region", { name: "Uno: Pago con tarjeta" })).getByRole("button", { name: textos.permiso.permitir }));
  expect(puente.resolverPermiso).toHaveBeenCalledWith(7, true);
  act(() => avisar({ tipo: "PermisoResuelto", dato: { id: 7, respuesta: "Permitida" } }));
  await waitFor(() => expect(screen.getByLabelText(textos.necesita.cuantos(1))).toBeTruthy());
  await usuario.click(boton("Abrir el hilo: Correo"));
  expect(await screen.findByRole("heading", { level: 1, name: "Dos" })).toBeTruthy();
});

test("RF-40: rf_40_al_terminar_dice_que_falta_y_lo_lleva_al_proyecto", async () => {
  const hilo = hiloAparte();
  const j = textos.juntar;
  const { usuario, puente } = await abrir({ hilos: [hilo], copias: [{ ...copia(hilo), estado: { tipo: "Sana", dato: { cambios: 2, adelante: 1 } } }] });
  await usuario.click(boton(/^Pago con tarjeta/));
  await usuario.click(await screen.findByRole("button", { name: n.entregar }));
  expect(await screen.findByText(j.falta(2, 1))).toBeTruthy();
  // Si choca no se termina: todavía hay algo que decidir.
  puente.juntarHilo.mockResolvedValueOnce({ rama: "main", archivos: 0, choca: ["pago\u202E.ts"] });
  await usuario.click(boton(j.yTerminar));
  expect(await screen.findByText("pago\\u{202E}.ts")).toBeTruthy();
  expect(puente.terminarHilo).not.toHaveBeenCalled();
  await usuario.click(boton(j.yTerminar));
  expect(await screen.findByText(j.listo(1, "main"))).toBeTruthy();
  expect(puente.terminarHilo).toHaveBeenCalledWith(30);
});

test("RF-31: rf_31_el_proyecto_y_conversacion_llevan_al_chat_principal", async () => {
  const { usuario } = await abrir({ hilos: [hiloAparte()] });
  const enHilo = () => screen.findByPlaceholderText(textos.caja.pedirEn("Uno", "Pago con tarjeta"));
  const enChat = () => screen.findByPlaceholderText(textos.caja.pedirEn("Uno", null));
  await enChat();
  await usuario.click(boton(/^Pago con tarjeta/));
  await enHilo();
  await usuario.click(boton(textos.pestanas.hilo));
  await enChat();
  await usuario.click(boton(/^Pago con tarjeta/));
  await enHilo();
  await usuario.click(boton(/^Uno/));
  await enChat();
});

test("RF-31: rf_31_ofrece_instalar_las_librerias_en_la_terminal_de_la_persona", async () => {
  const entorno = { repositorio: null, carpeta: "/copias/pago", git: { rama: "hilo/pago", cambios: 0 }, instalar: "npm ci --ignore-scripts" };
  const { usuario, puente } = await abrir({ hilos: [hiloAparte()], entorno });
  await usuario.click(boton(/^Pago con tarjeta/));
  await usuario.click(await screen.findByRole("button", { name: textos.librerias.instalar }));
  expect(puente.escribirTerminal).toHaveBeenCalledWith(30, "npm ci --ignore-scripts\r");
  expect(await screen.findByText(textos.librerias.corriendo)).toBeTruthy();
});
