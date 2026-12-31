import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Regla } from "../contratos";
import { Reglas } from "../modulos/permisos/Reglas";
import { textos } from "../textos/es";
import { doble, proyecto, solicitud } from "./doble";

const t = textos.reglas;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const caja = () => screen.findByRole("textbox", { name: textos.caja.etiqueta });
const regla = (id: number, clase: Regla["clase"], texto: string): Regla => ({ id, proyecto: 1, clase, texto, creada: 0 });

async function abrir(datos: Parameters<typeof doble>[0], donde: string = textos.ajustes.titulo) {
  const usuario = userEvent.setup();
  const { puente } = doble(datos);
  render(<App puente={puente} />);
  await caja();
  await usuario.click(boton(donde));
  return { usuario, puente };
}

test("RF-21: los frenos se agregan y se quitan, y lo permitido se ve aparte", async () => {
  const { usuario, puente } = await abrir({ reglas: [regla(1, "Freno", "precios/"), regla(2, "Permiso", "./revisar.sh")] }, textos.pestanas.proyecto);
  expect(await screen.findByText("precios/")).toBeTruthy();
  expect(screen.getByText("./revisar.sh")).toBeTruthy();
  expect(screen.getByText("Leer contraseñas o llaves")).toBeTruthy();
  puente.agregarFreno.mockRejectedValueOnce({ tipo: "YaEsta" });
  await usuario.type(screen.getByRole("textbox", { name: t.nuevo }), "npm install{Enter}");
  expect((await screen.findByRole("alert")).textContent).toBe(t.errores.YaEsta);
  await usuario.click(boton(t.agregar));
  expect(await screen.findByText("npm install")).toBeTruthy();
  await usuario.click(boton("Quitar: ./revisar.sh"));
  expect(puente.quitarRegla).toHaveBeenCalledWith(2);
  expect(screen.getByText(t.sinPermitidos)).toBeTruthy();
});

test("RF-21: solo se ofrece recordar lo que se puede recordar", async () => {
  const usuario = userEvent.setup();
  const pendientes = [solicitud("git push", 1, 7), { ...solicitud("./revisar.sh", 1, 8), recordable: true }];
  const { puente } = doble({ pendientes });
  render(<App puente={puente} />);
  await caja();
  await screen.findByText("git push");
  const siempre = screen.getAllByRole("button", { name: textos.permiso.siempre.Ejecutar.nombre });
  expect(siempre).toHaveLength(1);
  await usuario.click(siempre[0]!);
  expect(puente.permitirSiempre).toHaveBeenCalledWith(8);
  expect(puente.resolverPermiso).not.toHaveBeenCalled();
});

test("RF-29: Acceso completo pide confirmación, se enciende por proyecto y se apaga de un toque", async () => {
  const { usuario, puente } = await abrir({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")] }, textos.pestanas.proyecto);
  const interruptor = () => screen.getByRole("switch", { name: "Acceso completo" });
  await usuario.click(interruptor());
  expect(puente.cambiarReglas).not.toHaveBeenCalled();
  await usuario.click(boton(t.libreNo));
  expect(screen.queryByRole("alertdialog")).toBeNull();
  await usuario.click(interruptor());
  await usuario.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: t.libreSi }));
  expect(puente.cambiarReglas).toHaveBeenLastCalledWith(1, { ...proyecto(1, "").reglas, modo: "SinFreno" });
  expect(await screen.findByText(t.libreEncendido)).toBeTruthy();

  await usuario.click(boton(/^Dos/));
  await usuario.click(boton(textos.pestanas.proyecto));
  expect(await screen.findByText(t.libreApagado)).toBeTruthy();
  await usuario.click(boton(/^Uno/));
  await usuario.click(boton(textos.pestanas.proyecto));
  await usuario.click(interruptor());
  expect(puente.cambiarReglas).toHaveBeenLastCalledWith(1, { ...proyecto(1, "").reglas, modo: "Auto" });
});

test("RF-29: el menú de modo no trae Acceso completo si no se encendió", async () => {
  const usuario = userEvent.setup();
  const motores = [{ ia: "Claude" as const, version: "1", problema: null, modelos: [], modos: ["Plan" as const, "Auto" as const, "SinFreno" as const] }];
  const con = (modo: "Auto" | "SinFreno") => ({ ...proyecto(1, "Uno"), reglas: { ...proyecto(1, "").reglas, modo } });
  for (const [modo, esperado] of [["Auto", ["Plan", "Auto"]], ["SinFreno", ["Plan", "Auto", "Acceso completo"]]] as const) {
    const { unmount } = render(<App puente={doble({ motores, proyectos: [con(modo)] }).puente} />);
    await usuario.click(await screen.findByRole("button", { name: /^Modo/ }));
    expect(screen.getAllByRole("menuitemradio").map((o) => o.querySelector(".menu-texto")!.firstChild!.textContent)).toEqual(esperado);
    unmount();
  }
});

test("RF-32: se elige cuántos hilos trabajan a la vez sin tocar los colores", async () => {
  const { usuario, puente } = await abrir({ ajustes: { apariencia: "Clara", fondo: "Tejido", hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, nube: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 } });
  await usuario.click(boton(textos.ajustes.partes.hilos));
  expect((await screen.findByRole("button", { name: "3" })).getAttribute("aria-current")).toBe("page");
  await usuario.click(boton("5"));
  expect(puente.cambiarAjustes).toHaveBeenCalledWith({ apariencia: "Clara", fondo: "Tejido", hilos_a_la_vez: 5, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, nube: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 });
});

test("RF-29: los colores se guardan y, si falla, vuelven a como estaban", async () => {
  const { usuario, puente } = await abrir({ ajustes: { apariencia: "Clara", fondo: "Tejido", hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, nube: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 } });
  await usuario.click(boton(textos.ajustes.partes.apariencia));
  expect((await screen.findByRole("button", { name: "Claros" })).getAttribute("aria-current")).toBe("page");
  await usuario.click(boton("Oscuros"));
  expect(puente.cambiarAjustes).toHaveBeenCalledWith({ apariencia: "Oscura", fondo: "Tejido", hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, nube: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 });
  puente.cambiarAjustes.mockRejectedValueOnce("sin disco");
  await usuario.click(boton("Los del equipo"));
  expect(await screen.findByRole("alert")).toBeTruthy();
  expect(boton("Oscuros").getAttribute("aria-current")).toBe("page");
});

test("RF-83: volver a un respaldo se pregunta antes, y uno viejo se avisa", async () => {
  const viejo = { nombre: "1-diario.sqlite", cuando: Date.now() - 4 * 86_400_000, clase: "Diario" as const, tamano: 4_200_000 };
  const { usuario, puente } = await abrir({ respaldos: [viejo] });
  const r = textos.respaldos;
  await usuario.click(boton(textos.ajustes.partes.datos));
  expect(await screen.findByText(r.viejo(4))).toBeTruthy();
  await usuario.click(boton(new RegExp(`^${r.volver}`)));
  expect(puente.volverARespaldo).not.toHaveBeenCalled();
  await usuario.click(boton(r.no));
  await usuario.click(boton(new RegExp(`^${r.volver}`)));
  puente.volverARespaldo.mockRejectedValueOnce({ tipo: "Ocupada" });
  await usuario.click(boton(r.si));
  expect(puente.volverARespaldo).toHaveBeenCalledWith("1-diario.sqlite");
  expect((await screen.findByRole("alert")).textContent).toBe(textos.errores.Ocupada);
  await usuario.click(boton(new RegExp(`^${r.borrar}:`)));
  expect(puente.borrarRespaldo).not.toHaveBeenCalled();
  await usuario.click(boton(r.borrarSi));
  expect(puente.borrarRespaldo).toHaveBeenCalledWith("1-diario.sqlite");
  await usuario.click(boton(r.ahora));
  expect(puente.respaldar).toHaveBeenCalled();
});

test("RF-21: rf_21_un_programa_se_permite_en_un_hilo_solo_si_se_ofrece", async () => {
  const e = textos.permiso.enHilo;
  const { usuario, puente } = await abrir({ pendientes: [{ ...solicitud("npx tsc -p app", 1, 7), programas: ["npx tsc"] }] });
  await usuario.click(screen.getByRole("button", { name: new RegExp(`^${textos.necesita.titulo}`) }));
  await usuario.click(await screen.findByRole("button", { name: e.nombre("«npx tsc»") }));
  expect(puente.permitirProgramas).toHaveBeenCalledWith(7);
});

test("RF-95: sin aislamiento, Acceso completo lo avisa; el menú dice cómo lo llama cada IA", async () => {
  const usuario = userEvent.setup();
  const regla = (abierto: boolean) => <Reglas puente={doble().puente} proyecto={proyecto(1, "Uno")} abierto={abierto} alGuardado={() => {}} />;
  const { rerender, unmount } = render(regla(false));
  await usuario.click(screen.getByRole("switch", { name: "Acceso completo" }));
  expect(screen.queryByText(t.libreAbierto)).toBeNull();
  rerender(regla(true));
  expect(screen.getByText(t.libreAbierto)).toBeTruthy();
  unmount();

  const motores = [{ ia: "Codex" as const, version: "1", problema: null, modelos: [], modos: ["Plan" as const, "Auto" as const] }];
  const uno = { ...proyecto(1, "Uno"), reglas: { ...proyecto(1, "").reglas, ias: ["Codex" as const], modo: "Auto" as const } };
  render(<App puente={doble({ motores, proyectos: [uno] }).puente} />);
  await usuario.click(await screen.findByRole("button", { name: /^Modo/ }));
  expect(screen.getByRole("menuitemradio", { name: /Aprobar por mí/ })).toBeTruthy();
});

test("RF-112, RF-115 y RF-116: seguir junto al reloj, los turnos y que cuente cada hilo se guardan", async () => {
  const { usuario, puente } = await abrir({});
  await usuario.click(boton(textos.ajustes.partes.hilos));
  await usuario.click(await screen.findByRole("switch", { name: textos.ajustes.segundoPlano }));
  expect(puente.cambiarAjustes).toHaveBeenLastCalledWith(expect.objectContaining({ segundo_plano: false }));
  await usuario.click(screen.getByRole("switch", { name: textos.ajustes.contar }));
  expect(puente.cambiarAjustes).toHaveBeenLastCalledWith(expect.objectContaining({ segundo_plano: false, contar_cada_hilo: false }));
  expect(boton("De una en una").getAttribute("aria-current")).toBe("page");
  await usuario.click(boton(textos.ajustes.sinTurnos));
  expect(puente.cambiarAjustes).toHaveBeenLastCalledWith(expect.objectContaining({ pesados_a_la_vez: 0 }));
});

test("RF-134: rf_134_hay_ajustes_generales_y_otros_por_proyecto", async () => {
  const { usuario } = await abrir({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")], reglas: [regla(1, "Freno", "precios/")] });
  const partes = () => within(screen.getByRole("navigation", { name: textos.ajustes.titulo })).getAllByRole("button").map((b) => b.textContent);
  // Lo de un proyecto no se mezcla con lo de toda la app.
  expect(partes()).toEqual(Object.values(textos.ajustes.partes).sort((a, b) => partes().indexOf(a) - partes().indexOf(b)));
  expect(partes()).not.toContain(textos.ajustes.partesDelProyecto.permisos);
  await usuario.click(boton(textos.ajustes.verProyecto("Uno")));
  expect(screen.getByRole("heading", { name: textos.ajustes.delProyecto("Uno") })).toBeTruthy();
  expect(await screen.findByText("precios/")).toBeTruthy();
  await usuario.click(boton(textos.ajustes.partesDelProyecto.aislamiento));
  expect(await screen.findByText(textos.aislamiento.detalle("Uno"))).toBeTruthy();
});

test("RF-135: rf_135_pulsar_un_proyecto_siempre_lo_abre", async () => {
  const { usuario } = await abrir({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")] });
  const abierto = (nombre: string) => screen.findByRole("heading", { level: 1, name: nombre });
  // Desde los ajustes generales, también el que ya estaba elegido.
  await usuario.click(boton(/^Uno/));
  expect(await abierto("Uno")).toBeTruthy();
  expect(await caja()).toBeTruthy();
  for (const donde of [textos.ajustes.titulo, textos.consumo.titulo, textos.pestanas.proyecto]) {
    for (const nombre of ["Dos", "Uno"]) {
      await usuario.click(boton(donde));
      await usuario.click(boton(new RegExp(`^${nombre}`)));
      expect(await abierto(nombre)).toBeTruthy();
      expect(await caja()).toBeTruthy();
    }
  }
});
