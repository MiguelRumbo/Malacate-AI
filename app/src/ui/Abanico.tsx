import type { ReactNode } from "react";
import "./Abanico.css";

export type EnAbanico = { clave: number; nombre: string; figura: ReactNode; alVer: () => void };

/** «Avatar fan-out»: las caras de quienes trabajan, encimadas; al señalarlas se abren y cada una lleva a lo suyo. */
export function Abanico({ etiqueta, quienes }: { etiqueta: string; quienes: EnAbanico[] }) {
  if (quienes.length < 2) return null;
  return (
    <ul className="abanico" aria-label={etiqueta} style={{ "--cuantos": quienes.length } as React.CSSProperties}>
      {quienes.map(({ clave, nombre, figura, alVer }, i) => (
        <li key={clave} style={{ "--i": i } as React.CSSProperties}>
          <button type="button" aria-label={nombre} title={nombre} onClick={alVer}>
            {figura}
          </button>
        </li>
      ))}
    </ul>
  );
}
