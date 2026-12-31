import type { ReactNode } from "react";
import type { Hilo } from "../../contratos";
import { textos } from "../../textos/es";
import type { Marca } from "../../ui/estados";
import { MarcaEstado } from "../../ui/MarcaEstado";

const t = textos.hilosSolos;
export type HiloConMarca = { hilo: Hilo; nombre: string; marca: Marca; texto: string };

const GRUPOS: { nombre: string; marcas: Marca[] }[] = [
  { nombre: t.teEsperan, marcas: ["teNecesita", "sinVer", "detenido"] },
  { nombre: t.trabajando, marcas: ["trabajando", "pausa"] },
  { nombre: t.terminados, marcas: ["terminado", "quieto"] },
];

/** Junto al chat principal: en qué va cada hilo, agrupado por lo que pide de la persona. */
export function HilosDelProyecto({ hilos, esperan, cuantos, alVer }: { hilos: HiloConMarca[]; /** Los que empiezan después. */ esperan: ReactNode; cuantos: number; alVer: (hilo: Hilo) => void }) {
  if (!hilos.length && !cuantos) return null;
  return (
    <section className="hilos-proyecto" aria-label={t.panel}>
      {GRUPOS.map(({ nombre, marcas }) => {
        const suyos = hilos.filter((h) => marcas.includes(h.marca));
        return (
          suyos.length > 0 && (
            <div key={nombre}>
              <h2>
                {nombre} <span>{suyos.length}</span>
              </h2>
              <ul>
                {suyos.map(({ hilo, nombre, marca, texto }) => (
                  <li key={hilo.id}>
                    <button type="button" aria-label={`${textos.propuesta.ver(nombre)}. ${texto}`} onClick={() => alVer(hilo)}>
                      <strong>{nombre}</strong>
                      <span className={`proyectos-estado ${marca}`}>
                        <MarcaEstado marca={marca} />
                        <span>{hilo.ia ? `${texto} · ${textos.ias[hilo.ia]}` : texto}</span>
                      </span>
                    </button>
                  </li>
                ))}
              </ul>
            </div>
          )
        );
      })}
      {cuantos > 0 && (
        <div>
          <h2>
            {textos.encadenados.titulo} <span>{cuantos}</span>
          </h2>
          {esperan}
        </div>
      )}
    </section>
  );
}
