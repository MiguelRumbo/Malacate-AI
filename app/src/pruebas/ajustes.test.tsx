import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { App } from "../App";
import type { Regla } from "../contratos";
import { textos } from "../textos/es";
import { Fondo } from "../ui/Fondo";
import { doble, proteccion, proyecto, solicitud } from "./doble";
import { delMenu } from "./manos";

const t = textos.reglas;
const x = textos.excepciones;
const boton = (nombre: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name: nombre });
const caja = () => screen.findByRole("textbox", { name: textos.caja.etiqueta });
const regla = (id: number, clase: Regla["clase"], texto: string): Regla => ({ id, proyecto: 1, clase, texto, creada: 0 });

async function abrir(datos: Parameters<typeof doble>[0], donde: string = textos.ajustes.corto) {
  const usuario = userEvent.setup();
  const { puente } = doble(datos);
  render(<App puente={puente} vista="hilo" />);
  await caja();
  await usuario.click(boton(donde));
  return { usuario, puente };
}

const avanzado = async (usuario: ReturnType<typeof userEvent.setup>) => usuario.click(await screen.findByRole("button", { name: new RegExp(`^${textos.ajustes.avanzado}`) }));
const libre = () => screen.findByRole<HTMLInputElement>("radio", { name: new RegExp(`^${t.modos.SinFreno.nombre}`) });

test("RF-21: los frenos se agregan y se quitan, y lo permitido se ve en la misma lista con su nombre", async () => {
  const { usuario, puente } = await abrir({ reglas: [regla(1, "Freno", "precios/"), regla(2, "Permiso", "./revisar.sh")] }, textos.ajustes.delProyecto);
  const fila = async (que: string) => (await screen.findByText(que)).closest("li")!.textContent;
  expect(await fila("precios/")).toContain(x.clases.Freno.es);
  expect(await fila("./revisar.sh")).toContain(x.clases.Permiso.es);
  await usuario.click(boton(t.verTodas(t.lista.length)));
  expect(screen.getByText("Leer contraseñas o llaves")).toBeTruthy();
  await usuario.click(boton(x.agregar));
  const nueva = within(screen.getByRole("region", { name: x.nueva }));
  puente.agregarFreno.mockRejectedValueOnce({ tipo: "YaEsta" });
  await usuario.type(nueva.getByRole("textbox", { name: x.clases.Freno.es }), "npm install{Enter}");
  expect((await nueva.findByRole("alert")).textContent).toBe(t.errores.YaEsta);
  await usuario.click(nueva.getByRole("button", { name: x.agregar }));
  // Con tres, el resto se ve aparte.
  await usuario.click(await screen.findByRole("button", { name: x.verTodas }));
  expect(screen.getByText("npm install")).toBeTruthy();
  await usuario.click(boton(x.quitar("./revisar.sh")));
  expect(puente.quitarRegla).toHaveBeenCalledWith(2);
  expect(screen.queryByText("./revisar.sh")).toBeNull();
});

test("RF-21: solo se ofrece recordar lo que se puede recordar", async () => {
  const usuario = userEvent.setup();
  const pendientes = [solicitud("git push", 1, 7), { ...solicitud("./revisar.sh", 1, 8), recordable: true }];
  const { puente } = doble({ pendientes });
  render(<App puente={puente} vista="hilo" />);
  await caja();
  await screen.findByText("git push");
  await usuario.click(boton(textos.permiso.siempreMas));
  const siempre = screen.getAllByRole("menuitem", { name: new RegExp(`^${textos.permiso.siempre.Ejecutar.nombre}`) });
  expect(siempre).toHaveLength(1);
  await usuario.click(siempre[0]!);
  expect(puente.permitirSiempre).toHaveBeenCalledWith(8);
  expect(puente.resolverPermiso).not.toHaveBeenCalled();
});

test("RF-29: Acceso completo pide confirmación, se enciende por proyecto y se apaga de un toque", async () => {
  const { usuario, puente } = await abrir({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")] }, textos.ajustes.delProyecto);
  await usuario.click(await libre());
  expect(puente.cambiarReglas).not.toHaveBeenCalled();
  await usuario.click(boton(t.libreNo));
  expect(screen.queryByRole("alertdialog")).toBeNull();
  await usuario.click(await libre());
  await usuario.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: t.libreSi }));
  expect(puente.cambiarReglas).toHaveBeenLastCalledWith(1, { ...proyecto(1, "").reglas, modo: "SinFreno" });
  expect((await libre()).checked).toBe(true);

  await usuario.click(boton(/^Dos/));
  await usuario.click(boton(textos.ajustes.delProyecto));
  expect((await libre()).checked).toBe(false);
  await usuario.click(boton(/^Uno/));
  await usuario.click(boton(textos.ajustes.delProyecto));
  await usuario.click(await screen.findByRole("radio", { name: new RegExp(`^${t.modos.Auto.nombre}`) }));
  expect(puente.cambiarReglas).toHaveBeenLastCalledWith(1, { ...proyecto(1, "").reglas, modo: "Auto" });
});

test("RF-29: el menú de modo no trae Acceso completo si no se encendió", async () => {
  const usuario = userEvent.setup();
  const motores = [{ ia: "Claude" as const, version: "1", problema: null, modelos: [], modos: ["Plan" as const, "Auto" as const, "SinFreno" as const] }];
  const con = (modo: "Auto" | "SinFreno") => ({ ...proyecto(1, "Uno"), reglas: { ...proyecto(1, "").reglas, modo } });
  for (const [modo, esperado] of [["Auto", ["Plan", "Auto"]], ["SinFreno", ["Plan", "Auto", "Acceso completo"]]] as const) {
    const { unmount } = render(<App puente={doble({ motores, proyectos: [con(modo)] }).puente} vista="hilo" />);
    await usuario.click(await screen.findByRole("button", { name: new RegExp(`^${textos.menus.modo}`) }));
    expect(screen.getAllByRole("menuitemradio").map((o) => o.querySelector(".menu-texto")!.firstChild!.textContent)).toEqual(esperado);
    unmount();
  }
});

test("RF-32: se elige cuántos hilos trabajan a la vez sin tocar los colores", async () => {
  const { usuario, puente } = await abrir({ ajustes: { apariencia: "Clara", fondo: "Sierra", hora: null, vidrio: "Translucido", vidrio_solo: true, hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 } });
  await avanzado(usuario);
  const carga = within(await screen.findByRole("navigation", { name: textos.ajustes.carga }));
  expect(carga.getByRole("button", { current: "page" }).textContent).toBe(textos.ajustes.cargas.normal);
  await usuario.click(carga.getByRole("button", { name: textos.ajustes.cargas.mucho }));
  expect(puente.cambiarAjustes).toHaveBeenCalledWith({ apariencia: "Clara", fondo: "Sierra", hora: null, vidrio: "Translucido", vidrio_solo: true, hilos_a_la_vez: 6, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 2 });
});

test("RF-29: los colores se guardan y, si falla, vuelven a como estaban", async () => {
  const { usuario, puente } = await abrir({ ajustes: { apariencia: "Clara", fondo: "Sierra", hora: null, vidrio: "Translucido", vidrio_solo: true, hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 } });
  expect((await screen.findByRole("button", { name: "Claro" })).getAttribute("aria-current")).toBe("page");
  await usuario.click(boton("Oscuro"));
  expect(puente.cambiarAjustes).toHaveBeenCalledWith({ apariencia: "Oscura", fondo: "Sierra", hora: null, vidrio: "Translucido", vidrio_solo: true, hilos_a_la_vez: 3, ayudantes: true, github: true, vista: true, comparar: true, pipelines: true, capacidades: true, terminal: true, agenda: true, navegador: true, escritorio: false, buscar_versiones: true, avisar: true, segundo_plano: true, contar_cada_hilo: true, pesados_a_la_vez: 1 });
  puente.cambiarAjustes.mockRejectedValueOnce("sin disco");
  await usuario.click(boton("Como el equipo"));
  expect(await screen.findByRole("alert")).toBeTruthy();
  expect(boton("Oscuro").getAttribute("aria-current")).toBe("page");
});

test("RF-83: volver a un respaldo se pregunta antes, y uno viejo se avisa", async () => {
  const viejo = { nombre: "1-diario.sqlite", cuando: Date.now() - 4 * 86_400_000, clase: "Diario" as const, tamano: 4_200_000 };
  const { usuario, puente } = await abrir({ respaldos: [viejo] });
  const r = textos.respaldos;
  await usuario.click(boton(textos.ajustes.partes.datos));
  expect(await screen.findByText(r.viejo)).toBeTruthy();
  await usuario.click(boton(new RegExp(`^${r.volver}`)));
  expect(puente.volverARespaldo).not.toHaveBeenCalled();
  await usuario.click(boton(r.no));
  await usuario.click(boton(new RegExp(`^${r.volver}`)));
  puente.volverARespaldo.mockRejectedValueOnce({ tipo: "Ocupada" });
  await usuario.click(boton(r.si));
  expect(puente.volverARespaldo).toHaveBeenCalledWith("1-diario.sqlite");
  expect((await screen.findByRole("alert")).textContent).toBe(textos.errores.Ocupada);
  await delMenu(r.borrar, new RegExp(`^${textos.menus.mas}:`));
  expect(puente.borrarRespaldo).not.toHaveBeenCalled();
  await usuario.click(boton(r.borrarSi));
  expect(puente.borrarRespaldo).toHaveBeenCalledWith("1-diario.sqlite");
  await usuario.click(boton(r.ahora));
  expect(puente.respaldar).toHaveBeenCalled();
});

test("RF-21: rf_21_un_programa_se_permite_en_un_hilo_solo_si_se_ofrece", async () => {
  const e = textos.permiso.enHilo;
  const { usuario, puente } = await abrir({ pendientes: [{ ...solicitud("npx tsc -p app", 1, 7), programas: ["npx tsc"] }] });
  await usuario.click(boton(new RegExp(`^${textos.inicio.titulo}`)));
  await delMenu(e.nombre("«npx tsc»"), textos.permiso.siempreMas);
  expect(puente.permitirProgramas).toHaveBeenCalledWith(7);
});

test("RF-95: sin aislamiento, Acceso completo lo avisa", async () => {
  const usuario = userEvent.setup();
  for (const nivel of ["Protegido", "Abierto"] as const) {
    const { unmount } = render(<App puente={doble({ proteccion: proteccion({ nivel }) }).puente} vista="proyecto" />);
    await screen.findByRole("heading", { level: 1, name: nivel === "Abierto" ? textos.aislamiento.sinBloqueo : textos.aislamiento.niveles.Protegido.nombre });
    await usuario.click(await libre());
    expect(!!screen.queryByText(t.libreAbierto)).toBe(nivel === "Abierto");
    unmount();
  }
});

test("RF-112, RF-115 y RF-116: seguir junto al reloj, los turnos y que cuente cada hilo se guardan", async () => {
  const { usuario, puente } = await abrir({});
  await usuario.click(await screen.findByRole("switch", { name: textos.ajustes.segundoPlano }));
  expect(puente.cambiarAjustes).toHaveBeenLastCalledWith(expect.objectContaining({ segundo_plano: false }));
  await avanzado(usuario);
  await usuario.click(await screen.findByRole("switch", { name: textos.ajustes.contar }));
  expect(puente.cambiarAjustes).toHaveBeenLastCalledWith(expect.objectContaining({ segundo_plano: false, contar_cada_hilo: false }));
  await usuario.click(boton(textos.ajustes.cargas.mucho));
  expect(puente.cambiarAjustes).toHaveBeenLastCalledWith(expect.objectContaining({ hilos_a_la_vez: 6, pesados_a_la_vez: 2 }));
});

test("RF-137: rf_137_lo_que_ya_tenia_se_conserva_aunque_no_sea_una_de_las_medidas", async () => {
  const todo = doble({});
  const suyos = { ...(await todo.puente.ajustes()), hilos_a_la_vez: 4, pesados_a_la_vez: 0 };
  const { usuario, puente } = await abrir({ ajustes: suyos });
  await avanzado(usuario);
  const a = textos.ajustes;
  const carga = within(await screen.findByRole("navigation", { name: a.carga }));
  expect(carga.queryByRole("button", { current: "page" })).toBeNull();
  expect(screen.getByText(a.cargaPropia(4, 0))).toBeTruthy();
  // Cambiar otra cosa no lo toca.
  await usuario.click(boton(a.vidrios.Denso));
  expect(puente.cambiarAjustes).toHaveBeenLastCalledWith(expect.objectContaining({ vidrio: "Denso", hilos_a_la_vez: 4, pesados_a_la_vez: 0 }));
});

test("RF-137: rf_137_el_fondo_se_elige_y_la_hora_se_puede_fijar", async () => {
  const { usuario, puente } = await abrir({});
  const a = textos.ajustes;
  await usuario.click(await screen.findByRole("radio", { name: a.fondos.Tierra }));
  expect(puente.cambiarAjustes).toHaveBeenLastCalledWith(expect.objectContaining({ fondo: "Tierra" }));
  await usuario.click(screen.getByRole("switch", { name: a.sigueHora }));
  expect(puente.cambiarAjustes).toHaveBeenLastCalledWith(expect.objectContaining({ hora: expect.stringMatching(/Amanecer|Dia|Atardecer|Noche/) }));
  expect(await screen.findByText(a.horaFija)).toBeTruthy();
  await usuario.click(screen.getByRole("radio", { name: a.fondos.Ninguno }));
  expect(await screen.findByText(a.sinImagen)).toBeTruthy();
  expect(screen.queryByRole("switch", { name: a.sigueHora })).toBeNull();
});

test("RF-134: rf_134_hay_ajustes_generales_y_otros_por_proyecto", async () => {
  const { usuario } = await abrir({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")], reglas: [regla(1, "Freno", "precios/")] });
  const a = textos.ajustes;
  const partes = (cual: string) => within(screen.getByRole("navigation", { name: cual })).getAllByRole("button").map((b) => b.textContent);
  // Lo de un proyecto no se mezcla con lo de toda la app.
  expect(partes(a.etiqueta)).toEqual(Object.values(a.partes));
  await usuario.click(boton(/^Uno/));
  await usuario.click(boton(a.delProyecto));
  expect(await screen.findByText(a.partesProyecto.sobre("Uno"))).toBeTruthy();
  expect(partes(a.partesProyecto.etiqueta)).toEqual([a.partesProyecto.permisos, a.partesProyecto.conectores]);
  expect(await screen.findByText("precios/")).toBeTruthy();
  expect(screen.getByRole("radiogroup", { name: textos.aislamiento.hasta })).toBeTruthy();
});

test("RF-135: rf_135_pulsar_un_proyecto_siempre_lo_abre", async () => {
  const { usuario } = await abrir({ proyectos: [proyecto(1, "Uno"), proyecto(2, "Dos")] });
  const abierto = async (nombre: string) => {
    await screen.findByPlaceholderText(textos.caja.pedirEn(nombre));
    return true;
  };
  // Desde los ajustes generales, también el que ya estaba elegido.
  await usuario.click(boton(/^Uno/));
  expect(await abierto("Uno")).toBeTruthy();
  expect(await caja()).toBeTruthy();
  for (const donde of [textos.ajustes.corto, new RegExp(`^${textos.motores.tusIas}`), textos.ajustes.delProyecto]) {
    for (const nombre of ["Dos", "Uno"]) {
      await usuario.click(boton(donde));
      await usuario.click(boton(new RegExp(`^${nombre}`)));
      expect(await abierto(nombre)).toBeTruthy();
      expect(await caja()).toBeTruthy();
    }
  }
});

test("RF-137: rf_137_si_desplazarse_va_lento_el_vidrio_se_apaga_solo", async () => {
  let ahora = 0;
  const cuadros: FrameRequestCallback[] = [];
  vi.stubGlobal("requestAnimationFrame", (f: FrameRequestCallback) => cuadros.push(f));
  const desplazar = (veces: number, tarda: number) => {
    for (let i = 0; i < veces; i++) {
      document.body.dispatchEvent(new Event("scroll"));
      cuadros.shift()!(ahora);
      ahora += tarda;
      cuadros.shift()!(ahora);
      ahora += 300;
    }
  };
  const { rerender } = render(<Fondo fondo="Sierra" hora="Dia" vidrio="Translucido" vidrio_solo />);
  const vidrio = () => document.documentElement.dataset.vidrio;
  act(() => desplazar(70, 16));
  expect(vidrio()).toBe("Translucido");
  // Un tirón solo no cuenta: hace falta que se repita.
  act(() => desplazar(30, 60));
  act(() => desplazar(30, 16));
  expect(vidrio()).toBe("Translucido");
  act(() => desplazar(62, 60));
  expect(vidrio()).toBe("Apagado");
  // Quien pidió que no se apague solo lo conserva.
  rerender(<Fondo fondo="Sierra" hora="Dia" vidrio="Translucido" vidrio_solo={false} />);
  expect(vidrio()).toBe("Translucido");
  vi.unstubAllGlobals();
});
