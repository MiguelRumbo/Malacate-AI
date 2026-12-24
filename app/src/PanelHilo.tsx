import { useCallback, useEffect, useState } from "react";
import type { Cambios as Lista, Envio, Hilo, Ia, Periodo, Proyecto } from "./contratos";
import type { Puente } from "./puente";
import { explicar, textos } from "./textos/es";
import { Panel } from "./ui/Panel";
import { ArchivosHilo } from "./modulos/git/ArchivosHilo";
import { Cambios } from "./modulos/git/Cambios";
import { esPrincipal } from "./modulos/git/Trabajo";
import { Entorno } from "./modulos/hilos/Entorno";
import { Terminal } from "./modulos/hilos/Terminal";

export const PESTANAS_PANEL = ["detalles", "cambios", "archivos", "terminal"] as const;
export type PestanaPanel = (typeof PESTANAS_PANEL)[number];

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  hilo: Hilo;
  pestana: PestanaPanel;
  alElegir: (pestana: PestanaPanel) => void;
  ampliado: boolean;
  alAmpliar: () => void;
  alCerrar: () => void;
  envio: Omit<Envio, "texto"> | null;
  /** Las que pueden seguir si la actual se detiene; las que tienen cuota, primero. */
  relevos: { ia: Ia; conCuota: boolean }[];
  alVerConsumo: () => void;
};

/** Lo que acompaña a un hilo, junto a su conversación. Se usa con `key` del hilo. */
export function PanelHilo({ puente, proyecto, hilo, pestana, alElegir, envio, relevos, alVerConsumo, ...panel }: Props) {
  const principal = esPrincipal(hilo);
  const [periodo, setPeriodo] = useState<Periodo>(principal ? "SinGuardar" : "TodoElHilo");
  const [leido, setLeido] = useState<{ periodo: Periodo; cambios: Lista | null; error: string | null; version: number }>({ periodo, cambios: null, error: null, version: 0 });
  const estado = hilo.estado.tipo;

  // Se vuelve a leer cada vez que un turno empieza o termina, y al volver a la ventana.
  const leer = useCallback(() => {
    let vivo = true;
    const poner = (cambios: Lista | null, error: string | null) => vivo && setLeido((l) => ({ periodo, cambios, error, version: l.version + 1 }));
    puente.cambios(hilo.id, periodo).then((c) => poner(c, null), (e) => poner(null, explicar(e)));
    return () => void (vivo = false);
  }, [puente, hilo.id, periodo]);
  useEffect(leer, [leer, estado]);
  useEffect(() => {
    window.addEventListener("focus", leer);
    return () => window.removeEventListener("focus", leer);
  }, [leer]);

  const alDia = leido.periodo === periodo ? leido : { cambios: null, error: null, version: leido.version };
  return (
    <Panel
      clave={String(proyecto.id)}
      pestanas={PESTANAS_PANEL.map((id) => ({ id, nombre: textos.panel.partes[id], cuenta: id === "cambios" ? leido.cambios?.total : undefined }))}
      valor={pestana}
      alElegir={alElegir}
      {...panel}
    >
      {pestana === "cambios" ? (
        <Cambios puente={puente} hilo={hilo.id} principal={principal} periodo={periodo} alPeriodo={setPeriodo} cambios={alDia.cambios} error={alDia.error} version={alDia.version} envio={envio} />
      ) : pestana === "archivos" ? (
        <ArchivosHilo puente={puente} hilo={hilo.id} cambios={alDia.cambios?.archivos ?? []} version={alDia.version} />
      ) : pestana === "terminal" ? (
        <Terminal puente={puente} hilo={hilo.id} />
      ) : (
        <Entorno puente={puente} proyecto={proyecto} hilo={hilo} relevos={relevos} alVerConsumo={alVerConsumo} />
      )}
    </Panel>
  );
}
