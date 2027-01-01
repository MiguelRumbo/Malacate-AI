import { Check, Pause, TriangleAlert } from "lucide-react";
import type { Marca } from "./estados";
import "./MarcaEstado.css";

/** Nunca va sola: el texto del estado siempre la acompaña. */
export function MarcaEstado({ marca }: { marca: Marca }) {
  if (marca === "quieto") return null;
  const Icono = { pausa: Pause, terminado: Check, detenido: TriangleAlert }[marca as string];
  return (
    <span className={`marca marca-${marca} ${marca === "trabajando" ? "obra" : ""}`} aria-hidden="true">
      {Icono && <Icono size={16} />}
    </span>
  );
}
