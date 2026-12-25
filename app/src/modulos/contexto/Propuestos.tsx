import { useState } from "react";
import type { Decision, Ensayo, Recuerdo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hace } from "../../ui/hora";

const t = textos.memoria;

type Props = {
  puente: Puente;
  recuerdos: Recuerdo[];
  nombreDe: (hilo: number) => string | null;
  /** `null`: comparar está apagado. */
  alEnsayar: ((ensayo: Ensayo) => void) | null;
  /** Con la decisión si se aceptó. */
  alResponder: (guardada: Decision | null) => Promise<void>;
};

/** Lo que propone una IA: ninguna lo recibe hasta que la persona lo acepta. */
export function Propuestos({ puente, recuerdos, nombreDe, alEnsayar, alResponder }: Props) {
  const [corrige, setCorrige] = useState<{ id: number; texto: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  if (!recuerdos.length) return null;

  async function responder(id: number, texto: string | null) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await alResponder(await puente.responderRecuerdo(id, texto));
      setCorrige(null);
    } catch (e) {
      const errores: Record<string, string> = t.errores;
      const { tipo } = (e ?? {}) as { tipo?: string };
      setError(errores[tipo ?? ""] ?? explicar(e));
      if (tipo === "NoExiste") await alResponder(null);
    }
    setOcupado(false);
  }

  return (
    <section className="propuestos" aria-label={t.propuestos(recuerdos.length)}>
      <h2>{t.propuestos(recuerdos.length)}</h2>
      <p>{t.propuestosDetalle}</p>
      {error && <p role="alert">{error}</p>}
      <ul>
        {recuerdos.map((r) => {
          const hilo = nombreDe(r.hilo);
          const texto = visible(r.texto);
          const abierto = corrige?.id === r.id ? corrige : null;
          return (
            <li key={r.id} className={`ia-${r.propuso}`}>
              <div>
                {abierto ? <textarea autoFocus rows={2} aria-label={t.campo} value={abierto.texto} onChange={(e) => setCorrige({ id: r.id, texto: e.target.value })} /> : <span>{texto}</span>}
                <small>
                  <span className="punto" aria-hidden="true" /> {textos.ias[r.propuso]}
                  {hilo && ` ${t.en(hilo)}`}, {hace(r.creado, Date.now())}
                </small>
              </div>
              <Boton variante="grana" disabled={ocupado} aria-label={`${t.aceptar}: ${texto}`} onClick={() => void responder(r.id, abierto?.texto ?? r.texto)}>
                {t.aceptar}
              </Boton>
              {abierto ? (
                <Boton onClick={() => setCorrige(null)}>{t.cancelar}</Boton>
              ) : (
                <>
                  <Boton aria-label={`${t.corregir}: ${texto}`} onClick={() => setCorrige({ id: r.id, texto: r.texto })}>
                    {t.corregir}
                  </Boton>
                  {alEnsayar && (
                    <Boton aria-label={`${textos.ensayo.ensayar}: ${texto}`} title={textos.ensayo.detalle} onClick={() => alEnsayar({ regla: r.texto, propuesta: r.id })}>
                      {textos.ensayo.ensayar}
                    </Boton>
                  )}
                  <Boton disabled={ocupado} aria-label={`${t.descartar}: ${texto}`} onClick={() => void responder(r.id, null)}>
                    {t.descartar}
                  </Boton>
                </>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
