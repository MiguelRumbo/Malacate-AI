import { useCallback, useEffect, useState } from "react";
import type { Agente, Cita, Pipeline } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar } from "../../textos/es";

/** Con qué se puede trabajar en un proyecto. */
export type Equipo = { agentes: Agente[]; pipelines: Pipeline[] };

/** Las de todos los proyectos, con los agentes y pipelines de cada uno. */
export function useAgenda(puente: Puente, proyectos: number[]) {
  const [citas, setCitas] = useState<Cita[] | null>(null);
  const [equipos, setEquipos] = useState<Record<number, Equipo>>({});
  const [error, setError] = useState<string | null>(null);
  const releer = useCallback(async () => {
    try {
      setCitas(await puente.agenda());
      setError(null);
    } catch (e) {
      setError(explicar(e));
    }
  }, [puente]);
  useEffect(() => {
    // Primero escuchar, después pedir.
    const dejar = puente.escuchar((aviso) => {
      if (aviso.tipo === "Agenda") void releer();
    });
    void releer();
    return dejar;
  }, [puente, releer]);
  const clave = proyectos.join();
  useEffect(() => {
    let vivo = true;
    for (const id of clave.split(",").filter(Boolean).map(Number))
      // Sin ellos, la agenda se ve igual, sin sus figuras.
      void Promise.all([puente.agentes(id), puente.pipelines(id)]).then(
        ([agentes, pipelines]) => vivo && setEquipos((e) => ({ ...e, [id]: { agentes, pipelines } })),
        () => {},
      );
    return () => void (vivo = false);
  }, [puente, clave]);
  return { citas, equipos, error, releer };
}
