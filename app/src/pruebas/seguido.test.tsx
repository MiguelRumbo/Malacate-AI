import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { App } from "../App";
import { textos } from "../textos/es";
import { doble, ev } from "./doble";

const t = textos.seguido;

test("RF-116: rf_116_lo_agregado_se_ve_dentro_de_la_respuesta", async () => {
  const { puente } = doble({
    eventos: [
      ev(1, { tipo: "Mensaje", dato: "haz el recibo" }),
      ev(2, { tipo: "Texto", dato: "Voy." }),
      ev(3, { tipo: "Agregado", dato: "que lleve la fecha" }),
      ev(4, { tipo: "Texto", dato: "Con fecha." }),
      ev(5, { tipo: "Fin" }),
    ],
  });
  render(<App puente={puente} vista="hilo" />);
  const suyo = await screen.findByText("que lleve la fecha");
  expect(screen.getByText(t.agregado)).toBeTruthy();
  const texto = document.body.textContent!;
  expect(texto.indexOf("Voy.")).toBeLessThan(texto.indexOf("que lleve la fecha"));
  expect(texto.indexOf("que lleve la fecha")).toBeLessThan(texto.indexOf("Con fecha."));
  expect(suyo).toBeTruthy();
});

test("RF-116: rf_116_lo_escrito_mientras_trabaja_dice_que_le_llega", async () => {
  const { puente } = doble({ estado: { tipo: "Trabajando" }, eventos: [ev(1, { tipo: "Mensaje", dato: "haz el recibo" })] });
  puente.cola.mockResolvedValue([{ id: 9, autor: "Persona", envio: { texto: "que lleve la fecha", ia: null, modelo: null, esfuerzo: null, modo: "Auto" } }]);
  render(<App puente={puente} vista="hilo" />);
  expect(await screen.findByText(t.enCola)).toBeTruthy();
});
