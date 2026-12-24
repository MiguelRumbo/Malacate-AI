import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { ReglaDeReparto } from "../contratos";
import { textos } from "../textos/es";
import { doble, motor, proyecto } from "./doble";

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

async function abrir() {
  const usuario = userEvent.setup();
  const uno = { ...proyecto(1, "Uno"), reglas: { ...proyecto(1, "").reglas, ias: ["Claude" as const, "Codex" as const], reparto } };
  const todo = doble({ proyectos: [uno], motores: [motor(), motor({ ia: "Codex" })] });
  render(<App puente={todo.puente} />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  await usuario.click(boton(textos.pestanas.equipo));
  const guardadas = () => todo.puente.cambiarReglas.mock.calls.at(-1)![1].reparto;
  return { usuario, guardadas, ...todo };
}

test("RF-38: rf_38_los_consejos_van_aparte_y_se_ordena_con_el_teclado", async () => {
  const { usuario, guardadas } = await abrir();
  const consejos = screen.getByRole("region", { name: q.consejos });
  expect(within(consejos).getByText("Antes, las pruebas")).toBeTruthy();
  expect(within(screen.getByRole("region", { name: q.reglas })).queryByText("Antes, las pruebas")).toBeNull();
  expect(boton(q.subir("Código a Claude")).getAttribute("aria-disabled")).toBe("true");
  boton(q.subir("Diseño a Codex")).focus();
  await usuario.keyboard("{Enter}");
  // Cambia de lugar con la regla de arriba; el consejo se queda donde estaba.
  expect(guardadas().map((r) => r.id)).toEqual([2, 4, 1]);
});

test("RF-38: rf_38_una_regla_se_apaga_y_si_falla_se_avisa", async () => {
  const { usuario, puente, guardadas } = await abrir();
  const interruptor = () => screen.getByRole("switch", { name: q.encender("Código a Claude") });
  puente.cambiarReglas.mockRejectedValueOnce({ tipo: "Base", dato: "x" });
  await usuario.click(interruptor());
  expect((await screen.findByRole("alert")).textContent).toBe(textos.errores.Base);
  expect(interruptor().getAttribute("aria-checked")).toBe("true");
  await usuario.click(interruptor());
  expect(guardadas()[0]!.encendida).toBe(false);
  expect(interruptor().getAttribute("aria-checked")).toBe("false");
  expect(screen.getByText(q.apagada)).toBeTruthy();
});

test("RF-38: rf_38_se_edita_una_regla_sin_perder_lo_escrito_si_falla", async () => {
  const { usuario, puente, guardadas } = await abrir();
  await usuario.click(boton(q.editar("Código a Claude")));
  const texto = screen.getByLabelText<HTMLTextAreaElement>(q.texto);
  await usuario.clear(texto);
  await usuario.type(texto, "Codex escribe");
  await usuario.click(screen.getByRole("checkbox", { name: textos.tareas.Depurar }));
  await usuario.click(boton(q.agregarIa("Codex")));
  await usuario.click(boton(q.subirIa("Codex")));
  await usuario.type(screen.getByLabelText(q.modelo("Codex")), "astra");
  await usuario.click(screen.getByRole("checkbox", { name: q.otraEmpresa }));
  puente.cambiarReglas.mockRejectedValueOnce({ tipo: "ReglaInvalida", dato: "Muy larga" });
  await usuario.click(boton(q.guardar));
  expect((await screen.findByRole("alert")).textContent).toContain("Muy larga");
  expect(screen.getByLabelText<HTMLTextAreaElement>(q.texto).value).toBe("Codex escribe");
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
  expect(screen.queryByLabelText(q.texto)).toBeNull();
});

test("RF-38: rf_38_se_agrega_con_id_libre_y_se_quita_preguntando", async () => {
  const { usuario, puente, guardadas } = await abrir();
  await usuario.click(boton(q.nueva));
  await usuario.click(boton(q.guardar));
  expect(screen.getByRole("alert").textContent).toBe(q.faltaTexto);
  await usuario.type(screen.getByLabelText(q.texto), "Investigar va a Codex");
  await usuario.click(screen.getByRole("checkbox", { name: textos.tareas.Investigar }));
  await usuario.click(boton(q.guardar));
  expect(screen.getByRole("alert").textContent).toBe(q.faltaIa);
  expect(puente.cambiarReglas).not.toHaveBeenCalled();
  await usuario.click(boton(q.agregarIa("Codex")));
  await usuario.click(boton(q.guardar));
  expect(guardadas().at(-1)).toMatchObject({ id: 5, origen: "Persona", usa: [{ ia: "Codex", modelo: null, esfuerzo: null }] });

  await usuario.click(boton(q.quitar("Diseño a Codex")));
  await usuario.click(boton(q.si));
  expect(guardadas().map((r) => r.id)).toEqual([1, 4, 5]);
});

test("RF-38: rf_38_probar_con_un_ejemplo_dice_quien_y_por_que_regla", async () => {
  const { usuario, puente } = await abrir();
  puente.ensayarReparto.mockResolvedValueOnce({ tipo: "Trabaja", dato: { ia: "Claude", modelo: "opus", esfuerzo: null, regla: "Código a Claude", releva: null } });
  await usuario.click(boton(new RegExp(`^${q.tarea}`)));
  await usuario.click(screen.getByRole("menuitemradio", { name: textos.tareas.Implementar }));
  await usuario.click(boton(q.ensayar));
  expect(puente.ensayarReparto).toHaveBeenCalledWith(1, "Implementar");
  const respuesta = await screen.findByRole("status", { name: q.probar });
  expect(respuesta.textContent).toContain(q.hace("Claude", "Opus"));
  expect(respuesta.textContent).toContain(q.porRegla("Código a Claude"));
  await usuario.click(boton(q.ensayar));
  expect((await screen.findByText(q.pregunta)).textContent).toBeTruthy();
});

test("RF-38: rf_38_el_editor_no_revive_ni_vuelve_a_encender_una_regla", async () => {
  const { usuario, guardadas } = await abrir();
  await usuario.click(boton(q.editar("Código a Claude")));
  await usuario.click(screen.getByRole("switch", { name: q.encender("Código a Claude") }));
  await usuario.click(boton(q.guardar));
  expect(guardadas()[0]!.encendida).toBe(false);

  await usuario.click(boton(q.editar("Diseño a Codex")));
  await usuario.click(boton(q.quitar("Diseño a Codex")));
  await usuario.click(boton(q.si));
  expect(screen.queryByLabelText(q.texto)).toBeNull();
});
