import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import { textos } from "../textos/es";
import { otroCamino } from "../modulos/hilos/otroCamino";
import { doble, ev } from "./doble";
import { delMenu } from "./manos";

const t = textos.bifurcar;

test("rf_81_el_nombre_se_numera_sin_repetirse", () => {
  expect(otroCamino("Pago", [])).toBe("Pago (2)");
  expect(otroCamino("Pago (2)", ["Pago", "Pago (2)"])).toBe("Pago (3)");
});

const eventos = [
  ev(1, { tipo: "Mensaje", dato: "uno" }, 1),
  ev(2, { tipo: "Fin" }, 1),
  ev(3, { tipo: "Mensaje", dato: "dos" }, 2),
  ev(4, { tipo: "Interrumpido", dato: { tipo: "SinCuota", dato: { reinicio: null } } }, 2),
  ev(5, { tipo: "Relevo", dato: { de: "Claude", a: "Codex", por_que: "SinCuota" } }, 3),
  ev(6, { tipo: "Fin" }, 3),
];

test("rf_81_se_sigue_por_otro_camino_desde_un_turno", async () => {
  const { puente } = doble({ eventos });
  render(<App puente={puente} vista="hilo" />);
  const uno = (await screen.findByText("uno")).closest<HTMLElement>("[data-turno]")!;
  // El que otra IA terminó no es un punto de partida, y el último se ofrece en «Más».
  expect(screen.getAllByRole("button", { name: t.accion })).toHaveLength(1);
  await userEvent.click(within(uno).getByRole("button", { name: t.accion }));
  expect(puente.bifurcar).toHaveBeenCalledWith(1, 1, `${t.principal} (2)`);
  await waitFor(() => expect(puente.historia).toHaveBeenLastCalledWith(42, null, expect.anything()));
});

test("rf_81_desde_el_ultimo_turno_se_pide_en_mas", async () => {
  const { puente } = doble({ eventos });
  render(<App puente={puente} vista="hilo" />);
  await screen.findByText("uno");
  await delMenu(t.accion);
  expect(puente.bifurcar).toHaveBeenCalledWith(1, 3, `${t.principal} (2)`);
});

test("rf_81_dice_si_ya_no_puede_y_no_se_ofrece_a_medio_turno", async () => {
  const { puente } = doble({ eventos, estado: { tipo: "Trabajando" } });
  puente.bifurcar.mockRejectedValue({ tipo: "SinPunto" });
  render(<App puente={puente} vista="hilo" />);
  await userEvent.click(await screen.findByRole("button", { name: t.accion }));
  await screen.findByText(textos.errores.SinPunto);
});
