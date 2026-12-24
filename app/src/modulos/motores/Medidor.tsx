import type { Ia, Ventana } from "../../contratos";
import { textos } from "../../textos/es";
import { llena, nombreVentana, vencida } from "./cuotas";

const t = textos.motores;

/** Una ventana de cuota: nombre, barra y porcentaje. `detalle` acompaña en la pantalla Motores. */
export function Medidor({ ia, ventana, ahora, detalle }: { ia: Ia; ventana: Ventana; ahora: number; detalle?: string }) {
  const nombre = nombreVentana(ventana.minutos);
  // Hacia abajo: 99.6 no es «100 %».
  const usado = Math.max(0, Math.min(100, Math.floor(ventana.usado)));
  const marca = llena(ventana, ahora) ? "llena" : "";
  if (vencida(ventana, ahora))
    return (
      <div className="medidor">
        <span>{nombre}</span>
        <span className="medidor-nota">{t.reiniciada}</span>
      </div>
    );
  return (
    <div className={`medidor ${marca}`}>
      <span>{nombre}</span>
      <span
        className="medidor-barra"
        role="meter"
        aria-label={[textos.ias[ia], ventana.grupo, nombre].filter(Boolean).join(", ")}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={usado}
        aria-valuetext={t.usado(usado)}
      >
        <span style={{ width: `${usado}%` }} />
      </span>
      <span className="medidor-cifra">{usado} %</span>
      {detalle && <span className="medidor-nota">{detalle}</span>}
    </div>
  );
}
