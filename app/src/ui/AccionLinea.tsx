import { ChevronRight, Terminal } from "lucide-react";
import { useState } from "react";
import { textos } from "../textos/es";
import { Boton } from "./Boton";
import "./AccionLinea.css";

const LINEAS = 20;
const LETRAS = 2000;

/** `bien` es `null` mientras sigue en marcha. */
export function AccionLinea({ que, bien, salida }: { que: string; bien: boolean | null; salida: string }) {
  const [todo, setTodo] = useState(false);
  const corta = salida.split("\n", LINEAS).join("\n").slice(0, LETRAS);
  return (
    <details className="accion">
      <summary>
        <Terminal size={16} aria-hidden="true" />
        <span className="accion-que">{que}</span>
        {bien !== true && <span className="accion-estado">{bien === null ? textos.accion.enMarcha : textos.accion.fallo}</span>}
        <ChevronRight className="accion-flecha" size={14} aria-hidden="true" />
      </summary>
      {salida ? <pre>{todo ? salida : corta}</pre> : bien !== null && <p>{textos.accion.sinSalida}</p>}
      {!todo && corta !== salida && <Boton onClick={() => setTodo(true)}>{textos.accion.verTodo}</Boton>}
    </details>
  );
}
