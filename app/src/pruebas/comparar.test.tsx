import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vitest";
import { App } from "../App";
import type { Hilo } from "../contratos";
import { textos } from "../textos/es";
import { candidata, comparacion, doble, hiloAparte, motor, proyecto } from "./doble";

const t = textos.comparar;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const dos = [{ ...proyecto(1, "Uno"), reglas: { ...proyecto(1, "Uno").reglas, ias: ["Claude" as const, "Codex" as const] } }];
const motores = [motor(), motor({ ia: "Codex" })];
const hoja = (c: HTMLElement) => c.querySelector<HTMLElement>(".app-hoja")!;

beforeEach(() => {
  window.innerWidth = 1440;
  localStorage.clear();
});

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: dos, motores, entorno: { repositorio: null, carpeta: "/p/Uno", git: { rama: "main", cambios: 0 }, instalar: null }, ...datos });
  const vista = render(<App puente={todo.puente} />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  return { usuario, ...vista, ...todo };
}

test("RF-61: se pide a dos IAs distintas y antes de empezar dice que cuesta dos trabajos", async () => {
  const { usuario, puente, container } = await abrir();
  await usuario.click(screen.getAllByRole("button", { name: textos.abrirHilo.abrir })[0]!);
  await usuario.type(await screen.findByLabelText(textos.abrirHilo.titulo), "Buscar por color");
  await usuario.type(screen.getByLabelText(textos.abrirHilo.objetivo), "Que se pueda buscar por color");
  expect(screen.queryByText(t.cuesta)).toBeNull();
  await usuario.click(await screen.findByRole("checkbox", { name: t.cual }));
  expect(screen.getByText(t.cuesta)).toBeTruthy();
  await usuario.click(boton(t.empezar));
  expect(puente.abrirHilo).not.toHaveBeenCalled();
  const [id, que] = puente.comparar.mock.calls[0]!;
  expect([id, que.titulo, que.ias.map((i) => i.ia)]).toEqual([1, "Buscar por color", ["Claude", "Codex"]]);
  expect(await screen.findByRole("heading", { name: new RegExp(t.trabajan) })).toBeTruthy();
  expect(hoja(container).textContent).not.toMatch(/Claude|Codex/);
  await usuario.click(boton(t.detener));
  expect(puente.detenerComparacion).toHaveBeenCalledWith(7);
});

test("RF-61: nada dice cuál es cuál hasta elegir, y al elegir se revela", async () => {
  const suyos: Hilo[] = [hiloAparte({ id: 30, titulo: "Buscar por color" })];
  const { usuario, puente, container, avisar } = await abrir({ comparaciones: [comparacion()] });
  const fila = await screen.findByRole("button", { name: /Buscar por color/ });
  expect(fila.textContent).toContain(t.lista);
  expect(fila.className).toBe("barra-hilo");
  await usuario.click(fila);
  expect(screen.getByRole("heading", { name: t.titulo })).toBeTruthy();
  expect(container.querySelector(".comparar [class*='ia-']")).toBeNull();
  expect(hoja(container).textContent).not.toMatch(/Claude|Codex/);
  // Ningún botón se ve preferido.
  expect(container.querySelector(".comparar .principal")).toBeNull();

  await usuario.click(boton(`${t.verCambios}: A`));
  expect(puente.detalleComparado).toHaveBeenCalledWith(7, "A", 0);
  expect(await screen.findByText("color();")).toBeTruthy();

  await usuario.click(boton(t.elegir("A")));
  expect(puente.elegirComparada).toHaveBeenCalledWith(7, { tipo: "Una", dato: "A" });
  expect(await screen.findByRole("heading", { name: t.elegiste("A", "Codex") })).toBeTruthy();
  expect(within(screen.getByRole("region", { name: t.opcion("B") })).getByText(t.enPapelera)).toBeTruthy();
  expect(screen.queryByRole("button", { name: t.elegir("B") })).toBeNull();
  avisar({ tipo: "Hilo", dato: suyos[0]! });
  await usuario.click(boton(t.abrirHilo));
  await waitFor(() => expect(screen.getByRole("textbox", { name: textos.caja.etiqueta })).toBeTruthy());
});

test("RF-61: si una no terminó se dice, y se puede intentar otra vez", async () => {
  const rota = comparacion({ partes: [candidata("A"), candidata("B", { falla: { tipo: "SinCuota" }, resumen: "", cambios: { archivos: [], total: 0 } })] });
  const { usuario, puente } = await abrir({ comparaciones: [rota] });
  await usuario.click(await screen.findByRole("button", { name: /Buscar por color/ }));
  expect(screen.getByText(t.noCuenta)).toBeTruthy();
  expect(screen.getByText(t.fallas.SinCuota)).toBeTruthy();
  await usuario.click(boton(t.seguir));
  expect(puente.seguirComparacion).toHaveBeenCalledWith(7);
  puente.elegirComparada.mockRejectedValueOnce({ tipo: "Hilo", dato: { tipo: "Git", dato: "La carpeta está en uso" } });
  await usuario.click(boton(t.ninguna));
  expect((await screen.findByRole("alert")).textContent).toContain("La carpeta está en uso");
  expect(boton(t.elegir("A"))).toBeTruthy();
});

test("RF-61: un permiso de una comparación se contesta desde Te necesita", async () => {
  const pide = { id: 9, hilo: 99, accion: { tipo: "Ejecutar" as const, dato: { comando: "git push", carpeta: null } }, motivo: "publica", creada: 0, recordable: false, programas: [] };
  const { usuario, puente } = await abrir({ comparaciones: [comparacion({ en_marcha: true, piden: [pide], partes: [] })], pendientes: [pide] });
  await usuario.click(await screen.findByRole("button", { name: new RegExp(textos.necesita.titulo) }));
  const caso = await screen.findByRole("region", { name: "Uno: Buscar por color" });
  await usuario.click(within(caso).getByRole("button", { name: textos.permiso.negar }));
  expect(puente.resolverPermiso).toHaveBeenCalledWith(9, false);
});

test("RNF-06: apagada en Ajustes, no se ofrece", async () => {
  const { usuario } = await abrir({ ajustes: { apariencia: "Sistema", fondo: "Tejido", hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: false, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, nube: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 } });
  await usuario.click(screen.getAllByRole("button", { name: textos.abrirHilo.abrir })[0]!);
  await screen.findByLabelText(textos.abrirHilo.titulo);
  expect(screen.queryByRole("checkbox", { name: t.cual })).toBeNull();
});
