import type { ReactNode } from "react";
import type { Fila, Ia, Informe, Suma } from "../../contratos";
import { textos } from "../../textos/es";
import { NombreIa } from "../../ui/NombreIa";
import { dato, informo, numero, tokens, usd } from "../../ui/formato";

const t = textos.consumo;
const TIPOS = ["cache_leida", "entrada_nueva", "cache_escrita", "salida"] as const;
const IAS = Object.keys(textos.ias);

/** Siempre en el mismo orden: no es una clasificación. */
export const porIa = (filas: Fila[]) => [...filas].sort((a, b) => IAS.indexOf(a.clave!) - IAS.indexOf(b.clave!));

export const deIa = (clave: string | null) => (clave && clave in textos.ias ? <NombreIa ia={clave as Ia} /> : t.sinDato);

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
      <td>
        <strong>{dato(suma, tokens(suma))}</strong>
      </td>
    </tr>
  );
}

/** Lo leído, lo escrito y lo que salió de la caché, por IA. */
export function Tipos({ informe }: { informe: Informe }) {
  const total = informe.total;
  const todos = tokens(total);
  return (
    <>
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
            {porIa(informe.filas).map((f) => (
              <FilaTokens key={f.clave ?? ""} nombre={deIa(f.clave)} suma={f.suma} />
            ))}
          </tbody>
          <tfoot>
            <FilaTokens nombre={t.total} suma={total} />
          </tfoot>
        </table>
      </div>
      {total.ahorro_cache !== 0 && <small>{total.ahorro_cache < 0 ? t.costo(usd(-total.ahorro_cache)) : t.ahorro(usd(total.ahorro_cache))}.</small>}
    </>
  );
}
