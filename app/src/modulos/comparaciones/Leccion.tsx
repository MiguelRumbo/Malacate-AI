import { useState, type FormEvent } from "react";
import type { Comparacion } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";

const t = textos.leccion;

/** Lo que se aprende al elegir. Nada se guarda sin que la persona lo pida, y nunca sin lo que se vio. */
export function Leccion({ puente, comparacion: c }: { puente: Puente; comparacion: Comparacion }) {
  const { eleccion, ensaya } = c;
  const elegida = eleccion?.tipo === "Una" ? c.partes.find((p) => p.letra === eleccion.dato) : undefined;
  const otra = elegida && c.partes.find((p) => p !== elegida);
  const gano = elegida?.con_regla ?? null;
  const visto = ensaya
    ? gano
      ? t.vistoCon(c.titulo)
      : ""
    : elegida?.quien && otra?.quien
      ? t.visto(c.titulo, textos.ias[elegida.quien.ia], textos.ias[otra.quien.ia])
      : "";
  const [datos, setDatos] = useState({ cuando: "", hacer: ensaya ? visible(ensaya.regla) : "", visto });
  const [abierta, setAbierta] = useState(gano === true);
  const [fin, setFin] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  // Sin una que gane no hay nada que aprender de dos IAs; una regla todavía se puede dejar o soltar.
  if (!eleccion || (!ensaya && !elegida)) return null;

  async function hacer(que: () => Promise<unknown>, dicho: string) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await que();
      setFin(dicho);
    } catch (e) {
      const errores: Record<string, string> = textos.memoria.errores;
      setError(errores[(e as { tipo?: string }).tipo ?? ""] ?? explicar(e));
    }
    setOcupado(false);
  }
  const guardar = (e: FormEvent) => {
    e.preventDefault();
    const cuando = datos.cuando.trim().replace(/[:.]$/, "");
    const texto = cuando ? `${cuando}: ${datos.hacer.trim()}` : datos.hacer;
    void hacer(() => puente.guardarLeccion(c.proyecto, texto, { visto: datos.visto, comparacion: c.id }, ensaya?.propuesta ?? null), t.guardada);
  };
  const propuesta = ensaya?.propuesta ?? null;
  const campo = (cual: keyof typeof datos, ejemplo?: string) => (
    <label className="campo">
      <span>{t.campos[cual]}</span>
      <textarea rows={2} value={datos[cual]} placeholder={ejemplo} onChange={(e) => setDatos({ ...datos, [cual]: e.target.value })} />
    </label>
  );

  return (
    <section className="leccion" aria-labelledby="leccion-titulo">
      <h2 id="leccion-titulo">{!ensaya ? t.titulo : gano === null ? t.sinGanar : gano ? t.gano : t.perdio}</h2>
      <p>{ensaya ? t.orienta : t.detalle}</p>
      {fin ? (
        <p role="status">{fin}</p>
      ) : abierta ? (
        <form onSubmit={guardar}>
          {!ensaya && campo("cuando", t.ejemploCuando)}
          {campo("hacer", t.ejemploHacer)}
          {campo("visto", t.ejemploVisto)}
          <div className="campo-acciones">
            <Boton type="submit" variante="principal" disabled={ocupado || !datos.hacer.trim() || !datos.visto.trim()}>
              {ensaya ? t.fijar : t.guardar}
            </Boton>
            <Boton onClick={() => setAbierta(false)}>{t.no}</Boton>
          </div>
        </form>
      ) : (
        <div className="campo-acciones">
          <Boton onClick={() => setAbierta(true)}>{ensaya ? t.fijar : t.escribir}</Boton>
          {propuesta !== null && (
            <Boton disabled={ocupado} onClick={() => void hacer(() => puente.responderRecuerdo(propuesta, null), t.descartada)}>
              {t.descartar}
            </Boton>
          )}
        </div>
      )}
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
