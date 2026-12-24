import { textos } from "../textos/es";
import "./Anillo.css";

const t = textos.contexto;

/** Cuánto de la conversación cabe todavía. Es distinto de la cuota. */
export function Anillo({ usados, ventana }: { usados: number | null; ventana: number | null }) {
  const parte = usados !== null && ventana ? Math.min(100, Math.round((usados / ventana) * 100)) : null;
  const cifra = parte !== null ? `${parte} %` : usados !== null ? t.tokens(usados.toLocaleString("es-MX")) : null;
  const nombre = t.anillo(parte !== null ? t.porciento(parte) : (cifra ?? textos.motores.noDisponible));
  return (
    <span className="anillo" role="img" aria-label={nombre} title={nombre}>
      <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
        <circle className="anillo-fondo" cx="8" cy="8" r="6" />
        {parte !== null && <circle className="anillo-usado" cx="8" cy="8" r="6" pathLength="100" strokeDasharray={`${parte} 100`} />}
      </svg>
      {cifra}
    </span>
  );
}
