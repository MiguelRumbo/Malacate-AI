import { useEffect, useState } from "react";
import type { Pipeline } from "../../contratos";
import type { Puente } from "../../puente";

/** Los del proyecto. Se releen al entrar a una pantalla que los usa. Sin ellos, lo demás sirve igual. */
export function usePipelines(puente: Puente, proyecto: number | undefined, alDia: boolean) {
  const [leidos, setLeidos] = useState<{ proyecto: number; lista: Pipeline[] } | null>(null);
  useEffect(() => {
    if (proyecto === undefined || !alDia) return;
    let vivo = true;
    puente.pipelines(proyecto).then((lista) => vivo && setLeidos({ proyecto, lista }), () => {});
    return () => void (vivo = false);
  }, [puente, proyecto, alDia]);
  return leidos && leidos.proyecto === proyecto ? leidos.lista : [];
}
