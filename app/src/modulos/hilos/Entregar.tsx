import { useEffect, useState } from "react";
import type { Hilo, Juntada } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";

const t = textos.juntar;
const MOSTRADOS = 12;

type Falta = { cambios: number; adelante: number | null };

/** Antes de terminar un hilo dice qué se queda en su copia y ofrece llevarlo al proyecto. Se usa con `key` del hilo. */
export function Entregar({ puente, hilo, alCerrar }: { puente: Puente; hilo: Hilo; alCerrar: () => void }) {
  /** `undefined` mientras se revisa; `null`, no se pudo saber. */
  const [falta, setFalta] = useState<Falta | null | undefined>(undefined);
  const [ocupado, setOcupado] = useState(false);
  const [hecho, setHecho] = useState<Juntada | null>(null);
  const [error, setError] = useState<string | null>(null);
  const abierto = hilo.situacion === "Abierto";

  useEffect(() => {
    let vivo = true;
    puente.copias(hilo.proyecto).then(
      (copias) => {
        const estado = copias.find((c) => c.carpeta === hilo.copia)?.estado;
        if (vivo) setFalta(estado?.tipo === "Sana" ? estado.dato : null);
      },
      () => vivo && setFalta(null),
    );
    return () => void (vivo = false);
  }, [puente, hilo.proyecto, hilo.copia]);

  async function hacer(juntar: boolean) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      const junta = juntar ? await puente.juntarHilo(hilo.id) : null;
      setHecho(junta);
      if (junta?.choca.length) return;
      if (abierto) await puente.terminarHilo(hilo.id);
      if (!junta) alCerrar();
    } catch (e) {
      setError(explicar(e));
    } finally {
      setOcupado(false);
    }
  }

  const nada = falta?.cambios === 0 && falta.adelante === 0;
  const listo = hecho && !hecho.choca.length;
  return (
    <section className="app-juntar" aria-label={t.titulo}>
      <div role="status">
        {listo ? (
          <p>{t.listo(hecho.archivos, visible(hecho.rama))}</p>
        ) : hecho ? (
          <>
            <p>{t.choca(hecho.choca.length, visible(hecho.rama))}</p>
            <ul>
              {hecho.choca.slice(0, MOSTRADOS).map((ruta) => (
                <li key={ruta}>
                  <code>{visible(ruta)}</code>
                </li>
              ))}
              {hecho.choca.length > MOSTRADOS && <li>{textos.cambios.primeros(MOSTRADOS, hecho.choca.length)}</li>}
            </ul>
          </>
        ) : (
          <p>{falta === undefined ? t.revisando : falta === null ? t.noSeSabe : nada ? t.nada : t.falta(falta.cambios, falta.adelante)}</p>
        )}
      </div>
      {!hecho && falta !== undefined && !nada && <small>{t.explica}</small>}
      {error && <p role="alert">{error}</p>}
      <div className="equipo-botones">
        {!listo && falta !== undefined && !nada && (
          <Boton variante="principal" disabled={ocupado} onClick={() => void hacer(true)}>
            {ocupado ? t.juntando : abierto ? t.yTerminar : t.boton}
          </Boton>
        )}
        {!listo && abierto && falta !== undefined && (
          <Boton variante={nada ? "principal" : "secundario"} disabled={ocupado} onClick={() => void hacer(false)}>
            {nada ? textos.abrirHilo.entregar : t.solo}
          </Boton>
        )}
        <Boton disabled={ocupado} onClick={alCerrar}>
          {listo ? t.cerrar : t.cancelar}
        </Boton>
      </div>
    </section>
  );
}
