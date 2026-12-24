import { useId, type ReactNode } from "react";
import type { Ia } from "../contratos";
import "./AvisoEstado.css";

type Props = { titulo: string; conservado: string; sigue: string; ia?: Ia; acciones?: ReactNode; children?: ReactNode };

/** Todo aviso dice qué pasó, qué se conservó y qué sigue. */
export function AvisoEstado({ titulo, conservado, sigue, ia, acciones, children }: Props) {
  const id = useId();
  return (
    <section className={`aviso ${ia ? `ia-${ia}` : ""}`} aria-labelledby={id}>
      <h2 id={id}>{titulo}</h2>
      <p>
        {conservado} {sigue}
      </p>
      {children}
      {acciones && <div className="aviso-acciones">{acciones}</div>}
    </section>
  );
}
