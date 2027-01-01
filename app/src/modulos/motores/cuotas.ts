import type { CuotaDeIa, Ventana } from "../../contratos";
import { textos } from "../../textos/es";

const t = textos.motores;

export function nombreVentana(minutos: number | null) {
  if (minutos === null) return t.limite;
  if (minutos === 10080) return t.semana;
  if (minutos === 43200) return t.mes;
  if (minutos % 1440 === 0) return t.dias(minutos / 1440);
  return minutos % 60 === 0 ? t.horas(minutos / 60) : t.minutos(minutos);
}

/** Ya se reinició: el porcentaje guardado no es el de ahora. */
export const vencida = (v: Ventana, ahora: number) => v.reinicio !== null && v.reinicio * 1000 <= ahora;

export const llena = (v: Ventana, ahora: number) => !vencida(v, ahora) && v.usado >= 100;

/** `null` si no se sabe de ningún límite vigente. `hasta` es `null` si no informó la hora. */
export function sinCuota(cuota: CuotaDeIa | undefined, ahora: number): { hasta: number | null } | null {
  if (!cuota) return null;
  if (cuota.limite !== null && cuota.limite * 1000 > ahora) return { hasta: cuota.limite };
  const llenas = cuota.ventanas.filter((v) => llena(v, ahora));
  if (!llenas.length) return null;
  const horas = llenas.map((v) => v.reinicio);
  return { hasta: horas.includes(null) ? null : Math.max(...(horas as number[])) };
}

/** Lo que lleva una IA de su límite más apretado. `null`: no lo informa. Las ventanas de un solo modelo no cuentan si hay una general. */
export function lleva(cuota: CuotaDeIa | undefined, ahora: number): { usado: number | null; hasta: number | null; agotada: boolean } {
  const sin = sinCuota(cuota, ahora);
  const vigentes = (cuota?.ventanas ?? []).filter((v) => !vencida(v, ahora));
  const generales = vigentes.filter((v) => v.grupo === null);
  const cuentan = generales.length ? generales : vigentes;
  return { usado: cuentan.length ? Math.min(100, Math.max(...cuentan.map((v) => v.usado))) : null, hasta: sin?.hasta ?? null, agotada: sin !== null };
}
