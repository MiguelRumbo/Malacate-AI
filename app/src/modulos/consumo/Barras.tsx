import { textos } from "../../textos/es";

export type Punto = { clave: string; rotulo: string; valor: number; texto: string };

/** El dibujo es para la vista; los mismos datos van en la tabla. La más alta va en tinta. */
export function Barras({ titulo, columna, puntos, sinTabla }: { titulo: string; columna: string; puntos: Punto[]; sinTabla?: boolean }) {
  const tope = Math.max(1, ...puntos.map((p) => p.valor));
  return (
    <div className="barras">
      <div className="barras-dibujo" aria-hidden="true">
        {puntos.map((p) => (
          <div key={p.clave} title={`${p.rotulo}: ${p.texto || textos.consumo.nada}`}>
            <i className={p.valor === tope ? "mayor" : undefined} style={{ height: `${(p.valor / tope) * 100}%` }} />
          </div>
        ))}
      </div>
      {puntos.length > 0 && (
        <p className="barras-rotulos" aria-hidden="true">
          <small>{puntos[0]!.rotulo}</small>
          <small>{puntos.length > 1 && puntos.at(-1)!.rotulo}</small>
        </p>
      )}
      <details className={sinTabla ? "solo-lectores" : undefined}>
        <summary>{textos.consumo.verTabla}</summary>
        <table>
          <caption className="solo-lectores">{titulo}</caption>
          <thead>
            <tr>
              <th scope="col">{columna}</th>
              <th scope="col">{titulo}</th>
            </tr>
          </thead>
          <tbody>
            {puntos
              .filter((p) => p.texto)
              .map((p) => (
                <tr key={p.clave}>
                  <th scope="row">{p.rotulo}</th>
                  <td>{p.texto}</td>
                </tr>
              ))}
          </tbody>
        </table>
      </details>
    </div>
  );
}
