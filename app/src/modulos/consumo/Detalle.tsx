import { ArrowDown, ArrowUp, ArrowUpDown, Download } from "lucide-react";
import { useState } from "react";
import type { Fila, Informe, Por, Suma } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Pestanas } from "../../ui/Pestanas";
import { conPrecio, dato, dinero, entrada, fecha, informo, numero, tiempo, tokens } from "../../ui/formato";

const t = textos.consumo;
export type Grupo = keyof typeof t.por & Por;

const parte = (s: Suma) => (s.cache_leida !== null && entrada(s) > 0 ? s.cache_leida / entrada(s) : null);

/** `null` es «no se sabe»: al ordenar queda al final. */
const VALORES: ((s: Suma) => number | null)[] = [
  (s) => s.turnos,
  (s) => s.trabajo,
  (s) => (informo(s) ? tokens(s) : null),
  parte,
  (s) => (conPrecio(s) ? s.equivalente : null),
];

type Props = {
  informe: Informe;
  por: Grupo;
  grupos: Grupo[];
  alAgrupar: (por: Grupo) => void;
  nombre: (clave: string) => string;
  alExportar: () => void;
};

export function Detalle({ informe, por, grupos, alAgrupar, nombre, alExportar }: Props) {
  const [orden, setOrden] = useState<{ columna: number; sube: boolean } | null>(null);
  const tope = Math.max(1, ...informe.filas.map((f) => tokens(f.suma)));
  const filas = orden
    ? [...informe.filas].sort((a, b) => {
        const [x, y] = [a, b].map((f) => VALORES[orden.columna]!(f.suma));
        if (x == null || y == null) return x == null ? (y == null ? 0 : 1) : -1;
        return orden.sube ? x - y : y - x;
      })
    : informe.filas;
  const columnas = [t.turnos, t.tiempoColumna, t.tokens, t.deCache, t.equivalente];
  const celdas = ({ suma }: Pick<Fila, "suma">, barra: boolean) => {
    const cache = parte(suma);
    return (
      <>
        <td>{numero(suma.turnos)}</td>
        <td>{tiempo(suma, suma.trabajo)}</td>
        <td>
          {barra && informo(suma) && <i className="consumo-barra" style={{ width: `${(tokens(suma) / tope) * 80}px` }} aria-hidden="true" />}
          {dato(suma, tokens(suma))}
          {informo(suma) && suma.sin_tokens > 0 && <small>{t.faltanTokens(suma.sin_tokens)}</small>}
        </td>
        <td>{cache === null || !informo(suma) ? t.sinDato : `${numero(cache * 100)} %`}</td>
        <td>
          {dinero(suma)}
          {barra && conPrecio(suma) && suma.sin_precio > 0 && <small>{t.sinPrecioTurnos(suma.sin_precio)}</small>}
        </td>
      </>
    );
  };
  return (
    <section>
      <h2>{t.detalleTitulo(t.por[por])}</h2>
      <p>
        <strong>{t.noPagaste}</strong>
      </p>
      {informe.precios && <small>{t.precios(fecha(informe.precios))}</small>}
      {informe.total.sin_precio > 0 && <small>{t.sinPrecioTurnos(informe.total.sin_precio)}</small>}
      {informe.total.anteriores > 0 && <small>{t.anterior.enInforme(informe.total.anteriores)}</small>}
      {informe.total.sin_tokens > 0 && <small>{t.sinTokens(informe.total.sin_tokens)}</small>}
      {informe.total.estimado && <small>{t.porQueEstimado}</small>}
      <div className="consumo-fila">
        <span>{t.agrupar}</span>
        <Pestanas juntas etiqueta={t.agrupar} opciones={grupos.map((id) => ({ id, nombre: t.por[id] }))} valor={por} alElegir={alAgrupar} />
        <Boton className="consumo-exportar" title={t.exportarDetalle} onClick={alExportar}>
          <Download size={16} aria-hidden="true" /> {t.exportar}
        </Boton>
      </div>
      {por === "Modelo" && <p>{t.noSuman}</p>}
      <div className="consumo-tabla">
        <table>
          <caption className="solo-lectores">{t.detalleTitulo(t.por[por])}</caption>
          <thead>
            <tr>
              <th scope="col">{t.por[por]}</th>
              {columnas.map((c, i) => {
                const suyo = orden?.columna === i ? orden : null;
                const Flecha = !suyo ? ArrowUpDown : suyo.sube ? ArrowUp : ArrowDown;
                return (
                  <th key={c} scope="col" aria-sort={suyo ? (suyo.sube ? "ascending" : "descending") : undefined}>
                    <button type="button" onClick={() => setOrden({ columna: i, sube: suyo ? !suyo.sube : false })}>
                      {c} <Flecha size={12} aria-hidden="true" />
                    </button>
                  </th>
                );
              })}
            </tr>
          </thead>
          <tbody>
            {filas.map((f) => (
              <tr key={f.clave ?? ""}>
                <th scope="row">{f.clave === null ? t.sinDato : nombre(f.clave)}</th>
                {celdas(f, true)}
              </tr>
            ))}
          </tbody>
          <tfoot>
            <tr>
              <th scope="row">{t.total}</th>
              {celdas({ suma: informe.total }, false)}
            </tr>
          </tfoot>
        </table>
      </div>
    </section>
  );
}
