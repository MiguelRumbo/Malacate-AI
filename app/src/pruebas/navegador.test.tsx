import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vitest";
import { App } from "../App";
import type { Hilo, Vista } from "../contratos";
import { textos } from "../textos/es";
import { doble, hiloAparte } from "./doble";

const t = textos.navegador;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const pagina = "http://localhost:5173/";
const vista = (mas: Partial<Vista> = {}): Vista => ({ pagina, senalando: false, senalado: null, detenida: null, ...mas });

beforeEach(() => {
  window.innerWidth = 1440;
  localStorage.clear();
});

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble({ hilos: [hiloAparte()], ...datos });
  render(<App puente={todo.puente} />);
  await usuario.click(await screen.findByRole("button", { name: /^Pago con tarjeta/ }));
  return { usuario, ...todo };
}

test("rf_46_se_senala_algo_y_la_nota_llega_al_hilo", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(screen.getByRole("tab", { name: "Navegador" }));
  puente.vistaLeer.mockResolvedValue(vista());
  await usuario.click(await screen.findByRole("button", { name: "localhost:5173" }));
  expect(puente.vistaAbrir).toHaveBeenCalledWith("5173");
  const senalado = { pagina, selector: "#pagar", nombre: "button Pagar\u202E", html: "<button>" };
  await usuario.click(await screen.findByRole("button", { name: t.senalar }));
  expect(puente.vistaSenalar).toHaveBeenCalledWith(true);
  puente.vistaLeer.mockResolvedValueOnce(vista({ senalado }));
  // Lo que dice la página se ve como es.
  expect(await screen.findByText("button Pagar\\u{202E}")).toBeTruthy();
  expect(puente.anotar).not.toHaveBeenCalled();
  await usuario.type(screen.getByRole("textbox", { name: t.nota }), "Más grande");
  await usuario.click(boton(t.agregar));
  expect(puente.anotar).toHaveBeenCalledWith(30, { tipo: "Elemento", dato: { ...senalado, imagen: null } }, "Más grande");
  await waitFor(() => expect(puente.notas).toHaveBeenCalledTimes(2));
  expect(puente.enviarNotas).not.toHaveBeenCalled();
});

test("rf_46_la_nota_lleva_como_se_ve_y_se_puede_quitar", async () => {
  const { usuario, puente } = await abrir();
  URL.createObjectURL = () => "blob:x";
  URL.revokeObjectURL = () => {};
  await usuario.click(screen.getByRole("tab", { name: "Navegador" }));
  puente.vistaFoto.mockResolvedValue(8);
  const senalado = { pagina, selector: "#pagar", nombre: "button Pagar", html: "<button>" };
  // Deja de señalar en la misma lectura en que llega lo elegido.
  puente.vistaLeer.mockResolvedValue(vista()).mockResolvedValueOnce(vista({ senalando: true })).mockResolvedValueOnce(vista({ senalado }));
  await usuario.click(await screen.findByRole("button", { name: "localhost:5173" }));
  expect(await screen.findByRole("button", { name: textos.imagenes.agrandar(t.foto) }, { timeout: 4000 })).toBeTruthy();
  expect(puente.vistaFoto).toHaveBeenCalledWith(1);
  await usuario.type(screen.getByRole("textbox", { name: t.nota }), "Más grande");
  await usuario.click(boton(t.agregar));
  expect(puente.anotar).toHaveBeenLastCalledWith(30, { tipo: "Elemento", dato: { ...senalado, imagen: 8 } }, "Más grande");

  puente.vistaLeer.mockResolvedValueOnce(vista({ senalado }));
  await usuario.click(await screen.findByRole("button", { name: t.sinFoto }, { timeout: 4000 }));
  await usuario.type(screen.getByRole("textbox", { name: t.nota }), "Otra");
  await usuario.click(boton(t.agregar));
  expect(puente.anotar).toHaveBeenLastCalledWith(30, { tipo: "Elemento", dato: { ...senalado, imagen: null } }, "Otra");
});

test("rf_46_una_direccion_de_fuera_no_se_abre_y_una_salida_se_dice", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(screen.getByRole("tab", { name: "Navegador" }));
  puente.vistaAbrir.mockRejectedValueOnce({ tipo: "Afuera" });
  await usuario.type(await screen.findByRole("textbox", { name: t.direccion }), "ejemplo.test");
  await usuario.click(boton(t.abrir));
  expect(await screen.findByText(t.errores.Afuera)).toBeTruthy();
  puente.vistaLeer.mockResolvedValue(vista());
  puente.vistaLeer.mockResolvedValueOnce(vista({ detenida: "https://ejemplo.test" }));
  await usuario.click(boton(t.abrir));
  expect(await screen.findByText(t.detenida("https://ejemplo.test"))).toBeTruthy();
});

test("rnf_06_apagada_no_hay_pestana_ni_con_el_teclado", async () => {
  localStorage.setItem("malacate.pestana.1", '"navegador"');
  const { puente } = await abrir({ ajustes: { apariencia: "Sistema", fondo: "Tejido", hilos_a_la_vez: 3, ayudantes: true, github: true, vista: false, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, nube: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 } });
  await waitFor(() => expect(screen.queryByRole("tab", { name: "Navegador" })).toBeNull());
  fireEvent.keyDown(window, { code: "Digit5", key: "5", altKey: true });
  expect(screen.getByRole("tab", { name: "Detalles" }).getAttribute("aria-selected")).toBe("true");
  expect(puente.vistaServidores).not.toHaveBeenCalled();
});

test("rf_70_la_persona_toma_el_control_y_lo_devuelve", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({ hilos: [hiloAparte()] });
  const de = (tomada: boolean) => ({ direccion: "https://ejemplo.com/a", tomada, ultimo: "Pulsó botón «Ver\u202E»" });
  puente.paginaDeIa.mockImplementation(async (hilo) => (hilo === 30 ? de(false) : null));
  render(<App puente={puente} />);
  await usuario.click(await screen.findByRole("button", { name: /^Pago con tarjeta/ }));
  expect(await screen.findByText(textos.paginaIa.usa("ejemplo.com"))).toBeTruthy();
  expect(screen.getByText("Pulsó botón «Ver\\u{202E}»")).toBeTruthy();
  puente.paginaDeIa.mockResolvedValue(de(true));
  await usuario.click(boton(textos.paginaIa.tomar));
  expect(puente.tomarPagina).toHaveBeenCalledWith(30, true);
  expect(await screen.findByText(textos.paginaIa.espera)).toBeTruthy();
  await usuario.click(boton(textos.paginaIa.devolver));
  expect(puente.tomarPagina).toHaveBeenLastCalledWith(30, false);
  puente.paginaDeIa.mockResolvedValue(null);
  await usuario.click(boton(textos.paginaIa.cerrar));
  await waitFor(() => expect(screen.queryByText(textos.paginaIa.espera)).toBeNull());
});

test("rf_70_un_sitio_se_pregunta_y_se_puede_recordar", async () => {
  const pide = { id: 5, hilo: 30, accion: { tipo: "Navegar" as const, dato: { paso: "Abrir" as const, sitio: "ejemplo.com", propio: false, que: "https://ejemplo.com/a" } }, motivo: "Abre un sitio de internet", creada: 0, recordable: true, programas: [] };
  const { usuario, puente } = await abrir({ pendientes: [pide] });
  expect((await screen.findAllByText(textos.permiso.navegar.Abrir)).length).toBeGreaterThan(0);
  await usuario.click(screen.getAllByRole("button", { name: textos.permiso.siempre.Navegar.nombre })[0]!);
  expect(puente.permitirSiempre).toHaveBeenCalledWith(5);
});

test("rf_46_pedir_ahora_manda_la_nota_y_la_pagina_se_recarga_al_terminar", async () => {
  const { usuario, puente, avisar } = await abrir();
  await usuario.click(screen.getByRole("tab", { name: "Navegador" }));
  puente.vistaLeer.mockResolvedValue(vista());
  await usuario.click(await screen.findByRole("button", { name: "localhost:5173" }));
  expect(await screen.findByText(t.enCopia)).toBeTruthy();
  await usuario.click(await screen.findByRole("button", { name: t.senalar }));
  puente.vistaLeer.mockResolvedValueOnce(vista({ senalado: { pagina, selector: "#pagar", nombre: "button Pagar", html: "" } }));
  await usuario.type(await screen.findByRole("textbox", { name: t.nota }, { timeout: 4000 }), "Más grande");
  await usuario.click(boton(t.pedirYa));
  await waitFor(() => expect(puente.enviarNotas).toHaveBeenCalledTimes(1));
  expect(puente.anotar).toHaveBeenCalledTimes(1);
  expect(puente.vistaRecargar).not.toHaveBeenCalled();
  const poner = async (estado: Hilo["estado"]) => act(async () => avisar({ tipo: "Hilo", dato: hiloAparte({ estado }) }));
  await poner({ tipo: "Trabajando" });
  await waitFor(() => expect(screen.getAllByText(textos.estados.trabajando).length).toBeGreaterThan(0));
  await poner({ tipo: "Listo" });
  await waitFor(() => expect(puente.vistaRecargar).toHaveBeenCalledTimes(1));
});
