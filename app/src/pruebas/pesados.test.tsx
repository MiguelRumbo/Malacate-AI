import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Contenido } from "../contratos";
import { textos } from "../textos/es";
import { doble, ev, hiloAparte } from "./doble";

const t = textos.pesados;
const espera: Contenido = { tipo: "EsperaTurno", dato: { comando: "npm run build", delante: [30] } };

async function abrir(...mas: Contenido[]) {
  const eventos = [{ tipo: "Mensaje" as const, dato: "compila" }, espera, ...mas].map((c, i) => ev(i + 1, c));
  const { puente } = doble({ eventos, hilos: [hiloAparte({ id: 30, titulo: "Pago", copia: "/casa/pago" })] });
  render(<App puente={puente} vista="hilo" />);
  return (await screen.findByText("npm run build")).closest("p")!.textContent!;
}

test("RF-115: rf_115_se_ve_a_quien_espera", async () => {
  const dicho = await abrir();
  expect(dicho).toContain(t.espera);
  expect(dicho).toContain("«Pago»");
});

test("RF-115: rf_115_al_tocarle_queda_una_linea", async () => {
  expect(await abrir({ tipo: "TuvoTurno", dato: { segundos: 200, sin_lugar: false } })).toBe(`${t.espero(200, false)} npm run build`);
  expect(document.body.textContent).not.toContain(t.espera);
});

test("RF-115: rf_115_si_se_detuvo_no_dice_que_espera", async () => {
  expect(await abrir({ tipo: "Interrumpido", dato: { tipo: "Detenido" } })).toContain(t.noLlego);
});
