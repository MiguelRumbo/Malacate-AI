import type { Informe, Suma } from "../../contratos";
import { textos } from "../../textos/es";
import { Barras } from "./Barras";
import { duracion, numero, tiempo } from "../../ui/formato";
import { deIa, porIa } from "./Tipos";

const t = textos.consumo;
const HORAS = Array.from({ length: 24 }, (_, i) => String(i).padStart(2, "0"));

function Celdas({ suma }: { suma: Suma }) {
  return (
    <>
      <td>{numero(suma.turnos)}</td>
      <td>
        {tiempo(suma, suma.trabajo)}
      </td>
      <td>{tiempo(suma, suma.reloj)}</td>
      <td>{tiempo(suma, suma.espera_permiso)}</td>
      <td>{tiempo(suma, suma.espera_cuota)}</td>
    </>
  );
}

export function Tiempo({ ia, hora }: { ia: Informe; hora: Informe }) {
  const horas = new Map(hora.filas.map((f) => [f.clave, f.suma.trabajo]));
  const puntos = HORAS.map((h) => {
    const ms = horas.get(h) ?? 0;
    return { clave: h, rotulo: `${h}:00`, valor: ms, texto: horas.has(h) ? duracion(ms) : "" };
  });
  const pico = puntos.reduce((m, p) => (p.valor > m.valor ? p : m));
  return (
    <>
      <h3>{t.tiempo(duracion(ia.total.trabajo), duracion(ia.total.reloj))}</h3>
      <small>{t.porQueDifieren}</small>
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
                <Celdas suma={f.suma} />
              </tr>
            ))}
          </tbody>
          <tfoot>
            <tr>
              <th scope="row">{t.total}</th>
              <Celdas suma={ia.total} />
            </tr>
          </tfoot>
        </table>
      </div>
      <small>{t.relojNoSuma}</small>
      {pico.valor > 0 && (
        <>
          <h3>{t.horaPico(pico.clave)}</h3>
          <Barras titulo={t.porHora} columna={t.horaColumna} puntos={puntos} />
        </>
      )}
    </>
  );
}
