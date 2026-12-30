import type { Informe, Suma } from "../../contratos";
import { textos } from "../../textos/es";
import { Barras } from "./Barras";
import { duracion, numero, tiempo } from "../../ui/formato";
import { deIa, porIa } from "./Resumen";

const t = textos.consumo;
const HORAS = Array.from({ length: 24 }, (_, i) => String(i).padStart(2, "0"));

function Celdas({ suma, tope, clave }: { suma: Suma; tope: number; clave?: string | null }) {
  return (
    <>
      <td>{numero(suma.turnos)}</td>
      <td>
        {tope > 0 && <i className={`consumo-barra ia-${clave}`} style={{ width: `${(suma.trabajo / tope) * 80}px` }} aria-hidden="true" />}
        {tiempo(suma, suma.trabajo)}
      </td>
      <td>{tiempo(suma, suma.reloj)}</td>
      <td>{tiempo(suma, suma.espera_permiso)}</td>
      <td>{tiempo(suma, suma.espera_cuota)}</td>
    </>
  );
}

export function Tiempo({ ia, hora }: { ia: Informe; hora: Informe }) {
  const tope = Math.max(0, ...ia.filas.map((f) => f.suma.trabajo));
  const horas = new Map(hora.filas.map((f) => [f.clave, f.suma.trabajo]));
  const puntos = HORAS.map((h) => {
    const ms = horas.get(h) ?? 0;
    return { clave: h, rotulo: `${h}:00`, valor: ms, texto: horas.has(h) ? duracion(ms) : "" };
  });
  const pico = puntos.reduce((m, p) => (p.valor > m.valor ? p : m));
  return (
    <>
      <section>
        <h2>{t.tiempo(duracion(ia.total.trabajo), duracion(ia.total.reloj))}</h2>
        <p>{t.porQueDifieren}</p>
        <div className="consumo-tabla">
          <table>
            <caption className="solo-lectores">{t.tiempoPorIa}</caption>
            <thead>
              <tr>
                {["IA", t.turnos, t.trabajo, t.reloj, t.permiso, t.cuota].map((c) => (
                  <th key={c} scope="col">
                    {c}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {porIa(ia.filas).map((f) => (
                <tr key={f.clave ?? ""}>
                  <th scope="row">{deIa(f.clave)}</th>
                  <Celdas suma={f.suma} tope={tope} clave={f.clave} />
                </tr>
              ))}
            </tbody>
            <tfoot>
              <tr>
                <th scope="row">{t.total}</th>
                <Celdas suma={ia.total} tope={0} />
              </tr>
            </tfoot>
          </table>
        </div>
        <small>{t.relojNoSuma}</small>
        {ia.total.anteriores > 0 && <small>{t.anterior.enInforme(ia.total.anteriores)}</small>}
      </section>
      {pico.valor > 0 && (
        <section>
          <h2>{t.horaPico(pico.clave)}</h2>
          <Barras titulo={t.porHora} columna={t.horaColumna} puntos={puntos} />
        </section>
      )}
    </>
  );
}
