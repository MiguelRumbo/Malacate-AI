import { useCallback, useEffect, useState } from "react";
import type { Donde, Recorrida } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Recorrido, useCapturas } from "../../ui/Recorrido";

const t = textos.recorrido;

/** El de un hilo, encima de sus cambios. Se pide con un botón porque gasta un mensaje. */
export function ElRecorrido({ puente, hilo, version, ocupado, alAbrir }: { puente: Puente; hilo: number; version: number; ocupado: boolean; alAbrir: (tramo: Donde) => void }) {
  const [hecho, setHecho] = useState<Recorrida | null>(null);
  const [visto, setVisto] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [pidiendo, setPidiendo] = useState(false);
  const capturas = useCapturas(puente.capturas, hilo, version);

  const leer = useCallback(() => puente.recorrido(hilo).then(setHecho), [puente, hilo]);
  useEffect(() => void leer().catch(() => {}), [leer, version, ocupado]);

  async function pedir() {
    setPidiendo(true);
    setError(null);
    try {
      await puente.pedirRecorrido(hilo);
      setVisto(true);
    } catch (e) {
      setError(explicar(e));
    }
    setPidiendo(false);
  }

  return (
    <section className="recorrido-caja" aria-label={t.titulo}>
      <div className="recorrido-cabecera">
        <Boton disabled={ocupado || pidiendo} title={t.gasta} onClick={() => void pedir()}>
          {hecho ? t.otraVez : t.pedir}
        </Boton>
        {hecho && (
          <Boton aria-expanded={visto} onClick={() => setVisto(!visto)}>
            {visto ? t.ocultar : t.ver}
          </Boton>
        )}
        {!hecho && <small>{t.gasta}</small>}
      </div>
      {error && <p role="alert">{error}</p>}
      {hecho && visto && (
        <>
          {hecho.viejo && <p className="recorrido-viejo">{t.viejo}</p>}
          <Recorrido leer={puente.imagen} recorrido={hecho.recorrido} capturas={capturas} alAbrir={alAbrir} />
        </>
      )}
    </section>
  );
}
