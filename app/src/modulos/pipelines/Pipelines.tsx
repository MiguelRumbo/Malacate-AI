import { ArrowLeft, ChevronDown, ChevronRight, Play, Plus, Trash2 } from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import type { Corrida, Hilo, Modo, Pipeline, Proyecto, Receta } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hace } from "../../ui/hora";
import { Mas } from "../../ui/Mas";
import { Menu } from "../../ui/Menu";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { FichaPipeline } from "./FichaPipeline";
import { comoVa, explicarPipeline, ICONO_DE_PASO, iconoDe, nombrePaso, pide } from "./palabras";
import { quien } from "./Pasos";
import { VerCorrida, type DeCorrida } from "./VerCorrida";
import "./pipelines.css";

const t = textos.pipelines;

type Props = DeCorrida & {
  marco: Marco;
  alVolver: () => void;
  proyecto: Proyecto;
  corridas: Corrida[];
  releer: (proyecto: number) => Promise<void>;
  hilos: Hilo[];
  /** Los que se pueden elegir para los pasos que cambian archivos. */
  modos: Modo[];
  ahora: number;
  /** Apagado, las que ya van se siguen viendo. */
  encendido: boolean;
  /** La que se abrió desde su hilo. */
};

/** Se usa con `key` del proyecto. */
export function Pipelines({ marco, alVolver, proyecto, corridas, releer, hilos, modos, ahora, encendido, ...deCorrida }: Props) {
  const { puente } = deCorrida;
  const [lista, setLista] = useState<Pipeline[] | null>(null);
  const [elegido, setElegido] = useState<number | null>(null);
  const [haciendo, setHaciendo] = useState<"iniciar" | "editar" | "nuevo" | "quitar" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  // Lo que la persona abrió o cerró a mano. Lo que la espera sale abierto.
  const [vistas, setVistas] = useState<Record<number, boolean>>({});
  const cual = lista?.find((p) => p.id === elegido) ?? lista?.[0];

  const leer = useCallback(() => {
    setError(null);
    return puente.pipelines(proyecto.id).then(setLista, (e) => setError(explicarPipeline(e)));
  }, [puente, proyecto.id]);
  useEffect(() => void leer(), [leer]);

  async function hacer(accion: () => Promise<unknown>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await accion();
      setHaciendo(null);
    } catch (e) {
      setError(explicarPipeline(e));
    }
    setOcupado(false);
  }
  const abrir = (que: typeof haciendo) => {
    setError(null);
    setHaciendo(que);
  };
  const guardar = (receta: Receta) =>
    void hacer(async () => {
      const guardado = haciendo === "editar" && cual ? await puente.cambiarPipeline(cual.id, receta) : await puente.crearPipeline(proyecto.id, receta);
      setElegido(guardado.id);
      await leer();
    });

  if (haciendo === "nuevo" || haciendo === "editar")
    return <FichaPipeline key={haciendo} inicial={haciendo === "editar" ? cual?.receta : undefined} ias={proyecto.reglas.ias} ocupado={ocupado} error={error} alGuardar={guardar} alCancelar={() => abrir(null)} />;
  return (
    <Pantalla
      {...marco}
      dato={lista ? t.cuantos(lista.length) : t.pestana}
      detalle={t.paraQue}
      acciones={
        <>
          <Boton onClick={alVolver}>
            <ArrowLeft size={16} aria-hidden="true" /> {textos.equipo.volverAEquipo}
          </Boton>
          <Boton variante="principal" onClick={() => abrir("nuevo")}>
            <Plus size={16} aria-hidden="true" /> {t.nuevo}
          </Boton>
        </>
      }
    >
      {!encendido && <p className="vidrio denso pipelines-aviso">{t.errores.Apagado}</p>}
      {error && (
        <p className="vidrio denso pipelines-aviso" role="alert">
          {error} {!lista && <Boton onClick={() => void leer()}>{textos.fallo.reintentar}</Boton>}
        </p>
      )}
      <div className="lado-a-lado pipelines">
        <Tarjeta titulo={t.pestana}>
          {lista && !cual && <p className="apoyo">{t.ninguno}</p>}
          <ul className="elegibles">
            {lista?.map((p) => (
              <li key={p.id}>
                <button
                  type="button"
                  aria-current={p.id === cual?.id ? "true" : undefined}
                  onClick={() => {
                    setElegido(p.id);
                    abrir(null);
                  }}
                >
                  <span>{p.receta.nombre}</span>
                  <small>{t.cuantosPasos(p.receta.pasos.length)}</small>
                </button>
              </li>
            ))}
          </ul>
        </Tarjeta>
        {cual && (
          <Tarjeta
            vidrio="denso"
            titulo={cual.receta.nombre}
            nota={cual.receta.detalle}
            aparte={
              <div className="corrida-botones">
                <Boton onClick={() => abrir("editar")}>{t.editar}</Boton>
                <Mas grupos={[[{ id: "quitar", nombre: t.quitar, icono: Trash2, alElegir: () => abrir("quitar") }]]} />
              </div>
            }
            pie={
              haciendo === null &&
              encendido && (
                <Boton variante="principal" onClick={() => abrir("iniciar")}>
                  <Play size={16} aria-hidden="true" /> {t.iniciar}
                </Boton>
              )
            }
          >
            {haciendo === "quitar" && (
              <div className="casilla pregunta-seguro" role="group" aria-label={t.quitarSeguro}>
                <p>{t.quitarSeguro}</p>
                <div>
                  <Boton autoFocus onClick={() => abrir(null)}>
                    {t.no}
                  </Boton>
                  <Boton variante="grana" onClick={() => void hacer(() => puente.quitarPipeline(cual.id).then(leer))}>
                    {t.siQuitar}
                  </Boton>
                </div>
              </div>
            )}
            {haciendo === "iniciar" ? (
              <Iniciar
                proyecto={proyecto}
                modos={modos}
                ocupado={ocupado}
                alCancelar={() => abrir(null)}
                alIniciar={(encargo) =>
                  void hacer(async () => {
                    const nueva = await puente.iniciarCorrida(cual.id, encargo);
                    setVistas((v) => ({ ...v, [nueva.id]: true }));
                    await releer(proyecto.id);
                  })
                }
              />
            ) : (
              <ol className="lista pipelines-receta" aria-label={t.losPasos}>
                {cual.receta.pasos.map((p, i) => {
                  const Icono = ICONO_DE_PASO[iconoDe(p)];
                  return (
                    <li key={i}>
                      <Renglon icono={<Icono size={16} aria-hidden="true" />} nombre={visible(nombrePaso(p))} detalle={quien(p)} />
                    </li>
                  );
                })}
              </ol>
            )}
          </Tarjeta>
        )}
      </div>
      {corridas.length ? <h2 className="pipelines-corridas">{t.corridas}</h2> : <p className="vidrio medio aviso-suelto">{t.sinCorridas}</p>}
      {corridas.map((c) => {
        const hilo = hilos.find((h) => h.id === c.hilo);
        const { marca, texto } = comoVa(c, hilo);
        const vista = vistas[c.id] ?? pide(c);
        const Flecha = vista ? ChevronDown : ChevronRight;
        return (
          <section key={c.id} className="corrida" aria-label={visible(c.titulo)}>
            <button type="button" className="vidrio medio" aria-expanded={vista} onClick={() => setVistas((v) => ({ ...v, [c.id]: !vista }))}>
              <span className="renglon-texto">
                <strong>{visible(c.titulo)}</strong>
                <small className={marca}>
                  {texto}. {c.pipeline}, {hace(c.movida, ahora)}
                </small>
              </span>
              <Flecha size={16} aria-hidden="true" />
            </button>
            {vista && <VerCorrida {...deCorrida} entera corrida={c} hilo={hilo} alCambiar={() => releer(proyecto.id)} />}
          </section>
        );
      })}
    </Pantalla>
  );
}

type PropsIniciar = {
  proyecto: Proyecto;
  modos: Modo[];
  ocupado: boolean;
  alIniciar: (encargo: { titulo: string; objetivo: string; repositorio: string | null; modo: Modo }) => void;
  alCancelar: () => void;
};

function Iniciar({ proyecto, modos, ocupado, alIniciar, alCancelar }: PropsIniciar) {
  const [titulo, setTitulo] = useState("");
  const [objetivo, setObjetivo] = useState("");
  const [repositorio, setRepositorio] = useState<string | null>(null);
  const [modo, setModo] = useState<Modo>(proyecto.reglas.modo);
  const listo = titulo.trim() !== "" && objetivo.trim() !== "" && !ocupado;
  function enviar(e: FormEvent) {
    e.preventDefault();
    if (listo) alIniciar({ titulo: titulo.trim(), objetivo, repositorio, modo });
  }
  return (
    <form className="pipelines-iniciar" onSubmit={enviar}>
      <p className="apoyo">{t.iniciarDetalle}</p>
      <label className="campo">
        <span>{textos.abrirHilo.titulo}</span>
        <input type="text" autoFocus maxLength={80} placeholder={textos.abrirHilo.ejemploTitulo} value={titulo} onChange={(e) => setTitulo(e.target.value)} />
      </label>
      <label className="campo">
        <span>{textos.abrirHilo.objetivo}</span>
        <textarea rows={4} placeholder={textos.abrirHilo.ejemploObjetivo} value={objetivo} onChange={(e) => setObjetivo(e.target.value)} />
      </label>
      <div className="corrida-botones">
        {proyecto.otros.length > 0 && (
          <Menu
            etiqueta={textos.repositorios.cual}
            valor={repositorio ?? ""}
            opciones={[proyecto.carpeta, ...proyecto.otros].map((c, i) => ({ id: i ? c : "", nombre: c.split(/[\\/]/).at(-1)!, detalle: visible(c) }))}
            alElegir={(c) => setRepositorio(c || null)}
          />
        )}
        <Menu etiqueta={t.modo} valor={modo} opciones={modos.map((id) => ({ id, ...textos.modos[id] }))} alElegir={(id) => setModo(id as Modo)} />
      </div>
      <div className="corrida-botones">
        <Boton type="submit" variante="principal" disabled={!listo}>
          {ocupado ? textos.abrirHilo.abriendo : t.empezar}
        </Boton>
        <Boton onClick={alCancelar}>{t.cancelar}</Boton>
      </div>
    </form>
  );
}
