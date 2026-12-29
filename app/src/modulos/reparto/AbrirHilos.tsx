import { useState } from "react";
import type { Proyecto, Reglas } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";

const t = textos.hilosSolos;

type Props = { puente: Puente; proyecto: Proyecto; alGuardado: (proyecto: Proyecto) => void };

/** Quién abre los hilos y qué se le explica de Malacate a cada IA. Se usa con `key` del proyecto. */
export function AbrirHilos({ puente, proyecto, alGuardado }: Props) {
  const solo = proyecto.reglas.hilos === "Solo";
  const [suyo, setSuyo] = useState(proyecto.reglas.manual);
  const [manual, setManual] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function hacer(que: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    await que().catch((e) => setError(explicar(e)));
    setOcupado(false);
  }
  const guardar = (cambio: Partial<Reglas>) =>
    hacer(async () => {
      alGuardado(await puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, ...cambio }));
      // Lo que se explica depende del ajuste.
      if ("hilos" in cambio) setManual(null);
    });

  return (
    <section aria-label={t.titulo}>
      <h2>{t.titulo}</h2>
      <div className="regla">
        <div className="regla-texto">
          <span>{t.solo}</span>
          <small>{solo ? t.siSolo : t.siNo}</small>
        </div>
        <Interruptor etiqueta={t.solo} encendido={solo} alCambiar={() => void guardar({ hilos: solo ? "ConPermiso" : "Solo" })} />
      </div>
      <label className="campo">
        <span>{t.suyo}</span>
        <textarea rows={3} maxLength={4000} value={suyo} placeholder={t.ejemplo} onChange={(e) => setSuyo(e.target.value)} />
      </label>
      <div className="equipo-botones">
        <Boton disabled={ocupado || suyo.trim() === proyecto.reglas.manual} onClick={() => void guardar({ manual: suyo.trim() })}>
          {t.guardar}
        </Boton>
        <Boton aria-expanded={manual !== null} onClick={() => (manual === null ? void hacer(async () => setManual(await puente.manual(proyecto.id))) : setManual(null))}>
          {manual === null ? t.ver : t.ocultar}
        </Boton>
      </div>
      {manual !== null && <pre className="hilos-manual">{manual}</pre>}
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
