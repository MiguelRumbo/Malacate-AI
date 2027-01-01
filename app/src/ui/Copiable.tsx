import { Check, Copy } from "lucide-react";
import { useRef, useState } from "react";
import { textos } from "../textos/es";
import { Boton } from "./Boton";
import "./Copiable.css";

/** Algo para pegar en otra parte. `que`: lo que dice el botón a quien no ve el texto. */
export function Copiable({ texto, que }: { texto: string; que: string }) {
  const [copiado, setCopiado] = useState(false);
  const caja = useRef<HTMLElement>(null);
  async function copiar() {
    try {
      await navigator.clipboard.writeText(texto);
    } catch {
      // Sin permiso para el portapapeles queda elegido, listo para Ctrl+C.
      window.getSelection()?.selectAllChildren(caja.current!);
      if (!document.execCommand?.("copy")) return;
    }
    setCopiado(true);
  }
  return (
    <div className="copiable">
      <code ref={caja}>{texto}</code>
      <Boton aria-label={`${textos.copiar.copiar}: ${que}`} onClick={() => void copiar()}>
        {copiado ? <Check className="palomita" size={16} aria-hidden="true" /> : <Copy size={16} aria-hidden="true" />}
        <span role="status">{copiado ? textos.copiar.copiado : textos.copiar.copiar}</span>
      </Boton>
    </div>
  );
}
