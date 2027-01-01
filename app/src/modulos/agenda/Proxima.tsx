import { Calendar, ChevronRight } from "lucide-react";
import type { Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { comoHora, semana } from "./cuando";
import { useAgenda } from "./useAgenda";

const t = textos.agenda;

/** Lo próximo que empieza solo, y la puerta a la agenda. */
export function Proxima({ puente, proyectos, ahora, alVer }: { puente: Puente; proyectos: Proyecto[]; ahora: number; alVer: () => void }) {
  const { citas } = useAgenda(puente, proyectos.map((p) => p.id));
  const dias = semana(citas ?? [], ahora);
  const cual = dias.findIndex((d) => d.citas.some((c) => !c.vez));
  const falta = dias[cual]?.citas.find((c) => !c.vez);
  return (
    <div className="agenda-proxima">
      <span className="icono">
        <Calendar size={16} aria-hidden="true" />
      </span>
      <div className="renglon-texto">
        <span>{falta ? t.aLas(cual === 0 ? t.esHoy : t.dias[dias[cual]!.fecha.getDay()]!, comoHora(falta.minutos)) : t.nadaProgramado}</span>
        {falta && <small>{visible(falta.cita.programa.titulo)}</small>}
      </div>
      <button type="button" className="enlace" onClick={alVer}>
        {t.titulo} <ChevronRight size={16} aria-hidden="true" />
      </button>
    </div>
  );
}
