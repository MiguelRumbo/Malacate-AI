import { createContext } from "react";
import type { Abierto, Encadenado, Envio, Hilo, Ia, Modo, Tras } from "../../contratos";
import type { Puente } from "../../puente";
import type { Marca } from "../../ui/estados";

export type HiloConMarca = { hilo: Hilo; nombre: string; marca: Marca; texto: string };

/** Lo que una pieza de la conversación necesita para actuar; va por contexto para no redibujar los turnos. */
export type Trato = {
  puente: Puente;
  /** El que se está viendo. */
  hilo: number;
  /** El de cada parte al empezar: el del proyecto. */
  modo: Modo;
  /** Las IAs del proyecto que se pueden usar; vacía mientras se revisan. */
  ias: Ia[];
  /** Los que se ofrecen con esa IA, o con la que elija Malacate. */
  modos: (ia: Ia | null) => Modo[];
  /** Lo que se enviaría. `null`: ninguna IA sirve. */
  eleccion: (ia: Ia | null, modo: Modo) => Omit<Envio, "texto"> | null;
  alAbiertos: (abiertos: Abierto[]) => void;
  alVer: (hilo: number) => void;
  /** Los hilos que salieron de esa propuesta, con cómo van. */
  delPlan: (propuesta: number) => HiloConMarca[];
  /** Los del proyecto que esperan a otros. */
  esperan: Encadenado[];
  nombreTras: (tras: Tras) => string;
  /** El chat principal los está abriendo solo. */
  abriendo: boolean;
};

export const Trato = createContext<Trato | null>(null);
/** Los números de las propuestas ya abiertas, separados por comas. */
export const Abiertas = createContext("");
