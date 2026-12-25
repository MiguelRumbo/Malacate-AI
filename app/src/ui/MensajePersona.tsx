import { useState, type ReactNode } from "react";
import { textos } from "../textos/es";
import "./MensajePersona.css";

/** Lo que se enseña de un mensaje muy largo hasta que se pide completo. */
const LETRAS = 1500;
const RENGLONES = 20;

function corto(texto: string) {
  if (texto.length <= LETRAS * 2 && texto.split("\n", RENGLONES * 2 + 1).length <= RENGLONES * 2) return null;
  // Por letras completas: cortar un emoji a la mitad deja un signo raro.
  return [...texto.slice(0, LETRAS * 2)].slice(0, LETRAS).join("").split("\n").slice(0, RENGLONES).join("\n");
}

/** `pie` es para lo que acompaña a un mensaje en cola, como «No enviar». */
export function MensajePersona({ texto, imagenes, pie }: { texto: string; imagenes?: ReactNode; pie?: ReactNode }) {
  const [completo, setCompleto] = useState(false);
  const breve = corto(texto);
  return (
    <div className="mensaje">
      {imagenes}
      <p>{breve === null || completo ? texto : `${breve}…`}</p>
      {breve !== null && (
        <button type="button" className="mensaje-ver" aria-expanded={completo} onClick={() => setCompleto(!completo)}>
          {completo ? textos.mensaje.menos : textos.mensaje.completo}
        </button>
      )}
      {pie && <div className="mensaje-pie">{pie}</div>}
    </div>
  );
}
