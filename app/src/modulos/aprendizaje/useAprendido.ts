import { useCallback, useEffect, useRef, useState } from "react";
import type { Aprendido } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";

export const motivo = (e: unknown) => {
  const { tipo, dato } = (e ?? {}) as { tipo?: string; dato?: unknown };
  return tipo === "Fallo" && typeof dato === "string" ? visible(dato) : explicar(e);
};

/** Lo aprendido del proyecto. `alDia` pide volver a leer al entrar en una pantalla que lo usa. */
export function useAprendido(puente: Puente, proyecto: number | undefined, alDia: boolean) {
  const [leido, setLeido] = useState<{ proyecto: number; datos?: Aprendido; error?: string } | null>(null);
  const pedido = useRef(0);
  // Se escucha una sola vez: volver a suscribirse perdería avisos.
  const ahora = useRef<{ proyecto?: number; releer?: () => Promise<void> }>({});

  const releer = useCallback(async () => {
    if (proyecto === undefined) return;
    // Solo vale la última lectura pedida.
    const este = ++pedido.current;
    try {
      const datos = await puente.aprendido(proyecto);
      if (este === pedido.current) setLeido({ proyecto, datos });
    } catch (e) {
      if (este === pedido.current) setLeido((l) => ({ proyecto, datos: l?.proyecto === proyecto ? l.datos : undefined, error: motivo(e) }));
    }
  }, [puente, proyecto]);

  useEffect(() => void releer(), [releer, alDia]);

  ahora.current = { proyecto, releer };

  useEffect(
    () =>
      puente.escuchar((aviso) => {
        const { proyecto, releer } = ahora.current;
        // Un cambio de reglas puede deshacer un ajuste.
        const suyo = aviso.tipo === "Aprendido" ? aviso.dato.proyecto : aviso.tipo === "Proyecto" ? aviso.dato.id : undefined;
        if (suyo !== undefined && suyo === proyecto) void releer?.();
      }),
    [puente],
  );

  const actual = leido?.proyecto === proyecto ? leido : null;
  return { datos: actual?.datos, error: actual?.error, releer };
}
