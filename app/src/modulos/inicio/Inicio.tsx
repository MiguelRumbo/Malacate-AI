import type { ReactNode } from "react";
import { useEffect, useState } from "react";
import type { Hilo, Ia } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Pantalla } from "../../ui/Pantalla";
import { Pliega } from "../../ui/Pliega";
import { Tarjeta } from "../../ui/Tarjeta";
import "./inicio.css";

const t = textos.inicio;

/** Espera un sí o un no. `tarjetas` ya traen cómo contestar. */
export type Pide = { clave: string; nombre: string; tarjetas: ReactNode };
/** Acabó y nadie lo ha visto, o se detuvo. */
export type PorVer = { clave: string; nombre: string; texto: string; figura: ReactNode; /** Para contar lo que cambió. */ hilo?: Hilo; boton: string; /** Otra cosa que se puede hacer desde aquí. */ otra?: ReactNode; alVer: () => void };
export type Solo = { clave: string; nombre: string; ia: Ia | null; texto: string; /** Ahora mismo; si no, espera algo. */ obra: boolean; figura: ReactNode; /** De un pipeline: el paso en que va. */ avance?: { van: number; de: number }; alVer: () => void };

type Props = {
  puente: Puente;
  cuantas: number;
  piden: Pide[];
  porVer: PorVer[];
  solos: Solo[];
  /** Los que empiezan cuando acaben otros. */
  despues: ReactNode;
  /** Lo próximo de la agenda. */
  agenda: ReactNode;
  /** Un aviso de una sola vez. */
  aviso: ReactNode;
  /** Abrir un hilo. */
  acciones: ReactNode;
  /** La caja de escribir del proyecto elegido. */
  caja: ReactNode;
};

function Cambiados({ puente, hilo, texto }: { puente: Puente; hilo: Hilo; texto: string }) {
  const [cuantos, setCuantos] = useState<number | null>(null);
  useEffect(() => {
    let vivo = true;
    puente.cambios(hilo.id, hilo.copia === null ? "UltimoTurno" : "TodoElHilo").then((c) => vivo && setCuantos(c.total), () => {});
    return () => void (vivo = false);
  }, [puente, hilo.id, hilo.copia]);
  return <>{cuantos ? t.cambio(texto, cuantos) : texto}</>;
}

/** Lo que espera a la persona, lo que sigue sin ella y por dónde empezar algo. */
export function Inicio({ puente, cuantas, piden, porVer, solos, despues, agenda, aviso, acciones, caja }: Props) {
  const izquierda = piden.length + porVer.length > 0 || !!aviso;
  return (
    <Pantalla
      abajo
      className="inicio"
      sobre={t.titulo}
      dato={cuantas ? t.esperan(cuantas) : solos.length ? t.trabajan(solos.length) : t.alDia}
      detalle={cuantas ? (solos.length ? t.siguen(solos.length) : t.nadaMas) : solos.length ? t.nadaPorTi : t.alDiaDetalle}
      acciones={acciones}
    >
      <div className={izquierda ? "lado-a-lado" : undefined}>
        {izquierda && (
          <div className="inicio-piden">
            {aviso}
            <Pliega>
              {piden.map((p) => (
                <div key={p.clave} role="group" aria-label={p.nombre}>
                  {p.tarjetas}
                </div>
              ))}
              {porVer.map((p) => (
                <section key={p.clave} className="vidrio medio inicio-ver" aria-label={p.nombre}>
                  {p.figura}
                  <div className="renglon-texto">
                    <strong>{p.nombre}</strong>
                    <small>{p.hilo ? <Cambiados puente={puente} hilo={p.hilo} texto={p.texto} /> : p.texto}</small>
                  </div>
                  {p.otra}
                  <Boton aria-label={`${p.boton}: ${p.nombre}`} onClick={p.alVer}>
                    {p.boton}
                  </Boton>
                </section>
              ))}
            </Pliega>
          </div>
        )}
        <Tarjeta titulo={solos.length ? t.solos : t.nadaSolo} className="inicio-solos" pie={agenda}>
          {solos.length > 0 && (
            <ul className="lista">
              {solos.map((s) => (
                <li key={s.clave}>
                  <button type="button" className="renglon" aria-label={t.ver(s.nombre, s.texto)} onClick={s.alVer}>
                    {s.figura}
                    <span className="renglon-texto">
                      <strong>{s.nombre}</strong>
                      <small>
                        {s.ia && (
                          <span className={`inicio-ia ${s.obra ? "obra" : ""} ia-${s.ia}`}>
                            <span className="punto" aria-hidden="true" /> {textos.ias[s.ia]}
                          </span>
                        )}
                        {s.texto}
                      </small>
                    </span>
                    {s.avance && (
                      <>
                        <span className={`barra ${s.obra ? "obra" : ""} ${s.ia ? `ia-${s.ia}` : ""}`} aria-hidden="true">
                          <span style={{ width: `${(s.avance.van / s.avance.de) * 100}%` }} />
                        </span>
                        <small className="inicio-cifra">{t.paso(s.avance.van + 1, s.avance.de)}</small>
                      </>
                    )}
                  </button>
                </li>
              ))}
            </ul>
          )}
          {despues && (
            <div className="inicio-despues">
              <h3>{textos.encadenados.titulo}</h3>
              {despues}
            </div>
          )}
        </Tarjeta>
      </div>
      {caja}
    </Pantalla>
  );
}
