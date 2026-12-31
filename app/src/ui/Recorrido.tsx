import { useEffect, useState } from "react";
import type { Captura, Donde, Recorrido as Dicho } from "../contratos";
import { textos } from "../textos/es";
import { visible } from "./BloqueGrana";
import { Imagen } from "./Imagen";
import "./Recorrido.css";

const t = textos.recorrido;

type Leer = (imagen: number) => Promise<ArrayBuffer>;

const igual = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

/** Las fotos de un hilo. Sin ellas el recorrido se lee igual. */
export function useCapturas(leer: (hilo: number) => Promise<Captura[]>, hilo: number, version: unknown): Captura[] {
  const [capturas, setCapturas] = useState<Captura[]>([]);
  useEffect(() => {
    let vivo = true;
    leer(hilo).then((c) => vivo && setCapturas(c), () => {});
    return () => void (vivo = false);
  }, [leer, hilo, version]);
  return capturas;
}

function Comparadas({ leer, nombre, capturas }: { leer: Leer; nombre: string; capturas: Captura[] }) {
  const de = (antes: boolean) => capturas.find((c) => c.antes === antes && igual(c.nombre, nombre));
  const fotos = [
    { foto: de(true), pie: t.antes },
    { foto: de(false), pie: t.despues },
  ].filter((f) => f.foto);
  if (!fotos.length) return null;
  return (
    <div className="recorrido-fotos">
      {fotos.map(({ foto, pie }) => (
        <figure key={pie}>
          <Imagen leer={leer} id={foto!.imagen} nombre={t.foto(pie, visible(nombre))} />
          <figcaption>{pie}</figcaption>
        </figure>
      ))}
    </div>
  );
}

type Props = {
  leer: Leer;
  recorrido: Dicho;
  capturas: Captura[];
  /** Sin esto, los archivos solo se nombran. */
  alAbrir?: (tramo: Donde) => void;
};

/** Los cambios contados paso a paso. */
export function Recorrido({ leer, recorrido, capturas, alAbrir }: Props) {
  // Las que ningún paso nombró también se tomaron para comparar.
  const sueltas = [...new Set(capturas.map((c) => c.nombre))].filter((n, i, todas) => todas.findIndex((o) => igual(o, n)) === i && !recorrido.pasos.some((p) => p.captura && igual(p.captura, n)));
  const lista = (titulo: string, lineas: string[]) =>
    lineas.length > 0 && (
      <section>
        <h3>{titulo}</h3>
        <ul>
          {lineas.map((l, i) => (
            <li key={i}>{visible(l)}</li>
          ))}
        </ul>
      </section>
    );
  return (
    <article className="recorrido" aria-label={t.titulo}>
      <p className="recorrido-resumen">{visible(recorrido.resumen)}</p>
      <ol>
        {recorrido.pasos.map((paso, i) => (
          <li key={i}>
            <h3>{visible(paso.titulo)}</h3>
            <p>{visible(paso.porque)}</p>
            {paso.captura && <Comparadas leer={leer} nombre={paso.captura} capturas={capturas} />}
            {paso.archivos.length > 0 && (
              <div className="recorrido-archivos">
                {paso.archivos.map((a, n) => {
                  const nombre = <code title={visible(a.ruta)}>{visible(a.ruta)}</code>;
                  return alAbrir ? (
                    <button key={n} type="button" onClick={() => alAbrir(a)}>
                      {nombre}
                    </button>
                  ) : (
                    <span key={n}>{nombre}</span>
                  );
                })}
              </div>
            )}
          </li>
        ))}
      </ol>
      {sueltas.map((nombre) => (
        <section key={nombre}>
          <h3>{visible(nombre)}</h3>
          <Comparadas leer={leer} nombre={nombre} capturas={capturas} />
        </section>
      ))}
      {lista(t.probar, recorrido.probar)}
      {lista(t.cuidado, recorrido.cuidado)}
    </article>
  );
}
