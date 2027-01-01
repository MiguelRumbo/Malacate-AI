import { useId, type ComponentProps, type ReactNode } from "react";
import "./Tarjeta.css";

type Props = Omit<ComponentProps<"section">, "title"> & {
  titulo?: ReactNode;
  /** Junto al título: un dato menor, un botón o un menú. */
  aparte?: ReactNode;
  /** Una línea bajo el título. */
  nota?: ReactNode;
  /** `denso` para leer y escribir; `medio` para listas y estados. */
  vidrio?: "medio" | "denso";
  /** Pegado al fondo de la tarjeta. */
  pie?: ReactNode;
};

/** Una tarjeta de vidrio. Dentro no va otra: lo demás es un tono. */
export function Tarjeta({ titulo, aparte, nota, vidrio = "medio", pie, className = "", children, ...resto }: Props) {
  const id = useId();
  return (
    <section className={`vidrio ${vidrio} tarjeta ${className}`} aria-labelledby={titulo && !resto["aria-label"] ? id : undefined} {...resto}>
      {(titulo || aparte) && (
        <header className="tarjeta-titulo">
          <div>
            {titulo && <h2 id={id}>{titulo}</h2>}
            {nota && <p className="apoyo">{nota}</p>}
          </div>
          {aparte}
        </header>
      )}
      {children}
      {pie && <footer className="tarjeta-pie">{pie}</footer>}
    </section>
  );
}

type Opcion<T> = { id: T; nombre: string; detalle?: ReactNode; apagada?: boolean };

/** Una de varias, cada una con su explicación de un renglón. */
export function Radios<T extends string>({ etiqueta, nombre, opciones, valor, disabled, alElegir }: { etiqueta: string; nombre: string; opciones: readonly Opcion<T>[]; valor: T | null; disabled?: boolean; alElegir: (id: T) => void }) {
  return (
    <div role="radiogroup" aria-label={etiqueta} className="radios">
      {opciones.map((o) => (
        <label key={o.id} className="radio">
          <input type="radio" name={nombre} checked={o.id === valor} disabled={disabled || o.apagada} onChange={() => alElegir(o.id)} />
          <span>
            <span className="radio-nombre">{o.nombre}</span>
            {o.detalle && <small>{o.detalle}</small>}
          </span>
        </label>
      ))}
    </div>
  );
}

/** Nombre y explicación a la izquierda, su control a la derecha. */
export function Renglon({ nombre, detalle, icono, children, className = "" }: { nombre: ReactNode; detalle?: ReactNode; icono?: ReactNode; children?: ReactNode; className?: string }) {
  return (
    <div className={`renglon ${className}`}>
      {icono}
      <div className="renglon-texto">
        <span>{nombre}</span>
        {detalle && <small>{detalle}</small>}
      </div>
      {children}
    </div>
  );
}
