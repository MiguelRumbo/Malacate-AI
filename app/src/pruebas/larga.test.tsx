import { act, render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { App } from "../App";
import type { Evento } from "../contratos";
import { textos } from "../textos/es";
import { doble, ev, texto } from "./doble";

const leidas = vi.hoisted(() => ({ n: 0 }));
vi.mock("react-markdown", () => ({
  default: ({ children }: { children: string }) => {
    leidas.n++;
    return <p>{children}</p>;
  },
}));

test("RNF-09: un evento nuevo cuesta lo mismo sin importar lo larga que sea la conversación", async () => {
  // Un solo turno, el peor caso: 100 respuestas separadas por acciones.
  const eventos: Evento[] = [ev(1, { tipo: "Mensaje", dato: "hola" })];
  for (let i = 0; i < 100; i++) {
    eventos.push(texto(10 + i * 2, `respuesta ${i}`), ev(11 + i * 2, { tipo: "AccionInicia", dato: { id: `${i}`, que: `paso ${i}` } }));
  }
  const { puente, avisar } = doble({ eventos });
  render(<App puente={puente} vista="hilo" />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  await screen.findByText("respuesta 99");
  leidas.n = 0;
  act(() => avisar({ tipo: "HiloEvento", dato: { hilo: 1, evento: texto(1000, "nueva") } }));
  await screen.findByText("nueva");
  expect(leidas.n).toBe(1);
});
