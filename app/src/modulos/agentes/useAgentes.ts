import { useCallback, useEffect, useState } from "react";
import type { Agente } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar } from "../../textos/es";

export type Agentes = { lista: Agente[]; error: string | null; releer: () => Promise<void> };

/** Los del proyecto que se ve. */
export function useAgentes(puente: Puente, proyecto: number | undefined): Agentes {
  const [leidos, setLeidos] = useState<{ proyecto: number; lista: Agente[]; error: string | null } | null>(null);
  const releer = useCallback(async () => {
    if (proyecto === undefined) return;
    try {
      setLeidos({ proyecto, lista: await puente.agentes(proyecto), error: null });
    } catch (e) {
      setLeidos({ proyecto, lista: [], error: explicar(e) });
    }
  }, [puente, proyecto]);
  useEffect(() => void releer(), [releer]);
  const suyos = leidos?.proyecto === proyecto ? leidos : null;
  return { lista: suyos?.lista ?? [], error: suyos?.error ?? null, releer };
}
