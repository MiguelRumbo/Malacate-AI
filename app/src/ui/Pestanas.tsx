import type { ReactNode } from "react";
import "./Pestanas.css";

type Props<T extends string> = { etiqueta: string; opciones: readonly { id: T; nombre: ReactNode; titulo?: string }[]; valor: T | null; alElegir: (id: T) => void; juntas?: boolean; disabled?: boolean };

/** Partes de una pantalla, sueltas sobre la imagen. `juntas`: una opción corta, dentro de una tarjeta. */
export function Pestanas<T extends string>({ etiqueta, opciones, valor, alElegir, juntas = false, disabled }: Props<T>) {
  return (
    <nav className={juntas ? "vistas" : "pestanas vidrio"} aria-label={etiqueta}>
      {opciones.map((o) => (
        <button key={o.id} type="button" title={o.titulo} aria-label={o.titulo} disabled={disabled} aria-current={o.id === valor ? "page" : undefined} onClick={() => alElegir(o.id)}>
          {o.nombre}
        </button>
      ))}
    </nav>
  );
}
