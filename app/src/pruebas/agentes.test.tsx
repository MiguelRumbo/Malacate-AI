import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import { textos } from "../textos/es";
import { agente, doble, ev, hiloAparte, motor, proyecto } from "./doble";

const t = textos.agentes;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const conCodex = agente({ id: 6, ficha: { ...agente().ficha, nombre: "Cuida", figura: "hexagono", ia: "Codex" } });

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: [proyecto(1, "Uno")], motores: [motor()], agentes: [agente(), conCodex], entorno: { repositorio: null, carpeta: "/p/Uno", git: { rama: "main", cambios: 0 }, instalar: null }, ...datos });
  render(<App puente={todo.puente} />);
  await usuario.click(await screen.findByRole("button", { name: textos.pestanas.equipo }));
  await usuario.click(boton(textos.equipo.agentes));
  return { usuario, ...todo };
}

test("RF-51: rf_51_cada_agente_dice_que_hace_y_en_que_anda", async () => {
  const trabaja = hiloAparte({ agente: 5, estado: { tipo: "Trabajando" } });
  const { usuario } = await abrir({ hilos: [trabaja, hiloAparte({ id: 31, titulo: "Correo", agente: 5 })] });
  // La figura es adorno: el nombre del botón lo dice todo.
  await usuario.click(await screen.findByRole("button", { name: t.tarjeta("Revisa", `${textos.ias.Claude}, ${textos.estados.trabajando}`) }));
  const detalle = screen.getByRole("complementary", { name: "Revisa" });
  expect(within(detalle).getByText("Busca errores graves.")).toBeTruthy();
  expect(within(detalle).getByText(t.laQueToque(textos.tareas.Revisar))).toBeTruthy();
  expect(within(detalle).getAllByRole("listitem")).toHaveLength(2);
  // Codex no está en este proyecto.
  await usuario.click(boton(t.tarjeta("Cuida", t.libre)));
  expect(within(screen.getByRole("complementary", { name: "Cuida" })).getByText(t.fuera)).toBeTruthy();
});

test("RF-51: rf_51_se_crea_uno_y_un_error_no_borra_lo_escrito", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(await screen.findByRole("button", { name: t.nuevo }));
  expect(boton(t.guardar).disabled).toBe(true);
  await usuario.type(screen.getByLabelText(t.nombre), "Traduce");
  await usuario.type(screen.getByLabelText(t.instrucciones), "Al inglés");
  await usuario.click(screen.getByRole("radio", { name: t.figuras.triangulo }));
  puente.crearAgente.mockRejectedValueOnce({ tipo: "YaEsta" });
  await usuario.click(boton(t.guardar));
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.YaEsta);
  expect(screen.getByLabelText<HTMLInputElement>(t.nombre).value).toBe("Traduce");
  await usuario.click(boton(t.guardar));
  expect(puente.crearAgente).toHaveBeenLastCalledWith(1, { nombre: "Traduce", figura: "triangulo", instrucciones: "Al inglés", tarea: "Implementar", modo: "Auto", ia: null });
  await waitFor(() => expect(screen.queryByLabelText(t.nombre)).toBeNull());
});

test("RF-51: rf_51_quitar_pregunta_y_apagado_no_se_le_pide", async () => {
  const { usuario, puente } = await abrir({ agentes: [agente({ encendido: false })] });
  await usuario.click(await screen.findByRole("button", { name: t.tarjeta("Revisa", t.apagado) }));
  expect(screen.queryByRole("button", { name: t.pedirle })).toBeNull();
  await usuario.click(boton(t.encender));
  expect(puente.encenderAgente).toHaveBeenCalledWith(5, true);
  await usuario.click(boton(t.quitar));
  expect(document.activeElement).toBe(boton(t.no));
  await usuario.click(boton(t.no));
  expect(document.activeElement).toBe(boton(t.quitar));
  expect(puente.quitarAgente).not.toHaveBeenCalled();
  await usuario.click(boton(t.quitar));
  await usuario.click(boton(t.si));
  expect(puente.quitarAgente).toHaveBeenCalledWith(5);
});

test("RF-51: rf_51_pedirle_algo_abre_su_hilo_con_su_ficha", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(await screen.findByRole("button", { name: t.tarjeta("Cuida", t.libre) }));
  await usuario.click(boton(t.pedirle));
  expect(await screen.findByText(t.lleva(textos.modos.Plan.nombre, textos.ias.Codex))).toBeTruthy();
  await usuario.type(screen.getByLabelText(textos.abrirHilo.titulo), "Pago");
  await usuario.type(screen.getByLabelText(textos.abrirHilo.objetivo), "Mira el pago");
  await usuario.click(boton(textos.abrirHilo.empezar));
  expect(puente.abrirHilo).toHaveBeenCalledWith(1, { titulo: "Pago", repositorio: null, agente: 6, envio: { texto: "Mira el pago", ia: null, modelo: null, esfuerzo: null, modo: "Plan" } });
});

test("un_aviso_que_llega_antes_que_la_respuesta_no_se_pierde", async () => {
  const { usuario, puente, avisar } = await abrir();
  const nuevo = hiloAparte({ id: 91, titulo: "Pago", ia: null, agente: 5 });
  puente.abrirHilo.mockImplementationOnce(async () => {
    act(() => {
      avisar({ tipo: "Hilo", dato: nuevo });
      avisar({ tipo: "HiloEvento", dato: { hilo: 91, evento: ev(1, { tipo: "Inicio", dato: { ia: "Codex", modelo: null, esfuerzo: null, modo: "Plan", paquete: null } }) } });
    });
    return { hilo: nuevo, sin_guardar: 0, con_lfs: false };
  });
  await usuario.click(await screen.findByRole("button", { name: t.tarjeta("Revisa", t.libre) }));
  await usuario.click(boton(t.pedirle));
  await usuario.type(screen.getByLabelText(textos.abrirHilo.titulo), "Pago");
  await usuario.type(screen.getByLabelText(textos.abrirHilo.objetivo), "Mira");
  await usuario.click(boton(textos.abrirHilo.empezar));
  const lista = screen.getByRole("list", { name: textos.proyectos.hilos("Uno") });
  await waitFor(() => expect(lista.querySelector(".ia-Codex")).toBeTruthy());
});
