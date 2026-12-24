import { ChevronLeft, ChevronRight, Pencil, Plus, Workflow } from "lucide-react";
import { useState, type ReactNode } from "react";
import type { Cita, Ia, Modo, Proyecto, Vez } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import type { Marca } from "../../ui/estados";
import { FiguraAgente } from "../../ui/FiguraAgente";
import { Interruptor } from "../../ui/Interruptor";
import { MarcaEstado } from "../../ui/MarcaEstado";
import { Pestanas } from "../../ui/Pestanas";
import { comoHora, dicho, enPalabras, porQueNo, semana, type Dia, type Ocurre } from "./cuando";
import { explicarAgenda, Programar } from "./Programar";
import { useAgenda } from "./useAgenda";
import "./agenda.css";

const t = textos.agenda;
const VISTAS = (["semana", "dia"] as const).map((id) => ({ id, nombre: t.vistas[id] }));

/** Cómo va el hilo que abrió. */
export type Suyo = { marca: Marca; texto: string; ia: Ia | null; alVer: () => void };

type Props = {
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

export function Agenda({ puente, proyectos, proyecto, modosDe, hiloDe, conPipelines, encendida, ahora }: Props) {
  const { citas, equipos, error: sinLeer, releer } = useAgenda(puente, proyectos.map((p) => p.id));
  const [vista, setVista] = useState<"semana" | "dia">("semana");
  const [dia, setDia] = useState(0);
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

  const nombreDe = (id: number) => proyectos.find((p) => p.id === id)?.nombre ?? "";
  const dias = semana(citas ?? [], ahora);
  const visto = dias[dia]!;

  /** El color es el de la IA de su último hilo. La cara dice cómo va esa vez; sin ella, si está encendida. */
  function figura({ proyecto: suyo, programa: { quien }, encendida: prendida, veces }: Cita, lado: number, vez?: Vez | null) {
    const cual = vez ?? veces[0];
    const va = cual?.hilo ? hiloDe(cual.hilo) : undefined;
    const agente = quien.tipo === "Agente" && equipos[suyo]?.agentes.find((a) => a.id === quien.dato);
    return (
      <span className={`agenda-figura ${(vez || prendida) && va?.ia ? `ia-${va.ia}` : ""}`}>
        {agente ? <FiguraAgente figura={agente.ficha.figura} lado={lado} marca={vez ? (va?.marca ?? "quieto") : prendida ? "quieto" : "pausa"} /> : <Workflow size={lado * 0.7} aria-hidden="true" />}
      </span>
    );
  }

  function resultado({ cita, vez }: Ocurre): ReactNode {
    if (!vez) return null;
    const va = vez.hilo ? hiloDe(vez.hilo) : undefined;
    const no = porQueNo(vez.como);
    return (
      <small className="en-marcha">
        <MarcaEstado marca={no ? (vez.como.tipo === "Empezando" ? "trabajando" : "detenido") : (va?.marca ?? "terminado")} />
        {no ?? va?.texto ?? t.sinHilo}
        <span className="solo-lectores">{visible(cita.programa.titulo)}</span>
      </small>
    );
  }

  const tarjeta = (o: Ocurre, conObjetivo = false) => {
    const { cita, minutos, vez } = o;
    const va = vez?.hilo ? hiloDe(vez.hilo) : undefined;
    return (
      <li key={`${cita.id} ${vez?.cuando ?? "falta"}`}>
        <button type="button" onClick={() => (va ? va.alVer() : setEditando(cita))}>
          {figura(cita, 24, vez)}
          <time>{comoHora(minutos)}</time>
          <strong>{visible(cita.programa.titulo)}</strong>
          <small>{nombreDe(cita.proyecto)}</small>
          {conObjetivo && <p>{visible(cita.programa.objetivo)}</p>}
          {resultado(o)}
        </button>
      </li>
    );
  };

  const nombreDia = (d: Dia, i: number) => (i ? t.dias[d.fecha.getDay()] : t.esHoy);

  const lista = (titulo: string, suyas: Cita[]) =>
    suyas.length > 0 && (
      <section aria-label={titulo}>
        <h2>{titulo}</h2>
        <ul className="agenda-lista">
          {suyas.map((cita) => {
            const { id, programa, encendida: prendida, veces } = cita;
            const nombre = visible(programa.titulo);
            const ultima = veces[0];
            const va = ultima?.hilo ? hiloDe(ultima.hilo) : undefined;
            const pipeline = programa.quien.tipo === "Pipeline" ? equipos[cita.proyecto]?.pipelines.find((p) => p.id === (programa.quien as { dato: number }).dato) : null;
            const pasada = programa.cuando.tipo === "Fecha" && !prendida && ultima;
            return (
              <li key={id} className={prendida ? undefined : "apagada"}>
                {figura(cita, 28, prendida ? veces[0] : null)}
                <div>
                  <span>
                    <strong>{nombre}</strong> {enPalabras(programa)}
                  </span>
                  {ultima && (
                    <small>
                      {t.ultima(dicho(ultima.cuando, ahora))} {porQueNo(ultima.como) ?? va?.texto ?? t.sinHilo}
                      {va && (
                        <button type="button" className="enlace" aria-label={t.verHilo(nombre)} onClick={va.alVer}>
                          {t.ver}
                        </button>
                      )}
                    </small>
                  )}
                </div>
                {pipeline !== undefined && <small>{t.hasta(pipeline?.sin_parar ?? 1)}</small>}
                <Boton aria-label={t.editar(nombre)} title={t.editar(nombre)} onClick={() => setEditando(cita)}>
                  <Pencil size={15} aria-hidden="true" />
                </Boton>
                <Interruptor
                  etiqueta={t.encender(nombre)}
                  encendido={prendida}
                  disabled={!!pasada}
                  alCambiar={() => {
                    setError(null);
                    void puente.encenderCita(id, !prendida).then(releer, (e) => setError(explicarAgenda(e)));
                  }}
                />
              </li>
            );
          })}
        </ul>
      </section>
    );

  const alguna = !!citas?.length;
  return (
    <div className="agenda">
      <header>
        <div>
          <h1>{t.titulo}</h1>
          <p>{t.detalle}</p>
        </div>
        {alguna && <Pestanas juntas etiqueta={t.vistas.etiqueta} opciones={VISTAS} valor={vista} alElegir={setVista} />}
        <Boton variante="principal" disabled={!proyectos.length} onClick={() => setEditando("nueva")}>
          <Plus size={16} aria-hidden="true" /> {t.programar}
        </Boton>
      </header>
      {!encendida && <p className="agenda-aviso">{t.apagada}</p>}
      {(error ?? sinLeer) && <p role="alert">{error ?? sinLeer}</p>}
      {citas && !alguna && <p className="agenda-vacia">{proyectos.length ? t.vacia : t.sinProyectos}</p>}
      {alguna && vista === "semana" && (
        <ol className="agenda-semana">
          {dias.map((d, i) => (
            <li key={i} aria-current={i ? undefined : "date"}>
              <h2>
                <button
                  type="button"
                  aria-label={t.verDia(d.fecha.toLocaleDateString("es-MX", { weekday: "long", day: "numeric", month: "long" }))}
                  onClick={() => {
                    setDia(i);
                    setVista("dia");
                  }}
                >
                  <small>{nombreDia(d, i)}</small>
                  {d.fecha.getDate()}
                </button>
              </h2>
              {d.citas.length > 0 && <ul>{d.citas.map((o) => tarjeta(o))}</ul>}
            </li>
          ))}
        </ol>
      )}
      {alguna && vista === "dia" && (
        <section className="agenda-dia" aria-label={t.vistas.dia}>
          <div>
            <h2>{enLargo(visto.fecha, dia)}</h2>
            <Boton aria-label={t.antes} title={t.antes} disabled={dia === 0} onClick={() => setDia(dia - 1)}>
              <ChevronLeft size={16} aria-hidden="true" />
            </Boton>
            <Boton aria-label={t.despues} title={t.despues} disabled={dia === 6} onClick={() => setDia(dia + 1)}>
              <ChevronRight size={16} aria-hidden="true" />
            </Boton>
          </div>
          {visto.citas.length ? <ul>{visto.citas.map((o) => tarjeta(o, true))}</ul> : <p>{t.nadaEseDia}</p>}
        </section>
      )}
      {lista(t.repiten, (citas ?? []).filter((c) => c.programa.cuando.tipo === "Dias"))}
      {lista(t.unaVez, (citas ?? []).filter((c) => c.programa.cuando.tipo === "Fecha"))}
      <p className="agenda-pie">
        {t.nunca} {t.abierta}
      </p>
    </div>
  );
}

const enLargo = (fecha: Date, i: number) => {
  const largo = fecha.toLocaleDateString("es-MX", { weekday: "long", day: "numeric", month: "long" });
  return i ? largo.charAt(0).toUpperCase() + largo.slice(1) : t.hoyLargo(largo);
};
