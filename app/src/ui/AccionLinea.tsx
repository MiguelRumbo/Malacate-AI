import { ChevronRight, Terminal } from "lucide-react";
import { useState } from "react";
import { textos } from "../textos/es";
import { visible } from "./BloqueGrana";
import { Boton } from "./Boton";
import "./AccionLinea.css";

const LINEAS = 20;
const LETRAS = 2000;

/** `bien` es `null` mientras sigue en marcha. */
export function AccionLinea({ que, bien, salida }: { que: string; bien: boolean | null; salida: string }) {
  const [todo, setTodo] = useState(false);
  const corta = salida.split("\n", LINEAS).join("\n").slice(0, LETRAS);
  const razon = bien === false ? salida.split("\n").find((l) => l.trim()) : undefined;
  return (
    <details className="accion">
      <summary>
        <Terminal size={16} aria-hidden="true" />
        <span className="accion-que">{que}</span>
        {bien !== true && <span className="accion-estado">{bien === null ? textos.accion.enMarcha : textos.accion.fallo}</span>}
        {razon && <span className="accion-razon">{visible(razon.slice(0, 300))}</span>}
        <ChevronRight className="accion-flecha" size={16} aria-hidden="true" />
      </summary>
      {bien === false && /forbidden path/i.test(salida) && <p>{textos.accion.sinCarpeta}</p>}
      {salida ? <pre>{todo ? salida : corta}</pre> : bien !== null && <p>{textos.accion.sinSalida}</p>}
      {!todo && corta !== salida && <Boton onClick={() => setTodo(true)}>{textos.accion.verTodo}</Boton>}
    </details>
  );
}
