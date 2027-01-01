import { useState } from "react";
import type { Hallazgo, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { NombreIa } from "../../ui/NombreIa";
import { Tarjeta } from "../../ui/Tarjeta";
import { cifra, numero } from "../../ui/formato";

const t = textos.consumo.anterior;
const fecha = (ms: number) => new Date(ms).toLocaleDateString("es-MX", { day: "numeric", month: "long", year: "numeric" });

/** Sumar lo que se usó antes de Malacate. Nada se lee hasta que la persona lo pide. Se usa con `key` del proyecto. */
export function Anterior({ puente, proyecto, alCambiar, alCerrar }: { puente: Puente; proyecto: Proyecto; alCambiar: () => void; alCerrar: () => void }) {
  const [hallado, setHallado] = useState<Hallazgo | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function hacer(que: () => Promise<Hallazgo>, cambia: boolean) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      setHallado(await que());
      if (cambia) alCambiar();
    } catch (e) {
      setError(typeof e === "string" ? visible(e) : explicar(e));
    }
    setOcupado(false);
  }

  return (
    <Tarjeta vidrio="denso" className="consumo-anterior" titulo={t.titulo} nota={t.detalle(proyecto.nombre)} aparte={<Boton onClick={alCerrar}>{textos.consumo.cerrar}</Boton>}>
      {!hallado ? (
        <Boton aria-disabled={ocupado} onClick={() => void hacer(() => puente.buscarConsumoAnterior(proyecto.id), false)}>
          {ocupado ? t.buscando : t.buscar}
        </Boton>
      ) : (
        <>
          {hallado.anteriores.length ? (
            <ul>
              {hallado.anteriores.map((a) => (
                <li key={a.ia}>
                  <NombreIa ia={a.ia} />
                  <span>{t.hay(numero(a.turnos), numero(a.sesiones), cifra(a.tokens))}</span>
                  <small>{t.entre(fecha(a.desde), fecha(a.hasta))}</small>
                </li>
              ))}
            </ul>
          ) : (
            <p>{t.nada}</p>
          )}
          {hallado.saltados > 0 && <p>{t.saltados(hallado.saltados)}</p>}
          <p>{t.falta}</p>
          <div className="consumo-fila">
            {hallado.anteriores.length > 0 && (
              <Boton variante={hallado.sumados ? "secundario" : "principal"} aria-disabled={ocupado} onClick={() => void hacer(() => puente.sumarConsumoAnterior(proyecto.id), true)}>
                {hallado.sumados ? t.otraVez : t.sumar}
              </Boton>
            )}
            {hallado.sumados > 0 && (
              <>
                <Boton aria-disabled={ocupado} onClick={() => void hacer(() => puente.quitarConsumoAnterior(proyecto.id).then(() => ({ ...hallado, sumados: 0 })), true)}>
                  {t.quitar}
                </Boton>
                <span role="status">{t.sumados(hallado.sumados)}</span>
              </>
            )}
          </div>
        </>
      )}
      {error && <p role="alert">{error}</p>}
    </Tarjeta>
  );
}
