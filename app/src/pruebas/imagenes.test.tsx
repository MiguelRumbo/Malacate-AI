import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test, vi } from "vitest";
import { App } from "../App";
import { textos } from "../textos/es";
import { preparar } from "../ui/preparar";
import { doble, ev } from "./doble";

vi.mock("../ui/preparar", async (original) => ({ ...(await original<object>()), preparar: vi.fn(async () => new Uint8Array([1])) }));

const t = textos.imagenes;
const foto = new File(["x"], "foto.png", { type: "image/png" });

beforeEach(() => {
  URL.createObjectURL = vi.fn(() => "blob:foto");
  URL.revokeObjectURL = vi.fn();
});

test("rf_79_se_pega_una_imagen_y_sale_con_el_mensaje", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({});
  render(<App puente={puente} vista="hilo" />);
  const caja = await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  fireEvent.paste(caja, { clipboardData: { types: ["Files"], files: [foto], getData: () => "" } });
  await screen.findByRole("button", { name: t.agrandar(t.nombre(1)) });
  screen.getByText(t.sale);
  await usuario.click(screen.getByRole("button", { name: textos.caja.enviar }));
  await waitFor(() => expect(puente.enviar).toHaveBeenCalledWith(1, expect.objectContaining({ texto: t.sola(1), imagenes: [31] })));
  await waitFor(() => expect(screen.queryByText(t.sale)).toBeNull());
});

test("rf_79_si_la_ventana_no_entrega_la_imagen_se_le_pide_al_sistema", async () => {
  const { puente } = doble({});
  render(<App puente={puente} vista="hilo" />);
  const caja = await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  fireEvent.paste(caja, { clipboardData: { types: ["text/plain"], files: [], getData: () => "hola" } });
  expect(puente.imagenCopiada).not.toHaveBeenCalled();
  // Nada copiado: no pasa nada.
  fireEvent.paste(caja, { clipboardData: { types: [], files: [], getData: () => "" } });
  await waitFor(() => expect(puente.imagenCopiada).toHaveBeenCalledTimes(1));
  expect(puente.guardarImagen).not.toHaveBeenCalled();
  puente.imagenCopiada.mockResolvedValueOnce(new ArrayBuffer(4));
  fireEvent.paste(caja, { clipboardData: { types: [], files: [], getData: () => "" } });
  await screen.findByRole("button", { name: t.agrandar(t.nombre(1)) });
});

test("rf_79_se_elige_se_quita_y_dice_por_que_no", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble({});
  render(<App puente={puente} vista="hilo" />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  const elegir = screen.getByLabelText(t.poner, { selector: "input" });
  await usuario.upload(elegir, foto);
  await usuario.click(await screen.findByRole("button", { name: t.quitar(1) }));
  expect(screen.queryByText(t.sale)).toBeNull();
  vi.mocked(preparar).mockRejectedValueOnce(new Error("no es"));
  await usuario.upload(elegir, foto);
  await screen.findByText(t.noEs);
  expect(puente.enviar).not.toHaveBeenCalled();
});

test("rf_79_la_conversacion_ensena_la_imagen_y_avisa_si_la_ia_no_la_vio", async () => {
  const { puente } = doble({
    eventos: [ev(1, { tipo: "Mensaje", dato: "mira esto" }), ev(2, { tipo: "Imagenes", dato: [8] }), ev(3, { tipo: "ImagenesSinVer" })],
  });
  render(<App puente={puente} vista="hilo" />);
  const mensaje = (await screen.findByText("mira esto")).closest<HTMLElement>(".mensaje")!;
  await userEvent.click(await within(mensaje).findByRole("button", { name: t.agrandar(t.nombre(1)) }));
  within(mensaje).getByRole("button", { name: t.achicar(t.nombre(1)) });
  screen.getByText(t.sinVer);
});
