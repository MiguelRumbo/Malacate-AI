import { Pencil, Play, Plus, Workflow } from "lucide-react";
import { useState } from "react";
import type { Cita, Ia, Modo, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import type { Marca } from "../../ui/estados";
import { FiguraAgente } from "../../ui/FiguraAgente";
import { Interruptor } from "../../ui/Interruptor";
import { Mas } from "../../ui/Mas";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Tarjeta } from "../../ui/Tarjeta";
import { comoHora, dicho, enPalabras, porQueNo, semana, type Ocurre } from "./cuando";
import { explicarAgenda, Programar } from "./Programar";
import { useAgenda } from "./useAgenda";
import "./agenda.css";

const t = textos.agenda;

/** Cómo va el hilo que abrió. */
export type Suyo = { marca: Marca; texto: string; ia: Ia | null; alVer: () => void };

type Props = {
  marco: Marco;
  puente: Puente;
  proyectos: Proyecto[];
  /** El que se estaba viendo. */
  proyecto: number | null;
  modosDe: (proyecto: Proyecto) => Modo[];
  /** `undefined`: ya no está a la vista. */
  hiloDe: (id: number) => Suyo | undefined;
  conPipelines: boolean;
  /** Apagada en Ajustes: se ve, pero nada empieza. */
  encendida: boolean;
  ahora: number;
};

export function Agenda({ marco, puente, proyectos, proyecto, modosDe, hiloDe, conPipelines, encendida, ahora }: Props) {
  const { citas, equipos, error: sinLeer, releer } = useAgenda(puente, proyectos.map((p) => p.id));
  const [editando, setEditando] = useState<Cita | "nueva" | null>(null);
  const [error, setError] = useState<string | null>(null);

  if (editando && proyectos.length)
    return (
      <Programar
        puente={puente}
        proyectos={proyectos}
        proyecto={proyecto}
        cita={editando === "nueva" ? null : editando}
        equipos={equipos}
        modosDe={modosDe}
        conPipelines={conPipelines}
        encendida={encendida}
        alAcabar={() => {
          setEditando(null);
          void releer();
        }}
      />
    );

  const nombreDe = (id: number) => visible(proyectos.find((p) => p.id === id)?.nombre ?? "");
  const dias = semana(citas ?? [], ahora);
  const cual = dias.findIndex((d) => d.citas.some((c) => !c.vez));
  const proxima = dias[cual]?.citas.find((c) => !c.vez);

  /** El color es el de la IA de su último hilo. */
  const colorDe = (cita: Cita, vez = cita.veces[0]) => {
    const ia = vez?.hilo ? hiloDe(vez.hilo)?.ia : null;
    return ia ? `ia-${ia}` : "";
  };

  /** La cara dice cómo va esa vez; sin ella, si está encendida. */
  function figura({ proyecto: suyo, programa: { quien }, encendida: prendida }: Cita) {
    const agente = quien.tipo === "Agente" && equipos[suyo]?.agentes.find((a) => a.id === quien.dato);
    return agente ? <FiguraAgente figura={agente.ficha.figura} lado={32} marca={prendida ? "quieto" : "pausa"} /> : <Workflow size={24} aria-hidden="true" />;
  }

  function ficha({ cita, minutos, vez }: Ocurre) {
    const va = vez?.hilo ? hiloDe(vez.hilo) : undefined;
    const como = vez && (porQueNo(vez.como) ?? va?.texto ?? t.sinHilo);
    return (
      <li key={`${cita.id} ${vez?.cuando ?? "falta"}`}>
        <button type="button" className={colorDe(cita, vez ?? undefined)} title={`${nombreDe(cita.proyecto)}: ${visible(cita.programa.objetivo)}`} onClick={() => (va ? va.alVer() : setEditando(cita))}>
          <time>{comoHora(minutos)}</time>
          <span>{visible(cita.programa.titulo)}</span>
          {como && <small>{como}</small>}
        </button>
      </li>
    );
  }

  function empezar(cita: Cita) {
    setError(null);
    void puente.empezarCita(cita.id).then(releer, (e) => setError(explicarAgenda(e)));
  }

  function renglon(cita: Cita) {
    const { id, programa, encendida: prendida, veces } = cita;
    const nombre = visible(programa.titulo);
    const ultima = veces[0];
    const va = ultima?.hilo ? hiloDe(ultima.hilo) : undefined;
    const pipeline = programa.quien.tipo === "Pipeline" ? equipos[cita.proyecto]?.pipelines.find((p) => p.id === (programa.quien as { dato: number }).dato) : null;
    const pasada = programa.cuando.tipo === "Fecha" && !prendida && ultima;
    return (
      <li key={id} className={`renglon ${colorDe(cita)} ${prendida ? "" : "apagada"}`}>
        <span className="agenda-figura">{figura(cita)}</span>
        <div className="renglon-texto">
          <strong>{nombre}</strong>
          <small>
            {[proyectos.length > 1 && nombreDe(cita.proyecto), enPalabras(programa), pipeline !== null && t.hasta(pipeline?.sin_parar ?? 1)].filter(Boolean).join(". ")}
            {ultima && `. ${t.ultima(dicho(ultima.cuando, ahora))} ${porQueNo(ultima.como) ?? va?.texto ?? t.sinHilo}`}
          </small>
        </div>
        {va && (
          <button type="button" className="enlace" aria-label={t.verHilo(nombre)} onClick={va.alVer}>
            {t.ver}
          </button>
        )}
        <Interruptor
          etiqueta={t.encender(nombre)}
          encendido={prendida}
          disabled={!!pasada}
          alCambiar={() => {
            setError(null);
            void puente.encenderCita(id, !prendida).then(releer, (e) => setError(explicarAgenda(e)));
          }}
        />
        <Mas
          etiqueta={t.mas(nombre)}
          grupos={[
            [
              { id: "cambiar", nombre: t.cambiar, icono: Pencil, alElegir: () => setEditando(cita) },
              encendida && { id: "ahora", nombre: t.ahora, detalle: t.ahoraDetalle, icono: Play, alElegir: () => empezar(cita) },
            ],
          ]}
        />
      </li>
    );
  }

  const alguna = !!citas?.length;
  return (
    <Pantalla
      {...marco}
      className="agenda"
      dato={!citas ? textos.hilo.cargando : proxima ? t.aLas(cual === 0 ? t.esHoy : t.dias[dias[cual]!.fecha.getDay()]!, comoHora(proxima.minutos)) : t.nadaProgramado}
      detalle={!encendida ? t.apagada : proxima ? t.queEnDonde(visible(proxima.cita.programa.titulo), nombreDe(proxima.cita.proyecto)) : proyectos.length ? t.vacia : t.sinProyectos}
      acciones={
        <Boton variante="principal" disabled={!proyectos.length} onClick={() => setEditando("nueva")}>
          <Plus size={16} aria-hidden="true" /> {t.programar}
        </Boton>
      }
    >
      {(error ?? sinLeer) && (
        <p className="vidrio denso aviso-suelto" role="alert">
          {error ?? sinLeer}
        </p>
      )}
      <Tarjeta className="agenda-hoja" aria-label={t.semana}>
        <ol className="agenda-semana">
          {dias.map((d, i) => (
            <li key={i} aria-current={i ? undefined : "date"}>
              <h2>
                <small>{i ? t.dias[d.fecha.getDay()] : t.esHoy}</small>
                {d.fecha.getDate()}
              </h2>
              {d.citas.length > 0 && <ul>{d.citas.map(ficha)}</ul>}
            </li>
          ))}
        </ol>
      </Tarjeta>
      {alguna && (
        <Tarjeta pie={<small>{t.corto}</small>}>
          <ul className="lista">{[...citas].sort((a, b) => Number(a.programa.cuando.tipo === "Fecha") - Number(b.programa.cuando.tipo === "Fecha")).map(renglon)}</ul>
        </Tarjeta>
      )}
    </Pantalla>
  );
}
