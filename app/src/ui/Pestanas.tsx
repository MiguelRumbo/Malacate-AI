import type { ReactNode } from "react";
import "./Pestanas.css";

type Props<T extends string> = { etiqueta: string; opciones: readonly { id: T; nombre: ReactNode }[]; valor: T; alElegir: (id: T) => void; juntas?: boolean };

/** Partes de una pantalla. `juntas`: el cambio corto de la derecha. */
export function Pestanas<T extends string>({ etiqueta, opciones, valor, alElegir, juntas = false }: Props<T>) {
  return (
    <nav className={juntas ? "vistas" : "pestanas"} aria-label={etiqueta}>
      {opciones.map((o) => (
        <button key={o.id} type="button" aria-current={o.id === valor ? "page" : undefined} onClick={() => alElegir(o.id)}>
          {o.nombre}
        </button>
      ))}
    </nav>
  );
}
