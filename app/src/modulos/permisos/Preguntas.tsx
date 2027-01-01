import { useId, useState } from "react";
import type { Pregunta } from "../../contratos";
import { textos } from "../../textos/es";
import { BloqueGrana, visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";

const t = textos.permiso.preguntas;
const LARGO = 4000;

type Dicha = { elegidas: string[]; otra: string };
const nada: Dicha = { elegidas: [], otra: "" };
const todo = ({ elegidas, otra }: Dicha) => (otra.trim() ? [...elegidas, otra.trim()] : elegidas);

type Props = { preguntas: Pregunta[]; ocupado: boolean; /** `null`: que decida la IA. */ alContestar: (respuestas: string[][] | null) => void };

/** Lo que una IA necesita saber para seguir. Una sola pregunta de una sola respuesta se contesta con un botón. */
export function Preguntas({ preguntas, ocupado, alContestar }: Props) {
  const [dichas, setDichas] = useState<Dicha[]>(() => preguntas.map(() => nada));
  const id = useId();
  const poner = (cual: number, que: (antes: Dicha) => Dicha) => setDichas((d) => d.map((x, i) => (i === cual ? que(x) : x)));
  const directa = preguntas.length === 1 && !preguntas[0]!.varias;
  const respuestas = dichas.map(todo);

  function elegir(cual: number, { varias }: Pregunta, nombre: string) {
    if (directa) return alContestar([[nombre]]);
    poner(cual, ({ elegidas, otra }) => {
      const quedan = elegidas.filter((e) => e !== nombre);
      const suma = quedan.length === elegidas.length ? [nombre] : [];
      return varias ? { elegidas: [...quedan, ...suma], otra } : { elegidas: suma, otra: "" };
    });
  }

  return (
    <BloqueGrana
      titulo={preguntas.length === 1 ? visible(preguntas[0]!.texto) : t.titulo(preguntas.length)}
      acciones={
        <>
          {(!directa || respuestas[0]!.length > 0) && (
            <Boton variante="grana" disabled={ocupado || respuestas.some((r) => !r.length)} onClick={() => alContestar(respuestas)}>
              {t.enviar}
            </Boton>
          )}
          <Boton disabled={ocupado} onClick={() => alContestar(null)}>
            {t.queDecida}
          </Boton>
        </>
      }
    >
      {preguntas.map((p, i) => (
        <fieldset key={i} className="pregunta" disabled={ocupado}>
          <legend className={preguntas.length === 1 ? "solo-lectores" : undefined}>{visible(p.texto)}</legend>
          {p.varias && <small>{t.varias}</small>}
          <div className="pregunta-opciones" {...(!directa && !p.varias && { role: "radiogroup", "aria-label": visible(p.titulo || p.texto) })}>
            {p.opciones.map((o) => (
              <button
                key={o.nombre}
                type="button"
                {...(!directa && { role: p.varias ? "checkbox" : "radio", "aria-checked": dichas[i]!.elegidas.includes(o.nombre) })}
                onClick={() => elegir(i, p, o.nombre)}
              >
                {visible(o.nombre)}
                {o.detalle && <small>{visible(o.detalle)}</small>}
              </button>
            ))}
          </div>
          <input
            id={`${id}-${i}`}
            type="text"
            aria-label={`${t.otra}: ${visible(p.texto)}`}
            placeholder={t.otra}
            maxLength={LARGO}
            value={dichas[i]!.otra}
            // Si solo cabe una, escribir otra quita la elegida.
            onChange={({ target }) => poner(i, ({ elegidas }) => ({ otra: target.value, elegidas: p.varias ? elegidas : [] }))}
          />
        </fieldset>
      ))}
    </BloqueGrana>
  );
}
