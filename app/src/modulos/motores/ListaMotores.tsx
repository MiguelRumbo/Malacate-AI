import { ChevronDown, ChevronRight } from "lucide-react";
import { useState } from "react";
import type { CuotaDeIa, Ia, Ventana } from "../../contratos";
import type { Motor } from "../../puente";
import { textos } from "../../textos/es";
import { hora } from "../../ui/hora";
import { recordado, recordar } from "../../ui/recordar";
import { useAhora } from "../../ui/useAhora";
import { cifra, tokens } from "../../ui/formato";
import { llena, nombreVentana, sinCuota, vencida } from "./cuotas";
import { delTope, type Gastos } from "./gasto";
import { Medidor } from "./Medidor";
import { usable } from "./eleccion";
import "./motores.css";

const t = textos.motores;

type Props = { motores: Motor[] | null; cuotas: Partial<Record<Ia, CuotaDeIa>>; gastos: Gastos; alAbrir: () => void };
type Plegado = { todo: boolean; abiertas: Ia[] };

function guardado(): Plegado {
  const dicho = recordado("motores.plegado") as Partial<Plegado> | null;
  return { todo: dicho?.todo === true, abiertas: Array.isArray(dicho?.abiertas) ? dicho.abiertas : [] };
}

export function ListaMotores({ motores, cuotas, gastos, alAbrir }: Props) {
  const ahora = useAhora();
  const [plegado, setPlegado] = useState(guardado);
  function plegar(nuevo: Plegado) {
    recordar("motores.plegado", nuevo);
    setPlegado(nuevo);
  }
  const agotadas = (motores ?? []).filter((m) => usable(m) && !m.problema && sinCuota(cuotas[m.ia], ahora)).length;
  const Todo = plegado.todo ? ChevronRight : ChevronDown;

  return (
    <section className="motores" aria-label={textos.barra.motores}>
      <div className="motores-cabeza">
        <button type="button" className="motores-flecha" aria-expanded={!plegado.todo} aria-label={t.verLista} onClick={() => plegar({ ...plegado, todo: !plegado.todo })}>
          <Todo size={14} aria-hidden="true" />
        </button>
        <button type="button" className="motores-abrir" onClick={alAbrir}>
          {textos.barra.motores}
        </button>
        {plegado.todo && agotadas > 0 && <small className="agotada">{t.agotadas(agotadas)}</small>}
      </div>
      {!plegado.todo && (
        <ul>
          {!motores && <li className="motores-espera">{t.revisando}</li>}
          {motores?.map((m) => {
            const cuota = cuotas[m.ia];
            const agotada = sinCuota(cuota, ahora);
            // Un solo grupo, para no repetir «5 horas»: el que la detiene, el general o el más usado.
            const peso = (v: Ventana) => (llena(v, ahora) ? 2000 : 0) + (v.grupo === null ? 1000 : 0) + v.usado;
            const orden = [...(cuota?.ventanas ?? [])].sort((a, b) => peso(b) - peso(a));
            const dos = orden.filter((v) => v.grupo === orden[0]!.grupo).slice(0, 2);
            dos.sort((a, b) => (a.minutos ?? 0) - (b.minutos ?? 0));
            const bien = usable(m) && !m.problema;
            const gasto = gastos[m.ia];
            const tope = gasto ? delTope(gasto) : null;
            const lleva = gasto?.suma ? cifra(tokens(gasto.suma)) : null;
            // Plegada enseña la que está más cerca de acabarse.
            const vigentes = dos.filter((v) => !vencida(v, ahora));
            const peor = tope ?? vigentes.reduce<Ventana | null>((a, b) => (a && a.usado >= b.usado ? a : b), null);
            const abierta = plegado.abiertas.includes(m.ia);
            const conMas = bien && (dos.length > 0 || !!gasto);
            const Flecha = abierta ? ChevronDown : ChevronRight;
            const nota = !bien ? (m.problema ?? t.noDisponible) : agotada ? (agotada.hasta ? t.vuelve(hora(agotada.hasta)) : t.sinCuota) : null;
            const renglon = (
              <>
                {conMas ? <Flecha size={14} aria-hidden="true" /> : <span className="motores-hueco" />}
                <span className="punto" aria-hidden="true" />
                <span className="motores-nombre">{textos.ias[m.ia]}</span>
                {nota ? (
                  <small className={agotada && bien ? "agotada" : undefined}>{nota}</small>
                ) : abierta ? (
                  <small>{dos[0]?.grupo}</small>
                ) : peor ? (
                  <Medidor ia={m.ia} ventana={peor} ahora={ahora} nombre={tope ? t.gasto.tuTope : nombreVentana(peor.minutos)} corto />
                ) : (
                  <small title={lleva ? t.gasto.esteMes(lleva) : undefined}>{lleva ? t.gasto.corto(lleva) : (dos.length ? t.reiniciada : t.noDisponible)}</small>
                )}
              </>
            );
            return (
              <li key={m.ia} className={`ia-${m.ia}`}>
                {conMas ? (
                  <button
                    type="button"
                    className="motores-ia"
                    aria-expanded={abierta}
                    onClick={() => plegar({ ...plegado, abiertas: abierta ? plegado.abiertas.filter((ia) => ia !== m.ia) : [...plegado.abiertas, m.ia] })}
                  >
                    {renglon}
                  </button>
                ) : (
                  <div className="motores-ia">{renglon}</div>
                )}
                {conMas && abierta && (
                  <div className="motores-mas">
                    {dos.map((v, i) => (
                      <Medidor key={i} ia={m.ia} ventana={v} ahora={ahora} />
                    ))}
                    {tope && <Medidor ia={m.ia} ventana={tope} ahora={ahora} nombre={t.gasto.tuTope} />}
                    {gasto && <span className="medidor-nota">{lleva ? t.gasto.esteMes(lleva) : t.noDisponible}</span>}
                  </div>
                )}
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
