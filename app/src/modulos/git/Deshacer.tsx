import { useCallback, useEffect, useState } from "react";
import type { Deshacible } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";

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
};

/** Regresar los archivos a como estaban antes del último turno, viendo antes cuáles. */
export function Deshacer({ puente, hilo, ocupado, version, alCambiar }: Props) {
  const [hay, setHay] = useState<Deshacible | null>(null);
  const [viendo, setViendo] = useState(false);
  const [haciendo, setHaciendo] = useState(false);
  const [nota, setNota] = useState<string | null>(null);

  const leer = useCallback(() => puente.deshacible(hilo).then(setHay, () => setHay(null)), [puente, hilo]);
  useEffect(() => void leer(), [leer, version]);

  async function hacer(que: () => Promise<string[]>) {
    setHaciendo(true);
    setNota(null);
    try {
      const quedan = await que();
      if (quedan.length) setNota(t.quedan(quedan.slice(0, NOMBRADOS).map(visible), quedan.length));
      setViendo(false);
      alCambiar();
      await leer();
    } catch (e) {
      setNota(explicar(e));
    } finally {
      setHaciendo(false);
    }
  }

  if (!hay || (hay.deshacer === null && hay.rehacer === null && !nota)) return null;
  const { deshacer, rehacer, cambios } = hay;
  const frenado = ocupado || haciendo;
  return (
    <section className="cambios-deshacer" aria-label={t.titulo}>
      {viendo && deshacer !== null ? (
        <>
          <p>{t.pregunta(cambios.total)}</p>
          <ul>
            {cambios.archivos.slice(0, NOMBRADOS).map((a) => (
              <li key={a.ruta}>
                <code>{visible(a.ruta)}</code> <small>{t.volvera[a.clase]}</small>
              </li>
            ))}
          </ul>
          {cambios.total > NOMBRADOS && <p>{t.masArchivos(cambios.total - NOMBRADOS)}</p>}
          <small>{t.detalle}</small>
          <div className="cambios-deshacer-botones">
            <Boton disabled={frenado} onClick={() => void hacer(() => puente.deshacer(hilo, deshacer))}>
              {t.si}
            </Boton>
            <Boton disabled={haciendo} onClick={() => setViendo(false)}>
              {t.no}
            </Boton>
          </div>
        </>
      ) : (
        <div className="cambios-deshacer-botones">
          {deshacer !== null && (
            <Boton disabled={frenado} onClick={() => setViendo(true)}>
              {t.accion}
            </Boton>
          )}
          {rehacer !== null && (
            <Boton disabled={frenado} onClick={() => void hacer(() => puente.rehacer(hilo, rehacer))}>
              {t.rehacer}
            </Boton>
          )}
        </div>
      )}
      {nota && <p role="alert">{nota}</p>}
    </section>
  );
}
