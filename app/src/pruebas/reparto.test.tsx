import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { ReglaDeReparto } from "../contratos";
import { textos } from "../textos/es";
import { doble, motor, proyecto } from "./doble";
import { delMenu } from "./manos";

const q = textos.quien;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });

const regla = (id: number, texto: string, mas: Partial<ReglaDeReparto> = {}): ReglaDeReparto => ({
  id,
  texto,
  encendida: true,
  tareas: ["Implementar"],
  usa: [{ ia: "Claude", modelo: "opus", esfuerzo: "high" }],
  otra_empresa: false,
  origen: "Fabrica",
  ...mas,
});
const reparto = [regla(1, "Código a Claude"), regla(4, "Antes, las pruebas", { tareas: [], usa: [] }), regla(2, "Diseño a Codex", { tareas: ["Diseno"] })];

async function abrir(balance = proyecto(1, "").reglas.balance) {
  const usuario = userEvent.setup();
  const uno = { ...proyecto(1, "Uno"), reglas: { ...proyecto(1, "").reglas, ias: ["Claude" as const, "Codex" as const], reparto, balance } };
  const todo = doble({ proyectos: [uno], motores: [motor(), motor({ ia: "Codex" })] });
  render(<App puente={todo.puente} vista="reparto" />);
  await screen.findByRole("list", { name: q.reglas });
  const guardadas = () => todo.puente.cambiarReglas.mock.calls.at(-1)![1].reparto;
  return { usuario, guardadas, ...todo };
}

test("RF-38: rf_38_los_consejos_van_aparte_y_se_ordena_con_el_teclado", async () => {
  const { usuario, guardadas } = await abrir();
  expect(within(screen.getByRole("list", { name: q.reglas })).queryByText("Antes, las pruebas")).toBeNull();
  // La primera no puede subir más.
  await usuario.click(boton(q.masDe("Código a Claude")));
  expect(screen.queryByRole("menuitem", { name: q.subir })).toBeNull();
  await usuario.keyboard("{Escape}");
  boton(q.masDe("Diseño a Codex")).focus();
  await usuario.keyboard("{Enter}");
  while (!document.activeElement?.textContent?.startsWith(q.subir)) await usuario.keyboard("{ArrowDown}");
  await usuario.keyboard("{Enter}");
  // Cambia de lugar con la regla de arriba; el consejo se queda donde estaba.
  expect(guardadas().map((r) => r.id)).toEqual([2, 4, 1]);
  // Los consejos se leen en Contexto.
  await usuario.click(boton(textos.pestanas.contexto));
  expect((await screen.findAllByText("Antes, las pruebas")).length).toBeGreaterThan(0);
});

test("RF-38: rf_38_una_regla_se_apaga_y_si_falla_se_avisa", async () => {
  const { puente, guardadas } = await abrir();
  const cambiar = (que: string) => delMenu(que, q.masDe("Código a Claude"));
  const fila = () => screen.getByText("Código a Claude").closest("li")!;
  puente.cambiarReglas.mockRejectedValueOnce({ tipo: "Base", dato: "x" });
  await cambiar(textos.agentes.apagar);
  expect((await screen.findByRole("alert")).textContent).toBe(textos.errores.Base);
  expect(fila().textContent).not.toContain(q.apagada);
  await cambiar(textos.agentes.apagar);
  expect(guardadas()[0]!.encendida).toBe(false);
  expect(fila().textContent).toContain(q.apagada);
});

test("RF-38: rf_38_se_edita_una_regla_sin_perder_lo_escrito_si_falla", async () => {
  const { usuario, puente, guardadas } = await abrir();
  await delMenu(q.cambiar, q.masDe("Código a Claude"));
  const texto = screen.getByRole<HTMLInputElement>("textbox", { name: q.texto });
  await usuario.clear(texto);
  await usuario.type(texto, "Codex escribe");
  await usuario.click(boton(textos.tareas.Depurar));
  await usuario.click(boton(q.agregarIa("Codex")));
  await usuario.click(boton(q.subirIa("Codex")));
  await usuario.type(screen.getByLabelText(q.modelo("Codex")), "astra");
  await usuario.click(screen.getByRole("switch", { name: q.otraEmpresa }));
  puente.cambiarReglas.mockRejectedValueOnce({ tipo: "ReglaInvalida", dato: "Muy larga" });
  await usuario.click(boton(q.guardar));
  expect((await screen.findByRole("alert")).textContent).toContain("Muy larga");
  expect(screen.getByRole<HTMLInputElement>("textbox", { name: q.texto }).value).toBe("Codex escribe");
  await usuario.click(boton(q.guardar));
  expect(guardadas()[0]).toEqual({
    id: 1,
    texto: "Codex escribe",
    encendida: true,
    tareas: ["Implementar", "Depurar"],
    usa: [
      { ia: "Codex", modelo: "astra", esfuerzo: null },
      { ia: "Claude", modelo: "opus", esfuerzo: "high" },
    ],
    otra_empresa: true,
    origen: "Persona",
  });
  expect(screen.queryByRole("textbox", { name: q.texto })).toBeNull();
});

test("RF-38: rf_38_se_agrega_con_id_libre_y_se_quita_preguntando", async () => {
  const { usuario, puente, guardadas } = await abrir();
  await usuario.click(boton(q.nueva));
  await usuario.click(boton(q.guardar));
  expect(screen.getByRole("alert").textContent).toBe(q.faltaTexto);
  await usuario.type(screen.getByRole("textbox", { name: q.texto }), "Investigar va a Codex");
  await usuario.click(boton(textos.tareas.Investigar));
  await usuario.click(boton(q.guardar));
  expect(screen.getByRole("alert").textContent).toBe(q.faltaIa);
  expect(puente.cambiarReglas).not.toHaveBeenCalled();
  await usuario.click(boton(q.agregarIa("Codex")));
  await usuario.click(boton(q.guardar));
  expect(guardadas().at(-1)).toMatchObject({ id: 5, origen: "Persona", usa: [{ ia: "Codex", modelo: null, esfuerzo: null }] });

  await delMenu(q.quitar, q.masDe("Diseño a Codex"));
  await usuario.click(boton(q.si));
  expect(guardadas().map((r) => r.id)).toEqual([1, 4, 5]);
});

test("RF-38: rf_38_dice_quien_haria_cada_trabajo_y_por_que_regla", async () => {
  const { puente } = await abrir({ encendido: false, aparte: [] });
  puente.ensayarReparto.mockResolvedValue({ tipo: "Trabaja", dato: { ia: "Codex", modelo: null, esfuerzo: null, regla: "Diseño a Codex", releva: null } });
  await delMenu(textos.tareas.Diseno, new RegExp(`^${textos.balance.para}`));
  expect(puente.ensayarReparto).toHaveBeenLastCalledWith(1, "Diseno");
  expect(await screen.findByText(q.hace("Codex", null))).toBeTruthy();
  expect(screen.getByText(q.porRegla("Diseño a Codex"))).toBeTruthy();
  puente.ensayarReparto.mockResolvedValue({ tipo: "Pregunta" } as never);
  await delMenu(textos.tareas.Implementar, new RegExp(`^${textos.balance.para}`));
  expect(await screen.findByText(q.pregunta)).toBeTruthy();
});

test("RF-38: rf_38_el_editor_no_revive_ni_vuelve_a_encender_una_regla", async () => {
  const { usuario, guardadas } = await abrir();
  await delMenu(q.cambiar, q.masDe("Código a Claude"));
  await delMenu(textos.agentes.apagar, q.masDe("Código a Claude"));
  await usuario.click(boton(q.guardar));
  expect(guardadas()[0]!.encendida).toBe(false);

  await delMenu(q.cambiar, q.masDe("Diseño a Codex"));
  await delMenu(q.quitar, q.masDe("Diseño a Codex"));
  await usuario.click(boton(q.si));
  expect(screen.queryByRole("textbox", { name: q.texto })).toBeNull();
});
