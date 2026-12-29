import { useState } from "react";
import type { Ia } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { recordado, recordar } from "../../ui/recordar";

/** Una vez por proyecto: aquí el sistema no encierra a esa IA. */
export function Suelta({ proyecto, ia }: { proyecto: number; ia: Ia }) {
  const clave = `${ia.toLowerCase()}-suelta.${proyecto}`;
  const [visto, setVisto] = useState(() => recordado(clave) === true);
  if (visto) return null;
  return (
    <div className="motores-suelta" role="note">
      <span>{textos.motores.suelta(ia)}</span>
      <Boton
        onClick={() => {
          recordar(clave, true);
          setVisto(true);
        }}
      >
        {textos.motores.sueltaEntendido}
      </Boton>
    </div>
  );
}
