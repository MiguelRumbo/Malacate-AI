import { ArrowDown, ArrowUp, ChevronRight } from "lucide-react";
import { useState } from "react";
import type { Ia, Informe, Por, Suma } from "../../contratos";
import { textos } from "../../textos/es";
import { conPrecio, dato, dinero, informo, numero, tiempo, tokens } from "../../ui/formato";
import { deCache } from "./leer";

const t = textos.consumo;
export type Grupo = keyof typeof t.por & Por;

/** `null` es «no se sabe»: al ordenar queda al final. */
const VALORES: ((s: Suma) => number | null)[] = [(s) => (informo(s) ? tokens(s) : null), (s) => s.trabajo, (s) => (conPrecio(s) ? s.equivalente : null)];

type Props = {
  informe: Informe;
  por: Grupo;
  nombre: (clave: string) => string;
  /** El color del borde de cada fila: las IAs que la hicieron. */
  ias: (clave: string) => Ia[];
  /** `null`: esa fila no lleva a ninguna parte. */
  alVer: (clave: string) => (() => void) | null;
};

export function Detalle({ informe, por, nombre, ias, alVer }: Props) {
  const [orden, setOrden] = useState({ columna: 0, sube: false });
  const filas = [...informe.filas].sort((a, b) => {
    const [x, y] = [a, b].map((f) => VALORES[orden.columna]!(f.suma));
    if (x == null || y == null) return x == null ? (y == null ? 0 : 1) : -1;
    return orden.sube ? x - y : y - x;
  });
  const Flecha = orden.sube ? ArrowUp : ArrowDown;
  return (
    <div className="consumo-tabla">
      <table className="consumo-detalle">
        <caption className="solo-lectores">{t.detalleTitulo(t.por[por])}</caption>
        <thead>
          <tr>
            <th scope="col">{t.por[por]}</th>
            {[t.tokens, t.trabajo, t.siFueraPorApi].map((c, i) => {
              const suyo = orden.columna === i;
              return (
                <th key={c} scope="col" aria-sort={suyo ? (orden.sube ? "ascending" : "descending") : undefined}>
                  <button type="button" onClick={() => setOrden({ columna: i, sube: suyo ? !orden.sube : false })}>
                    {c} {suyo && <Flecha size={12} aria-hidden="true" />}
                  </button>
                </th>
              );
            })}
            <th aria-hidden="true" />
          </tr>
        </thead>
        <tbody>
          {filas.map((f) => {
            const ver = f.clave === null ? null : alVer(f.clave);
            const llamado = f.clave === null ? t.sinDato : nombre(f.clave);
            const cache = deCache(f.suma);
            return (
              <tr key={f.clave ?? ""} className={ver ? "abre" : undefined} onClick={ver ?? undefined}>
                <th scope="row">
                  <span className="consumo-riel" aria-hidden="true">
                    {(f.clave === null ? [] : ias(f.clave)).map((ia) => (
                      <i key={ia} className={`ia-${ia}`} />
                    ))}
                  </span>
                  <span>
                    {ver ? (
                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          ver();
                        }}
                      >
                        {llamado}
                      </button>
                    ) : (
                      llamado
                    )}
                    <small>
                      {[
                        t.turnosN(f.suma.turnos, numero(f.suma.turnos)),
                        cache !== null && informo(f.suma) && t.dLaCache(numero(cache * 100)),
                        informo(f.suma) && f.suma.sin_tokens > 0 && t.faltanTokens(f.suma.sin_tokens),
                      ]
                        .filter(Boolean)
                        .join(", ")}
                    </small>
                  </span>
                </th>
                <td>
                  <strong>{dato(f.suma, tokens(f.suma))}</strong>
                </td>
                <td>{tiempo(f.suma, f.suma.trabajo)}</td>
                <td>
                  {dinero(f.suma)}
                  {conPrecio(f.suma) && f.suma.sin_precio > 0 && <small>{t.sinPrecioTurnos(f.suma.sin_precio)}</small>}
                </td>
                <td>{ver && <ChevronRight size={16} aria-hidden="true" />}</td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
