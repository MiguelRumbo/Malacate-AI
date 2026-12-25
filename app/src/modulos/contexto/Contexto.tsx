import { useState } from "react";
import { textos } from "../../textos/es";
import { Pestanas } from "../../ui/Pestanas";
import { Archivos } from "./Archivos";
import { Memoria, type PropsMemoria } from "./Memoria";

const PARTES = (["archivos", "memoria"] as const).map((id) => ({ id, nombre: textos.partesContexto[id] }));

/** Se usa con `key` del proyecto. */
export function Contexto(props: PropsMemoria) {
  const { puente, proyecto, recuerdos } = props;
  const [parte, setParte] = useState<(typeof PARTES)[number]["id"]>(recuerdos.length ? "memoria" : "archivos");
  return (
    <>
      <div className="contexto-partes">
        <Pestanas juntas etiqueta={textos.partesContexto.etiqueta} opciones={PARTES} valor={parte} alElegir={setParte} />
      </div>
      {parte === "archivos" ? <Archivos puente={puente} proyecto={proyecto} /> : <Memoria {...props} />}
    </>
  );
}
