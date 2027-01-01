import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { App } from "../App";
import type { Conexion, Contenedor, EstadoExtension, Filas } from "../contratos";
import { cifradoUsual, mirar } from "../modulos/bases/palabras";
import { textos } from "../textos/es";
import { doble, proyecto } from "./doble";

const { extensiones: t, docker: d, bases: b, prestar, permiso } = textos;
const boton = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });

async function verHerramientas(usuario: ReturnType<typeof userEvent.setup>) {
  await usuario.click(await screen.findByRole("button", { name: textos.ajustes.corto }));
  await usuario.click(await screen.findByRole("button", { name: textos.ajustes.partes.herramientas }));
}

function preparar(...encendidas: EstadoExtension["cual"][]) {
  const usuario = userEvent.setup();
  const todo = doble({ proyectos: [proyecto(1, "Uno")] });
  let lista: EstadoExtension[] = (["Docker", "Bases"] as const).map((cual) => ({ cual, encendida: encendidas.includes(cual) }));
  todo.puente.extensiones.mockImplementation(async () => lista);
  todo.puente.ponerExtension.mockImplementation(async (cual, encendida) => void (lista = lista.map((e) => (e.cual === cual ? { cual, encendida } : e))));
  return { usuario, ...todo };
}

const web: Contenedor = { id: "a1b2c3d4e5f6", nombre: "tienda-web-1", imagen: "nginx:1.29", marcha: "Corriendo", detalle: "Up 2 minutes", puertos: "127.0.0.1:8080->80/tcp", grupo: "tienda", ia: "Nada" };
const suelto: Contenedor = { ...web, id: "ffffffffffff", nombre: "viejo", marcha: "Detenido", puertos: "", grupo: null };

async function abrirDocker() {
  const todo = preparar("Docker");
  todo.puente.dockerContenedores.mockResolvedValue([suelto, web]);
  todo.puente.dockerMedidas.mockResolvedValue([{ id: web.id, cpu: "0.35%", memoria: "48MiB / 15.6GiB" }]);
  todo.puente.dockerRegistros.mockResolvedValue("listo\u{202E}");
  render(<App puente={todo.puente} vista="hilo" />);
  await todo.usuario.click(await screen.findByRole("button", { name: t.nombres.Docker }));
  return todo;
}

const conexion = (con: Partial<Conexion> = {}, solo_lectura = false): Conexion => ({
  id: 7,
  ficha: { nombre: "Tienda", donde: { tipo: "Servidor", dato: { clase: "Postgres", servidor: "localhost", puerto: 5432, base: "tienda", usuario: "ana", cifrado: "Ninguno" } }, solo_lectura },
  ia: "Nada",
  abierta: true,
  ...con,
});
const filas = (con: Partial<Filas>): Filas => ({ columnas: [], filas: [], cortado: false, cambiadas: null, tardo: 3, ...con });

async function abrirBases(...conexiones: Conexion[]) {
  const todo = preparar("Bases");
  todo.puente.basesConexiones.mockResolvedValue(conexiones);
  render(<App puente={todo.puente} vista="hilo" />);
  await todo.usuario.click(await screen.findByRole("button", { name: t.nombres.Bases }));
  // Con una sola no hay lista: se ve esa.
  if (conexiones[0]) await screen.findByRole("heading", { level: 1, name: conexiones[0].ficha.nombre });
  return todo;
}

test("rf_92_vienen_apagadas_y_al_prender_una_aparece_en_la_barra", async () => {
  const { usuario, puente } = preparar();
  render(<App puente={puente} vista="hilo" />);
  await verHerramientas(usuario);
  expect(screen.queryByRole("button", { name: t.nombres.Docker })).toBeNull();
  const interruptor = await screen.findByRole("switch", { name: t.nombres.Docker });
  expect(interruptor.getAttribute("aria-checked")).toBe("false");
  await usuario.click(interruptor);
  expect(puente.ponerExtension).toHaveBeenCalledWith("Docker", true);
  await usuario.click(await screen.findByRole("button", { name: t.nombres.Docker }));
  expect(await screen.findByText(d.sinContenedores)).toBeTruthy();
  // Y al apagarla se va.
  await verHerramientas(usuario);
  await usuario.click(await screen.findByRole("switch", { name: t.nombres.Docker }));
  await screen.findByRole("switch", { name: t.nombres.Docker, checked: false });
  expect(screen.queryByRole("button", { name: t.nombres.Docker })).toBeNull();
});

test("rf_92_tambien_apaga_lo_que_ya_venia_con_malacate", async () => {
  const { usuario, puente } = preparar();
  render(<App puente={puente} vista="hilo" />);
  await verHerramientas(usuario);
  await usuario.click(await screen.findByRole("switch", { name: textos.ajustes.herramientas.nombres.pipelines }));
  expect(puente.cambiarAjustes).toHaveBeenCalledWith(expect.objectContaining({ pipelines: false, agenda: true }));
  // Viene apagado.
  expect((await screen.findByRole("switch", { name: textos.ajustes.herramientas.nombres.escritorio })).getAttribute("aria-checked")).toBe("false");
});

test("rf_93_se_ven_por_grupo_y_se_detiene_uno", async () => {
  const { usuario, puente } = await abrirDocker();
  const nombres = (await screen.findAllByRole("button", { name: /^(viejo|tienda-web-1)/ })).map((x) => x.textContent);
  expect(nombres).toEqual(["tienda-web-1nginx:1.29Corriendo", "viejonginx:1.29Detenido"]);
  await usuario.click(boton(/^tienda-web-1/));
  expect(await screen.findByText(new RegExp(d.usoDe("0.35%", "48MiB / 15.6GiB")))).toBeTruthy();
  // Lo que voltea el texto se ve escrito.
  expect((await screen.findByLabelText(d.vistas.registros)).textContent).toBe("listo\\u{202E}");
  await usuario.click(boton(d.ordenes.Detener));
  expect(puente.dockerMover).toHaveBeenCalledWith(web.id, "Detener");
});

test("rf_93_quitar_pregunta_antes", async () => {
  const { usuario, puente } = await abrirDocker();
  await usuario.click(await screen.findByRole("button", { name: /^viejo/ }));
  await usuario.click(boton(d.ordenes.Quitar));
  expect(puente.dockerMover).not.toHaveBeenCalled();
  puente.dockerMover.mockRejectedValueOnce({ tipo: "EnMarcha" });
  await usuario.click(boton(d.siQuitar));
  expect(puente.dockerMover).toHaveBeenCalledWith(suelto.id, "Quitar");
  expect((await screen.findByRole("alert")).textContent).toBe(d.errores.EnMarcha);
});

test("rf_93_ejecuta_un_comando_y_dice_como_acabo", async () => {
  const { usuario, puente } = await abrirDocker();
  await usuario.click(await screen.findByRole("button", { name: /^tienda-web-1/ }));
  await usuario.click(boton(d.vistas.ejecutar));
  puente.dockerCorrer.mockResolvedValueOnce({ codigo: 2, texto: "no such file" });
  await usuario.type(screen.getByRole("textbox", { name: d.orden }), "ls /nada{Enter}");
  expect(puente.dockerCorrer).toHaveBeenCalledWith(web.id, "ls /nada");
  expect((await screen.findByRole("status")).textContent).toBe(d.acabo(2));
  expect(screen.getByText("no such file")).toBeTruthy();
});

test("rf_93_prestarlo_a_una_ia_lo_decide_la_persona", async () => {
  const { usuario, puente } = await abrirDocker();
  await usuario.click(await screen.findByRole("button", { name: /^tienda-web-1/ }));
  const acceso = screen.getByRole("navigation", { name: prestar.titulo });
  expect(within(acceso).getByRole("button", { current: "page" }).textContent).toBe(prestar.opciones.Nada);
  await usuario.click(within(acceso).getByRole("button", { name: prestar.opciones.Leer }));
  expect(puente.dockerPrestar).toHaveBeenCalledWith(web.id, "Leer");
});

test("rf_93_sin_docker_dice_que_falta_y_se_puede_volver_a_intentar", async () => {
  const { usuario, puente } = preparar("Docker");
  puente.dockerEstado.mockResolvedValueOnce({ tipo: "SinPrograma" });
  render(<App puente={puente} vista="hilo" />);
  await usuario.click(await screen.findByRole("button", { name: t.nombres.Docker }));
  expect(await screen.findByText(d.sinPrograma)).toBeTruthy();
  expect(puente.dockerContenedores).not.toHaveBeenCalled();
  await usuario.click(boton(d.otraVez));
  expect(await screen.findByText(d.sinContenedores)).toBeTruthy();
});

test("rf_94_una_conexion_nueva_nace_solo_para_leer", async () => {
  const { usuario, puente } = await abrirBases();
  await usuario.click(boton(b.nueva));
  await usuario.type(screen.getByRole("textbox", { name: b.nombre }), "Tienda");
  await usuario.type(screen.getByRole("textbox", { name: b.usuario }), "ana");
  expect(screen.getByText(b.cifradoDetalle.Ninguno)).toBeTruthy();
  const servidor = screen.getByRole("textbox", { name: b.servidor });
  await usuario.clear(servidor);
  await usuario.type(servidor, "base.ejemplo.com");
  await usuario.click(boton(b.guardar));
  expect(puente.basesGuardar).toHaveBeenCalledWith(null, {
    nombre: "Tienda",
    donde: { tipo: "Servidor", dato: { clase: "Postgres", servidor: "base.ejemplo.com", puerto: 5432, base: "", usuario: "ana", cifrado: "Comprobado" } },
    solo_lectura: true,
  });
});

test("rf_94_la_contrasena_se_pide_al_conectar_y_no_se_queda_escrita", async () => {
  const { usuario, puente } = await abrirBases(conexion({ abierta: false }));
  const clave = await screen.findByLabelText<HTMLInputElement>(new RegExp(`^${b.clave}`));
  expect(clave.type).toBe("password");
  puente.basesAbrir.mockRejectedValueOnce({ tipo: "NoEntra", dato: "password authentication failed" });
  await usuario.type(clave, "secreta");
  await usuario.click(boton(b.conectar));
  expect(puente.basesAbrir).toHaveBeenCalledWith(7, "secreta");
  expect((await screen.findByRole("alert")).textContent).toBe(b.noEntra("password authentication failed"));
  expect(clave.value).toBe("");
});

test("rf_94_ejecuta_una_consulta_y_distingue_lo_vacio_de_null", async () => {
  const { usuario, puente } = await abrirBases(conexion());
  puente.basesConsultar.mockResolvedValueOnce(filas({ columnas: ["id", "nota"], filas: [["1", null], ["2", ""]], cortado: true }));
  await usuario.type(await screen.findByRole("textbox", { name: b.consulta }), "SELECT 1{Control>}{Enter}{/Control}");
  expect(puente.basesConsultar).toHaveBeenCalledWith(7, "SELECT 1", false);
  expect((await screen.findAllByRole("cell")).map((c) => c.textContent)).toEqual(["1", b.nulo, "2", ""]);
  expect(screen.getByText(b.cortado)).toBeTruthy();
});

test("rf_94_lo_que_cambia_datos_espera_un_si_a_la_vista", async () => {
  const { usuario, puente } = await abrirBases(conexion());
  const caja = await screen.findByRole("textbox", { name: b.consulta });
  puente.basesConsultar.mockRejectedValue({ tipo: "PideConfirmar" });
  await usuario.type(caja, "DELETE FROM pedidos");
  await usuario.click(boton(b.ejecutar));
  expect(await screen.findByText(b.pideTitulo("Tienda"))).toBeTruthy();
  // Si lo cambia, el sí ya no vale.
  await usuario.type(caja, " WHERE id = 1");
  expect(screen.queryByRole("button", { name: b.siEjecutar })).toBeNull();
  await usuario.click(boton(b.ejecutar));
  puente.basesConsultar.mockResolvedValueOnce(filas({ cambiadas: 1 }));
  await usuario.click(await screen.findByRole("button", { name: b.siEjecutar }));
  expect(puente.basesConsultar).toHaveBeenLastCalledWith(7, "DELETE FROM pedidos WHERE id = 1", true);
  expect(await screen.findByText(b.cambiadas(1))).toBeTruthy();
});

test("rf_94_ver_una_tabla_la_consulta_menos_en_dynamo", async () => {
  const { usuario, puente } = await abrirBases(conexion());
  puente.basesEstructura.mockResolvedValue([{ esquema: "public", nombre: "pedidos", vista: false, columnas: [{ nombre: "id", tipo: "bigint" }] }]);
  await usuario.click(boton(b.releer));
  await usuario.click(await screen.findByTitle(b.verFilas));
  expect(puente.basesConsultar).toHaveBeenCalledWith(7, 'SELECT * FROM "public"."pedidos" LIMIT 100', false);
  const rara = { esquema: "s", nombre: 'a"`b', vista: false, columnas: [] };
  expect(mirar("MySql", rara)).toBe('SELECT * FROM `s`.`a"``b` LIMIT 100');
  expect(mirar("Archivo", rara)).toBe('SELECT * FROM "a""`b" LIMIT 100');
  expect(mirar("Dynamo", rara)).toBe('SELECT * FROM "a""`b"');
  expect([cifradoUsual("Postgres", "localhost"), cifradoUsual("MySql", "127.0.0.1"), cifradoUsual("MySql", "localhost.ejemplo.com")]).toEqual(["Ninguno", "SinComprobar", "Comprobado"]);
});

test("rf_94_solo_para_leer_no_ofrece_prestar_con_cambios", async () => {
  await abrirBases(conexion({}, true));
  const acceso = await screen.findByRole("navigation", { name: prestar.titulo });
  expect(within(acceso).getAllByRole("button").map((x) => x.textContent)).toEqual([prestar.opciones.Nada, prestar.opciones.Leer]);
});

test("rf_94_el_permiso_dice_donde_y_que", async () => {
  const todo = preparar("Bases");
  todo.puente.permisosPendientes.mockResolvedValue([
    { id: 1, hilo: 1, ia: "Claude", accion: { tipo: "Extension", dato: { paso: "Cambiar", donde: "Tienda\nde prueba", que: "DELETE FROM pedidos" } }, motivo: "x", programas: [], recordable: false } as never,
  ]);
  render(<App puente={todo.puente} vista="hilo" />);
  expect(await screen.findByText(permiso.extension.Cambiar)).toBeTruthy();
  expect(screen.getByText(/DELETE FROM pedidos/).textContent).not.toContain("Tienda\nde");
});
