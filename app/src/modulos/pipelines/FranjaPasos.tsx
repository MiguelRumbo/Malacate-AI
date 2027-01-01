import type { Corrida } from "../../contratos";
import { textos } from "../../textos/es";
import { Pasos } from "./Pasos";

/** En el hilo que lleva un pipeline: por qué paso va. */
export function FranjaPasos({ corrida }: { corrida: Corrida }) {
  return (
    <section className="vidrio medio franja-pasos" aria-label={textos.pipelines.losPasos}>
      <Pasos corrida={corrida} />
    </section>
  );
}
