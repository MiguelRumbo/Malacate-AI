import { useMemo } from "react";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { comandoDe } from "./comandos";
import { useHilo } from "./useHilo";
import "./Terminal.css";

const t = textos.terminal;

/** Lo que ejecutaron las IAs. No es una consola: aquí la persona solo lee. Se usa con `key` del hilo. */
export function Terminal({ puente, hilo }: { puente: Puente; hilo: number }) {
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

  if (error) return <p role="alert">{error}</p>;
  if (!cargado) return <p>{t.leyendo}</p>;
  if (!comandos.length) return <p>{t.vacia}</p>;
  return (
    <div className="terminal">
      <p>{t.detalle}</p>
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
  );
}
