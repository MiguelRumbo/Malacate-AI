import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import { explicarEscritorio, textos } from "../textos/es";
import { doble, hiloAparte } from "./doble";

const t = textos.escritorio;
const pide = { id: 5, hilo: 30, accion: { tipo: "Manejar" as const, dato: { paso: "Pedir" as const, ventana: "", delicado: false, que: "Blender, para hacer la casa" } }, motivo: "Lo que se vea va a la IA", creada: 0, recordable: false, programas: [] };
const boton = (name: string) => screen.findByRole("button", { name });
const trabajando = { ...hiloAparte(), estado: { tipo: "Trabajando" as const } };

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  URL.createObjectURL = () => "blob:x";
  URL.revokeObjectURL = () => {};
  const usuario = userEvent.setup();
  const todo = doble({ hilos: [trabajando], ...datos });
  render(<App puente={todo.puente} vista="hilo" />);
  await usuario.click(await screen.findByRole("button", { name: /^Pago con tarjeta/ }));
  return { usuario, ...todo };
}

test("rf_72_la_persona_elige_que_ventana_presta", async () => {
  const { usuario, puente } = await abrir({ pendientes: [pide] });
  puente.ventanasAbiertas.mockResolvedValue([
    { id: 7, app: "Blender", titulo: "casa\u202E.blend", con_sesiones: false },
    { id: 8, app: "Firefox", titulo: "Correo", con_sesiones: true },
  ]);
  await usuario.click(await boton(t.elegir.buscar));
  // Nada viene elegido: prestar pide mirar la lista.
  const prestar = (await boton(t.elegir.prestar(""))) as HTMLButtonElement;
  expect(prestar.disabled).toBe(true);
  await usuario.click(await screen.findByRole("radio", { name: /Firefox/ }));
  expect(screen.getByText(t.elegir.conSesiones)).toBeTruthy();
  await usuario.click(screen.getByRole("radio", { name: "Blendercasa\\u{202E}.blend" }));
  expect(screen.queryByText(t.elegir.conSesiones)).toBeNull();
  puente.prestarVentana.mockRejectedValueOnce({ tipo: "NoEsta" });
  await usuario.click(await boton(t.elegir.prestar("Blender")));
  expect(await screen.findByText(t.errores.NoEsta)).toBeTruthy();
  await usuario.click(await boton(t.elegir.prestar("Blender")));
  expect(puente.prestarVentana).toHaveBeenLastCalledWith(5, 7);
});

test("rf_72_se_ve_que_hace_y_se_le_quita", async () => {
  const { usuario, puente } = await abrir();
  const de = (tomada: boolean) => ({ app: "Blender", titulo: "casa.blend", tomada, ultimo: "Agregar un cono", recorte: 4 });
  puente.escritorioDeIa.mockImplementation(async (hilo) => (hilo === 30 ? de(false) : null));
  expect(await screen.findByText(t.barra.usa("Blender"), undefined, { timeout: 3000 })).toBeTruthy();
  expect(screen.getByText("Agregar un cono")).toBeTruthy();
  expect(await screen.findByRole("button", { name: textos.imagenes.agrandar(t.barra.loQueVe) })).toBeTruthy();
  puente.escritorioDeIa.mockResolvedValue(de(true));
  await usuario.click(await boton(t.barra.tomar));
  expect(puente.tomarEscritorio).toHaveBeenCalledWith(30, true);
  expect(await screen.findByText(t.barra.espera)).toBeTruthy();
  await usuario.click(await boton(t.barra.devolver));
  expect(puente.tomarEscritorio).toHaveBeenLastCalledWith(30, false);
  puente.escritorioDeIa.mockResolvedValue(null);
  await usuario.click(await boton(t.barra.quitar));
  expect(puente.quitarVentana).toHaveBeenCalledWith(30);
  await waitFor(() => expect(screen.queryByText(t.barra.espera)).toBeNull());
});

test("rf_72_viene_apagado_y_dice_si_este_equipo_no_puede", async () => {
  const { usuario, puente } = await abrir();
  puente.ventanasAbiertas.mockRejectedValue({ tipo: "Wayland" });
  await usuario.click(await boton(textos.ajustes.corto));
  await usuario.click(await boton(textos.ajustes.partes.herramientas));
  const suyo = await screen.findByRole("switch", { name: textos.ajustes.herramientas.nombres.escritorio });
  expect(suyo.getAttribute("aria-checked")).toBe("false");
  expect(puente.ventanasAbiertas).not.toHaveBeenCalled();
  await usuario.click(suyo);
  expect(puente.cambiarAjustes).toHaveBeenCalledWith(expect.objectContaining({ escritorio: true }));
  expect(await screen.findByText(explicarEscritorio({ tipo: "Wayland" }))).toBeTruthy();
});
