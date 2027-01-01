import type { CuotaDeIa, Ia } from "../../contratos";
import type { Motor } from "../../puente";
import { textos } from "../../textos/es";
import { hora } from "../../ui/hora";
import { lleva } from "./cuotas";
import { delTope, type Gastos } from "./gasto";
import { usable } from "./eleccion";
import "./motores.css";

const t = textos.motores;

type Props = { motores: Motor[] | null; cuotas: Partial<Record<Ia, CuotaDeIa>>; gastos: Gastos; ahora: number; aqui: boolean; alAbrir: () => void };

/** Una barra por IA y, en palabras, la que va más cerca de su límite. */
export function MiniIas({ motores, cuotas, gastos, ahora, aqui, alAbrir }: Props) {
  const listas = (motores ?? []).filter(usable).map((m) => {
    const { usado, hasta, agotada } = lleva(cuotas[m.ia], ahora);
    const gasto = gastos[m.ia];
    return { ia: m.ia, usado: usado ?? (gasto ? (delTope(gasto)?.usado ?? null) : null), hasta, agotada };
  });
  const peor = [...listas].sort((a, b) => Number(b.agotada) - Number(a.agotada) || (b.usado ?? -1) - (a.usado ?? -1))[0];
  const dicho = !motores ? t.revisandoCorto : !peor ? t.ninguna : peor.agotada ? (peor.hasta ? t.agotadaHasta(textos.ias[peor.ia], hora(peor.hasta)) : t.agotada(textos.ias[peor.ia])) : peor.usado === null ? "" : t.vaEn(textos.ias[peor.ia], Math.floor(peor.usado));
  return (
    <button type="button" className="mini-ias" aria-current={aqui ? "page" : undefined} onClick={alAbrir}>
      <span>
        {t.tusIas} <small>{dicho}</small>
      </span>
      {listas.length > 0 && (
        <span className="mini-ias-barras" aria-hidden="true">
          {listas.map(({ ia, usado, agotada }) => (
            <span key={ia} className={`barra ${agotada ? "llena" : ""}`}>
              {(usado !== null || agotada) && <span style={{ width: `${agotada ? 100 : Math.min(100, usado!)}%` }} />}
            </span>
          ))}
        </span>
      )}
    </button>
  );
}
