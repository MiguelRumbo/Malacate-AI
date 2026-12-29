import { useState } from "react";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { recordado, recordar } from "../../ui/recordar";

/** Una vez por proyecto: aquí el sistema no encierra a Antigravity. */
export function Suelta({ proyecto }: { proyecto: number }) {
  const clave = `antigravity-suelta.${proyecto}`;
  const [visto, setVisto] = useState(() => recordado(clave) === true);
  if (visto) return null;
  return (
    <div className="motores-suelta" role="note">
      <span>{textos.motores.suelta}</span>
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
