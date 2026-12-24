import type { Ia, Modo } from "../../contratos";
import type { Motor } from "../../puente";

export type Eleccion = { modelo: string | null; esfuerzo: string | null; modo: Modo };

export const usable = (motor: Motor) => motor.version !== null && motor.modos.length > 0;

/** Lo elegido, ajustado a lo que el motor ofrece hoy. `null` si no se puede usar. */
export function eleccionValida(motor: Motor | undefined, preferido: Modo, elegida?: Eleccion): Eleccion | null {
  if (!motor || !usable(motor)) return null;
  const modelo = motor.modelos.find((m) => m.id === elegida?.modelo);
  const modo = [elegida?.modo, preferido].find((m) => m && motor.modos.includes(m)) ?? motor.modos[0]!;
  const esfuerzo = elegida?.esfuerzo && modelo?.esfuerzos.includes(elegida.esfuerzo) ? elegida.esfuerzo : null;
  return { modelo: modelo?.id ?? null, esfuerzo, modo };
}

export const nombreModelo = (motores: Motor[], ia: Ia, id: string | null) =>
  id === null ? null : (motores.find((m) => m.ia === ia)?.modelos.find((m) => m.id === id)?.nombre ?? id);
