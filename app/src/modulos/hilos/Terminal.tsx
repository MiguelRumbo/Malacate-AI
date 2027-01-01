import { useMemo, type ReactNode } from "react";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Tarjeta } from "../../ui/Tarjeta";
import { comandoDe } from "./comandos";
import { useHilo } from "./useHilo";
import "./Terminal.css";

const t = textos.terminal;

/** Lo que ejecutaron las IAs. No es una consola: aquí la persona solo lee. Se usa con `key` del hilo. */
export function Terminal({ puente, hilo, partes }: { puente: Puente; hilo: number; /** Para volver a la de la persona. */ partes?: ReactNode }) {
  const { eventos, cargado, error } = useHilo(puente, hilo);
  const comandos = useMemo(() => {
    const lista = new Map<string, { numero: number; que: string; bien: boolean | null; salida: string }>();
    for (const { numero, turno, contenido: c } of eventos) {
      const que = c.tipo === "AccionInicia" ? comandoDe(c.dato.que) : null;
      if (c.tipo === "AccionInicia" && que) lista.set(`${turno} ${c.dato.id}`, { numero, que, bien: null, salida: "" });
      if (c.tipo === "AccionTermina") {
        const suyo = lista.get(`${turno} ${c.dato.id}`);
        if (suyo) Object.assign(suyo, { bien: c.dato.bien, salida: c.dato.salida });
      }
    }
    return [...lista.values()];
  }, [eventos]);

  return (
    <Tarjeta vidrio="denso" className="terminal">
      {partes && <header className="terminal-cabeza">{partes}</header>}
      <div className="recorre" tabIndex={0}>
        {error ? <p role="alert">{error}</p> : !cargado ? <p className="apoyo">{t.leyendo}</p> : !comandos.length && <p className="apoyo">{t.vacia}</p>}
        {comandos.map((c, i) => (
          <details key={c.numero} open={i === comandos.length - 1 || c.bien === false}>
            <summary>
              <code>{visible(c.que)}</code>
              <span className={c.bien === false ? "mal" : undefined}>{c.bien === null ? textos.accion.enMarcha : c.bien ? t.listo : textos.accion.fallo}</span>
            </summary>
            <pre>{visible(c.salida) || (c.bien === null ? "" : textos.accion.sinSalida)}</pre>
          </details>
        ))}
      </div>
    </Tarjeta>
  );
}
