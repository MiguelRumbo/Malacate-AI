import { vi } from "vitest";
import type { Aviso, Contenido, Estado, Evento, Proyecto, Solicitud } from "../contratos";
import type { Motor, Puente } from "../puente";

export const proyecto = (id: number, nombre: string): Proyecto => ({
  id,
  nombre,
  carpeta: `/p/${nombre}`,
  reglas: { ias: ["Claude"], modo: "Auto" },
});

export const motor = (mas: Partial<Motor> = {}): Motor => ({
  ia: "Claude",
  version: "1",
  problema: null,
  modelos: [{ id: "opus", nombre: "Opus", esfuerzos: ["low", "xhigh", "raro"] }],
  modos: ["Plan", "Auto"],
  ...mas,
});

export const ev = (numero: number, contenido: Contenido, turno = 1): Evento => ({ numero, turno, cuando: numero, contenido });

export const texto = (numero: number, dato: string, turno = 1) => ev(numero, { tipo: "Texto", dato }, turno);

export const solicitud = (comando: string, hilo = 1, id = 7): Solicitud => ({
  id,
  hilo,
  accion: { tipo: "Ejecutar", dato: { comando, carpeta: null } },
  motivo: "Publicar siempre pregunta",
  creada: 0,
});

/** Puente doble: datos en memoria, cada método es un espía y `avisar` manda avisos. El hilo lleva el número de su proyecto. */
export function doble(datos: { proyectos?: Proyecto[]; motores?: Motor[]; eventos?: Evento[]; estado?: Estado; pendientes?: Solicitud[] } = {}) {
  const oyentes = new Set<(a: Aviso) => void>();
  const proyectos = datos.proyectos ?? [proyecto(1, "Uno")];
  const puente = {
    proyectos: vi.fn<Puente["proyectos"]>(async () => proyectos),
    elegirCarpeta: vi.fn<Puente["elegirCarpeta"]>(async () => "/casa/tienda"),
    registrarProyecto: vi.fn<Puente["registrarProyecto"]>(async (nombre) => proyecto(9, nombre)),
    motores: vi.fn<Puente["motores"]>(async () => datos.motores ?? [motor()]),
    hiloPrincipal: vi.fn<Puente["hiloPrincipal"]>(async (id) => ({ id, proyecto: id, estado: datos.estado ?? { tipo: "Listo" } })),
    historia: vi.fn<Puente["historia"]>(async () => datos.eventos ?? []),
    cola: vi.fn<Puente["cola"]>(async () => []),
    enviar: vi.fn<Puente["enviar"]>(async (_hilo, envio) => ({ id: 100, envio })),
    retirar: vi.fn<Puente["retirar"]>(async () => {}),
    detener: vi.fn<Puente["detener"]>(async () => {}),
    continuar: vi.fn<Puente["continuar"]>(async () => {}),
    permisosPendientes: vi.fn<Puente["permisosPendientes"]>(async () => datos.pendientes ?? []),
    resolverPermiso: vi.fn<Puente["resolverPermiso"]>(async () => {}),
    escuchar: vi.fn<Puente["escuchar"]>((cb) => {
      oyentes.add(cb);
      return () => void oyentes.delete(cb);
    }),
  } satisfies Puente;
  return { puente, avisar: (a: Aviso) => oyentes.forEach((cb) => cb(a)) };
}
