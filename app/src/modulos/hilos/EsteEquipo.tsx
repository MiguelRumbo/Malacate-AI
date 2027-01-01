import { useEffect, useState } from "react";
import type { Equipo, Uso } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Tarjeta } from "../../ui/Tarjeta";

const t = textos.equipoLocal;
const CADA = 5000;
const LLENO = 90;
const RADIO = 25;
const VUELTA = 2 * Math.PI * RADIO;

const GB = 1024 ** 3;
const numero = (n: number) => n.toLocaleString("es-MX", { maximumFractionDigits: n < 10 ? 1 : 0 });
const deTotal = ({ usado, total }: Uso) =>
  total >= 1000 * GB ? t.de(numero(usado / GB / 1024), numero(total / GB / 1024), "TB") : t.de(numero(usado / GB), numero(total / GB), "GB");

/** Tres cuartos de vuelta y en tinta: ni cuota ni contexto. */
function Arco({ nombre, valor, pie, seLlena = true }: { nombre: string; valor: number | null; pie?: string; seLlena?: boolean }) {
  const lleno = seLlena && valor !== null && valor >= LLENO;
  return (
    <div className="equipo-arco">
      <div>
        <svg viewBox="0 0 56 56" width={56} height={56} aria-hidden="true">
          <circle cx={28} cy={28} r={RADIO} strokeDasharray={`${VUELTA * 0.75} ${VUELTA}`} className="fondo" />
          {!!valor && <circle cx={28} cy={28} r={RADIO} strokeDasharray={`${VUELTA * 0.75 * (valor / 100)} ${VUELTA}`} />}
        </svg>
        {valor !== null && <strong>{Math.round(valor)} %</strong>}
      </div>
      <span>{nombre}</span>
      <small>{valor === null ? t.sinDato : lleno ? t.lleno : pie}</small>
    </div>
  );
}

/** Solo lee mientras está a la vista. */
export function EsteEquipo({ puente }: { puente: Puente }) {
  const [equipo, setEquipo] = useState<Equipo | null>(null);

  useEffect(() => {
    let vivo = true;
    let pidiendo = false;
    const leer = () => {
      if (pidiendo || document.visibilityState !== "visible") return;
      pidiendo = true;
      puente
        .equipo()
        .then((e) => vivo && setEquipo(e), () => {})
        .finally(() => (pidiendo = false));
    };
    leer();
    const reloj = setInterval(leer, CADA);
    return () => {
      vivo = false;
      clearInterval(reloj);
    };
  }, [puente]);

  if (!equipo) return null;
  const parte = (uso: Uso | null) => uso && (uso.usado * 100) / uso.total;
  return (
    <Tarjeta className="equipo-local" aria-label={t.titulo} titulo={t.titulo} aparte={<small>{equipo.sistema}</small>}>
      <div className="equipo-arcos">
        <Arco nombre={t.cpu} valor={equipo.cpu} pie={t.nucleos(equipo.nucleos)} />
        <Arco nombre={t.gpu} valor={equipo.gpu && equipo.gpu.uso} pie={equipo.gpu?.memoria ? deTotal(equipo.gpu.memoria) : undefined} seLlena={false} />
        <Arco nombre={t.memoria} valor={parte(equipo.memoria)} pie={equipo.memoria ? deTotal(equipo.memoria) : undefined} />
        <Arco nombre={t.disco} valor={parte(equipo.disco)} pie={equipo.disco ? deTotal(equipo.disco) : undefined} />
      </div>
    </Tarjeta>
  );
}
