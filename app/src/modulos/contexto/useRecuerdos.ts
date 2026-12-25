import { useCallback, useEffect, useRef, useState } from "react";
import type { Recuerdo } from "../../contratos";
import type { Puente } from "../../puente";

/** Lo que las IAs proponen recordar en un proyecto. Se relee cuando llega otro. */
export function useRecuerdos(puente: Puente, proyecto: number | undefined): { recuerdos: Recuerdo[]; releer: () => Promise<void> } {
  const [leidos, setLeidos] = useState<{ proyecto: number; lista: Recuerdo[] } | null>(null);
  const releer = useCallback(async () => {
    if (proyecto === undefined) return;
    // Sin ellos, la memoria se puede usar igual.
    const lista = await puente.recuerdos(proyecto).catch(() => []);
    setLeidos({ proyecto, lista });
  }, [puente, proyecto]);
  useEffect(() => void releer(), [releer]);
  // Se escucha una sola vez: volver a suscribirse perdería avisos.
  const ahora = useRef({ proyecto, releer });
  ahora.current = { proyecto, releer };
  useEffect(
    () =>
      puente.escuchar((aviso) => {
        if (aviso.tipo === "Recuerdo" && aviso.dato.proyecto === ahora.current.proyecto) void ahora.current.releer();
      }),
    [puente],
  );
  return { recuerdos: leidos && leidos.proyecto === proyecto ? leidos.lista : [], releer };
}
