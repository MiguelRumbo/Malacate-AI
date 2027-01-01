import { useCallback, useEffect, useState } from "react";
import type { Agente } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar } from "../../textos/es";

export type Agentes = { lista: Agente[]; error: string | null; releer: () => Promise<void> };
type Leidos = Record<number, { lista: Agente[]; error: string | null }>;

/** Los de cada proyecto: su figura sale en Inicio y en la barra, aunque no sea el elegido. */
export function useAgentes(puente: Puente, proyectos: number[]) {
  const [leidos, setLeidos] = useState<Leidos>({});
  const leer = useCallback(
    async (proyecto: number) => {
      const poner = (suyos: Leidos[number]) => setLeidos((l) => ({ ...l, [proyecto]: suyos }));
      await puente.agentes(proyecto).then((lista) => poner({ lista, error: null }), (e) => poner({ lista: [], error: explicar(e) }));
    },
    [puente],
  );
  const cuales = proyectos.join(",");
  useEffect(() => {
    for (const id of cuales.split(",").filter(Boolean)) void leer(Number(id));
  }, [leer, cuales]);
  const de = (proyecto: number) => leidos[proyecto]?.lista ?? [];
  return { de, enProyecto: (proyecto: number): Agentes => ({ lista: de(proyecto), error: leidos[proyecto]?.error ?? null, releer: () => leer(proyecto) }) };
}
