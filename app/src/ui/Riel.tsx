import type { ReactNode } from "react";
import type { Ia } from "../contratos";
import "./Riel.css";

/** Un tramo del hilo. Varios seguidos forman el riel de la conversación. */
export function Riel({ ia, trabajando = false, children }: { ia: Ia | null; trabajando?: boolean; children: ReactNode }) {
  return (
    <div className={["riel", ia && `ia-${ia}`, trabajando && "obra"].filter(Boolean).join(" ")}>
      {children}
      {trabajando && <span className="riel-punta" aria-hidden="true" />}
    </div>
  );
}
