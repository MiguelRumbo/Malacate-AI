import type { Hilo } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { MarcaEstado } from "../../ui/MarcaEstado";
import type { Marca } from "../../ui/estados";

const t = textos.enMarcha;

type Props = {
  hilos: { hilo: Hilo; nombre: string; proyecto: string; marca: Marca; texto: string }[];
  alAbrir: (hilo: Hilo) => void;
  comparaciones: { id: number; nombre: string; proyecto: string; marca: Marca; texto: string; alAbrir: () => void }[];
};

/** Lo que trabaja o espera ahora, de todos los proyectos. */
export function EnMarcha({ hilos, alAbrir, comparaciones }: Props) {
  return (
    <div className="trabajo">
      <h1>{t.titulo}</h1>
      {hilos.length + comparaciones.length === 0 && <p>{t.nada}</p>}
      <ul>
        {hilos.map(({ hilo, nombre, proyecto, marca, texto }) => (
          <li key={hilo.id} className={hilo.ia ? `ia-${hilo.ia}` : undefined}>
            <div>
              <strong>{nombre}</strong>
              <span className="en-marcha">
                <MarcaEstado marca={marca} />
                {texto}
              </span>
              <small>
                {proyecto}
                {hilo.ia && ` · ${textos.ias[hilo.ia]}`}
              </small>
            </div>
            <Boton aria-label={`${textos.trabajo.abrir}: ${nombre}`} onClick={() => alAbrir(hilo)}>
              {textos.trabajo.abrir}
            </Boton>
          </li>
        ))}
        {comparaciones.map(({ id, nombre, proyecto, marca, texto, alAbrir }) => (
          <li key={`comparar-${id}`}>
            <div>
              <strong>{nombre}</strong>
              <span className="en-marcha">
                <MarcaEstado marca={marca} />
                {texto}
              </span>
              <small>{textos.comparar.donde(proyecto)}</small>
            </div>
            <Boton aria-label={`${textos.trabajo.abrir}: ${nombre}`} onClick={alAbrir}>
              {textos.trabajo.abrir}
            </Boton>
          </li>
        ))}
      </ul>
    </div>
  );
}
