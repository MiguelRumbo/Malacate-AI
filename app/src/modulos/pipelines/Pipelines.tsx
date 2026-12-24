import { Pencil, Play, Plus, ShieldCheck } from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import type { Corrida, Hilo, Modo, Pipeline, Proyecto, Receta } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hace } from "../../ui/hora";
import { MarcaEstado } from "../../ui/MarcaEstado";
import { Menu } from "../../ui/Menu";
import { FichaPipeline } from "./FichaPipeline";
import { comoVa, explicarPipeline, pide } from "./palabras";
import { Pasos } from "./Pasos";
import { VerCorrida, type DeCorrida } from "./VerCorrida";
import "./pipelines.css";

const t = textos.pipelines;

type Props = DeCorrida & {
  proyecto: Proyecto;
  corridas: Corrida[];
  releer: (proyecto: number) => Promise<void>;
  hilos: Hilo[];
  /** Los que se pueden elegir para los pasos que cambian archivos. */
  modos: Modo[];
  ahora: number;
  /** Apagado, las que ya van se siguen viendo. */
  encendido: boolean;
  /** La que se abrió desde «Te necesita». */
  abierta: number | null;
};

/** Se usa con `key` del proyecto. */
export function Pipelines({ proyecto, corridas, releer, hilos, modos, ahora, encendido, abierta, ...deCorrida }: Props) {
  const { puente } = deCorrida;
  const [lista, setLista] = useState<Pipeline[] | null>(null);
  const [elegido, setElegido] = useState<number | null>(null);
  const [haciendo, setHaciendo] = useState<"iniciar" | "editar" | "nuevo" | "quitar" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  // Lo que la persona abrió o cerró a mano. Lo que la espera sale abierto.
  const [vistas, setVistas] = useState<Record<number, boolean>>(abierta === null ? {} : { [abierta]: true });
  const cual = lista?.find((p) => p.id === elegido) ?? lista?.[0];
  const revisa = cual?.receta.pasos.some((p) => p.tipo === "Ia" && p.dato.tarea === "Revisar" && !p.dato.ia);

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

  return (
    <div className="pipelines">
      <nav aria-label={t.pestana}>
        {lista?.map((p) => (
          <button
            key={p.id}
            type="button"
            aria-current={p.id === cual?.id && haciendo !== "nuevo" ? "true" : undefined}
            onClick={() => {
              setElegido(p.id);
              abrir(null);
            }}
          >
            <strong>{p.receta.nombre}</strong>
            <small>{t.cuantosPasos(p.receta.pasos.length)}</small>
          </button>
        ))}
        <Boton onClick={() => abrir("nuevo")}>
          <Plus size={16} aria-hidden="true" /> {t.nuevo}
        </Boton>
      </nav>
      <div className="pipelines-hoja">
        {haciendo === "nuevo" || haciendo === "editar" ? (
          <>
            <h1>{haciendo === "nuevo" ? t.nuevo : t.editar}</h1>
            <FichaPipeline key={haciendo} inicial={haciendo === "editar" ? cual?.receta : undefined} ias={proyecto.reglas.ias} ocupado={ocupado} error={error} alGuardar={guardar} alCancelar={() => abrir(null)} />
          </>
        ) : (
          <>
            {lista && !cual && <p>{t.ninguno}</p>}
            {cual && (
              <>
                <header>
                  <div>
                    <h1>{cual.receta.nombre}</h1>
                    <p>{cual.receta.detalle}</p>
                  </div>
                  <Boton onClick={() => abrir("quitar")}>{t.quitar}</Boton>
                  <Boton onClick={() => abrir("editar")}>
                    <Pencil size={15} aria-hidden="true" /> {t.editar}
                  </Boton>
                  {encendido && (
                    <Boton variante="principal" onClick={() => abrir("iniciar")}>
                      <Play size={15} aria-hidden="true" /> {t.iniciar}
                    </Boton>
                  )}
                </header>
                {haciendo === "quitar" && (
                  <div className="equipo-botones" role="group" aria-label={t.quitarSeguro}>
                    <span>{t.quitarSeguro}</span>
                    <Boton autoFocus onClick={() => abrir(null)}>
                      {t.no}
                    </Boton>
                    <Boton variante="grana" onClick={() => void hacer(() => puente.quitarPipeline(cual.id).then(leer))}>
                      {t.siQuitar}
                    </Boton>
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
                  <Pasos pasos={cual.receta.pasos} />
                )}
                {revisa && (
                  <p className="pipelines-nota">
                    <ShieldCheck size={16} aria-hidden="true" /> {t.otraEmpresa}
                  </p>
                )}
              </>
            )}
            {error && (
              <p role="alert">
                {error} {!lista && <Boton onClick={() => void leer()}>{textos.fallo.reintentar}</Boton>}
              </p>
            )}
            <h2>{t.corridas}</h2>
            {!corridas.length && <p>{t.sinCorridas}</p>}
            <ul className="corridas">
              {corridas.map((c) => {
                const hilo = hilos.find((h) => h.id === c.hilo);
                const { marca, texto } = comoVa(c, hilo);
                const vista = vistas[c.id] ?? pide(c);
                return (
                  <li key={c.id} className={pide(c) ? "pide" : undefined}>
                    <button type="button" aria-expanded={vista} onClick={() => setVistas((v) => ({ ...v, [c.id]: !vista }))}>
                      <strong>{visible(c.titulo)}</strong>
                      <span className="corrida-riel" aria-hidden="true">
                        {c.hechos.filter((h) => h.ia).map((h, i) => (
                          <span key={i} className={`ia-${h.ia}`} />
                        ))}
                      </span>
                      <span className="corrida-estado">
                        <MarcaEstado marca={marca} /> {texto}
                      </span>
                      <small>
                        {c.pipeline} · {hace(c.movida, ahora)}
                      </small>
                    </button>
                    {vista && <VerCorrida {...deCorrida} corrida={c} hilo={hilo} alCambiar={() => releer(proyecto.id)} />}
                  </li>
                );
              })}
            </ul>
          </>
        )}
      </div>
    </div>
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
    <form className="formulario pipelines-iniciar" onSubmit={enviar}>
      <p>{t.iniciarDetalle}</p>
      <label className="campo">
        <span>{textos.abrirHilo.titulo}</span>
        <input type="text" autoFocus maxLength={80} placeholder={textos.abrirHilo.ejemploTitulo} value={titulo} onChange={(e) => setTitulo(e.target.value)} />
      </label>
      <label className="campo">
        <span>{textos.abrirHilo.objetivo}</span>
        <textarea rows={4} placeholder={textos.abrirHilo.ejemploObjetivo} value={objetivo} onChange={(e) => setObjetivo(e.target.value)} />
      </label>
      <div className="equipo-botones">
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
      <div className="equipo-botones">
        <Boton type="submit" variante="principal" disabled={!listo}>
          {ocupado ? textos.abrirHilo.abriendo : t.empezar}
        </Boton>
        <Boton onClick={alCancelar}>{t.cancelar}</Boton>
      </div>
    </form>
  );
}
