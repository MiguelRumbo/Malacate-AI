import { useEffect, useState } from "react";
import type { DeLaNube } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Tarjeta } from "../../ui/Tarjeta";

const t = textos.nube;

/** Una sola vez: «Mandar a la nube» ya no está, y dónde siguen los trabajos que ya se habían mandado. */
export function AvisoNube({ puente, dato, alLeer }: { puente: Puente; dato: DeLaNube; alLeer: () => void }) {
  const [error, setError] = useState<string | null>(null);
  const { mandados } = dato;
  return (
    <Tarjeta titulo={t.titulo} nota={mandados.length ? t.detalle(mandados.length) : t.sinTrabajos}>
      {mandados.length > 0 && (
        <ul className="lista">
          {mandados.map((m) => (
            <li key={m.id} className="renglon">
              <div className={`renglon-texto ia-${m.ia}`}>
                <span>{visible(m.encargo)}</span>
                <small>{m.con_enlace ? textos.ias[m.ia] : `${textos.ias[m.ia]}. ${t.sinEnlace}`}</small>
              </div>
              {m.con_enlace && (
                <Boton aria-label={t.verCual(visible(m.encargo))} onClick={() => void puente.verEnLaNube(m.id).catch((e) => setError(explicar(e)))}>
                  {t.ver}
                </Boton>
              )}
            </li>
          ))}
        </ul>
      )}
      {error && <p role="alert">{error}</p>}
      <div className="tarjeta-pie">
        <Boton onClick={() => void puente.nubeLeida().then(alLeer, (e) => setError(explicar(e)))}>{t.entendido}</Boton>
      </div>
    </Tarjeta>
  );
}

/** `null` si nunca se usó o ya se leyó. */
export function useNube(puente: Puente) {
  const [dato, setDato] = useState<DeLaNube | null>(null);
  useEffect(() => void puente.deLaNube().then(setDato, () => {}), [puente]);
  return { dato, olvidar: () => setDato(null) };
}
