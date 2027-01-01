import { useEffect, useState } from "react";
import type { Suma } from "../../contratos";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { entrada, fecha, dato, tokens } from "../../ui/formato";
import type { Fila } from "../../contratos";
import type { Punto } from "./Barras";

/** Cuántos días antes de hoy empieza cada periodo. */
const DIAS = { hoy: 0, semana: 6, mes: 29, todo: null };
export type Periodo = keyof typeof DIAS;
export const PERIODOS = (["hoy", "semana", "mes", "todo"] as const).map((id) => ({ id, nombre: textos.consumo.periodos[id] }));

/** A medianoche de este equipo; `Date` se encarga de los cambios de horario. */
export function desde(periodo: Periodo) {
  const dias = DIAS[periodo];
  if (dias === null) return null;
  const hoy = new Date();
  return new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() - dias).getTime();
}

/** El contrato entrega sus errores como texto. */
export const motivo = (e: unknown) => (typeof e === "string" ? visible(e) : explicar(e));

/** Lo leído con otra clave no se enseña: `null` mientras llega lo nuevo. */
export function useLeido<T>(clave: string, leer: () => Promise<T>) {
  const [leido, setLeido] = useState<{ clave: string; dato?: T; error?: string } | null>(null);
  useEffect(() => {
    let vivo = true;
    leer().then(
      (dato) => vivo && setLeido({ clave, dato }),
      (e) => vivo && setLeido({ clave, error: motivo(e) }),
    );
    return () => void (vivo = false);
  }, [clave]);
  return leido?.clave === clave ? leido : null;
}

/** Los días entre el primero y el último, también los que no tienen nada. */
export function porDia(filas: Fila[]): Punto[] {
  const dias = new Map(filas.flatMap((f) => (/^\d{4}-\d\d-\d\d$/.test(f.clave ?? "") ? [[f.clave!, f.suma] as const] : [])));
  const orden = [...dias.keys()].sort();
  const puntos: Punto[] = [];
  if (!orden.length) return puntos;
  const [a, m, d] = orden[0]!.split("-").map(Number);
  for (let i = 0; ; i++) {
    const hoy = new Date(a!, m! - 1, d! + i);
    const clave = [hoy.getFullYear(), hoy.getMonth() + 1, hoy.getDate()].map((n) => String(n).padStart(2, "0")).join("-");
    if (clave > orden.at(-1)!) return puntos;
    const suma = dias.get(clave);
    puntos.push({ clave, rotulo: fecha(clave, { day: "numeric", month: "short" }), valor: suma ? tokens(suma) : 0, texto: suma ? dato(suma, tokens(suma)) : "" });
  }
}

/** Qué parte de lo leído ya estaba en la caché, de 0 a 1. `null`: no se sabe. */
export const deCache = (s: Suma) => (s.cache_leida !== null && entrada(s) > 0 ? s.cache_leida / entrada(s) : null);
