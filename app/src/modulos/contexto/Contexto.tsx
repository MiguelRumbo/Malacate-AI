import { useState } from "react";
import type { Proyecto, Recuerdo } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Pestanas } from "../../ui/Pestanas";
import { Archivos } from "./Archivos";
import { Memoria } from "./Memoria";

const PARTES = (["archivos", "memoria"] as const).map((id) => ({ id, nombre: textos.partesContexto[id] }));

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  /** Lo que las IAs proponen recordar. */
  recuerdos: Recuerdo[];
  releer: () => Promise<void>;
  nombreDe: (hilo: number) => string | null;
};

/** Se usa con `key` del proyecto. */
export function Contexto({ puente, proyecto, recuerdos, releer, nombreDe }: Props) {
  const [parte, setParte] = useState<(typeof PARTES)[number]["id"]>(recuerdos.length ? "memoria" : "archivos");
  return (
    <>
      <div className="contexto-partes">
        <Pestanas juntas etiqueta={textos.partesContexto.etiqueta} opciones={PARTES} valor={parte} alElegir={setParte} />
      </div>
      {parte === "archivos" ? <Archivos puente={puente} proyecto={proyecto} /> : <Memoria puente={puente} proyecto={proyecto} recuerdos={recuerdos} releer={releer} nombreDe={nombreDe} />}
    </>
  );
}
