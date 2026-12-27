import { ChevronRight } from "lucide-react";
import type { CuotaDeIa, Ia, Ventana } from "../../contratos";
import type { Motor } from "../../puente";
import { textos } from "../../textos/es";
import { hora } from "../../ui/hora";
import { useAhora } from "../../ui/useAhora";
import { llena, sinCuota } from "./cuotas";
import { Medidor } from "./Medidor";
import { usable } from "./eleccion";
import "./motores.css";

const t = textos.motores;

type Props = { motores: Motor[] | null; cuotas: Partial<Record<Ia, CuotaDeIa>>; alAbrir: () => void };

export function ListaMotores({ motores, cuotas, alAbrir }: Props) {
  const ahora = useAhora();
  return (
    <section className="motores" aria-label={textos.barra.motores}>
      <button type="button" className="barra-titulo motores-abrir" onClick={alAbrir}>
        {textos.barra.motores}
        <ChevronRight size={14} aria-hidden="true" />
      </button>
      <ul>
        {!motores && <li>{t.revisando}</li>}
        {motores?.map((m) => {
          const cuota = cuotas[m.ia];
          const agotada = sinCuota(cuota, ahora);
          // Un solo grupo, para no repetir «5 horas»: el que la detiene, el general o el más usado.
          const peso = (v: Ventana) => (llena(v, ahora) ? 2000 : 0) + (v.grupo === null ? 1000 : 0) + v.usado;
          const orden = [...(cuota?.ventanas ?? [])].sort((a, b) => peso(b) - peso(a));
          const dos = orden.filter((v) => v.grupo === orden[0]!.grupo).slice(0, 2);
          dos.sort((a, b) => (a.minutos ?? 0) - (b.minutos ?? 0));
          const bien = usable(m) && !m.problema;
          const grupo = dos[0]?.grupo;
          return (
            <li key={m.ia} className={`ia-${m.ia}`}>
              <span className="punto" aria-hidden="true" />
              {textos.ias[m.ia]}
              <small className={agotada && bien ? "agotada" : undefined}>
                {!bien ? (m.problema ?? t.noDisponible) : agotada ? (agotada.hasta ? t.vuelve(hora(agotada.hasta)) : t.sinCuota) : grupo}
              </small>
              {bien && (dos.length ? dos.map((v, i) => <Medidor key={i} ia={m.ia} ventana={v} ahora={ahora} />) : <span className="medidor-nota">{t.noInforma[m.ia] ? t.sinLimitePropio : t.noDisponible}</span>)}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
