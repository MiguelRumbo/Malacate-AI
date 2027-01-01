import { render, screen, within } from "@testing-library/react";
import { expect, test } from "vitest";
import { App } from "../App";
import { textos } from "../textos/es";
import { doble, ev } from "./doble";

test("rf_80_una_revision_se_lee_con_su_lista", async () => {
  const { puente } = doble({ eventos: [ev(1, { tipo: "Mensaje", dato: "revisa" }), ev(2, { tipo: "Dictamen", dato: { bien: false, hallazgos: ["Falta el total", "<b>No</b> cobra"] } })] });
  render(<App puente={puente} vista="hilo" />);
  const dictamen = await screen.findByRole("region", { name: textos.dictamen.titulo });
  within(dictamen).getByText(textos.dictamen.corregir);
  expect(within(dictamen).getAllByRole("listitem").map((l) => l.textContent)).toEqual(["Falta el total", "<b>No</b> cobra"]);
});
