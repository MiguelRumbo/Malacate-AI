import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test } from "vitest";
import { App } from "../App";
import type { Cambio, Detalle, EnMapa, Nota } from "../contratos";
import { textos } from "../textos/es";
import { doble, ev, hiloAparte } from "./doble";
import { delMenu, irA } from "./manos";

const t = textos.cambios;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const actual = () => within(screen.getByRole("navigation", { name: textos.vistaHilo.partes })).getAllByRole("button").find((b) => b.hasAttribute("aria-current"))?.textContent;
const cambio = (ruta: string, mas: Partial<Cambio> = {}): Cambio => ({ ruta, antes: null, clase: "Cambiado", mas: 2, menos: 1, ...mas });
const detalle: Detalle = {
  tipo: "Texto",
  dato: [
    [
      { clase: "Igual", antes: 40, ahora: 40, texto: "cobrar({" },
      { clase: "Menos", antes: 41, ahora: null, texto: "  total," },
      { clase: "Mas", antes: null, ahora: 41, texto: "  conIva(total),\u202E" },
    ],
  ],
};

beforeEach(() => {
  window.innerWidth = 1440;
  localStorage.clear();
});

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble(datos);
  todo.puente.detalle.mockResolvedValue(detalle);
  const vista = render(<App puente={todo.puente} vista="hilo" />);
  await screen.findByRole("textbox", { name: textos.caja.etiqueta });
  return { usuario, ...vista, ...todo };
}

test("rf_40_se_ven_los_archivos_y_las_lineas_desde_el_momento_elegido", async () => {
  const { usuario, puente, avisar } = await abrir({ hilos: [hiloAparte()], cambios: { archivos: [cambio("pagar.ts"), cambio("nuevo\u200B.ts", { clase: "Nuevo", menos: 0 })], total: 2 } });
  await usuario.click(boton(/^Pago con tarjeta/));
  expect(await screen.findByRole("button", { name: textos.vistaHilo.cambios(2) })).toBeTruthy();
  await irA("cambios");
  expect(puente.cambios).toHaveBeenLastCalledWith(30, "TodoElHilo");
  const archivos = within(await screen.findByRole("list", { name: t.archivos }));
  // Un nombre con caracteres invisibles se ve como es.
  const filas = () => archivos.getAllByRole("button");
  expect(filas().map((b) => b.textContent)).toEqual(["pagar.ts+2−1", "nuevo\\u{200B}.tsNuevo+2"]);
  expect(puente.detalle).toHaveBeenLastCalledWith(30, "TodoElHilo", "pagar.ts", null);
  expect(await screen.findByText("conIva(total),\\u{202E}")).toBeTruthy();

  // El elegido se lee al lado y la lista no se mueve.
  await usuario.click(filas()[1]!);
  expect(filas().map((b) => b.getAttribute("aria-current"))).toEqual([null, "true"]);
  await waitFor(() => expect(puente.detalle).toHaveBeenLastCalledWith(30, "TodoElHilo", "nuevo\u200B.ts", null));
  await usuario.click(filas()[0]!);
  expect(filas().map((b) => b.getAttribute("aria-current"))).toEqual(["true", null]);

  await delMenu(t.periodos.UltimoTurno, new RegExp(`^${t.desde}`));
  await waitFor(() => expect(puente.detalle).toHaveBeenLastCalledWith(30, "UltimoTurno", "pagar.ts", null));
  puente.cambios.mockRejectedValue({ tipo: "SinPunto" });
  act(() => avisar({ tipo: "HiloEstado", dato: { hilo: 30, estado: { tipo: "Trabajando" } } }));
  expect(await screen.findByText(textos.errores.SinPunto)).toBeTruthy();
});

test("rf_40_las_lineas_se_ajustan_a_la_ventana_y_se_recuerda", async () => {
  const { usuario, container } = await abrir({ hilos: [hiloAparte()], cambios: { archivos: [cambio("pagar.ts")], total: 1 } });
  await usuario.click(boton(/^Pago con tarjeta/));
  await irA("cambios");
  await screen.findByText("conIva(total),\\u{202E}");
  expect(container.querySelector(".codigo.ajustada")).toBeTruthy();
  await usuario.click(boton(t.ajustar));
  expect(container.querySelector(".codigo.ajustada")).toBeNull();
  await irA("detalles");
  await irA("cambios");
  expect((await screen.findByRole("button", { name: t.ajustar })).getAttribute("aria-pressed")).toBe("false");
  await usuario.click(boton(t.ajustar));
});

test("rf_82_se_pide_el_revisor_de_una_cli_y_solo_mira", async () => {
  const { usuario, puente } = await abrir({ hilos: [hiloAparte()], cambios: { archivos: [cambio("pagar.ts")], total: 1 } });
  await usuario.click(boton(/^Pago con tarjeta/));
  await irA("cambios");
  await delMenu(t.revisar.nombre("Claude", "Seguridad"));
  expect(puente.enviar).toHaveBeenCalledWith(30, expect.objectContaining({ ia: "Claude", revisor: "Seguridad", modo: "Plan", texto: t.revisar.pedido.Seguridad }));
});

test("rf_40_un_comentario_en_una_linea_llega_al_hilo_y_dice_que_no_va_a_github", async () => {
  const { usuario, puente } = await abrir({ hilos: [hiloAparte()], cambios: { archivos: [cambio("pagar.ts")], total: 1 } });
  await usuario.click(boton(/^Pago con tarjeta/));
  await irA("cambios");
  await usuario.click(await screen.findByRole("button", { name: t.comentarQuitada(41) }));
  expect(screen.getByText(t.noGithub)).toBeTruthy();
  await usuario.click(boton(t.descartar));
  await usuario.click(boton(t.comentar(41)));
  await usuario.type(screen.getByRole("textbox", { name: t.tuComentario(41) }), "¿Y el IVA?");
  puente.enviarNotas.mockRejectedValueOnce({ tipo: "EnPapelera" });
  await usuario.click(boton(t.enviar));
  const sobre = { tipo: "Linea", dato: { ruta: "pagar.ts", clase: "Mas", numero: 41, codigo: "  conIva(total),\u202E" } };
  expect(puente.anotar).toHaveBeenCalledWith(30, sobre, "¿Y el IVA?");
  expect(puente.enviarNotas).toHaveBeenCalledWith(30, expect.objectContaining({ texto: "", modo: "Auto" }));
  expect(await screen.findByText(textos.errores.EnPapelera)).toBeTruthy();
});

test("rf_40_las_notas_guardadas_siguen_ahi_y_salen_juntas", async () => {
  const nota = (id: number, texto: string): Nota => ({ id, hilo: 1, sobre: { tipo: "Linea", dato: { ruta: "a.ts", clase: "Mas", numero: id, codigo: "" } }, texto, creada: 0 });
  const { usuario, puente } = await abrir({ notas: [nota(1, "Uno mal"), nota(2, "Dos mal")] });
  await irA("cambios");
  expect((await screen.findAllByText(t.vacio)).length).toBeGreaterThan(0);
  const notas = within(await screen.findByRole("region", { name: textos.notas.titulo(2) }));
  await usuario.click(notas.getByRole("button", { name: "Editar: Uno mal" }));
  const campo = notas.getByRole("textbox", { name: textos.notas.campo });
  await usuario.clear(campo);
  await usuario.type(campo, "Uno");
  await usuario.click(notas.getByRole("button", { name: textos.notas.deAcuerdo }));
  expect(puente.cambiarNota).toHaveBeenCalledWith(1, "Uno");
  puente.notas.mockResolvedValue([]);
  await usuario.click(notas.getByRole("button", { name: textos.notas.enviar(2) }));
  expect(puente.enviarNotas).toHaveBeenCalledTimes(1);
  await waitFor(() => expect(screen.queryByRole("region", { name: textos.notas.titulo(2) })).toBeNull());
});

test("rf_68_las_partes_del_hilo_se_cambian_con_teclado", async () => {
  const uno = await abrir({ hilos: [hiloAparte()] });
  await uno.usuario.click(boton(/^Pago con tarjeta/));
  expect(actual()).toBe(textos.pestanas.hilo);
  const va = (n: number) => fireEvent.keyDown(window, { code: `Digit${n}`, key: `${n}`, altKey: true });
  va(2);
  expect(actual()).toMatch(/^Cambios/);
  va(4);
  expect(actual()).toBe(textos.panel.partes.terminal);
  va(5);
  expect(await screen.findByRole("heading", { level: 1, name: textos.panel.partes.detalles })).toBeTruthy();
  va(1);
  expect(actual()).toBe(textos.pestanas.hilo);
});

test("rf_68_archivos_se_abren_por_carpeta_o_buscando_y_solo_se_leen", async () => {
  const { usuario, puente } = await abrir({ cambios: { archivos: [cambio("carrito/pagar.ts")], total: 1 } });
  puente.archivos.mockResolvedValue(["LEEME.md", "carrito/pagar.ts", "carrito/total.ts"]);
  puente.archivo.mockResolvedValue({ tipo: "Binario" });
  await irA("cambios");
  await usuario.click(await screen.findByRole("button", { name: t.verCopia }));
  const lista = within(await screen.findByRole("list", { name: textos.archivosHilo.titulo }));
  expect(screen.getByText(textos.archivosHilo.soloLeer)).toBeTruthy();
  expect(await lista.findByText("LEEME.md")).toBeTruthy();
  expect(lista.queryByText("pagar.ts")).toBeNull();
  await usuario.click(lista.getByRole("button", { name: "carrito" }));
  expect(lista.getByRole("button", { name: /^pagar.ts/ }).textContent).toBe("pagar.ts+2−1");
  await usuario.type(screen.getByRole("searchbox"), "TOTAL");
  await usuario.click(lista.getByRole("button", { name: "carrito/total.ts" }));
  expect(puente.archivo).toHaveBeenCalledWith(1, "carrito/total.ts");
  expect(await screen.findByText(t.binario)).toBeTruthy();
});

test("rf_68_terminal_enseña_lo_que_corrieron_las_ias_y_nada_mas", async () => {
  const accion = (n: number, id: string, que: string) => ev(n, { tipo: "AccionInicia", dato: { id, que } });
  const { usuario, avisar } = await abrir({
    eventos: [accion(1, "a", "Bash: npm test"), ev(2, { tipo: "AccionTermina", dato: { id: "a", bien: false, salida: "1 falla" } }), accion(3, "b", "Read: a.ts"), accion(4, "c", "comando: git status")],
  });
  await irA("terminal");
  const panel = within(screen.getByRole("main"));
  await usuario.click(panel.getByRole("button", { name: textos.consola.partes.ias }));
  expect((await panel.findByText("npm test")).closest("details")!.textContent).toBe("npm testFalló1 falla");
  expect(panel.getByText("git status").closest("details")!.textContent).toContain(textos.accion.enMarcha);
  expect(panel.queryByText(/a\.ts/)).toBeNull();
  act(() => avisar({ tipo: "HiloEvento", dato: { hilo: 1, evento: ev(5, { tipo: "AccionTermina", dato: { id: "c", bien: true, salida: "limpio" } }) } }));
  expect(panel.getByText("limpio")).toBeTruthy();
});

test("rf_66_este_equipo_dice_lo_que_sabe_y_lo_que_no", async () => {
  await abrir();
  await irA("detalles");
  const equipo = within(await screen.findByRole("region", { name: textos.equipoLocal.titulo }));
  expect(equipo.getByText("18 %")).toBeTruthy();
  expect(equipo.getByText("98 %")).toBeTruthy();
  expect(equipo.getByText("5 de 16 GB")).toBeTruthy();
  expect(equipo.getByText(textos.equipoLocal.sinDato)).toBeTruthy();
});

test("rf_42_el_mapa_dice_quien_trabajo_y_si_choca_y_la_lista_dice_lo_mismo", async () => {
  const hilo = hiloAparte();
  const suyo: EnMapa = {
    carpeta: hilo.copia!,
    rama: "hilo/pago",
    hilo: 30,
    copia: { tipo: "Sana", dato: { cambios: 0, adelante: 2 } },
    desde: Date.now() - 2e8,
    hasta: Date.now() - 1e8,
    tramos: [{ ia: "Claude", desde: Date.now() - 2e8 }, { ia: "Codex", desde: Date.now() - 1.5e8 }],
    union: { adelante: 2, unida: false, choca: ["pagar.ts"] },
  };
  const { usuario, puente, container } = await abrir({
    hilos: [hilo],
    copias: [{ carpeta: suyo.carpeta, rama: suyo.rama, estado: suyo.copia, movida: 0 }],
    mapa: { repositorio: "/p/Uno", publicado: { rama: "main", commit: "a", fechas: [], remoto: false }, trabajos: [suyo] },
  });
  await usuario.click(boton("Trabajo"));
  expect(await screen.findByTitle(textos.mapa.local)).toBeTruthy();
  expect(container.querySelectorAll(".mapa .mapa-nudo")).toHaveLength(1);
  expect(screen.getByText(textos.trabajo.choca("Pago con tarjeta", 1))).toBeTruthy();
  // Pulsarlo lo abre.
  await usuario.click(within(container.querySelector<HTMLElement>(".mapa")!).getByRole("button", { name: /Pago con tarjeta/ }));
  expect(actual()).toBe(textos.pestanas.hilo);

  await usuario.click(boton(/^Uno/));
  await usuario.click(boton("Trabajo"));
  await delMenu(textos.trabajo.verCopias);
  expect(await screen.findByText("Choca con lo publicado en 1 archivo: pagar.ts")).toBeTruthy();
  await usuario.click(screen.getByText(textos.acciones.ver));
  await usuario.click(boton("Ver cambios: Pago con tarjeta"));
  expect(actual()).toMatch(/^Cambios/);
  expect(puente.cambios).toHaveBeenLastCalledWith(30, "TodoElHilo");
});
