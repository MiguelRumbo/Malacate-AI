import type { Ia } from "../contratos";
import { textos } from "../textos/es";
import "./NombreIa.css";

export function NombreIa({ ia, detalle }: { ia: Ia; detalle?: string | null }) {
  return (
    <div className={`nombre-ia ia-${ia}`}>
      <span className="punto" aria-hidden="true" />
      {textos.ias[ia]}
      {detalle && <small>{detalle}</small>}
    </div>
  );
}
