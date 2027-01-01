import { Globe } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import type { PaginaDeIa } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import "./navegador.css";

const t = textos.paginaIa;
const CADA = 1500;

function sitioDe(direccion: string) {
  try {
    return new URL(direccion).host || direccion;
  } catch {
    return direccion;
  }
}

type Props = { puente: Puente; hilo: number; /** Solo entonces puede abrir una. */ trabaja: boolean };

/** La página que maneja la IA de este hilo, con el botón para quitársela. Se usa con `key` del hilo. */
export function PaginaIa({ puente, hilo, trabaja }: Props) {
  const [pagina, setPagina] = useState<PaginaDeIa | null>(null);
  const [error, setError] = useState<string | null>(null);
  const leer = useCallback(() => puente.paginaDeIa(hilo).then(setPagina), [puente, hilo]);
  const mirar = trabaja || pagina !== null;
  useEffect(() => {
    void leer().catch(() => {});
    if (!mirar) return;
    const reloj = setInterval(() => void leer().catch(() => {}), CADA);
    return () => clearInterval(reloj);
  }, [leer, mirar]);

  if (!pagina) return null;
  const hacer = (que: Promise<void>) => {
    setError(null);
    void que.then(leer).catch((e) => setError(explicar(e)));
  };
  const sitio = visible(sitioDe(pagina.direccion));
  return (
    <section className="pagina-ia vidrio denso" aria-label={pagina.tomada ? t.tuya(sitio) : t.usa(sitio)}>
      <Globe size={16} aria-hidden="true" />
      <div>
        <strong>{pagina.tomada ? t.tuya(sitio) : t.usa(sitio)}</strong>
        {(pagina.tomada || pagina.ultimo) && <span>{pagina.tomada ? t.espera : visible(pagina.ultimo ?? "")}</span>}
        {error && <span role="alert">{error}</span>}
      </div>
      <Boton variante={pagina.tomada ? "principal" : "secundario"} onClick={() => hacer(puente.tomarPagina(hilo, !pagina.tomada))}>
        {pagina.tomada ? t.devolver : t.tomar}
      </Boton>
      <Boton onClick={() => hacer(puente.cerrarPagina(hilo))}>{t.cerrar}</Boton>
    </section>
  );
}
