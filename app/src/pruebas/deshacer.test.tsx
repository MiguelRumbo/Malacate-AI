import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { Deshacer } from "../modulos/git/Deshacer";
import { textos } from "../textos/es";
import { doble } from "./doble";

const t = textos.deshacer;
const uno = { archivos: [{ ruta: "pagar.ts", antes: null, clase: "Nuevo" as const, mas: 3, menos: 0 }], total: 1 };
const nada = { archivos: [], total: 0 };

test("RF-107: enseña qué va a regresar antes de deshacer y ofrece volver a ponerlo", async () => {
  const { puente } = doble({});
  puente.deshacible.mockResolvedValueOnce({ deshacer: 7, cambios: uno, rehacer: null }).mockResolvedValue({ deshacer: null, cambios: nada, rehacer: 7 });
  puente.deshacer.mockResolvedValue(["video.mp4"]);
  let cambio = 0;
  render(<Deshacer puente={puente} hilo={1} ocupado={false} version={1} alCambiar={() => void cambio++} />);
  await userEvent.click(await screen.findByRole("button", { name: t.accion }));
  expect(puente.deshacer).not.toHaveBeenCalled();
  expect(screen.getByText("pagar.ts")).toBeTruthy();
  expect(screen.getByText(t.volvera.Nuevo)).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: t.si }));
  expect(puente.deshacer).toHaveBeenCalledWith(1, 7);
  expect((await screen.findByRole("alert")).textContent).toContain("video.mp4");
  expect(cambio).toBe(1);
  await userEvent.click(await screen.findByRole("button", { name: t.rehacer }));
  await waitFor(() => expect(puente.rehacer).toHaveBeenCalledWith(1, 7));
});

test("RF-107: con una IA trabajando no se puede, y sin nada que deshacer no estorba", async () => {
  const { puente } = doble({});
  const { container, unmount } = render(<Deshacer puente={puente} hilo={1} ocupado={false} version={1} alCambiar={() => {}} />);
  await waitFor(() => expect(puente.deshacible).toHaveBeenCalled());
  expect(container.textContent).toBe("");
  unmount();
  puente.deshacible.mockResolvedValue({ deshacer: 7, cambios: uno, rehacer: null });
  render(<Deshacer puente={puente} hilo={1} ocupado version={1} alCambiar={() => {}} />);
  expect((await screen.findByRole<HTMLButtonElement>("button", { name: t.accion })).disabled).toBe(true);
});
