import { expect, test, vi } from "vitest";

const orden: string[] = [];
let lista: () => void = () => {};
vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true, invoke: async (comando: string) => void orden.push(comando) }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: () => new Promise((listo) => (lista = () => (orden.push("escucha"), listo(() => {})))),
}));

test("nada se pide a la app antes de estar escuchando sus avisos", async () => {
  const { puenteDelEntorno } = await import("../puente");
  const puente = puenteDelEntorno(null);
  puente.escuchar(() => {});
  const pedido = puente.proyectos();
  await new Promise((r) => setTimeout(r));
  expect(orden).toEqual([]);
  lista();
  await pedido;
  expect(orden).toEqual(["escucha", "proyectos"]);
});
