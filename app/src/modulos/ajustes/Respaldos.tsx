import { useEffect, useState } from "react";
import type { Respaldo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";

const t = textos.respaldos;
const DIA = 86_400_000;

/** Las copias de la base en este equipo, y cómo volver a una. */
export function Respaldos({ puente }: { puente: Puente }) {
  const [lista, setLista] = useState<Respaldo[] | null>(null);
  const [pregunta, setPregunta] = useState<{ uno: Respaldo; que: "volver" | "borrar" } | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [aviso, setAviso] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    puente.respaldos().then(
      (r) => vivo && setLista(r),
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente]);

  async function hacer(que: () => Promise<unknown>, listo?: string) {
    setOcupado(true);
    setError(null);
    setAviso(null);
    setPregunta(null);
    try {
      if ((await que()) !== false && listo) setAviso(listo);
      setLista(await puente.respaldos());
    } catch (e) {
      setError(explicar(e));
    } finally {
      setOcupado(false);
    }
  }

  const cuando = (r: Respaldo) => new Date(r.cuando).toLocaleString("es-MX", { day: "numeric", month: "long", hour: "2-digit", minute: "2-digit", hourCycle: "h23" });
  const dias = lista?.[0] ? Math.floor((Date.now() - lista[0].cuando) / DIA) : 0;
  return (
    <section className="respaldos">
      <h2>{t.titulo}</h2>
      <p>{t.detalle}</p>
      <Boton disabled={ocupado} onClick={() => void hacer(() => puente.respaldar())}>
        {ocupado ? t.haciendo : t.ahora}
      </Boton>
      {dias > 2 && <p role="status">{t.viejo(dias)}</p>}
      {error && <p role="alert">{error}</p>}
      {aviso && <p role="status">{aviso}</p>}
      {lista?.length === 0 && <p>{t.vacio}</p>}
      {!!lista?.length && (
        <ul>
          {lista.map((r) => (
            <li key={r.nombre}>
              <span className="respaldo-cuando">{cuando(r)}</span>
              <span className="respaldo-clase">
                {t.clases[r.clase]} · {t.mb((r.tamano / 1e6).toLocaleString("es-MX", { maximumFractionDigits: 1 }))}
              </span>
              <span className="respaldo-botones">
                <Boton disabled={ocupado} aria-label={t.de(t.volver, cuando(r))} onClick={() => setPregunta({ uno: r, que: "volver" })}>
                  {t.volver}
                </Boton>
                <Boton disabled={ocupado} aria-label={t.de(t.guardar, cuando(r))} onClick={() => void hacer(() => puente.guardarRespaldoEn(r.nombre), t.guardado)}>
                  {t.guardar}
                </Boton>
                <Boton disabled={ocupado} aria-label={t.de(t.borrar, cuando(r))} onClick={() => setPregunta({ uno: r, que: "borrar" })}>
                  {t.borrar}
                </Boton>
              </span>
              {pregunta?.uno.nombre === r.nombre && (
                <div role="alertdialog" className="respaldo-pregunta" aria-label={pregunta.que === "volver" ? t.pregunta(cuando(r)) : t.preguntaBorrar(cuando(r))}>
                  <strong>{pregunta.que === "volver" ? t.pregunta(cuando(r)) : t.preguntaBorrar(cuando(r))}</strong>
                  <p>{pregunta.que === "volver" ? t.preguntaDetalle : t.borrarDetalle}</p>
                  <span className="respaldo-botones">
                    <Boton variante="grana" onClick={() => void hacer(() => (pregunta.que === "volver" ? puente.volverARespaldo(r.nombre) : puente.borrarRespaldo(r.nombre)))}>
                      {pregunta.que === "volver" ? t.si : t.borrarSi}
                    </Boton>
                    <Boton autoFocus onClick={() => setPregunta(null)}>
                      {t.no}
                    </Boton>
                  </span>
                </div>
              )}
            </li>
          ))}
        </ul>
      )}
      <p>{t.nota}</p>
    </section>
  );
}
