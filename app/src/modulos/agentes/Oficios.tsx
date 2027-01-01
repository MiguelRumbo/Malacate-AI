import { ChevronRight, MessagesSquare, Pencil, Plus, Trash2 } from "lucide-react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import type { Agente, Ficha, Hilo, Ia, Modo, Solicitud, Tarea } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { enMarcha, marcaDe, ordenar, type Marca } from "../../ui/estados";
import { FiguraAgente } from "../../ui/FiguraAgente";
import { Interruptor } from "../../ui/Interruptor";
import { MarcaEstado } from "../../ui/MarcaEstado";
import { Mas, type Accion } from "../../ui/Mas";
import { Menu } from "../../ui/Menu";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { FichaAgente } from "./FichaAgente";
import type { Agentes } from "./useAgentes";
import "./agentes.css";

const t = textos.agentes;

type Props = {
  marco: Marco;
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
  /** Abrir hilos sin preguntar: lo hace quien dirige. */
  solo: { encendido: boolean; alCambiar: () => void };
  /** Lo demás del equipo, en el menú. */
  mas: (Accion | false)[];
  /** Las dos tarjetas de abajo: el relevo y los pipelines. */
  children: ReactNode;
};

type Suyo = { hilo: Hilo; marca: Marca; texto: string };

/** Se usa con `key` del proyecto. */
export function Oficios({ marco, puente, proyecto, ias, agentes, hilos, nombreDe, pideDe, alPedir, alVer, solo, mas, children }: Props) {
  const { lista, releer } = agentes;
  const [suElegido, setElegido] = useState<number | null>(null);
  const [editando, setEditando] = useState<"nuevo" | "suyo" | null>(null);
  const [quitando, setQuitando] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  // Al entrar se ve el que más urge, o el primero.
  const urge = () => ordenar(hilos.filter((h) => h.agente !== null && h.situacion === "Abierto").map((hilo) => ({ hilo, ...marcaDe(hilo, pideDe(hilo.id)) })))[0]?.hilo.agente;
  const agente = lista.find((a) => a.id === suElegido) ?? lista.find((a) => a.id === urge()) ?? lista[0];
  const dirige = lista.find((a) => a.ficha.tarea === "Planear");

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

  // La que le tocaría a cada oficio ahora mismo, según el reparto.
  const [tocaria, setTocaria] = useState<Partial<Record<Tarea, Ia>>>({});
  const tareas = [...new Set(lista.filter((a) => !a.ficha.ia).map((a) => a.ficha.tarea))].join();
  useEffect(() => {
    let vivo = true;
    for (const tarea of tareas.split(",").filter(Boolean) as Tarea[])
      // Sin saberlo, dice que la elige Malacate.
      void puente.ensayarReparto(proyecto, tarea).then((e) => vivo && e.tipo === "Trabaja" && setTocaria((x) => ({ ...x, [tarea]: e.dato.ia })), () => {});
    return () => void (vivo = false);
  }, [puente, proyecto, tareas, ias.join()]);
  const suya = (a: Agente) => comoVa(a).ia ?? (a.ficha.ia && ias.includes(a.ficha.ia) ? a.ficha.ia : tocaria[a.ficha.tarea]);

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

  const cambiar = (cambio: Partial<Ficha>) => agente && void pedir(() => puente.cambiarAgente(agente.id, { ...agente.ficha, ...cambio }));
  const activos = lista.filter((a) => ["trabajando", "teNecesita"].includes(comoVa(a).marca)).length;
  const va = agente && comoVa(agente);
  const suyos = agente ? trabajosDe(agente) : [];

  const detalle = agente && va && (
    <Tarjeta
      vidrio="denso"
      className="agente-detalle"
      aria-label={agente.ficha.nombre}
      pie={
        quitando ? (
          <div key="seguro" className="campo-acciones" role="group" aria-label={t.seguro}>
            <span>{t.seguro}</span>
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
            <Boton autoFocus onClick={() => setQuitando(false)}>
              {t.no}
            </Boton>
          </div>
        ) : (
          <div key="botones" className="campo-acciones">
            {agente.encendido && (
              <Boton variante="principal" onClick={() => alPedir(agente)}>
                {t.pedirle}
              </Boton>
            )}
            <Boton aria-disabled={ocupado} onClick={() => void pedir(() => puente.encenderAgente(agente.id, !agente.encendido))}>
              {agente.encendido ? t.apagar : t.encender}
            </Boton>
            <Mas
              etiqueta={t.masDe(agente.ficha.nombre)}
              grupos={[
                [
                  { id: "editar", nombre: t.editar, icono: Pencil, alElegir: () => (setError(null), setEditando("suyo")) },
                  { id: "quitar", nombre: t.quitar, icono: Trash2, alElegir: () => setQuitando(true) },
                ],
              ]}
            />
          </div>
        )
      }
    >
      <header className={`agente-cabeza ${suya(agente) ? `ia-${suya(agente)}` : ""}`}>
        <FiguraAgente figura={agente.ficha.figura} marca={va.marca} lado={48} />
        <div>
          <h2>{agente.ficha.nombre}</h2>
          <small className={`agente-${va.marca}`}>
            <MarcaEstado marca={va.marca} /> {va.texto}
          </small>
        </div>
      </header>
      {error && <p role="alert">{error}</p>}
      <div className="lista recorre">
        <Renglon
          nombre={t.queIa}
          detalle={agente.ficha.ia && !ias.includes(agente.ficha.ia) ? t.fuera : agente.ficha.ia ? undefined : suya(agente) ? t.ahoraEs(textos.ias[suya(agente)!]) : t.paraTarea(textos.tareas[agente.ficha.tarea])}
        >
          <Menu
            etiqueta={t.queIa}
            valor={agente.ficha.ia ?? ""}
            opciones={[{ id: "", nombre: t.cualquiera, detalle: t.cualquieraDetalle }, ...ias.map((ia) => ({ id: ia, nombre: textos.ias[ia], ia }))]}
            alElegir={(id) => cambiar({ ia: (id || null) as Ia | null })}
          />
        </Renglon>
        <Renglon nombre={t.hasta} detalle={t.nuncaMas}>
          <Menu etiqueta={t.hasta} valor={agente.ficha.modo} opciones={(Object.keys(textos.modos) as Modo[]).map((id) => ({ id, ...textos.modos[id] }))} alElegir={(id) => cambiar({ modo: id as Modo })} />
        </Renglon>
        {agente === dirige && (
          <Renglon nombre={textos.hilosSolos.solo} detalle={solo.encendido ? textos.hilosSolos.siSolo : textos.hilosSolos.siNo}>
            <Interruptor etiqueta={textos.hilosSolos.solo} encendido={solo.encendido} alCambiar={solo.alCambiar} />
          </Renglon>
        )}
        <button type="button" className="renglon agente-instrucciones" {...desde("agente-editar", () => (setError(null), setEditando("suyo")))}>
          <span className="renglon-texto">
            <span>{t.susInstrucciones}</span>
            <small>{visible(agente.ficha.instrucciones)}</small>
          </span>
          <ChevronRight size={16} aria-hidden="true" />
        </button>
        {suyos.map(({ hilo, marca, texto }) => (
          <button key={hilo.id} type="button" className={`renglon agente-hilo ${hilo.ia ? `ia-${hilo.ia}` : ""}`} onClick={() => alVer(hilo)}>
            <span className="renglon-texto">
              <span>{nombreDe(hilo)}</span>
              <small>
                <MarcaEstado marca={marca} /> {texto}
              </small>
            </span>
            <ChevronRight size={16} aria-hidden="true" />
          </button>
        ))}
      </div>
    </Tarjeta>
  );

  return (
    <Pantalla
      {...marco}
      className="agentes"
      dato={activos ? t.trabajan(activos) : t.todosLibres}
      detalle={t.detalle}
      acciones={
        <>
          <Mas
            grupos={[
              mas,
              [!dirige && { id: "solo", nombre: solo.encendido ? textos.hilosSolos.dejarDeAbrir : textos.hilosSolos.solo, detalle: solo.encendido ? textos.hilosSolos.siSolo : textos.hilosSolos.siNo, icono: MessagesSquare, alElegir: solo.alCambiar }],
            ]}
          />
          <Boton {...desde("agente-nuevo", () => (setError(null), setEditando("nuevo")))}>
            <Plus size={16} aria-hidden="true" /> {t.nuevo}
          </Boton>
        </>
      }
    >
      {agentes.error && (
        <div role="alert" className="vidrio denso aviso-suelto">
          {agentes.error} <Boton onClick={() => void releer()}>{textos.fallo.reintentar}</Boton>
        </div>
      )}
      <div className="lado-a-lado crece agentes-cuerpo">
        <div className="agentes-izquierda">
          <Tarjeta className="agentes-lista" aria-label={t.titulo}>
            <ul>
              {lista.map((a) => {
                const { trabajos, marca, texto } = comoVa(a);
                const ia = suya(a);
                return (
                  <li key={a.id}>
                    <button
                      type="button"
                      className={["agente", ia && `ia-${ia}`, `agente-${marca}`, marca === "trabajando" && "obra", !a.encendido && "apagado"].filter(Boolean).join(" ")}
                      aria-pressed={a.id === agente?.id}
                      aria-label={t.tarjeta(a.ficha.nombre, [texto, ia && textos.ias[ia]].filter(Boolean).join(", "))}
                      onClick={() => {
                        setElegido(a.id);
                        setEditando(null);
                        setQuitando(false);
                        setError(null);
                      }}
                    >
                      {trabajos.length > 1 && <small className="agente-cuenta">{trabajos.length}</small>}
                      <FiguraAgente figura={a.ficha.figura} marca={marca} lado={52} />
                      <strong>{a.ficha.nombre}</strong>
                      <small>{texto}</small>
                      <small className="agente-ia">
                        {ia ? (
                          <>
                            <span className="punto" aria-hidden="true" /> {textos.ias[ia]}
                          </>
                        ) : (
                          t.cualquiera
                        )}
                      </small>
                    </button>
                  </li>
                );
              })}
            </ul>
          </Tarjeta>
          <div className="lado-a-lado siempre agentes-abajo">{children}</div>
        </div>
        {editando ? (
          <Tarjeta vidrio="denso" className="agente-detalle" titulo={editando === "nuevo" ? t.nuevo : agente?.ficha.nombre}>
            <FichaAgente
              key={editando === "suyo" ? agente?.id : "nuevo"}
              inicial={editando === "suyo" ? agente?.ficha : undefined}
              ias={ias}
              ocupado={ocupado}
              error={error}
              alGuardar={guardar}
              alCancelar={() => (setError(null), setEditando(null))}
            />
          </Tarjeta>
        ) : (
          detalle
        )}
      </div>
    </Pantalla>
  );
}
