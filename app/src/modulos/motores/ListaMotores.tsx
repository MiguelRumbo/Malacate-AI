import type { Motor } from "../../puente";
import { textos } from "../../textos/es";
import { usable } from "./motores";
import "./motores.css";

const t = textos.motores;

export function ListaMotores({ motores }: { motores: Motor[] | null }) {
  return (
    <section className="motores" aria-label={textos.barra.motores}>
      <div className="barra-titulo">{textos.barra.motores}</div>
      <ul>
        {!motores && <li>{t.revisando}</li>}
        {motores?.map((m) => (
          <li key={m.ia} className={`ia-${m.ia}`}>
            <span className="punto" aria-hidden="true" />
            {textos.ias[m.ia]}
            <small>{m.problema ?? (usable(m) ? t.listo : t.noDisponible)}</small>
          </li>
        ))}
      </ul>
    </section>
  );
}
