import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Corrida } from "../contratos";
import { textos } from "../textos/es";
import { corrida, doble, hiloAparte, motor, proyecto, receta } from "./doble";
import { delMenu } from "./manos";

const t = textos.pipelines;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const espera = (mas: Partial<Corrida> = {}) =>
  corrida({
    va: 2,
    hechos: [
      { paso: 0, ia: "Claude", como: "Bien" },
      { paso: 1, ia: "Codex", como: "Bien" },
    ],
    estado: { tipo: "Espera", dato: { que: "VistoBueno", huella: "abc", resumen: "Quedó **listo**", cambios: { archivos: [{ ruta: "pago.ts", antes: null, clase: "Nuevo", mas: 3, menos: 0 }], total: 1 } } },
    ...mas,
  });

async function abrir(datos: Parameters<typeof doble>[0] = {}) {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: [proyecto(1, "Uno")], motores: [motor()], hilos: [hiloAparte()], pipelines: [{ id: 3, proyecto: 1, receta, sin_parar: 2 }], ...datos });
  render(<App puente={todo.puente} vista="pipelines" />);
  await screen.findByRole("heading", { name: receta.nombre });
  return { usuario, ...todo };
}

test("RF-60: rf_60_iniciar_pide_objetivo_y_ensena_la_corrida", async () => {
  const { usuario, puente } = await abrir();
  expect(within(screen.getByRole("list", { name: t.losPasos })).getAllByRole("listitem")).toHaveLength(4);
  await usuario.click(boton(t.iniciar));
  expect(boton(t.empezar).disabled).toBe(true);
  await usuario.type(screen.getByRole("textbox", { name: new RegExp(`^${textos.abrirHilo.titulo}`) }), "Pago");
  await usuario.type(screen.getByRole("textbox", { name: new RegExp(`^${textos.abrirHilo.objetivo}`) }), "Cobrar");
  puente.corridas.mockImplementation(async () => [corrida()]);
  await usuario.click(boton(t.empezar));
  expect(puente.iniciarCorrida).toHaveBeenCalledWith(3, { titulo: "Pago", objetivo: "Cobrar", repositorio: null, modo: "Auto" });
  expect(await screen.findByText(t.enPaso("Construir"))).toBeTruthy();
});

test("RF-60: rf_60_se_aprueba_lo_que_se_esta_viendo", async () => {
  const { usuario, puente } = await abrir({ corridas: [espera()] });
  const bloque = await screen.findByRole("region", { name: t.espera.VistoBueno("Pago") });
  expect(within(bloque).getByText("listo")).toBeTruthy();
  expect(within(bloque).getByText("pago.ts")).toBeTruthy();
  // Se sabe quién hizo cada paso y en cuál va.
  const pasos = within(bloque.closest<HTMLElement>(".corrida")!).getByRole("list", { name: t.losPasos });
  expect(within(pasos).getByText(textos.ias.Codex)).toBeTruthy();
  expect(pasos.querySelector('[aria-current="step"]')!.textContent).toContain(t.pasos.Aprobar);

  puente.aprobarCorrida.mockRejectedValueOnce({ tipo: "Cambio" });
  await usuario.click(boton(t.aprobar));
  expect(puente.aprobarCorrida).toHaveBeenCalledWith(8, "abc");
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.Cambio);

  await usuario.click(boton(t.pedirCambio));
  await usuario.type(screen.getByLabelText(t.queCambiar), "Falta el total");
  await usuario.click(boton(t.enviarCambio));
  expect(puente.corregirCorrida).toHaveBeenCalledWith(8, "Falta el total");
});

test("RF-60: rf_60_lo_que_espera_sale_en_te_necesita_y_un_hilo_detenido_no_sale_dos_veces", async () => {
  const detenida = corrida({ id: 9, titulo: "Otro", estado: { tipo: "Detenida", dato: { tipo: "Hilo" } } });
  const { usuario, puente } = await abrir({ corridas: [espera(), detenida] });
  await usuario.click(boton(new RegExp(`^${textos.inicio.titulo}`)));
  expect(await screen.findByRole("heading", { level: 1, name: textos.inicio.esperan(1) })).toBeTruthy();
  const suya = screen.getByRole("group", { name: "Uno: Pago" });
  // Se decide ahí mismo.
  expect(within(suya).getByRole("region", { name: t.espera.VistoBueno("Pago") })).toBeTruthy();
  await usuario.click(within(suya).getByRole("button", { name: t.aprobar }));
  expect(puente.aprobarCorrida).toHaveBeenCalledTimes(1);
  await delMenu(t.abrirHilo, `${textos.menus.mas}: Pago`);
  expect(await screen.findByRole("navigation", { name: textos.vistaHilo.partes })).toBeTruthy();
});

test("RF-60: rf_60_un_comando_que_no_pasa_ensena_por_que_y_deja_elegir", async () => {
  const estado = { tipo: "Detenida" as const, dato: { tipo: "Comando" as const, dato: { salida: "falló\u202E uno" } } };
  const { usuario, puente } = await abrir({ corridas: [corrida({ estado })] });
  expect(await screen.findByText("falló\\u{202E} uno")).toBeTruthy();
  await usuario.click(boton(t.queLoCorrija));
  expect(puente.corregirCorrida).toHaveBeenCalledWith(8, "");
  await delMenu(t.saltar, `${textos.menus.mas}: Pago`);
  expect(puente.saltarPaso).toHaveBeenCalledWith(8);
  // Dejarla no se puede deshacer: pregunta.
  await delMenu(t.dejar, `${textos.menus.mas}: Pago`);
  expect(puente.dejarCorrida).not.toHaveBeenCalled();
  await usuario.click(boton(t.si));
  expect(puente.dejarCorrida).toHaveBeenCalledWith(8);
});

test("RF-60: rf_60_se_arma_uno_nuevo_con_teclado", async () => {
  const { usuario, puente } = await abrir();
  await usuario.click(boton(t.nuevo));
  await usuario.type(screen.getByLabelText(t.nombre), "Mío");
  await usuario.type(screen.getByLabelText(t.titulo), "Hacer");
  await usuario.type(screen.getByLabelText(t.instrucciones), "Hazlo");
  await delMenu(t.clases.Comprobar, new RegExp(`^${t.agregar}`));
  expect(boton(t.guardar).disabled).toBe(true);
  await usuario.type(screen.getByLabelText(new RegExp(t.orden)), "npm test");
  await delMenu(t.clases.Aprobar, new RegExp(`^${t.agregar}`));
  await usuario.click(boton(t.subir(3)));
  puente.crearPipeline.mockRejectedValueOnce({ tipo: "Orden" });
  await usuario.click(boton(t.guardar));
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.Orden);
  await usuario.click(boton(t.guardar));
  const hacer = { tipo: "Ia", dato: { titulo: "Hacer", instrucciones: "Hazlo", tarea: "Implementar", solo_lectura: false, ia: null } };
  expect(puente.crearPipeline).toHaveBeenLastCalledWith(1, { nombre: "Mío", detalle: "", pasos: [hacer, { tipo: "Aprobar" }, { tipo: "Comprobar", dato: { orden: "npm test" } }] });
  await waitFor(() => expect(screen.queryByLabelText(t.nombre)).toBeNull());
});

test("RF-60: rf_60_apagado_no_se_inicia_pero_lo_que_va_se_ve", async () => {
  const ajustes = { apariencia: "Sistema" as const, fondo: "Sierra" as const, hora: null, vidrio: "Translucido" as const, vidrio_solo: true as const, hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: false, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 };
  await abrir({ ajustes, corridas: [espera()] });
  await waitFor(() => expect(screen.queryByRole("button", { name: t.iniciar })).toBeNull());
  expect(await screen.findByRole("region", { name: t.espera.VistoBueno("Pago") })).toBeTruthy();
});
