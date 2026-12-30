import type { Ia, Ventana } from "../../contratos";
import { textos } from "../../textos/es";
import { llena, nombreVentana, vencida } from "./cuotas";

const t = textos.motores;

type Props = {
  ia: Ia;
  ventana: Ventana;
  ahora: number;
  /** Acompaña en la pantalla Motores. */
  detalle?: string;
  /** Si no es una ventana que informó la IA. */
  nombre?: string;
  /** Solo barra y porcentaje: el nombre queda para lectores de pantalla y al pasar el ratón. */
  corto?: boolean;
};

/** Una ventana de cuota: nombre, barra y porcentaje. */
export function Medidor({ ia, ventana, ahora, detalle, nombre = nombreVentana(ventana.minutos), corto }: Props) {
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
    <span className={`medidor ${marca} ${corto ? "corto" : ""}`} title={corto ? nombre : undefined}>
      {!corto && <span>{nombre}</span>}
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
    </span>
  );
}
