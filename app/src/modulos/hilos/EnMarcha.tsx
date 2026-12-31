import type { ReactNode } from "react";
import type { Hilo } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { MarcaEstado } from "../../ui/MarcaEstado";
import type { Marca } from "../../ui/estados";

const t = textos.enMarcha;

type Props = {
  hilos: { hilo: Hilo; nombre: string; proyecto: string; marca: Marca; texto: string }[];
  alAbrir: (hilo: Hilo) => void;
  /** Lo que no es un hilo: comparaciones. */
  aparte: { clave: string; nombre: string; donde: string; marca: Marca; texto: string; alAbrir: () => void }[];
  /** Los que empiezan cuando acaben otros. */
  despues: ReactNode;
};

/** Lo que trabaja o espera ahora, de todos los proyectos. */
export function EnMarcha({ hilos, alAbrir, aparte, despues }: Props) {
  return (
    <div className="trabajo">
      <h1>{t.titulo}</h1>
      {hilos.length + aparte.length === 0 && !despues && <p>{t.nada}</p>}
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
        {aparte.map(({ clave, nombre, donde, marca, texto, alAbrir }) => (
          <li key={clave}>
            <div>
              <strong>{nombre}</strong>
              <span className="en-marcha">
                <MarcaEstado marca={marca} />
                {texto}
              </span>
              <small>{donde}</small>
            </div>
            <Boton aria-label={`${textos.trabajo.abrir}: ${nombre}`} onClick={alAbrir}>
              {textos.trabajo.abrir}
            </Boton>
          </li>
        ))}
      </ul>
      {despues && (
        <>
          <h2>{textos.encadenados.titulo}</h2>
          {despues}
        </>
      )}
    </div>
  );
}
