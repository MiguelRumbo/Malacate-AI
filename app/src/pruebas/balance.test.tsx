import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import { sugerirNivel } from "../modulos/reparto/sugerir";
import type { CombinacionProbada, OpcionDeBalance } from "../contratos";
import { textos } from "../textos/es";
import { doble, proyecto } from "./doble";
import { delMenu } from "./manos";

const t = textos.balance;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });

const opcion = (mas: Partial<OpcionDeBalance> = {}): OpcionDeBalance => ({
  ia: "Claude",
  modelo: "opus",
  nombre: "Opus",
  esfuerzo: "high",
  nota: 1427,
  aprendido: 0,
  duda: 20,
  sustento: "Medido",
  alcanza: true,
  gasto: 2.37,
  casos: 0,
  bien: 0,
  por_que: "Balanceador, trabajo exigente: da el nivel y es lo que menos gasta.",
  ...mas,
});
const combinacion = (nombre: string, mas: Partial<CombinacionProbada> = {}): CombinacionProbada => ({ ia: "Claude", modelo: nombre, nombre, esfuerzo: null, bien: 0, de: 0, fallo: null, ...mas });

function abrir(uno = proyecto(1, "Uno")) {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: [uno] });
  todo.puente.balance.mockResolvedValue([
    { nivel: "Alto", opciones: [opcion({ casos: 12, bien: 11, aprendido: 30 }), opcion({ ia: "Codex", nombre: "Astra", sustento: "Estimado" })] },
    { nivel: "Critico", opciones: [opcion({ esfuerzo: "xhigh", alcanza: false, gasto: null })] },
  ]);
  const vista = render(<App puente={todo.puente} vista="reparto" />);
  return { usuario, vista, ...todo };
}

test("RF-129: rf_129_lo_delicado_y_lo_grande_piden_mas", () => {
  for (const [dicho, esperado] of [
    ["Pago con tarjeta. Agregar el cobro y avisar si el pago falla", "Alto"],
    ["Cambiar cómo se guardan las contraseñas", "Alto"],
    ["Reescribir toda la app", "Alto"],
    ["Migrar los pagos en producción", "Critico"],
    ["Que el botón diga Comprar", null],
    ["Avisar si falla la subida", null],
    ["", null],
  ] as const)
    expect(sugerirNivel(dicho), dicho).toBe(esperado);
});

test("RF-130: rf_130_la_tabla_dice_quien_por_que_y_con_que_datos", async () => {
  const { usuario, puente } = abrir();
  const lista = await screen.findByRole("list", { name: t.quien });
  const alto = (await within(lista).findAllByRole("listitem"))[0]!;
  expect(alto.textContent).toContain("ClaudeOpus, alto");
  await usuario.click(within(alto).getByRole("button"));
  for (const dicho of [t.nota(1427, 20), t.sustento.Medido, t.gasto(2.37), t.contigo(11, 12, 30), "Codex, Astra"]) expect(alto.textContent).toContain(dicho);
  const critico = within(lista).getAllByRole("button").at(-1)!;
  await usuario.click(critico);
  expect(critico.closest("li")!.textContent).toContain(t.noLlega);
  await usuario.click(boton(t.deDonde));
  expect(screen.getByText(/42 modelos/)).toBeTruthy();
  await usuario.click(boton(textos.ajustes.volver));
  await delMenu(textos.tareas.Diseno, new RegExp(`^${t.para}`));
  await waitFor(() => expect(puente.balance).toHaveBeenLastCalledWith(1, "Diseno"));
});

test("RF-130: rf_130_se_apaga_y_fable_solo_si_se_pide", async () => {
  const { usuario, puente, vista } = abrir();
  const aparte = await screen.findByRole("switch", { name: t.aparte });
  expect(aparte.getAttribute("aria-checked")).toBe("true");
  await usuario.click(aparte);
  await waitFor(() => expect(puente.cambiarReglas).toHaveBeenCalled());
  expect(puente.cambiarReglas.mock.calls[0]![1].balance).toEqual({ encendido: true, aparte: [] });
  await delMenu(textos.quien.dejarReglas);
  await waitFor(() => expect(puente.cambiarReglas.mock.calls[1]![1].balance.encendido).toBe(false));
  vista.unmount();
  const apagado = proyecto(1, "Uno");
  const otra = abrir({ ...apagado, reglas: { ...apagado.reglas, balance: { encendido: false, aparte: [] } } });
  expect(await screen.findByText(t.siApagado)).toBeTruthy();
  expect(otra.puente.balance).not.toHaveBeenCalled();
});

test("RF-130: rf_130_si_manda_una_regla_suya_lo_dice", async () => {
  const uno = proyecto(1, "Uno");
  const suya = { id: 1, texto: "El código, Codex", encendida: true, tareas: ["Implementar" as const], usa: [], otra_empresa: false, origen: "Persona" as const };
  const { puente } = abrir({ ...uno, reglas: { ...uno.reglas, reparto: [suya] } });
  puente.ensayarReparto.mockResolvedValue({ tipo: "Trabaja", dato: { ia: "Codex", modelo: null, esfuerzo: null, regla: suya.texto, releva: null } });
  expect(await screen.findByText(textos.quien.porRegla(suya.texto))).toBeTruthy();
});

test("RF-128: rf_128_buscar_datos_dice_si_hay_nuevos_o_por_que_no", async () => {
  const { usuario, puente } = abrir();
  await screen.findByRole("list", { name: t.quien });
  await usuario.click(boton(t.deDonde));
  await usuario.click(boton(t.buscar));
  expect(await screen.findByText(t.iguales)).toBeTruthy();
  puente.actualizarBalanceador.mockResolvedValueOnce(true);
  await usuario.click(boton(t.buscar));
  expect(await screen.findByText(t.nuevos)).toBeTruthy();
  puente.actualizarBalanceador.mockRejectedValueOnce({ tipo: "NoSePudoBajar", dato: "SinSesion" });
  await usuario.click(boton(t.buscar));
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.NoSePudoBajar());
});

test("RF-132: rf_132_no_manda_nada_hasta_que_se_ve_el_plan_y_se_dice_que_si", async () => {
  const { usuario, puente, avisar } = abrir();
  await screen.findByRole("list", { name: t.quien });
  await usuario.click(boton(t.deDonde));
  puente.planearAfinacion.mockResolvedValue({ mensajes: 28, combinaciones: [combinacion("Opus"), combinacion("Haiku")], aviso: "No mide diseño." });
  await usuario.click(boton(t.afinar.ver));
  expect(await screen.findByText(t.afinar.plan(2, 28))).toBeTruthy();
  expect(screen.getByText("No mide diseño.")).toBeTruthy();
  expect(puente.afinarBalanceador).not.toHaveBeenCalled();

  // Cambiar el tope quita el plan: lo que se manda es lo que se vio.
  await usuario.click(boton(new RegExp(`^${t.afinar.tope}`)));
  await usuario.click(screen.getByRole("menuitemradio", { name: new RegExp(t.afinar.mensajes(16)) }));
  expect(screen.queryByRole("button", { name: t.afinar.mandar(28) })).toBeNull();
  await usuario.click(boton(t.afinar.ver));
  await screen.findByText(t.afinar.plan(2, 28));

  let acaba!: (v: Awaited<ReturnType<typeof puente.afinarBalanceador>>) => void;
  puente.afinarBalanceador.mockReturnValue(new Promise((r) => (acaba = r)));
  await usuario.click(boton(t.afinar.mandar(28)));
  expect(puente.afinarBalanceador).toHaveBeenCalledWith(1, 16);
  avisar({ tipo: "Afinando", dato: { van: 5, de: 28 } });
  expect((await screen.findAllByText(t.afinar.van(5, 28))).length).toBeGreaterThan(0);
  await usuario.click(boton(t.afinar.detener));
  expect(puente.detenerAfinacion).toHaveBeenCalled();
  acaba({ mensajes: 6, detenida: true, combinaciones: [combinacion("Opus", { bien: 2, de: 3 }), combinacion("Haiku", { fallo: "Se quedó sin cuota." })] });
  expect(await screen.findByText(t.afinar.detenida(6))).toBeTruthy();
  expect(screen.getByText(t.acerto(2, 3))).toBeTruthy();
  expect(screen.getByText("Se quedó sin cuota.")).toBeTruthy();
  await usuario.click(boton(t.afinar.borrar));
  expect(await screen.findByText(t.afinar.borradas)).toBeTruthy();
  expect(puente.borrarAfinaciones).toHaveBeenCalledOnce();
});
