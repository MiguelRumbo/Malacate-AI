import { useCallback, useEffect, useState } from "react";
import type { EscritorioDeIa } from "../../contratos";
import type { Puente } from "../../puente";
import { explicarEscritorio, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Imagen } from "../../ui/Imagen";
import "./escritorio.css";

const t = textos.escritorio.barra;
const CADA = 1000;

type Props = { puente: Puente; hilo: number; /** Solo entonces puede usarla. */ trabaja: boolean };

/** La ventana que se le prestó a la IA de este hilo: qué ve, qué hace y cómo quitársela. Se usa con `key` del hilo. */
export function EscritorioIa({ puente, hilo, trabaja }: Props) {
  const [suyo, setSuyo] = useState<EscritorioDeIa | null>(null);
  const [error, setError] = useState<string | null>(null);
  const leer = useCallback(() => puente.escritorioDeIa(hilo).then(setSuyo), [puente, hilo]);
  // Lo distingue el número: la dirección siempre es la misma.
  const recorte = useCallback(() => puente.recorteDeIa(hilo), [puente, hilo]);
  useEffect(() => {
    void leer().catch(() => {});
    if (!trabaja) return;
    const reloj = setInterval(() => void leer().catch(() => {}), CADA);
    return () => clearInterval(reloj);
  }, [leer, trabaja]);

  if (!suyo) return null;
  const hacer = (que: Promise<void>) => {
    setError(null);
    void que.then(leer).catch((e) => setError(explicarEscritorio(e)));
  };
  const app = visible(suyo.app);
  const nombre = suyo.tomada ? t.tuya(app) : trabaja ? t.usa(app) : t.puede(app);
  return (
    <section className="escritorio-ia vidrio denso" aria-label={nombre}>
      {suyo.recorte !== null && <Imagen entera leer={recorte} id={suyo.recorte} nombre={t.loQueVe} />}
      <div>
        <strong>{nombre}</strong>
        <span>{suyo.tomada ? t.espera : visible(suyo.ultimo ?? suyo.titulo)}</span>
        {trabaja && !suyo.tomada && <span>{t.mueve}</span>}
        {error && <span role="alert">{error}</span>}
      </div>
      {(trabaja || suyo.tomada) && (
        <Boton variante={suyo.tomada ? "principal" : "secundario"} onClick={() => hacer(puente.tomarEscritorio(hilo, !suyo.tomada))}>
          {suyo.tomada ? t.devolver : t.tomar}
        </Boton>
      )}
      <Boton onClick={() => hacer(puente.quitarVentana(hilo))}>{t.quitar}</Boton>
    </section>
  );
}
