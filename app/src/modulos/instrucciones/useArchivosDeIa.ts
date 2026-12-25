import { useCallback, useEffect, useRef, useState } from "react";
import type { DelProyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { hora } from "../../ui/hora";

const t = textos.instrucciones;
const CADA = 1000;

export function motivo(error: unknown): string {
  const { tipo, dato } = (error ?? {}) as { tipo?: string; dato?: unknown };
  if (tipo === "Fallo") return t.fallo(visible(String(dato)));
  if (tipo === "SinCuota") return t.sinCuota(typeof dato === "number" ? hora(dato) : null);
  return (t.errores as Record<string, string>)[tipo ?? ""] ?? explicar(error);
}

export type ArchivosLeidos = { datos?: DelProyecto; error?: string; releer: () => Promise<void> };

/** Los del proyecto que se ve. `alDia` pide volver a mirar las carpetas al entrar en su pantalla. */
export function useArchivosDeIa(puente: Puente, proyecto: number | undefined, alDia: boolean): ArchivosLeidos {
  const [leido, setLeido] = useState<{ proyecto: number; datos?: DelProyecto; error?: string } | null>(null);
  const pedido = useRef(0);
  const releer = useCallback(async () => {
    if (proyecto === undefined) return;
    // Solo vale la última lectura pedida.
    const este = ++pedido.current;
    try {
      const datos = await puente.archivosDeIa(proyecto);
      if (este === pedido.current) setLeido({ proyecto, datos });
    } catch (e) {
      if (este === pedido.current) setLeido((l) => ({ proyecto, datos: l?.proyecto === proyecto ? l.datos : undefined, error: motivo(e) }));
    }
  }, [puente, proyecto]);
  useEffect(() => void releer(), [releer, alDia]);

  const suyo = leido?.proyecto === proyecto ? leido : null;
  // Pudo empezar antes de volver a esta pantalla.
  const trabaja = !!suyo?.datos?.en_marcha;
  useEffect(() => {
    if (!trabaja) return;
    const reloj = setInterval(() => void releer(), CADA);
    return () => clearInterval(reloj);
  }, [trabaja, releer]);
  return { datos: suyo?.datos, error: suyo?.error, releer };
}
