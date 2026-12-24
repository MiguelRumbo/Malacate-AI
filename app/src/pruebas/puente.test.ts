import { afterEach, expect, test, vi } from "vitest";
import type { Aviso } from "../contratos";
import { crearPuenteSimulado } from "../puente";

afterEach(() => vi.useRealTimers());

const envio = { texto: "hola", modelo: null, esfuerzo: null, modo: "Auto" } as const;

test("el puente simulado responde, avisa y detiene", async () => {
  vi.useFakeTimers();
  const puente = crearPuenteSimulado();
  const avisos: Aviso[] = [];
  const dejar = puente.escuchar((aviso) => avisos.push(aviso));
  const [proyecto] = await puente.proyectos();
  const hilo = await puente.hiloPrincipal(proyecto!.id);

  await puente.enviar(hilo.id, envio);
  await puente.enviar(hilo.id, { ...envio, texto: "otra" });
  expect(await puente.cola(hilo.id)).toHaveLength(1);
  await vi.runAllTimersAsync();
  expect(await puente.cola(hilo.id)).toHaveLength(0);
  const historia = await puente.historia(hilo.id, null, 200);
  expect(historia.at(-1)?.contenido.tipo).toBe("Fin");
  expect(await puente.historia(hilo.id, historia.at(-1)!.numero, 1)).toEqual([historia.at(-2)]);
  expect(avisos.map((a) => a.tipo)).toContain("HiloEvento");

  await puente.enviar(hilo.id, envio);
  await puente.detener(hilo.id);
  await vi.runAllTimersAsync();
  expect(avisos.at(-1)).toEqual({ tipo: "HiloEstado", dato: { hilo: hilo.id, estado: { tipo: "Interrumpido", dato: { tipo: "Detenido" } } } });

  dejar();
  const antes = avisos.length;
  await puente.continuar(hilo.id);
  await vi.runAllTimersAsync();
  expect(avisos).toHaveLength(antes);
});

test("un permiso se resuelve una sola vez", async () => {
  const puente = crearPuenteSimulado();
  const [solicitud] = await puente.permisosPendientes();
  await puente.resolverPermiso(solicitud!.id, false);
  expect(await puente.permisosPendientes()).toEqual([]);
  await expect(puente.resolverPermiso(solicitud!.id, true)).rejects.toEqual({ tipo: "YaResuelta" });
});
