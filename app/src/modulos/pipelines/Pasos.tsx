import { Check, Hand, RotateCcw, SkipForward } from "lucide-react";
import type { Corrida, PasoDePipeline } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { nombrePaso } from "./palabras";
import "./pipelines.css";

const t = textos.pipelines;

export const quien = (p: PasoDePipeline) => {
  if (p.tipo === "Comprobar") return visible(p.dato.orden);
  if (p.tipo !== "Ia") return t.teToca;
  return p.dato.ia ? textos.ias[p.dato.ia] : p.dato.tarea === "Revisar" ? t.otraIa : textos.tareas[p.dato.tarea];
};

/** Los pasos de una corrida en fila, unidos por un hilo; el que va, del color de quien lo hace. */
export function Pasos({ corrida }: { corrida: Corrida }) {
  return (
    <ol className="pasos" aria-label={t.losPasos}>
      {corrida.pasos.map((p, i) => {
        // Un paso puede salir varias veces: vale la última. Lo que se va a repetir ya no cuenta como hecho.
        const hecho = corrida.hechos.filter((h) => h.paso === i).at(-1);
        const va = corrida.va === i && corrida.estado.tipo !== "Terminada";
        const listo = hecho && i < corrida.va;
        const espera = va && corrida.estado.tipo === "Espera";
        const Hecho = hecho?.como === "Corregir" ? RotateCcw : hecho?.como === "Saltado" ? SkipForward : Check;
        return (
          <li key={i} className={[hecho?.ia && `ia-${hecho.ia}`, va && (espera ? "va" : "va obra"), listo && "listo", espera && "espera"].filter(Boolean).join(" ")} aria-current={va ? "step" : undefined}>
            <span className="paso-nudo" aria-hidden="true">
              {espera ? <Hand size={16} /> : listo ? <Hecho className={Hecho === Check ? "palomita" : undefined} size={16} /> : i + 1}
            </span>
            <span className="paso-nombre">{visible(nombrePaso(p))}</span>
            <small>
              {espera ? t.teToca : hecho?.ia ? textos.ias[hecho.ia] : quien(p)}
              {(va || listo) && <span className="solo-lectores">. {va ? t.aqui : t.como[hecho!.como]}</span>}
            </small>
          </li>
        );
      })}
    </ol>
  );
}
