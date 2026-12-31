import { useState, type ReactNode } from "react";
import type { CuotaDeIa, Ia } from "../../contratos";
import type { Motor } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { visible } from "../../ui/BloqueGrana";
import { hora } from "../../ui/hora";
import { useAhora } from "../../ui/useAhora";
import { llena, sinCuota, vencida } from "./cuotas";
import type { Gastos } from "./gasto";
import { Medidor } from "./Medidor";
import { Tope } from "./Tope";
import "./motores.css";

const t = textos.motores;

type Props = {
  motores: Motor[] | null;
  cuotas: Partial<Record<Ia, CuotaDeIa>>;
  gastos: Gastos;
  alPonerTope: (ia: Ia, tope: number | null) => void;
  actualizar: () => Promise<void>;
  alVolver: () => void;
  /** Las cuentas de cada una. */
  cuentas?: (ia: Ia) => ReactNode;
  /** El panel de relevo del proyecto. */
  panel: ReactNode;
};

export function Motores({ motores, cuotas, gastos, alPonerTope, actualizar, alVolver, cuentas, panel }: Props) {
  const ahora = useAhora();
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function pedir() {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await actualizar();
    } catch (e) {
      setError(explicar(e));
    }
    setOcupado(false);
  }

  return (
    <div className="motores-pantalla">
      <div className="motores-lista">
        <div className="motores-acciones">
          <Boton onClick={alVolver}>{t.volver}</Boton>
          <Boton aria-disabled={ocupado} onClick={() => void pedir()}>
            {ocupado ? t.actualizando : t.actualizar}
          </Boton>
        </div>
        <h1>{textos.barra.motores}</h1>
        <p className="motores-detalle">{t.detalle}</p>
        {error && <p role="alert">{error}</p>}
        {!motores && <p>{t.revisando}</p>}
        {motores?.map((m) => {
          const cuota = cuotas[m.ia];
          const agotada = sinCuota(cuota, ahora);
          const nombre = textos.ias[m.ia];
          const grupos = [...new Set(cuota?.ventanas.map((v) => v.grupo))];
          return (
            <section key={m.ia} className={`motor ia-${m.ia}`} aria-label={nombre}>
              <h2>
                {nombre}
                {agotada && <small>{agotada.hasta ? t.sinCuotaHasta(hora(agotada.hasta)) : t.sinCuota}</small>}
              </h2>
              {m.version && <p>{t.version(m.version)}</p>}
              {m.problema && <p className="agotada">{m.problema}</p>}
              {m.version && cuentas?.(m.ia)}
              {grupos.map((grupo) => (
                <div key={grupo ?? ""}>
                  {grupo && <h3>{grupo}</h3>}
                  {cuota!.ventanas
                    .filter((v) => v.grupo === grupo)
                    .map((v, i) => (
                      <Medidor
                        key={i}
                        ia={m.ia}
                        ventana={v}
                        ahora={ahora}
                        detalle={
                          vencida(v, ahora)
                            ? undefined
                            : v.reinicio === null
                              ? t.sinReinicio
                              : (llena(v, ahora) ? t.vuelve : t.reinicia)(hora(v.reinicio))
                        }
                      />
                    ))}
                </div>
              ))}
              {!cuota?.ventanas.length && <p>{t.noInforma[m.ia] ?? t.noDisponible}</p>}
              {gastos[m.ia] && <Tope ia={m.ia} gasto={gastos[m.ia]!} ahora={ahora} alPoner={(tope) => alPonerTope(m.ia, tope)} />}
              {!t.noInforma[m.ia] && (
                <p className="medidor-nota">
                  {cuota?.leida ? t.informado(nombre, t.hace(Math.max(0, Math.floor((ahora - cuota.leida) / 60_000)))) : t.sinInforme(nombre)}
                </p>
              )}
              {cuota?.problema && !t.noInforma[m.ia] && (
                <p className="agotada">
                  {t.problema} {visible(cuota.problema)}
                </p>
              )}
            </section>
          );
        })}
      </div>
      {panel}
    </div>
  );
}
