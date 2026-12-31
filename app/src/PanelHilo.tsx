import { useCallback, useEffect, useState, type ReactNode } from "react";
import type { Cambios as Lista, Envio, Hilo, Ia, Nota, Periodo, Proyecto, Revisor } from "./contratos";
import type { Puente } from "./puente";
import { explicar, textos } from "./textos/es";
import { Panel } from "./ui/Panel";
import { ArchivosHilo } from "./modulos/git/ArchivosHilo";
import { Cambios } from "./modulos/git/Cambios";
import { Notas } from "./modulos/git/Notas";
import { esPrincipal } from "./modulos/git/Trabajo";
import { Entorno } from "./modulos/hilos/Entorno";
import { HilosDelProyecto, type HiloConMarca } from "./modulos/hilos/HilosDelProyecto";
import { Terminal } from "./modulos/hilos/Terminal";
import { Navegador } from "./modulos/navegador/Navegador";
import { Consola } from "./modulos/terminal/Consola";
import { Pestanas } from "./ui/Pestanas";

export const PESTANAS_PANEL = ["detalles", "cambios", "archivos", "terminal", "navegador"] as const;
export type PestanaPanel = (typeof PESTANAS_PANEL)[number];

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  hilo: Hilo;
  pestana: PestanaPanel;
  /** La vista previa está encendida en Ajustes. */
  conVista: boolean;
  /** La persona puede abrir una terminal. */
  conTerminal: boolean;
  alElegir: (pestana: PestanaPanel) => void;
  ampliado: boolean;
  alAmpliar: () => void;
  alCerrar: () => void;
  envio: Omit<Envio, "texto"> | null;
  /** Las que pueden seguir si la actual se detiene; las que tienen cuota, primero. */
  relevos: { ia: Ia; conCuota: boolean }[];
  revisores: { ia: Ia; cual: Revisor }[];
  alVerConsumo: () => void;
  /** Los del proyecto, para el chat principal. */
  hilos: HiloConMarca[];
  esperan: ReactNode;
  cuantosEsperan: number;
  alVerHilo: (hilo: Hilo) => void;
};

/** Lo que acompaña a un hilo, junto a su conversación. Se usa con `key` del hilo. */
export function PanelHilo({ puente, proyecto, hilo, pestana: pedida, conVista, conTerminal, alElegir, envio, relevos, revisores, alVerConsumo, hilos, esperan, cuantosEsperan, alVerHilo, ...panel }: Props) {
  const pestana = pedida === "navegador" && !conVista ? "detalles" : pedida;
  const [notas, setNotas] = useState<Nota[]>([]);
  const leerNotas = useCallback(() => puente.notas(hilo.id).then(setNotas), [puente, hilo.id]);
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
    if (pestana === "navegador") void leerNotas().catch(() => {});
  }, [leerNotas, pestana]);
  useEffect(() => {
    window.addEventListener("focus", leer);
    return () => window.removeEventListener("focus", leer);
  }, [leer]);

  const alDia = leido.periodo === periodo ? leido : { cambios: null, error: null, version: leido.version };
  return (
    <Panel
      clave={String(proyecto.id)}
      pestanas={PESTANAS_PANEL.filter((id) => conVista || id !== "navegador").map((id) => ({ id, nombre: textos.panel.partes[id], cuenta: id === "cambios" ? leido.cambios?.total : undefined }))}
      valor={pestana}
      alElegir={alElegir}
      {...panel}
    >
      {pestana === "cambios" ? (
        <Cambios puente={puente} hilo={hilo.id} principal={principal} periodo={periodo} alPeriodo={setPeriodo} cambios={alDia.cambios} error={alDia.error} version={alDia.version} envio={envio} revisores={revisores} ocupado={estado !== "Listo" && estado !== "Interrumpido"} releer={() => void leer()} />
      ) : pestana === "archivos" ? (
        <ArchivosHilo puente={puente} hilo={hilo.id} cambios={alDia.cambios?.archivos ?? []} version={alDia.version} />
      ) : pestana === "terminal" ? (
        <Terminales puente={puente} hilo={hilo.id} conTerminal={conTerminal} />
      ) : pestana === "navegador" ? (
        <Navegador
          puente={puente}
          proyecto={proyecto.id}
          hilo={hilo.id}
          alAnotar={() => void leerNotas().catch(() => {})}
          pedir={envio && (() => puente.enviarNotas(hilo.id, { ...envio, texto: "" }).then(() => {}))}
          trabaja={estado === "Trabajando" || estado === "EsperaPermiso"}
          enCopia={!principal}
        >
          <Notas puente={puente} hilo={hilo.id} notas={notas} releer={leerNotas} envio={envio} />
        </Navegador>
      ) : (
        <>
          {principal && <HilosDelProyecto hilos={hilos} esperan={esperan} cuantos={cuantosEsperan} alVer={alVerHilo} />}
          <Entorno puente={puente} proyecto={proyecto} hilo={hilo} relevos={relevos} alVerConsumo={alVerConsumo} />
        </>
      )}
    </Panel>
  );
}

const PARTES = (["tuya", "ias"] as const).map((id) => ({ id, nombre: textos.consola.partes[id] }));

/** La de la persona y lo que corrieron las IAs. */
function Terminales({ puente, hilo, conTerminal }: { puente: Puente; hilo: number; conTerminal: boolean }) {
  const [parte, setParte] = useState<(typeof PARTES)[number]["id"]>("tuya");
  if (!conTerminal) return <Terminal puente={puente} hilo={hilo} />;
  return (
    <div className="terminales">
      <Pestanas juntas etiqueta={textos.consola.partes.etiqueta} opciones={PARTES} valor={parte} alElegir={setParte} />
      {parte === "tuya" ? <Consola puente={puente} hilo={hilo} /> : <Terminal puente={puente} hilo={hilo} />}
    </div>
  );
}
