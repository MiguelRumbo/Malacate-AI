import type { ReactNode } from "react";
import type { Hilo } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { partes } from "./Interrumpido";

const t = textos.necesita;

/** Se detuvo sin que la persona lo pidiera. */
export const detenido = ({ estado }: Hilo) => estado.tipo === "Interrumpido" && estado.dato.tipo !== "Detenido";

type Props = {
  hilos: { hilo: Hilo; nombre: string; proyecto: string; permisos: ReactNode }[];
  alAbrir: (hilo: Hilo) => void;
  /** Comparaciones que piden permiso. */
  comparaciones: { id: number; nombre: string; proyecto: string; permisos: ReactNode; alAbrir: () => void }[];
};

/** Lo que espera a la persona, de todos los proyectos. */
export function Necesita({ hilos, alAbrir, comparaciones }: Props) {
  return (
    <div className="trabajo">
      <h1>{t.titulo}</h1>
      {hilos.length + comparaciones.length === 0 && <p>{t.nada}</p>}
      {hilos.map(({ hilo, nombre, proyecto, permisos }) => (
        <section key={hilo.id} className="necesita" aria-label={`${proyecto}: ${nombre}`}>
          <header>
            <div>
              <strong>{nombre}</strong>
              <small>{proyecto}</small>
            </div>
            <Boton aria-label={`${textos.trabajo.abrir}: ${nombre}`} onClick={() => alAbrir(hilo)}>
              {textos.trabajo.abrir}
            </Boton>
          </header>
          {hilo.estado.tipo === "Interrumpido" && detenido(hilo) && <p>{partes(hilo.estado.dato, hilo.ia ?? "Claude").titulo}</p>}
          {permisos}
        </section>
      ))}
      {comparaciones.map(({ id, nombre, proyecto, permisos, alAbrir }) => (
        <section key={`comparar-${id}`} className="necesita" aria-label={`${proyecto}: ${nombre}`}>
          <header>
            <div>
              <strong>{nombre}</strong>
              <small>{textos.comparar.donde(proyecto)}</small>
            </div>
            <Boton aria-label={`${textos.trabajo.abrir}: ${nombre}`} onClick={alAbrir}>
              {textos.trabajo.abrir}
            </Boton>
          </header>
          {permisos}
        </section>
      ))}
    </div>
  );
}
