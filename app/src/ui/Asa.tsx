import { GripVertical } from "lucide-react";
import { levantar } from "./levantar";
import "./Asa.css";

/** De donde se toma un renglón para cambiarlo de lugar. Solo con el ratón o el dedo: el teclado tiene «Subir». */
export const Asa = ({ i, alMover }: { i: number; alMover: (de: number, a: number) => void }) => (
  <span className="asa" aria-hidden="true" onPointerDown={levantar(i, alMover)}>
    <GripVertical size={16} />
  </span>
);
