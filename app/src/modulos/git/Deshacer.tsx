import { useCallback, useEffect, useState } from "react";
import type { Deshacible } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import "./cambios.css";

const t = textos.deshacer;
const NOMBRADOS = 8;

type Props = {
  puente: Puente;
  hilo: number;
  /** Con alguien trabajando no se puede. */
  ocupado: boolean;
  /** Otra lectura de los cambios. */
  version: number;
  alCambiar: () => void;
  alCerrar: () => void;
};

/** Regresar los archivos a como estaban antes del último turno, viendo antes cuáles. Se abre desde «Más». */
export function Deshacer({ puente, hilo, ocupado, version, alCambiar, alCerrar }: Props) {
  // `undefined`: todavía no se sabe.
  const [hay, setHay] = useState<Deshacible | null | undefined>();
  const [haciendo, setHaciendo] = useState(false);
  const [nota, setNota] = useState<string | null>(null);

  const leer = useCallback(() => puente.deshacible(hilo).then(setHay, () => setHay(null)), [puente, hilo]);
  useEffect(() => void leer(), [leer, version]);

  async function hacer(que: () => Promise<string[]>) {
    setHaciendo(true);
    setNota(null);
    try {
      const quedan = await que();
      alCambiar();
      await leer();
      if (quedan.length) setNota(t.quedan(quedan.slice(0, NOMBRADOS).map(visible), quedan.length));
      else alCerrar();
    } catch (e) {
      setNota(explicar(e));
    } finally {
      setHaciendo(false);
    }
  }

  const frenado = ocupado || haciendo;
  const { deshacer = null, rehacer = null, cambios } = hay ?? {};
  return (
    <section className="vidrio denso deshacer" role="dialog" aria-label={t.titulo}>
      <h2>{hay === undefined ? t.mirando : deshacer !== null && cambios ? t.pregunta(cambios.total) : rehacer !== null ? t.rehacerPregunta : t.nada}</h2>
      {deshacer !== null && cambios && (
        <>
          <ul>
            {cambios.archivos.slice(0, NOMBRADOS).map((a) => (
              <li key={a.ruta}>
                <code>{visible(a.ruta)}</code> <small className="apoyo">{t.volvera[a.clase]}</small>
              </li>
            ))}
          </ul>
          {cambios.total > NOMBRADOS && <p>{t.masArchivos(cambios.total - NOMBRADOS)}</p>}
          <p className="apoyo">{t.detalle}</p>
        </>
      )}
      {nota && <p role="alert">{nota}</p>}
      <div className="deshacer-botones">
        {deshacer !== null && (
          <Boton variante="principal" disabled={frenado} onClick={() => void hacer(() => puente.deshacer(hilo, deshacer))}>
            {t.si}
          </Boton>
        )}
        {rehacer !== null && (
          <Boton disabled={frenado} onClick={() => void hacer(() => puente.rehacer(hilo, rehacer))}>
            {t.rehacer}
          </Boton>
        )}
        <Boton autoFocus disabled={haciendo} onClick={alCerrar}>
          {deshacer !== null ? t.no : t.cerrar}
        </Boton>
      </div>
    </section>
  );
}
