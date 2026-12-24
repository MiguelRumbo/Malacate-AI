import { Check, GitPullRequestArrow, RotateCcw, SkipForward, Terminal } from "lucide-react";
import type { Corrida, PasoDePipeline } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { nombrePaso } from "./palabras";

const t = textos.pipelines;

const quien = (p: PasoDePipeline) => {
  if (p.tipo !== "Ia") return p.tipo === "Comprobar" ? t.unComando : t.tu;
  return p.dato.ia ? textos.ias[p.dato.ia] : textos.tareas[p.dato.tarea];
};

/** Los pasos en fila, unidos por un hilo del color de quien los hizo. */
export function Pasos({ pasos, corrida }: { pasos: PasoDePipeline[]; corrida?: Corrida }) {
  return (
    <ol className="pasos" aria-label={t.losPasos}>
      {pasos.map((p, i) => {
        // Un paso puede salir varias veces: vale la última. Lo que se va a repetir ya no cuenta como hecho.
        const hecho = corrida?.hechos.filter((h) => h.paso === i).at(-1);
        const va = corrida?.va === i && corrida.estado.tipo !== "Terminada";
        const listo = hecho && corrida && i < corrida.va;
        const persona = p.tipo === "Aprobar" || p.tipo === "Publicar";
        const clase = [hecho?.ia && `ia-${hecho.ia}`, va && "va", listo && "listo", persona && "persona", va && corrida?.estado.tipo === "Espera" && "espera"];
        const como = va ? t.aqui : hecho && listo ? t.como[hecho.como] : null;
        return (
          <li key={i} className={clase.filter(Boolean).join(" ")} aria-current={va ? "step" : undefined}>
            <span className="paso-nudo" aria-hidden="true">
              {p.tipo === "Publicar" ? <GitPullRequestArrow size={13} /> : p.tipo === "Comprobar" ? <Terminal size={13} /> : null}
            </span>
            <strong>{visible(nombrePaso(p))}</strong>
            <span>{hecho?.ia ? textos.ias[hecho.ia] : quien(p)}</span>
            {como && (
              <small>
                {!va && (hecho?.como === "Corregir" ? <RotateCcw size={12} aria-hidden="true" /> : hecho?.como === "Saltado" ? <SkipForward size={12} aria-hidden="true" /> : <Check size={12} aria-hidden="true" />)} {como}
              </small>
            )}
            {!corrida && p.tipo === "Ia" && <small className="paso-que">{visible(p.dato.instrucciones)}</small>}
            {!corrida && p.tipo === "Comprobar" && <code>{visible(p.dato.orden)}</code>}
            {!corrida && persona && <small className="paso-que">{p.tipo === "Aprobar" ? t.aprobarDetalle : t.publicarDetalle}</small>}
          </li>
        );
      })}
    </ol>
  );
}
