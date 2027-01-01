import { X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import type { Desglose, Ia, QueOcupa } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";

const t = textos.contexto;
const cifra = (n: number) => n.toLocaleString("es-MX");

type Props = { puente: Puente; hilo: number; ia: Ia; enMarcha: boolean; alCerrar: () => void };

/** Qué ocupa la conversación de una IA y cómo soltarlo. */
export function Ocupado({ puente, hilo, ia, enMarcha, alCerrar }: Props) {
  // `undefined`: todavía no contesta. `null`: la IA no lo informa.
  const [datos, setDatos] = useState<Desglose | null | undefined>();
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const cerrar = useRef<HTMLButtonElement>(null);
  const nombre = textos.ias[ia];

  useEffect(() => {
    let vivo = true;
    cerrar.current?.focus();
    puente.desglose(hilo, ia).then(
      (d) => vivo && setDatos(d),
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente, hilo, ia]);

  async function liberar() {
    if (ocupado || enMarcha) return;
    setOcupado(true);
    setError(null);
    try {
      await puente.liberar(hilo, ia);
      alCerrar();
    } catch (e) {
      setError(explicar(e));
      setOcupado(false);
    }
  }

  const total = datos && (datos.ventana ?? datos.usados);
  const parte = (n: number) => {
    if (!total) return "";
    const p = (n / total) * 100;
    return n > 0 && p < 0.1 ? t.casiNada : `${p.toLocaleString("es-MX", { maximumFractionDigits: 1 })} %`;
  };
  const libre = datos?.ventana ? Math.max(0, datos.ventana - datos.usados) : null;
  const filas: { que: QueOcupa | "Libre"; tokens: number }[] = datos?.partes.length ? [...datos.partes, ...(libre === null ? [] : [{ que: "Libre" as const, tokens: libre }])] : [];

  return (
    <section
      className="ocupado vidrio denso"
      role="dialog"
      aria-label={t.titulo(nombre)}
      onKeyDown={(e) => {
        if (e.key === "Escape") alCerrar();
      }}
    >
      <header>
        <h2>{t.titulo(nombre)}</h2>
        <Boton ref={cerrar} className="boton-icono boton-liso" aria-label={t.cerrar} title={t.cerrar} onClick={alCerrar}>
          <X size={16} aria-hidden="true" />
        </Boton>
      </header>
      <p>{t.noEsCuota}</p>
      {datos === undefined && !error && <p>{t.midiendo}</p>}
      {datos === null && <p>{t.sinDato(nombre)}</p>}
      {datos && (
        <>
          <p className="ocupado-total">
            <strong>{datos.ventana ? t.porciento(Math.min(100, Math.round((datos.usados / datos.ventana) * 100))) : t.tokens(cifra(datos.usados))}</strong>
            {datos.ventana && <span>{t.de(cifra(datos.usados), cifra(datos.ventana))}</span>}
          </p>
          {filas.length > 0 && (
            <div className="ocupado-barra" aria-hidden="true">
              {filas.map((f) => f.tokens > 0 && <span key={f.que} className={`ocupa-${f.que}`} style={{ flexGrow: f.tokens }} />)}
            </div>
          )}
          <p>{filas.length ? t.estimadas(nombre) : t.soloTotal(nombre)}</p>
          {filas.length > 0 && (
            <ul>
              {filas.map((f) => (
                <li key={f.que}>
                  <span className={`ocupado-muestra ocupa-${f.que}`} aria-hidden="true" />
                  <span>{t.partes[f.que]}</span>
                  <span>{cifra(f.tokens)}</span>
                  <span>{parte(f.tokens)}</span>
                </li>
              ))}
            </ul>
          )}
          <strong>{t.siLiberas}</strong>
          <p>{t.conserva}</p>
          <p>{t.pierde(nombre)}</p>
          <Boton variante="principal" aria-disabled={ocupado || enMarcha} onClick={() => void liberar()}>
            {t.liberar}
          </Boton>
          {enMarcha && <p>{t.enMarcha}</p>}
        </>
      )}
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
