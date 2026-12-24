import { textos } from "../../textos/es";

export type Punto = { clave: string; rotulo: string; valor: number; texto: string };

/** El dibujo es para la vista; los mismos datos van en la tabla. */
export function Barras({ titulo, columna, puntos }: { titulo: string; columna: string; puntos: Punto[] }) {
  const tope = Math.max(1, ...puntos.map((p) => p.valor));
  const cada = Math.ceil(puntos.length / 6);
  return (
    <>
      <div className="barras" aria-hidden="true">
        {puntos.map((p, i) => (
          <div key={p.clave} title={`${p.rotulo}: ${p.texto}`}>
            <span>
              <i style={{ height: `${(p.valor / tope) * 100}%` }} />
            </span>
            <small>{i % cada === 0 ? p.rotulo : ""}</small>
          </div>
        ))}
      </div>
      <details>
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
    </>
  );
}
