import type { Ia, Modo, Tarea } from "../../contratos";
import type { Motor } from "../../puente";

export type Eleccion = { ia: Ia | null; modelo: string | null; esfuerzo: string | null; modo: Modo; tarea?: Tarea };

export const usable = (motor: Motor) => motor.version !== null && motor.modos.length > 0;

const LIBERTAD: Modo[] = ["Plan", "Preguntar", "Auto", "SinFreno"];

/** El modo pedido o, si no lo ofrece, el más cercano con menos libertad. Nunca uno con más. */
const modoPara = (motor: Motor, pedido: Modo) =>
  LIBERTAD.slice(0, LIBERTAD.indexOf(pedido) + 1)
    .reverse()
    .find((m) => motor.modos.includes(m));

export const puede = (motor: Motor | undefined, pedido: Modo): motor is Motor => !!motor && usable(motor) && !!modoPara(motor, pedido);

/**
 * Qué IA se enseña y lo que se enviará con ella, ajustado a lo que ofrece hoy. `ia` va en `null`
 * si la persona no eligió; `eleccion` va en `null` si ninguna de la lista sirve.
 */
export function eleccionValida(motores: Motor[], ias: Ia[], ultima: Ia | null, preferido: Modo, elegida: Partial<Eleccion> = {}) {
  const pedido = elegida.modo ?? preferido;
  const sirve = (ia: Ia) => puede(motores.find((m) => m.ia === ia), pedido);
  const suya = elegida.ia && ias.includes(elegida.ia) && sirve(elegida.ia) ? elegida.ia : null;
  const orden = ultima && ias.includes(ultima) ? [ultima, ...ias] : ias;
  const ia = suya ?? orden.find(sirve) ?? orden[0]!;
  const motor = motores.find((m) => m.ia === ia);
  if (!puede(motor, pedido)) return { ia, motor, eleccion: null };
  const modelo = suya ? motor.modelos.find((m) => m.id === elegida.modelo) : undefined;
  const esfuerzo = elegida.esfuerzo && modelo?.esfuerzos.includes(elegida.esfuerzo) ? elegida.esfuerzo : null;
  const eleccion: Eleccion = { ia: suya, modelo: modelo?.id ?? null, esfuerzo, modo: modoPara(motor, pedido)!, ...(elegida.tarea && { tarea: elegida.tarea }) };
  return { ia, motor, eleccion };
}

export const nombreModelo = (motores: Motor[], ia: Ia, id: string | null) =>
  id === null ? null : (motores.find((m) => m.ia === ia)?.modelos.find((m) => m.id === id)?.nombre ?? id);
