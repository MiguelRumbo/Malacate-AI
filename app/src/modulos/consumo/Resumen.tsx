import type { ReactNode } from "react";
import type { Fila, Ia, Informe, Suma } from "../../contratos";
import { textos } from "../../textos/es";
import { NombreIa } from "../../ui/NombreIa";
import { Barras, type Punto } from "./Barras";
import { cifra, conPrecio, dato, dinero, entrada, fecha, informo, numero, tokens, usd } from "../../ui/formato";

const t = textos.consumo;
const TIPOS = ["cache_leida", "entrada_nueva", "cache_escrita", "salida"] as const;
const IAS = Object.keys(textos.ias);

/** Siempre en el mismo orden: no es una clasificación. */
export const porIa = (filas: Fila[]) => [...filas].sort((a, b) => IAS.indexOf(a.clave!) - IAS.indexOf(b.clave!));

export const deIa = (clave: string | null) => (clave && clave in textos.ias ? <NombreIa ia={clave as Ia} /> : t.sinDato);

/** Los días entre el primero y el último, también los que no tienen nada. */
function porDia(filas: Fila[]): Punto[] {
  const dias = new Map(filas.flatMap((f) => (/^\d{4}-\d\d-\d\d$/.test(f.clave ?? "") ? [[f.clave!, f.suma] as const] : [])));
  const orden = [...dias.keys()].sort();
  const puntos: Punto[] = [];
  if (!orden.length) return puntos;
  const [a, m, d] = orden[0]!.split("-").map(Number);
  for (let i = 0; ; i++) {
    const hoy = new Date(a!, m! - 1, d! + i);
    const clave = [hoy.getFullYear(), hoy.getMonth() + 1, hoy.getDate()].map((n) => String(n).padStart(2, "0")).join("-");
    if (clave > orden.at(-1)!) return puntos;
    const suma = dias.get(clave);
    puntos.push({ clave, rotulo: fecha(clave, { day: "numeric", month: "short" }), valor: suma ? tokens(suma) : 0, texto: suma ? dato(suma, tokens(suma)) : "" });
  }
}

function FilaTokens({ nombre, suma }: { nombre: ReactNode; suma: Suma }) {
  return (
    <tr>
      <th scope="row">
        {nombre}
        {informo(suma) && suma.sin_tokens > 0 && <small>{t.faltanTokens(suma.sin_tokens)}</small>}
      </th>
      {TIPOS.map((tipo) => (
        <td key={tipo}>{dato(suma, suma[tipo])}</td>
      ))}
      <td>{dato(suma, tokens(suma))}</td>
    </tr>
  );
}

const ahorro = (s: Suma) => (s.ahorro_cache < 0 ? t.costoCorto(usd(-s.ahorro_cache)) : t.ahorroCorto(usd(s.ahorro_cache)));

export function Resumen({ ia, dia }: { ia: Informe; dia: Informe }) {
  const total = ia.total;
  const filas = porIa(ia.filas);
  const puntos = porDia(dia.filas);
  const pico = puntos.reduce<Punto | null>((m, p) => (p.valor > (m?.valor ?? 0) ? p : m), null);
  const todos = tokens(total);
  return (
    <>
      <section className="consumo-cabeza">
        <p>
          <strong>{dato(total, todos)}</strong>
          {t.enTurnos(total.turnos, numero(total.turnos))}
        </p>
        {total.cache_leida !== null && entrada(total) > 0 && (
          <div>
            <h2>{t.cache(Math.round((total.cache_leida / entrada(total)) * 10))}</h2>
            <p>{t.cacheDetalle(cifra(entrada(total)), cifra(total.cache_leida))}</p>
          </div>
        )}
      </section>
      {todos > 0 && (
        <div className="consumo-reparto" role="img" aria-label={t.reparto(TIPOS.map((x) => `${t.tipos[x]} ${numero(((total[x] ?? 0) / todos) * 100)} %`).join(", "))}>
          {TIPOS.map((x) => ((total[x] ?? 0) > 0 ? <span key={x} className={x} style={{ flexGrow: (total[x] ?? 0) / todos }} /> : null))}
        </div>
      )}
      <div className="consumo-tabla">
        <table>
          <caption className="solo-lectores">{t.porTipo}</caption>
          <thead>
            <tr>
              <th scope="col">IA</th>
              {TIPOS.map((x) => (
                <th key={x} scope="col">
                  <i className={x} aria-hidden="true" />
                  {t.tipos[x]}
                </th>
              ))}
              <th scope="col">{t.total}</th>
            </tr>
          </thead>
          <tbody>
            {filas.map((f) => (
              <FilaTokens key={f.clave ?? ""} nombre={deIa(f.clave)} suma={f.suma} />
            ))}
          </tbody>
          <tfoot>
            <FilaTokens nombre={t.total} suma={total} />
          </tfoot>
        </table>
      </div>
      {total.anteriores > 0 && <p>{t.anterior.enInforme(total.anteriores)}</p>}
      {total.sin_tokens > 0 && <p>{t.sinTokens(total.sin_tokens)}</p>}
      <div className="consumo-dos">
        {pico && (
          <section>
            <h2>{t.diaPico(pico.rotulo, pico.texto)}</h2>
            <Barras titulo={t.porDia} columna={t.dia} puntos={puntos} />
            <small>{t.diasVacios}</small>
          </section>
        )}
        <section>
          <h2>{t.equivalente}</h2>
          <p className="consumo-dinero">{dinero(total)}</p>
          <p>
            <strong>{t.noPagaste}</strong>
          </p>
          {conPrecio(total) && (
            <>
              <p>{total.ahorro_cache < 0 ? t.costo(usd(-total.ahorro_cache)) : t.ahorro(usd(total.ahorro_cache))}</p>
              <ul>
                {filas.map((f) => (
                  <li key={f.clave ?? ""}>
                    {deIa(f.clave)}
                    <span>
                      {dinero(f.suma)}
                      {conPrecio(f.suma) && ` · ${ahorro(f.suma)}`}
                    </span>
                  </li>
                ))}
              </ul>
            </>
          )}
          {ia.precios && <small>{t.precios(fecha(ia.precios))}</small>}
          {total.sin_precio > 0 && <small>{t.sinPrecioTurnos(total.sin_precio)}</small>}
          {total.estimado && <small>{t.porQueEstimado}</small>}
          <small>{t.noCompara}</small>
        </section>
      </div>
    </>
  );
}
