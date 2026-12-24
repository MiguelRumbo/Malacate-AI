import { useState } from "react";
import type { Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Pestanas } from "../../ui/Pestanas";
import { Archivos } from "./Archivos";
import { Memoria } from "./Memoria";

const PARTES = (["archivos", "memoria"] as const).map((id) => ({ id, nombre: textos.partesContexto[id] }));

/** Se usa con `key` del proyecto. */
export function Contexto({ puente, proyecto }: { puente: Puente; proyecto: Proyecto }) {
  const [parte, setParte] = useState<(typeof PARTES)[number]["id"]>("archivos");
  return (
    <>
      <div className="contexto-partes">
        <Pestanas juntas etiqueta={textos.partesContexto.etiqueta} opciones={PARTES} valor={parte} alElegir={setParte} />
      </div>
      {parte === "archivos" ? <Archivos puente={puente} proyecto={proyecto} /> : <Memoria puente={puente} proyecto={proyecto} />}
    </>
  );
}
