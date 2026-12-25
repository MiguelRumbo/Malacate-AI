import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Corrida } from "../../contratos";
import type { Puente } from "../../puente";

export type Corridas = { lista: Corrida[]; releer: (proyecto: number) => Promise<void> };

/** Las de todos los proyectos: también salen en «Te necesita». */
export function useCorridas(puente: Puente, proyectos: number[]): Corridas {
  const [de, setDe] = useState<Record<number, Corrida[]>>({});
  const lecturas = useRef(new Map<number, number>());
  const releer = useCallback(
    async (proyecto: number) => {
      const esta = (lecturas.current.get(proyecto) ?? 0) + 1;
      lecturas.current.set(proyecto, esta);
      // Sin ellas, lo demás de la app sigue sirviendo.
      const suyas = await puente.corridas(proyecto).catch(() => null);
      if (suyas && esta === lecturas.current.get(proyecto)) setDe((d) => ({ ...d, [proyecto]: suyas }));
    },
    [puente],
  );
  const clave = proyectos.join();
  useEffect(() => {
    for (const id of clave.split(",").filter(Boolean)) void releer(Number(id));
  }, [clave, releer]);
  useEffect(
    () =>
      puente.escuchar((aviso) => {
        if (aviso.tipo === "Corrida") void releer(aviso.dato.proyecto);
      }),
    [puente, releer],
  );
  const lista = useMemo(() => Object.values(de).flat(), [de]);
  return { lista, releer };
}
