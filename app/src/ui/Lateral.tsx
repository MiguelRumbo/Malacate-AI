import { ChevronRight, Ellipsis } from "lucide-react";
import { useEffect, useState } from "react";
import { textos } from "../textos/es";
import { Boton } from "./Boton";
import { Acciones, type Grupos } from "./Mas";
import { recordado, recordar } from "./recordar";
import "./Lateral.css";

const ID = "lateral";
const CLAVE = "lateral";

/** Abierto o plegado, como lo dejó la persona, en cualquier hilo. */
export function useLateral() {
  const [abierto, setAbierto] = useState(() => recordado(CLAVE) === true);
  useEffect(() => recordar(CLAVE, abierto), [abierto]);
  return [abierto, setAbierto] as const;
}

type Props = { abierto: boolean; alCambiar: (abierto: boolean) => void };

/** Los tres puntos: despliegan la pestaña de la derecha y la pliegan. */
export function BotonLateral({ abierto, alCambiar }: Props) {
  return (
    <Boton className="boton-icono" aria-label={textos.menus.mas} title={textos.menus.mas} aria-expanded={abierto} aria-controls={ID} onClick={() => alCambiar(!abierto)}>
      <Ellipsis size={16} aria-hidden="true" />
    </Boton>
  );
}

/** La pestaña: lo que no es la acción principal, al lado de lo que se ve y no encima. */
export function Lateral({ abierto, alCambiar, grupos }: Props & { grupos: Grupos }) {
  if (!abierto) return null;
  return (
    <aside id={ID} className="vidrio medio lateral" aria-label={textos.menus.mas}>
      <header>
        <h2>{textos.menus.mas}</h2>
        <Boton className="boton-icono boton-liso" aria-label={textos.menus.plegar} title={textos.menus.plegar} onClick={() => alCambiar(false)}>
          <ChevronRight size={16} aria-hidden="true" />
        </Boton>
      </header>
      <div className="lateral-lista">
        <Acciones grupos={grupos} />
      </div>
    </aside>
  );
}
