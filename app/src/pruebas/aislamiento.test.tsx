import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { Escudo } from "../modulos/aislamiento/Aislamiento";
import { App } from "../App";
import { textos } from "../textos/es";
import { doble, motor, proteccion, proyecto } from "./doble";
import { delMenu } from "./manos";

const abrir = (datos: Parameters<typeof doble>[0] = {}) => {
  const { puente } = doble({ proyectos: [proyecto(1, "Tienda")], ...datos });
  render(<App puente={puente} vista="proyecto" />);
  return { puente, persona: userEvent.setup() };
};
const x = textos.excepciones;
/** Agrega una de las que se escriben. */
const agregar = async (persona: ReturnType<typeof userEvent.setup>, clase: keyof typeof x.clases, valor: string) => {
  await persona.click(await screen.findByRole("button", { name: x.agregar }));
  await delMenu(x.clases[clase].es, new RegExp(`^${x.clase}`));
  const nueva = within(screen.getByRole("region", { name: x.nueva }));
  await persona.type(nueva.getByRole("textbox", { name: x.clases[clase].es }), valor);
  await persona.click(nueva.getByRole("button", { name: x.agregar }));
};

test("rf_91 la persona elige cuánto alcanzan las IAs", async () => {
  const { puente, persona } = abrir();
  expect(await screen.findByRole("radio", { name: /^Protegido/ })).toHaveProperty("checked", true);
  await persona.click(screen.getByRole("radio", { name: /^Solo mirar/ }));
  expect(puente.cambiarAislamiento).toHaveBeenCalledWith(1, { ...proteccion().restricciones, nivel: "SoloMirar" });
  expect(await screen.findByRole("radio", { name: /^Solo mirar/ })).toHaveProperty("checked", true);
  expect(await screen.findByRole("heading", { level: 1, name: "Solo mirar" })).toBeTruthy();
});

test("rf_90 donde el sistema no puede bloquear, lo dice y no lo ofrece", async () => {
  abrir({ proteccion: proteccion({ nivel: "Abierto", soporte: { tipo: "No", dato: "falta instalar bubblewrap" } }) });
  expect(await screen.findByText(/Aquí no hay un bloqueo real: falta instalar bubblewrap/)).toBeTruthy();
  for (const modo of [/^Solo mirar/, /^Cerrado/, /^Protegido/]) expect(screen.getByRole("radio", { name: modo })).toHaveProperty("disabled", true);
  expect(screen.getByRole("heading", { level: 1, name: "Sin bloqueo" })).toBeTruthy();
});

test("rf_90 comprobar enseña lo que se bloqueó y lo que no", async () => {
  const { puente, persona } = abrir();
  puente.comprobarAislamiento.mockResolvedValue([
    { que: "LeerClave", bloqueado: true, debia: true, detalle: "" },
    { que: "HablarConDocker", bloqueado: false, debia: true, detalle: "entró por /var/run/docker.sock" },
    { que: "EscribirEnElProyecto", bloqueado: false, debia: false, detalle: "lo escribió" },
  ]);
  await persona.click(await screen.findByRole("button", { name: "Comprobar ahora" }));
  const filas = within(await screen.findByRole("list", { name: "Resultado de la comprobación" })).getAllByRole("listitem");
  expect(filas.map((f) => f.querySelector(".renglon > small")?.textContent)).toEqual(["Bloqueado", "No se bloqueó", "Permitido en este modo"]);
});

test("rf_91 se agrega y se quita lo que sí alcanza, y un error no cambia nada", async () => {
  const { puente, persona } = abrir({ proteccion: proteccion({ restricciones: { ...proteccion().restricciones, leer: ["/marca"] } }) });
  puente.cambiarAislamiento.mockRejectedValueOnce({ tipo: "RutaInvalida", dato: "/casa/.aws es donde otros programas guardan tus claves" });
  await agregar(persona, "Leer", "/casa/.aws");
  expect((await screen.findByRole("alert")).textContent).toContain("guardan tus claves");
  expect(screen.getByText("/marca")).toBeTruthy();
  await persona.click(screen.getByRole("button", { name: "Quitar /marca" }));
  expect(puente.cambiarAislamiento).toHaveBeenLastCalledWith(1, expect.objectContaining({ leer: [] }));
});

test("rf_90 un archivo con claves se ve vacío hasta que la persona lo deja ver", async () => {
  const { puente, persona } = abrir({ tapados: [".env"] });
  await persona.click(await screen.findByRole("button", { name: x.agregar }));
  await delMenu(x.clases.ConClaves.es, new RegExp(`^${x.clase}`));
  const nueva = within(screen.getByRole("region", { name: x.nueva }));
  const poner = nueva.getByRole<HTMLButtonElement>("button", { name: x.agregar });
  expect(poner.disabled).toBe(true);
  await delMenu(".env", new RegExp(`^${x.clases.ConClaves.es}`));
  await persona.click(poner);
  expect(puente.cambiarAislamiento).toHaveBeenCalledWith(1, expect.objectContaining({ a_la_vista: [".env"] }));
});

test("rf_90 prepara el conector de AWS con las claves que la persona eligió, y apagado", async () => {
  const { puente, persona } = abrir();
  puente.elegirCarpeta.mockResolvedValue("/casa/solo-lectura");
  await delMenu(textos.aislamiento.aws.titulo);
  await persona.click(await screen.findByRole("button", { name: "Elegir la carpeta de las claves" }));
  await persona.click(screen.getByRole("button", { name: "Crear el conector" }));
  expect(puente.contenedorDeAws).toHaveBeenCalledWith("us-east-1");
  expect(puente.crearConector).toHaveBeenCalledWith(1, expect.objectContaining({ programa: "docker", argumentos: ["run", "imagen"], variables: [] }), ["Claude"]);
  expect(puente.encenderConector).not.toHaveBeenCalled();
});

const conDos = (ia: "Antigravity" | "Copilot" = "Antigravity") => {
  localStorage.clear();
  const suyo = proyecto(1, "Tienda");
  return { proyectos: [{ ...suyo, reglas: { ...suyo.reglas, ias: [ia] } }], motores: [motor({ ia })] };
};
const PORQUE = "en Windows solo trabaja en los proyectos que están en Abierto, porque el aislamiento no deja alcanzar su sesión";
const SUELTAS = [["Antigravity"], ["Copilot"]] as const;

test.each(SUELTAS)("rf_97 rf_99 donde %s no puede trabajar se dice por qué y no se ofrece", async (ia) => {
  const { puente } = doble({ ...conDos(ia), proteccion: proteccion({ sin_ellas: [[ia, PORQUE]], no_abren: [[ia, PORQUE]] }) });
  render(<App puente={puente} vista="hilo" />);
  expect(await screen.findByText(new RegExp(textos.hilo.aquiNo(ia, PORQUE)))).toBeTruthy();
  expect(screen.queryByRole("textbox")).toBeNull();
});

test.each(SUELTAS)("rf_97 rf_99 en Abierto avisa una sola vez que Windows no encierra a %s", async (ia) => {
  const datos = { ...conDos(ia), proteccion: proteccion({ nivel: "Abierto", sin_ellas: [[ia, PORQUE]] }) };
  const { unmount } = render(<App puente={doble(datos).puente} vista="hilo" />);
  expect(await screen.findByText(textos.motores.suelta(ia))).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: textos.motores.sueltaEntendido }));
  expect(screen.queryByText(textos.motores.suelta(ia))).toBeNull();
  unmount();
  render(<App puente={doble(datos).puente} vista="hilo" />);
  expect(await screen.findByRole("button", { name: "Sin bloqueo" })).toBeTruthy();
  expect(screen.queryByText(textos.motores.suelta(ia))).toBeNull();
});

test("rf_97 en Linux sin bloqueo no dice que Copilot está en Windows", async () => {
  const datos = { ...conDos("Copilot"), proteccion: proteccion({ nivel: "Abierto", soporte: { tipo: "No", dato: "falta instalar bubblewrap" }, sin_ellas: [["Copilot", "falta instalar bubblewrap"]] }) };
  render(<App puente={doble(datos).puente} vista="hilo" />);
  expect(await screen.findByRole("textbox")).toBeTruthy();
  expect(screen.queryByText(textos.motores.suelta("Copilot"))).toBeNull();
});

test("rf_90 se avisa junto a la caja solo si algo trabaja sin bloqueo", () => {
  const { rerender } = render(<Escudo proteccion={proteccion()} alAbrir={() => {}} />);
  expect(screen.queryByRole("button")).toBeNull();
  rerender(<Escudo proteccion={proteccion({ sin_ellas: [["Codex", "x"]] })} alAbrir={() => {}} />);
  expect(screen.getByRole("button").textContent).toBe(" Codex, sin bloqueo");
  rerender(<Escudo proteccion={proteccion({ sin_ellas: [["Codex", "x"]], no_abren: [["Codex", "x"]] })} alAbrir={() => {}} />);
  expect(screen.queryByRole("button")).toBeNull();
  rerender(<Escudo proteccion={proteccion({ nivel: "Abierto" })} alAbrir={() => {}} />);
  expect(screen.getByRole("button").textContent).toBe(" Sin bloqueo");
});
