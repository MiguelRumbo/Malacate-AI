import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { App } from "../App";
import { Preparar } from "../modulos/reparto/Preparar";
import { textos } from "../textos/es";
import { doble, ev, proyecto } from "./doble";

const t = textos.preparar;

test("RF-109: la sugerencia se ofrece y no se guarda sola", async () => {
  const { puente } = doble({});
  puente.sugerirPreparar.mockResolvedValue("npm ci");
  const alGuardado = vi.fn();
  render(<Preparar puente={puente} proyecto={proyecto(1, "Uno")} alGuardado={alGuardado} />);
  await userEvent.click(await screen.findByRole("button", { name: t.usar("npm ci") }));
  expect(puente.cambiarReglas).not.toHaveBeenCalled();
  await userEvent.click(screen.getByRole("button", { name: t.guardar }));
  expect(puente.cambiarReglas).toHaveBeenCalledWith(1, expect.objectContaining({ preparar: "npm ci" }));
  expect(alGuardado).toHaveBeenCalled();
});

test("RF-109: la conversación dice qué corrió y por qué falló", async () => {
  const { puente } = doble({ eventos: [ev(1, { tipo: "Mensaje", dato: "hola" }), ev(2, { tipo: "Prepara", dato: "npm ci" }), ev(3, { tipo: "Preparada", dato: { falla: "sin red" } })] });
  render(<App puente={puente} vista="hilo" />);
  expect(await screen.findByText("npm ci")).toBeTruthy();
  expect(screen.getByText(t.fallo)).toBeTruthy();
  expect(screen.getByText("sin red")).toBeTruthy();
});
