import type { Pipeline } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Tarjeta } from "../../ui/Tarjeta";

const t = textos.equipo;

/** Cuántos hay, y la puerta a ellos. Se usa en «Equipo». */
export function ResumenPipelines({ lista, alVer }: { lista: Pipeline[]; alVer: () => void }) {
  return (
    <Tarjeta
      titulo={t.pipelines(lista.length)}
      pie={
        <button type="button" className="enlace" onClick={alVer}>
          {t.verPipelines}
        </button>
      }
    >
      <p>{lista[0] ? t.pipelinesVarios(visible(lista[0].receta.nombre), lista.length - 1) : t.pipelinesNinguno}</p>
    </Tarjeta>
  );
}
