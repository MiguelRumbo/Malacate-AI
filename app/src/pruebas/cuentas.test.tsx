import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import type { Cuenta, PasoEntrada } from "../contratos";
import { Cuentas } from "../modulos/motores/Cuentas";
import { textos } from "../textos/es";
import { doble } from "./doble";

afterEach(cleanup);

const t = textos.motores.cuentas;
const cuenta = (c: Partial<Cuenta> = {}): Cuenta => ({ id: "chatgpt", nombre: "ChatGPT", dentro: false, plan: null, como: { tipo: "Boton" }, ...c });

function poner(suyas: Cuenta[]) {
  const { puente } = doble();
  puente.cuentas.mockResolvedValue(suyas);
  const alEntrar = vi.fn();
  render(<Cuentas puente={puente} ia="Codex" alEntrar={alEntrar} />);
  const va = (paso: PasoEntrada) => puente.entrando.mockResolvedValue({ ia: "Codex", cuenta: "chatgpt", paso });
  return { puente, alEntrar, va };
}

test("RF-120: entra con un botón, enseña el código y al terminar vuelve a leer", async () => {
  const usuario = userEvent.setup();
  const { puente, alEntrar, va } = poner([cuenta()]);
  expect(await screen.findByText(t.fuera)).toBeTruthy();
  va({ tipo: "Pagina", dato: { url: "https://github.com/login/device", codigo: "AB12-CD34" } });
  await usuario.click(screen.getByRole("button", { name: t.entrarCon("ChatGPT") }));
  expect(puente.entrar).toHaveBeenCalledWith("Codex", "chatgpt");
  expect(await screen.findByText("AB12-CD34")).toBeTruthy();
  await usuario.click(screen.getByRole("button", { name: t.abrir }));
  expect(puente.abrirEntrada).toHaveBeenCalledOnce();
  expect(alEntrar).not.toHaveBeenCalled();
  puente.cuentas.mockResolvedValue([cuenta({ dentro: true, plan: "Plus" })]);
  va({ tipo: "Dentro" });
  expect(await screen.findByText(t.listo("ChatGPT"), {}, { timeout: 3000 })).toBeTruthy();
  expect(await screen.findByText(t.conPlan("Plus"))).toBeTruthy();
  expect(alEntrar).toHaveBeenCalledOnce();
});

test("RF-120: si falla dice por qué y deja intentarlo otra vez; se puede cancelar", async () => {
  const usuario = userEvent.setup();
  const { puente, va } = poner([cuenta()]);
  va({ tipo: "SuPagina" });
  await usuario.click(await screen.findByRole("button", { name: t.entrarCon("ChatGPT") }));
  await usuario.click(await screen.findByRole("button", { name: t.cancelar }));
  expect(puente.cancelarEntrada).toHaveBeenCalledOnce();
  va({ tipo: "Fallo", dato: "cancelado" });
  await usuario.click(screen.getByRole("button", { name: t.entrarCon("ChatGPT") }));
  expect(await screen.findByText(t.fallo("cancelado"))).toBeTruthy();
  expect(screen.getByRole("button", { name: t.entrarCon("ChatGPT") })).toBeTruthy();
});

test("RF-120: la que no lo permite dice el comando y por qué, sin botón", async () => {
  const { puente } = doble();
  puente.cuentas.mockResolvedValue([cuenta({ id: "claude", nombre: "Claude", como: { tipo: "Comando", dato: "claude auth login" } })]);
  render(<Cuentas puente={puente} ia="Claude" alEntrar={vi.fn()} />);
  expect(await screen.findByText("claude auth login")).toBeTruthy();
  expect(screen.getByText(new RegExp(t.porque.Claude!))).toBeTruthy();
  expect(screen.queryByRole("button")).toBeNull();
});
