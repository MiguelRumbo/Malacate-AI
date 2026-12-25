import type { Hilo, Solicitud } from "../contratos";
import { textos } from "../textos/es";
import { esHoy, hora } from "./hora";

const t = textos.estados;

/** De lo que más urge a lo que menos. */
export const MARCAS = ["teNecesita", "sinVer", "trabajando", "pausa", "detenido", "terminado", "quieto"] as const;
export type Marca = (typeof MARCAS)[number];

/** Cómo va un hilo, en una marca y pocas palabras. `pide` es el permiso que espera. */
export function marcaDe({ estado, situacion, sin_ver, ia }: Hilo, pide?: Solicitud): { marca: Marca; texto: string } {
  if (pide || estado.tipo === "EsperaPermiso") return { marca: "teNecesita", texto: pide ? t.pide(t.que[pide.accion.tipo]) : t.teNecesita };
  if (estado.tipo === "Trabajando") return { marca: "trabajando", texto: t.trabajando };
  if (estado.tipo === "EsperaLugar") return { marca: "pausa", texto: t.enFila };
  if (estado.tipo === "EsperaCuota") return { marca: "pausa", texto: (esHoy(estado.dato.hasta) ? t.vuelve : t.vuelveEl)(hora(estado.dato.hasta)) };
  if (estado.tipo === "Interrumpido") return { marca: "detenido", texto: t.detenido[estado.dato.tipo] };
  if (sin_ver) return { marca: "sinVer", texto: t.sinVer };
  if (situacion === "Terminado") return { marca: "terminado", texto: t.terminado };
  return { marca: "quieto", texto: ia ? t.listo : t.nuevo };
}

export const enMarcha = ({ estado }: Hilo) => ["Trabajando", "EsperaPermiso", "EsperaCuota", "EsperaLugar"].includes(estado.tipo);

/** Primero lo que urge; lo demás, de lo más reciente a lo más viejo. */
export function ordenar<T extends { hilo: Hilo; marca: Marca }>(lista: T[]): T[] {
  return [...lista].sort((a, b) => MARCAS.indexOf(a.marca) - MARCAS.indexOf(b.marca) || (b.hilo.movido ?? 0) - (a.hilo.movido ?? 0) || a.hilo.id - b.hilo.id);
}

export const masUrgente = <T extends { marca: Marca }>(lista: T[]): T | undefined => [...lista].sort((a, b) => MARCAS.indexOf(a.marca) - MARCAS.indexOf(b.marca))[0];
