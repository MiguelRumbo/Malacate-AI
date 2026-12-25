import { Pencil, Plus } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import type { Agente, Ficha, Hilo, Ia, Solicitud } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { enMarcha, marcaDe, ordenar, type Marca } from "../../ui/estados";
import { FiguraAgente } from "../../ui/FiguraAgente";
import { MarcaEstado } from "../../ui/MarcaEstado";
import { FichaAgente } from "./FichaAgente";
import type { Agentes } from "./useAgentes";
import "./agentes.css";

const t = textos.agentes;

type Props = {
  puente: Puente;
  proyecto: number;
  /** Las que el proyecto permite. */
  ias: Ia[];
  agentes: Agentes;
  hilos: Hilo[];
  nombreDe: (hilo: Hilo) => string;
  pideDe: (hilo: number) => Solicitud | undefined;
  alPedir: (agente: Agente) => void;
  alVer: (hilo: Hilo) => void;
};

type Suyo = { hilo: Hilo; marca: Marca; texto: string };

/** Se usa con `key` del proyecto. */
export function Oficios({ puente, proyecto, ias, agentes, hilos, nombreDe, pideDe, alPedir, alVer }: Props) {
  const { lista, releer } = agentes;
  const [elegido, setElegido] = useState<number | null>(null);
  const [editando, setEditando] = useState<"nuevo" | "suyo" | null>(null);
  const [quitando, setQuitando] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const agente = lista.find((a) => a.id === elegido);

  const trabajosDe = ({ id }: Agente): Suyo[] =>
    ordenar(hilos.filter((h) => h.agente === id && h.situacion === "Abierto").map((hilo) => ({ hilo, ...marcaDe(hilo, pideDe(hilo.id)) })));

  /** Lo que más urge de sus trabajos. Los que ya se vieron no cuentan. */
  function comoVa(a: Agente) {
    const suyos = trabajosDe(a);
    const trabajos = suyos.filter(({ hilo, marca }) => enMarcha(hilo) || marca === "teNecesita");
    const primero = suyos.find(({ marca }) => marca !== "quieto" && marca !== "terminado");
    if (!a.encendido || !primero) return { trabajos, marca: "quieto" as const, texto: a.encendido ? t.libre : t.apagado, ia: undefined };
    return { trabajos, marca: primero.marca, texto: primero.texto, ia: primero.hilo.ia };
  }

  /** Si la ficha se cierra, el foco vuelve a lo que la abrió. */
  const origen = useRef<string | null>(null);
  useEffect(() => {
    if (!editando && !quitando && origen.current) document.querySelector<HTMLElement>(`[data-origen="${origen.current}"]`)?.focus();
  }, [editando, quitando]);
  const desde = (boton: string, accion: () => void) => ({
    "data-origen": boton,
    onClick: () => {
      origen.current = boton;
      accion();
    },
  });

  async function pedir(accion: () => Promise<unknown>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await accion();
      await releer();
    } catch (e) {
      const errores: Record<string, string> = t.errores;
      setError(errores[(e as { tipo?: string }).tipo ?? ""] ?? explicar(e));
      if ((e as { tipo?: string }).tipo === "NoExiste") await releer();
    }
    setOcupado(false);
  }

  const guardar = (ficha: Ficha) =>
    void pedir(async () => {
      const guardado = editando === "suyo" && agente ? await puente.cambiarAgente(agente.id, ficha) : await puente.crearAgente(proyecto, ficha);
      setElegido(guardado.id);
      setEditando(null);
    });

  return (
    <section className="agentes" aria-label={t.titulo}>
      <div className="agentes-lista">
        <header>
          <h1>{t.titulo}</h1>
          <Boton {...desde("agente-nuevo", () => (setError(null), setElegido(null), setEditando("nuevo")))}>
            <Plus size={16} aria-hidden="true" /> {t.nuevo}
          </Boton>
        </header>
        <p>{t.detalle}</p>
        {agentes.error && (
          <div role="alert">
            {agentes.error} <Boton onClick={() => void releer()}>{textos.fallo.reintentar}</Boton>
          </div>
        )}
        <ul>
          {lista.map((a) => {
            const { trabajos, marca, texto, ia } = comoVa(a);
            const segunda = marca === "trabajando" && ia ? textos.ias[ia] : texto;
            return (
              <li key={a.id}>
                <button
                  type="button"
                  className={["agente", ia && `ia-${ia}`, `agente-${marca}`, !a.encendido && "apagado"].filter(Boolean).join(" ")}
                  aria-pressed={a.id === elegido}
                  aria-label={t.tarjeta(a.ficha.nombre, segunda === texto ? texto : `${segunda}, ${texto}`)}
                  onClick={() => {
                    setElegido(a.id === elegido ? null : a.id);
                    setEditando(null);
                    setQuitando(false);
                    setError(null);
                  }}
                >
                  {trabajos.length > 1 && <small className="agente-cuenta">{trabajos.length}</small>}
                  <span className="agente-figura">
                    <FiguraAgente figura={a.ficha.figura} marca={marca} />
                    <MarcaEstado marca={marca} />
                  </span>
                  <strong>{a.ficha.nombre}</strong>
                  <small>{segunda}</small>
                </button>
              </li>
            );
          })}
        </ul>
      </div>
      {editando ? (
        <aside className="agente-detalle" aria-label={editando === "nuevo" ? t.nuevo : t.editar}>
          <FichaAgente
            key={editando === "suyo" ? agente?.id : "nuevo"}
            inicial={editando === "suyo" ? agente?.ficha : undefined}
            ias={ias}
            ocupado={ocupado}
            error={error}
            alGuardar={guardar}
            alCancelar={() => (setError(null), setEditando(null))}
          />
        </aside>
      ) : (
        agente && (
          <aside className="agente-detalle" aria-label={agente.ficha.nombre}>
            <header className={comoVa(agente).ia ? `ia-${comoVa(agente).ia}` : undefined}>
              <FiguraAgente figura={agente.ficha.figura} marca={comoVa(agente).marca} />
              <h2>{agente.ficha.nombre}</h2>
            </header>
            <h3>{t.que}</h3>
            <p className="agente-instrucciones">{agente.ficha.instrucciones}</p>
            <h3>{t.quien}</h3>
            {agente.ficha.ia ? (
              <p className={`ia-${agente.ficha.ia}`}>
                <span className="punto" aria-hidden="true" /> {textos.ias[agente.ficha.ia]}
                {!ias.includes(agente.ficha.ia) && <small> {t.fuera}</small>}
              </p>
            ) : (
              <p>{t.laQueToque(textos.tareas[agente.ficha.tarea])}</p>
            )}
            <h3>{t.hasta}</h3>
            <p>
              {textos.modos[agente.ficha.modo].nombre}: {textos.modos[agente.ficha.modo].detalle.toLowerCase()}. {t.nuncaMas}
            </p>
            {trabajosDe(agente).length > 0 && (
              <>
                <h3>{t.trabajando}</h3>
                <ul>
                  {trabajosDe(agente).map(({ hilo, marca, texto }) => (
                    <li key={hilo.id} className={hilo.ia ? `ia-${hilo.ia}` : undefined}>
                      <button type="button" onClick={() => alVer(hilo)}>
                        <MarcaEstado marca={marca} />
                        <span>{nombreDe(hilo)}</span>
                        <small>{texto}</small>
                      </button>
                    </li>
                  ))}
                </ul>
              </>
            )}
            {error && <p role="alert">{error}</p>}
            {quitando ? (
              <div key="seguro" className="equipo-botones" role="group" aria-label={t.seguro}>
                <span>{t.seguro}</span>
                <Boton autoFocus onClick={() => setQuitando(false)}>
                  {t.no}
                </Boton>
                <Boton
                  variante="grana"
                  onClick={() =>
                    void pedir(async () => {
                      await puente.quitarAgente(agente.id);
                      setElegido(null);
                      setQuitando(false);
                    })
                  }
                >
                  {t.si}
                </Boton>
              </div>
            ) : (
              <div key="botones" className="equipo-botones">
                {agente.encendido && (
                  <Boton variante="principal" onClick={() => alPedir(agente)}>
                    {t.pedirle}
                  </Boton>
                )}
                <Boton {...desde("agente-editar", () => (setError(null), setEditando("suyo")))}>
                  <Pencil size={15} aria-hidden="true" /> {t.editar}
                </Boton>
                <Boton aria-disabled={ocupado} onClick={() => void pedir(() => puente.encenderAgente(agente.id, !agente.encendido))}>
                  {agente.encendido ? t.apagar : t.encender}
                </Boton>
                <Boton {...desde("agente-quitar", () => setQuitando(true))}>{t.quitar}</Boton>
              </div>
            )}
          </aside>
        )
      )}
    </section>
  );
}
