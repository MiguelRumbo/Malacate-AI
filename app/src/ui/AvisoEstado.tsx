import { useId, type ReactNode } from "react";
import type { Ia } from "../contratos";
import { FiguraIa } from "./FiguraAgente";
import "./AvisoEstado.css";

type Props = { titulo: string; conservado?: string; sigue?: string; ia?: Ia; acciones?: ReactNode; children?: ReactNode };

/** Todo aviso dice qué pasó, qué se conservó y qué sigue. */
export function AvisoEstado({ titulo, conservado, sigue, ia, acciones, children }: Props) {
  const id = useId();
  return (
    <section className="aviso vidrio denso" aria-labelledby={id}>
      {ia && <FiguraIa ia={ia} marca="pausa" />}
      <div className="aviso-texto">
        <h2 id={id}>{titulo}</h2>
        <p>{[conservado, sigue].filter(Boolean).join(" ")}</p>
        {children}
      </div>
      {acciones && <div className="aviso-acciones">{acciones}</div>}
    </section>
  );
}
