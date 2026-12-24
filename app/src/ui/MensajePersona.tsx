import type { ReactNode } from "react";
import "./MensajePersona.css";

/** `pie` es para lo que acompaña a un mensaje en cola, como «No enviar». */
export function MensajePersona({ texto, imagenes, pie }: { texto: string; imagenes?: ReactNode; pie?: ReactNode }) {
  return (
    <div className="mensaje">
      {imagenes}
      <p>{texto}</p>
      {pie && <div className="mensaje-pie">{pie}</div>}
    </div>
  );
}
