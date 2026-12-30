import { ChevronDown, ChevronRight } from "lucide-react";
import { Fragment, useEffect, useState } from "react";
import type { ClaseDeUso, FilaDeUso, InformeDeUsos, ParteDeUso, SumaDeUso } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { NombreIa } from "../../ui/NombreIa";
import { conPrecio, dato, dinero, fecha, informo, numero, tokens } from "../../ui/formato";

const t = textos.consumo;
const u = t.usos;
/** Cada clase es una sección. Contar otra cosa, como las lecturas de los archivos de IA, es agregarla aquí y en `textos`. */
const CLASES: ClaseDeUso[] = ["Skill", "Plugin", "Conector", "Subagente"];

type Props = {
  informe: InformeDeUsos;
  /** Sin un proyecto elegido, cada fila dice en cuáles se usó. */
  varios: boolean;
  proyecto: (id: number) => string;
  hilo: (id: number) => string;
  /** El agente que hace ese hilo, si tiene. */
  agente: (hilo: number) => string | null;
};

const Celdas = ({ suma }: { suma: SumaDeUso }) => (
  <>
    <td>
      {numero(suma.veces)}
      {suma.veces === 0 && <small>{u.heredada}</small>}
      {suma.fallas > 0 && <small>{u.fallas(suma.fallas)}</small>}
    </td>
    <td>{numero(suma.turnos)}</td>
    <td>
      {dato(suma, tokens(suma))}
      {informo(suma) && suma.sin_tokens > 0 && <small>{t.faltanTokens(suma.sin_tokens)}</small>}
      {informo(suma) && suma.sin_salida > 0 && <small>{u.sinSalida}</small>}
    </td>
    <td>
      {dinero(suma)}
      {conPrecio(suma) && suma.sin_precio > 0 && <small>{t.sinPrecioTurnos(suma.sin_precio)}</small>}
    </td>
  </>
);

const Cabeza = ({ primeras }: { primeras: string[] }) => (
  <thead>
    <tr>
      {[...primeras, u.veces, t.turnos, t.tokens, t.equivalente].map((c, i) => (
        <th key={c} scope="col" className={i < primeras.length ? "consumo-izquierda" : undefined}>
          {c}
        </th>
      ))}
    </tr>
  </thead>
);

const llamado = (f: FilaDeUso) => visible(f.nombre) || u.sinNombre;

export function Usos({ informe, varios, proyecto, hilo, agente }: Props) {
  const [abierta, setAbierta] = useState<string | null>(null);
  // Otro filtro trae otras filas: ninguna queda abierta.
  useEffect(() => setAbierta(null), [informe]);

  const quien = (p: ParteDeUso) =>
    [visible(hilo(p.hilo)), agente(p.hilo) && u.agente(visible(agente(p.hilo)!)), p.subagente !== null && u.subagente(visible(p.subagente) || u.sinNombre)]
      .filter(Boolean)
      .join(" · ");

  const fila = (f: FilaDeUso) => {
    const clave = JSON.stringify([f.clase, f.nombre, f.plugin]);
    const abre = abierta === clave;
    const Flecha = abre ? ChevronDown : ChevronRight;
    const lugares = [...new Set(f.partes.map((p) => proyecto(p.proyecto)))].map(visible);
    return (
      <Fragment key={clave}>
        <tr>
          <th scope="row">
            <button type="button" aria-expanded={abre} onClick={() => setAbierta(abre ? null : clave)}>
              <Flecha size={14} aria-hidden="true" /> {llamado(f)}
            </button>
            {f.plugin !== null && <small>{u.dePlugin(visible(f.plugin))}</small>}
            {varios && <small>{u.en(lugares)}</small>}
          </th>
          <Celdas suma={f.suma} />
        </tr>
        {abre && (
          <tr className="consumo-quien">
            <td colSpan={5}>
              <table>
                <caption>{u.quien(llamado(f))}</caption>
                <Cabeza primeras={[t.proyecto, u.quienColumna]} />
                <tbody>
                  {f.partes.map((p) => (
                    <tr key={JSON.stringify([p.proyecto, p.hilo, p.ia, p.subagente])}>
                      <th scope="row">{visible(proyecto(p.proyecto))}</th>
                      <td className="consumo-izquierda">
                        <NombreIa ia={p.ia} detalle={quien(p)} />
                      </td>
                      <Celdas suma={p.suma} />
                    </tr>
                  ))}
                </tbody>
              </table>
              {f.herramientas.length > 0 && <p>{u.herramientas(f.herramientas.map(([cual, n]) => `${visible(cual)} (${numero(n)})`).join(", "))}</p>}
            </td>
          </tr>
        )}
      </Fragment>
    );
  };

  return (
    <>
      <section>
        <p>{u.noSuman}</p>
        <p>
          <strong>{u.noPagaste}</strong>
        </p>
        {informe.precios && <small>{t.precios(fecha(informe.precios))}</small>}
        {informe.sin_anotar > 0 && <small>{u.sinAnotar(informe.sin_anotar)}</small>}
        {informe.filas.some((f) => f.suma.sin_tokens > 0) && <small>{u.sinTokens}</small>}
        {informe.filas.some((f) => f.suma.estimado) && <small>{t.porQueEstimado}</small>}
      </section>
      {CLASES.map((clase) => {
        const filas = informe.filas.filter((f) => f.clase === clase);
        const c = u.clases[clase];
        return (
          <section key={clase} aria-label={c.titulo}>
            <h2>{filas[0] ? c.lider(llamado(filas[0]), informo(filas[0].suma)) : c.titulo}</h2>
            <small>{c.detalle}</small>
            {filas.length === 0 ? (
              <p>{c.vacio}</p>
            ) : (
              <div className="consumo-tabla">
                <table className="consumo-usos">
                  <caption className="solo-lectores">{c.titulo}</caption>
                  <Cabeza primeras={[c.columna]} />
                  <tbody>{filas.map(fila)}</tbody>
                </table>
              </div>
            )}
          </section>
        );
      })}
      <details>
        <summary>{u.queDice}</summary>
        <div className="consumo-tabla">
          <table className="consumo-que-dice">
            <thead>
              <tr>
                {u.queDiceColumnas.map((c) => (
                  <th key={c} scope="col">
                    {c}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {u.queDiceFilas.map(([que, ...ias]) => (
                <tr key={que}>
                  <th scope="row">{que}</th>
                  {ias.map((dice, i) => (
                    <td key={i}>{dice}</td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <p>{u.fuera}</p>
      </details>
    </>
  );
}
