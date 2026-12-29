import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { Aislamiento, Escudo } from "../modulos/aislamiento/Aislamiento";
import { App } from "../App";
import { textos } from "../textos/es";
import { doble, motor, proteccion, proyecto } from "./doble";

const abrir = (datos: Parameters<typeof doble>[0] = {}) => {
  const { puente } = doble(datos);
  const alCambiar = vi.fn();
  render(<Aislamiento puente={puente} proyecto={proyecto(1, "Tienda")} alCambiar={alCambiar} />);
  return { puente, alCambiar, persona: userEvent.setup() };
};

test("rf_91 la persona elige cuánto alcanzan las IAs", async () => {
  const { puente, alCambiar, persona } = abrir();
  expect(await screen.findByRole("radio", { name: /^Protegido/ })).toHaveProperty("checked", true);
  await persona.click(screen.getByRole("radio", { name: /^Solo mirar/ }));
  expect(puente.cambiarAislamiento).toHaveBeenCalledWith(1, { ...proteccion().restricciones, nivel: "SoloMirar" });
  expect(await screen.findByRole("radio", { name: /^Solo mirar/ })).toHaveProperty("checked", true);
  expect(alCambiar).toHaveBeenCalledWith(expect.objectContaining({ nivel: "SoloMirar" }));
  // Ahí los permisos de más no cuentan: no se ofrecen.
  expect(screen.queryByLabelText("Carpetas donde puede escribir")).toBeNull();
});

test("rf_90 donde el sistema no puede bloquear, lo dice y no lo ofrece", async () => {
  abrir({ proteccion: proteccion({ nivel: "Abierto", soporte: { tipo: "No", dato: "falta instalar bubblewrap" } }) });
  expect(await screen.findByText(/Aquí no hay un bloqueo real: falta instalar bubblewrap/)).toBeTruthy();
  for (const modo of [/^Solo mirar/, /^Cerrado/, /^Protegido/]) expect(screen.getByRole("radio", { name: modo })).toHaveProperty("disabled", true);
  expect(screen.queryByText(/Bloqueo real/)).toBeNull();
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
  expect(filas.map((f) => f.querySelector("strong")?.textContent)).toEqual(["Bloqueado", "No se bloqueó", "Permitido en este modo"]);
});

test("rf_91 se agrega y se quita lo que sí alcanza, y un error no cambia nada", async () => {
  const { puente, persona } = abrir({ proteccion: proteccion({ restricciones: { ...proteccion().restricciones, leer: ["/marca"] } }) });
  puente.cambiarAislamiento.mockRejectedValueOnce({ tipo: "RutaInvalida", dato: "/casa/.aws es donde otros programas guardan tus claves" });
  await persona.type(await screen.findByLabelText("Carpetas que puede leer"), "/casa/.aws");
  await persona.click(screen.getByRole("button", { name: "Agregar a: Carpetas que puede leer" }));
  expect((await screen.findByRole("alert")).textContent).toContain("guardan tus claves");
  expect(screen.getByText("/marca")).toBeTruthy();
  await persona.click(screen.getByRole("button", { name: "Quitar /marca" }));
  expect(puente.cambiarAislamiento).toHaveBeenLastCalledWith(1, expect.objectContaining({ leer: [] }));
});

test("rf_90 un archivo con claves se ve vacío hasta que la persona lo deja ver", async () => {
  const { puente, persona } = abrir({ tapados: [".env"] });
  await persona.click(await screen.findByRole("switch", { name: "Dejar ver .env" }));
  expect(puente.cambiarAislamiento).toHaveBeenCalledWith(1, expect.objectContaining({ a_la_vista: [".env"] }));
});

test("rf_90 prepara el conector de AWS con las claves que la persona eligió, y apagado", async () => {
  const { puente, persona } = abrir();
  puente.elegirCarpeta.mockResolvedValue("/casa/solo-lectura");
  await persona.click(await screen.findByRole("button", { name: "Elegir la carpeta de las claves" }));
  await persona.click(screen.getByRole("button", { name: "Crear el conector" }));
  expect(puente.contenedorDeAws).toHaveBeenCalledWith("us-east-1");
  expect(puente.crearConector).toHaveBeenCalledWith(1, expect.objectContaining({ programa: "docker", argumentos: ["run", "imagen"], variables: [] }), ["Claude"]);
  expect(puente.encenderConector).not.toHaveBeenCalled();
});

const conDos = () => {
  localStorage.clear();
  const suyo = proyecto(1, "Tienda");
  return { proyectos: [{ ...suyo, reglas: { ...suyo.reglas, ias: ["Antigravity" as const] } }], motores: [motor({ ia: "Antigravity" })] };
};
const PORQUE = "en Windows solo trabaja en los proyectos que están en Abierto";

test("rf_99 donde Antigravity no puede trabajar se dice por qué y no se ofrece", async () => {
  const { puente } = doble({ ...conDos(), proteccion: proteccion({ sin_ellas: [["Antigravity", PORQUE]], no_abren: [["Antigravity", PORQUE]] }) });
  render(<App puente={puente} />);
  expect(await screen.findByText(new RegExp(textos.hilo.aquiNo("Antigravity", PORQUE)))).toBeTruthy();
  expect(screen.queryByRole("textbox")).toBeNull();
});

test("rf_99 en Abierto avisa una sola vez que Windows no la encierra", async () => {
  const datos = { ...conDos(), proteccion: proteccion({ nivel: "Abierto", sin_ellas: [["Antigravity", PORQUE]] }) };
  const { unmount } = render(<App puente={doble(datos).puente} />);
  expect(await screen.findByText(textos.motores.suelta)).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: textos.motores.sueltaEntendido }));
  expect(screen.queryByText(textos.motores.suelta)).toBeNull();
  unmount();
  render(<App puente={doble(datos).puente} />);
  expect(await screen.findByRole("button", { name: "Sin bloqueo" })).toBeTruthy();
  expect(screen.queryByText(textos.motores.suelta)).toBeNull();
});

test("rf_90 el escudo no dice protegido si no lo está", () => {
  const { rerender } = render(<Escudo proteccion={proteccion()} alAbrir={() => {}} />);
  expect(screen.getByRole("button").textContent).toBe("Protegido");
  rerender(<Escudo proteccion={proteccion({ sin_ellas: [["Codex", "x"]] })} alAbrir={() => {}} />);
  expect(screen.getByRole("button").textContent).toBe("Protegido, menos Codex");
  rerender(<Escudo proteccion={proteccion({ sin_ellas: [["Codex", "x"]], no_abren: [["Codex", "x"]] })} alAbrir={() => {}} />);
  expect(screen.getByRole("button").textContent).toBe("Protegido");
  rerender(<Escudo proteccion={proteccion({ nivel: "Abierto" })} alAbrir={() => {}} />);
  expect(screen.getByRole("button").textContent).toBe("Sin bloqueo");
});
