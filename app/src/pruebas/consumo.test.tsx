import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Agente, FilaDeUso, Informe, InformeDeUsos, SumaDeUso } from "../contratos";
import { crearPuenteSimulado } from "../puente";
import { textos } from "../textos/es";
import { doble, informe, proyecto, suma } from "./doble";

const t = textos.consumo;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const texto = () => document.querySelector(".app-hoja")!.textContent!;

async function abrir(datos: Parameters<typeof doble>[0] = {}, preparar?: (p: ReturnType<typeof doble>["puente"]) => void) {
  const usuario = userEvent.setup();
  const { puente } = doble(datos);
  preparar?.(puente);
  render(<App puente={puente} />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  await usuario.click(boton(t.titulo));
  return { usuario, puente };
}

const medianoche = (dias: number) => {
  const hoy = new Date();
  return new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() - dias).getTime();
};

test("rf_58_el_dinero_es_equivalente_por_api_con_su_aviso_fecha_y_lo_que_quedo_fuera", async () => {
  const total = suma({ sin_precio: 3, estimado: true, sin_tokens: 1 });
  await abrir({ informes: () => informe({ total }) });
  expect(await screen.findByText("19.72 USD, estimado")).toBeTruthy();
  expect(screen.getByText(t.noPagaste)).toBeTruthy();
  expect(screen.getByText(t.precios("23 de diciembre de 2026"))).toBeTruthy();
  expect(screen.getByText(t.sinPrecioTurnos(3))).toBeTruthy();
  expect(screen.getByText(t.sinTokens(1))).toBeTruthy();
  expect(screen.getByText(t.ahorro("5.00 USD"))).toBeTruthy();
});

test("rf_58_sin_ningun_turno_con_precio_dice_sin_precio_y_no_cero", async () => {
  const sin = suma({ turnos: 2, sin_precio: 2, equivalente: 0, ahorro_cache: 0 });
  await abrir({ informes: () => informe({ total: sin, filas: [{ clave: "Claude", suma: sin }], precios: null }) });
  expect(await screen.findByText(t.sinPrecio)).toBeTruthy();
  expect(texto()).not.toContain("0.00 USD");
});

test("rf_62_lo_que_no_se_sabe_dice_sin_dato_y_no_cero", async () => {
  const sin = suma({ turnos: 2, sin_tokens: 2, entrada_nueva: null, cache_leida: null, cache_escrita: null, salida: null, equivalente: 0, ahorro_cache: 0 });
  const { usuario } = await abrir({ informes: () => informe({ total: sin, filas: [{ clave: null, suma: sin }], precios: null }) });
  await usuario.click(await screen.findByRole("button", { name: t.vistas.detalle }));
  const fila = await screen.findByRole("row", { name: new RegExp(`^${t.sinDato}`) });
  expect(within(fila).getAllByRole("cell").map((c) => c.textContent)).not.toContain("0");
  expect(within(fila).getAllByText(t.sinDato).length).toBeGreaterThan(1);
});

test("rf_62_el_alcance_y_el_periodo_llegan_al_informe_con_medianoche_local", async () => {
  const hilo = { id: 30, proyecto: 1, copia: "/c/pago", titulo: "Pago", padre: null, ia: null, situacion: "Abierto" as const, estado: { tipo: "Listo" as const }, sin_ver: false, movido: null, antes: null, agente: null, propuesta: null, dirigido: false };
  const { usuario, puente } = await abrir({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")], hilos: [hilo] });
  const ultimo = () => puente.consumo.mock.lastCall![0];
  await screen.findByText(t.noPagaste);
  expect(ultimo()).toEqual({ proyecto: 1, hilo: null, desde: medianoche(29), hasta: null });
  await usuario.click(boton(t.periodos.hoy));
  expect(ultimo().desde).toBe(medianoche(0));
  await usuario.click(boton(t.periodos.semana));
  expect(ultimo().desde).toBe(medianoche(6));
  await usuario.click(boton(t.periodos.todo));
  expect(ultimo().desde).toBeNull();
  await usuario.click(boton(new RegExp(`^${t.hilo}:`)));
  await usuario.click(screen.getByRole("menuitemradio", { name: "Pago" }));
  expect(ultimo()).toMatchObject({ proyecto: 1, hilo: 30 });
  await usuario.click(boton(new RegExp(`^${t.proyecto}:`)));
  await usuario.click(screen.getByRole("menuitemradio", { name: t.todosProyectos }));
  expect(ultimo()).toMatchObject({ proyecto: null, hilo: null });
});

test("rf_62_una_respuesta_vieja_no_pisa_a_la_nueva", async () => {
  let soltar!: (i: Informe) => void;
  const { usuario, puente } = await abrir();
  await screen.findByText(t.noPagaste);
  puente.consumo.mockImplementationOnce(() => new Promise((r) => (soltar = r)));
  await usuario.click(boton(t.periodos.hoy));
  await usuario.click(boton(t.periodos.semana));
  expect(await screen.findByText("19.72 USD")).toBeTruthy();
  await act(async () => soltar(informe({ total: suma({ equivalente: 99_000_000 }) })));
  expect(screen.queryByText("99.00 USD")).toBeNull();
  expect(screen.getByText("19.72 USD")).toBeTruthy();
});

test("rf_62_el_detalle_agrupa_y_por_modelo_aclara_que_no_suma", async () => {
  const { usuario, puente } = await abrir({ informes: (_, por) => informe({ filas: [{ clave: por === "Tarea" ? "Depurar" : "opus", suma: suma() }] }) });
  await usuario.click(await screen.findByRole("button", { name: t.vistas.detalle }));
  expect(await screen.findByRole("rowheader", { name: "Opus" })).toBeTruthy();
  expect(screen.getByText(t.noSuman)).toBeTruthy();
  expect(screen.getByText(t.noPagaste)).toBeTruthy();
  await usuario.click(boton(t.por.Tarea));
  expect(await screen.findByRole("rowheader", { name: textos.tareas.Depurar })).toBeTruthy();
  expect(puente.consumo.mock.lastCall![1]).toBe("Tarea");
  expect(screen.queryByText(t.noSuman)).toBeNull();
});

test("rf_59_el_tiempo_ensena_trabajo_y_reloj_juntos_y_por_que_difieren", async () => {
  const total = suma({ trabajo: 7_500_000, reloj: 3_600_000, espera_permiso: 120_000 });
  const { usuario } = await abrir({ informes: (_, por) => informe({ total, filas: [{ clave: por === "Hora" ? "09" : "Claude", suma: total }] }) });
  await usuario.click(await screen.findByRole("button", { name: t.vistas.tiempo }));
  expect(await screen.findByRole("heading", { name: t.tiempo("2 h 5 min", "1 h 0 min") })).toBeTruthy();
  expect(screen.getByText(t.porQueDifieren)).toBeTruthy();
  expect(screen.getByRole("heading", { name: t.horaPico("09") })).toBeTruthy();
});

test("rf_62_exportar_usa_el_filtro_y_dice_si_se_guardo_o_fallo", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(await screen.findByRole("button", { name: t.vistas.detalle }));
  puente.exportarConsumo.mockRejectedValueOnce("No se pudo guardar el archivo: sin disco");
  await usuario.click(await screen.findByRole("button", { name: t.exportar }));
  expect((await screen.findByRole("alert")).textContent).toContain("sin disco");
  await usuario.click(boton(t.exportar));
  expect(await screen.findByText(t.exportado)).toBeTruthy();
  expect(puente.exportarConsumo.mock.lastCall![0]).toMatchObject({ proyecto: 1, hilo: null });
});

test("rf_62_si_el_informe_falla_se_ve_y_se_puede_reintentar", async () => {
  const { usuario } = await abrir({}, (p) =>
    // El primero es el de la barra de Motores.
    void p.consumo.mockRejectedValueOnce("base ocupada").mockRejectedValueOnce("base ocupada"),
  );
  expect((await screen.findByRole("alert")).textContent).toContain("base ocupada");
  await usuario.click(boton(textos.fallo.reintentar));
  expect(await screen.findByText("19.72 USD")).toBeTruthy();
});

test("rf_62_sin_consumo_lo_dice_y_lleva_al_proyecto", async () => {
  const cero = suma({ turnos: 0 });
  const { usuario } = await abrir({ informes: () => informe({ total: cero, filas: [], precios: null }) });
  await usuario.click(await screen.findByRole("button", { name: t.periodos.todo }));
  expect(await screen.findByRole("heading", { name: t.vacio })).toBeTruthy();
  expect(texto()).not.toContain("USD");
  await usuario.click(boton(t.irA("Uno")));
  expect(await screen.findByRole("textbox", { name: textos.caja.etiqueta })).toBeTruthy();
});

test("rf_63_pausar_un_proyecto_se_ve_claro", async () => {
  const { usuario, puente } = await abrir();
  const interruptor = await screen.findByRole("switch", { name: t.medir("Uno") });
  puente.pausarConsumo.mockRejectedValueOnce("sin disco");
  await usuario.click(interruptor);
  expect((await screen.findByRole("alert")).textContent).toContain("sin disco");
  expect(screen.queryByText(t.enPausa("Uno"))).toBeNull();
  await usuario.click(interruptor);
  expect(puente.pausarConsumo).toHaveBeenLastCalledWith(1, true);
  expect(await screen.findByText(t.enPausa("Uno"))).toBeTruthy();
  expect(interruptor.getAttribute("aria-checked")).toBe("false");
});

test("rf_63_borrar_pide_confirmacion_y_dice_que_borra", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(await screen.findByRole("button", { name: t.borrar }));
  const aviso = screen.getByRole("alertdialog");
  expect(aviso.textContent).toContain(t.borrarQue("Uno"));
  expect(aviso.textContent).toContain(t.borrarAviso);
  await usuario.click(within(aviso).getByRole("button", { name: t.borrarNo }));
  expect(puente.borrarConsumo).not.toHaveBeenCalled();
  const antes = puente.consumo.mock.calls.length;
  await usuario.click(boton(t.borrar));
  await usuario.click(boton(t.borrarSi));
  expect(puente.borrarConsumo).toHaveBeenCalledWith(1);
  expect(puente.consumo.mock.calls.length).toBeGreaterThan(antes);

  await usuario.click(boton(new RegExp(`^${t.proyecto}:`)));
  await usuario.click(screen.getByRole("menuitemradio", { name: t.todosProyectos }));
  await usuario.click(boton(t.borrar));
  expect(screen.getByRole("alertdialog").textContent).toContain(t.borrarQue(null));
  await usuario.click(boton(t.borrarSi));
  expect(puente.borrarConsumo).toHaveBeenLastCalledWith(null);
});

test("rf_62_cada_grafica_tiene_su_tabla_con_los_dias_que_tienen_consumo", async () => {
  const filas = [
    { clave: "2026-12-01", suma: suma() },
    { clave: "2026-12-03", suma: suma({ salida: 990_500 }) },
  ];
  await abrir({ informes: (_, por) => informe(por === "Dia" ? { filas } : {}) });
  expect(await screen.findByRole("heading", { name: t.diaPico("3 dic", "1.0 M") })).toBeTruthy();
  const tabla = screen.getByRole("table", { name: t.porDia, hidden: true });
  expect(within(tabla).getAllByRole("rowheader", { hidden: true }).map((c) => c.textContent)).toEqual(["1 dic", "3 dic"]);
  expect(document.querySelectorAll(".barras > div")).toHaveLength(3);
});

test("rf_62_ordenar_el_detalle_deja_al_final_lo_que_no_se_sabe", async () => {
  const filas = [
    { clave: "sin", suma: suma({ turnos: 1, sin_tokens: 1 }) },
    { clave: "poco", suma: suma({ salida: 1 }) },
    { clave: "mucho", suma: suma({ salida: 900_000 }) },
  ];
  const { usuario } = await abrir({ informes: () => informe({ filas }) });
  await usuario.click(await screen.findByRole("button", { name: t.vistas.detalle }));
  const nombres = () => within(document.querySelector("tbody")!).getAllByRole("rowheader").map((c) => c.textContent);
  await usuario.click(await screen.findByRole("button", { name: t.tokens }));
  expect(nombres()).toEqual(["mucho", "poco", "sin"]);
  await usuario.click(boton(t.tokens));
  expect(nombres()).toEqual(["poco", "mucho", "sin"]);
});

test("rf_62_desde_un_hilo_se_abre_su_consumo", async () => {
  const usuario = userEvent.setup();
  const { puente } = doble();
  render(<App puente={puente} />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  await usuario.click(boton(textos.panel.ver));
  await usuario.click(await screen.findByRole("button", { name: t.verHilo }));
  expect(puente.consumo.mock.lastCall![0]).toMatchObject({ proyecto: 1, hilo: 1 });
});

test("rf_63_el_puente_simulado_no_tiene_nada_tras_borrar", async () => {
  const puente = crearPuenteSimulado("consumo");
  const todo = { proyecto: null, hilo: null, desde: null, hasta: null };
  const antes = await puente.consumo(todo, "Ia");
  expect(antes.filas.reduce((n, f) => n + f.suma.turnos, 0)).toBe(antes.total.turnos);
  await puente.borrarConsumo(null);
  expect((await puente.consumo(todo, "Ia")).total.turnos).toBe(0);
  expect((await crearPuenteSimulado("consumo-sin-datos").consumo(todo, "Ia")).filas).toEqual([]);
});

test("rf_65_nada_se_lee_hasta_pedirlo_y_se_ve_que_falta_antes_de_sumar", async () => {
  const total = suma({ turnos: 9, anteriores: 9, trabajo: 0, reloj: 0 });
  const { usuario, puente } = await abrir({ informes: () => informe({ total, filas: [{ clave: "Codex", suma: total }] }) });
  const a = t.anterior;
  expect(puente.buscarConsumoAnterior).not.toHaveBeenCalled();
  await usuario.click(await screen.findByRole("button", { name: a.buscar }));
  expect(await screen.findByText(a.hay("9", "2", "12 mil"))).toBeTruthy();
  expect(texto()).toContain(a.saltados(1));
  expect(texto()).toContain(a.falta);
  expect(puente.sumarConsumoAnterior).not.toHaveBeenCalled();
  const antes = puente.consumo.mock.calls.length;
  await usuario.click(boton(a.sumar));
  expect(puente.sumarConsumoAnterior).toHaveBeenCalledWith(1);
  expect(await screen.findByText(a.sumados(9))).toBeTruthy();
  expect(puente.consumo.mock.calls.length).toBeGreaterThan(antes);
  // No se inventa cuánto tardaron.
  expect(texto()).toContain(a.enInforme(9));
  await usuario.click(boton(a.quitar));
  expect(puente.quitarConsumoAnterior).toHaveBeenCalledWith(1);
});

const sumaDeUso = (mas: Partial<SumaDeUso> = {}): SumaDeUso => ({ veces: 2, fallas: 0, turnos: 2, sin_tokens: 0, sin_salida: 0, entrada_nueva: 1000, cache_leida: 8000, cache_escrita: null, salida: 500, equivalente: 1_500_000, sin_precio: 0, estimado: false, ...mas });
const sinTokens = sumaDeUso({ sin_tokens: 2, entrada_nueva: null, cache_leida: null, salida: null, equivalente: 0 });
const filaDeUso = (mas: Partial<FilaDeUso>): FilaDeUso => ({ clase: "Skill", nombre: "recibos", plugin: null, suma: sumaDeUso(), partes: [], herramientas: [], ...mas });
const usos = (filas: FilaDeUso[], mas: Partial<InformeDeUsos> = {}): InformeDeUsos => ({ turnos: 4, sin_anotar: 0, filas, precios: "2026-12-23", ...mas });
const seccion = (clase: keyof typeof t.usos.clases) => within(screen.getByRole("region", { name: t.usos.clases[clase].titulo }));

test("rf_88_cada_skill_dice_cuanto_en_que_proyecto_y_quien_la_uso", async () => {
  const hilo = { id: 30, proyecto: 2, copia: "/c/pago", titulo: "Pago", padre: null, ia: null, situacion: "Abierto" as const, estado: { tipo: "Listo" as const }, sin_ver: false, movido: null, antes: null, agente: 7, propuesta: null, dirigido: false };
  const revisor = { id: 7, proyecto: 2, ficha: { nombre: "Rita", figura: "Circulo", instrucciones: "", tarea: "Revisar", modo: "Plan", ia: null }, encendido: true } as unknown as Agente;
  const partes = [
    { proyecto: 2, hilo: 30, ia: "Claude" as const, subagente: "lector", suma: sumaDeUso() },
    { proyecto: 1, hilo: 1, ia: "Antigravity" as const, subagente: null, suma: sinTokens },
  ];
  const { usuario, puente } = await abrir({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")], hilos: [hilo], agentes: [revisor], usos: usos([filaDeUso({ plugin: "tienda", suma: sumaDeUso({ turnos: 4, sin_tokens: 2 }), partes })]) });
  await usuario.click(await screen.findByRole("button", { name: t.vistas.usos }));
  await usuario.click(boton(new RegExp(`^${t.proyecto}:`)));
  await usuario.click(screen.getByRole("menuitemradio", { name: t.todosProyectos }));
  const skill = await screen.findByRole("button", { name: "recibos" });
  expect(puente.usos.mock.lastCall![0]).toMatchObject({ proyecto: null, hilo: null, desde: medianoche(29) });
  expect(seccion("Skill").getByText(t.usos.en(["Dos", "Uno"]))).toBeTruthy();
  expect(seccion("Skill").getByText(t.usos.dePlugin("tienda"))).toBeTruthy();
  expect(seccion("Skill").getByText(t.faltanTokens(2))).toBeTruthy();
  await usuario.click(skill);
  const quien = within(screen.getByRole("table", { name: t.usos.quien("recibos") }));
  expect(await quien.findByText(`Pago · ${t.usos.agente("Rita")} · ${t.usos.subagente("lector")}`)).toBeTruthy();
  const antigravity = quien.getByRole("row", { name: /^Uno/ });
  expect(within(antigravity).getAllByText(t.sinDato).length).toBe(2);
});

test("rf_88_plugins_conectores_y_subagentes_van_aparte_y_dicen_que_no_suman", async () => {
  const filas = [filaDeUso({ clase: "Conector", nombre: "tienda", suma: sumaDeUso({ fallas: 1 }), herramientas: [["buscar", 2]] }), filaDeUso({ clase: "Subagente", nombre: "", suma: sinTokens })];
  const { usuario } = await abrir({ usos: usos(filas, { sin_anotar: 3 }) });
  await usuario.click(await screen.findByRole("button", { name: t.vistas.usos }));
  expect(await screen.findByText(t.usos.noSuman)).toBeTruthy();
  expect(screen.getByText(t.usos.noPagaste)).toBeTruthy();
  expect(screen.getByText(t.usos.sinAnotar(3))).toBeTruthy();
  expect(screen.getByText(t.usos.sinTokens)).toBeTruthy();
  expect(seccion("Skill").getByText(t.usos.clases.Skill.vacio)).toBeTruthy();
  expect(seccion("Plugin").getByText(t.usos.clases.Plugin.vacio)).toBeTruthy();
  expect(seccion("Conector").getByText(t.usos.fallas(1))).toBeTruthy();
  expect(seccion("Subagente").getByRole("heading", { name: t.usos.clases.Subagente.lider(t.usos.sinNombre, false) })).toBeTruthy();
  await usuario.click(boton("tienda"));
  expect(screen.getByText(t.usos.herramientas("buscar (2)"))).toBeTruthy();
});

test("rf_88_solo_la_pestana_del_desglose_lo_pide_y_el_simulado_lo_trae", async () => {
  const { usuario, puente } = await abrir();
  await screen.findByText(t.noPagaste);
  expect(puente.usos).not.toHaveBeenCalled();
  await usuario.click(boton(t.vistas.usos));
  expect(await screen.findByText(t.usos.noSuman)).toBeTruthy();
  const simulado = crearPuenteSimulado();
  const todo = { proyecto: null, hilo: null, desde: null, hasta: null };
  const { filas } = await simulado.usos(todo);
  expect(new Set(filas.map((f) => f.clase)).size).toBe(4);
  for (const f of filas) expect(f.partes.reduce((n, p) => n + p.suma.turnos, 0)).toBe(f.suma.turnos);
  await simulado.borrarConsumo(null);
  expect((await simulado.usos(todo)).filas).toEqual([]);
});
