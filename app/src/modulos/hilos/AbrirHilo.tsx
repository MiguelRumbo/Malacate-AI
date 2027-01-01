import { ChevronDown, ChevronUp, Play } from "lucide-react";
import { useEffect, useState, type FormEvent, type ReactNode } from "react";
import type { Abierto, Agente, Comparacion, Corrida, Eleccion, Entorno, Envio, Ia, NivelDeTrabajo, Preferencia, Tarea, Tras } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { FiguraAgente, FiguraIa } from "../../ui/FiguraAgente";
import { Interruptor } from "../../ui/Interruptor";
import { Menu } from "../../ui/Menu";
import { Pantalla } from "../../ui/Pantalla";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import "./abrir.css";

const t = textos.abrirHilo;
/** Lo que cabe del nombre en la barra y en el mapa, con margen. */
const LARGO = 60;
const TAREAS = Object.keys(textos.tareas) as Tarea[];
const NIVELES = Object.keys(textos.balance.niveles) as NivelDeTrabajo[];

type Props = {
  puente: Puente;
  proyecto: { id: number; nombre: string; carpeta: string; otros: string[] };
  /** El hilo del chat del proyecto: de su carpeta nace la copia. */
  principal: number;
  /** `null` si ninguna IA sirve ahora. */
  eleccion: Omit<Envio, "texto"> | null;
  controles: ReactNode;
  /** Qué trabajo parece, por lo escrito. */
  proponer: (texto: string) => Tarea | null;
  /** Cuánto pide, si lo escrito lo delata. */
  pesar: (texto: string) => NivelDeTrabajo | null;
  nombreModelo: (ia: Ia, id: string | null) => string | null;
  /** La elección se puso sola, por lo aprendido. */
  puesto: boolean;
  /** Lo que ya viene escrito, por ejemplo desde un issue. */
  inicial?: { titulo: string; objetivo: string; repositorio?: string | null; pull?: number | null } | null;
  /** Los encendidos del proyecto. Vacío: no se ofrecen. */
  agentes: Agente[];
  /** El que ya viene elegido. */
  conAgente?: number | null;
  /** Las que pueden hacer lo mismo para comparar. Vacío: no se ofrece. */
  rivales: Ia[];
  alComparar: (comparacion: Comparacion) => void;
  alAbierto: (abierto: Abierto) => void;
  /** Los que se pueden esperar, con su nombre. Vacío: no se ofrece. */
  anteriores: { tras: Tras; nombre: string }[];
  /** Los que se pueden seguir en vez de abrir un solo hilo. */
  pipelines: { id: number; nombre: string; detalle: string }[];
  alIniciado: (corrida: Corrida) => void;
  /** El comando que deja lista cada copia. */
  preparar: ReactNode;
  /** Quedó esperando a otro. */
  alEncadenado: () => void;
  alCancelar: () => void;
};

/** El nombre sale de lo que se pidió: su primera frase, sin partir palabras. */
export function nombrar(objetivo: string) {
  const frase = objetivo.trim().split(/\n|[.:;?!](?:\s|$)/)[0]!.trim();
  if (frase.length <= LARGO) return frase;
  const corte = frase.slice(0, LARGO + 1);
  return corte.slice(0, corte.lastIndexOf(" ") > 20 ? corte.lastIndexOf(" ") : LARGO);
}

/** Se usa con `key` del proyecto. */
export function AbrirHilo({ puente, proyecto, principal, eleccion, controles, proponer, pesar, nombreModelo, puesto, inicial, agentes, conAgente = null, rivales, alComparar, alAbierto, anteriores, pipelines, alIniciado, preparar, alEncadenado, alCancelar }: Props) {
  // `null`: la persona no lo escribió y sale del objetivo.
  const [suTitulo, setTitulo] = useState<string | null>(inicial?.titulo ?? null);
  const [objetivo, setObjetivo] = useState(inicial?.objetivo ?? "");
  const titulo = suTitulo ?? nombrar(objetivo);
  const [repositorio, setRepositorio] = useState<string | null>(inicial?.repositorio ?? null);
  const [cambiando, setCambiando] = useState(false);
  const [mas, setMas] = useState(false);
  const [suPipeline, setPipeline] = useState<number | null>(null);
  const [conPull, setConPull] = useState(true);
  // Solo existe en el repositorio de donde vino.
  const ofrecePull = !!inicial?.pull && repositorio === (inicial.repositorio ?? null);
  const pull = ofrecePull && conPull ? inicial.pull! : undefined;
  const [cuando, setCuando] = useState(0);
  const pipeline = pull ? undefined : pipelines.find((p) => p.id === suPipeline);
  const tras = pull || pipeline ? undefined : anteriores[cuando - 1]?.tras;
  const [comparar, setComparar] = useState(false);
  const [cual, setCual] = useState(conAgente);
  const agente = agentes.find((a) => a.id === cual) ?? null;
  // `undefined`: la persona no lo tocó y vale lo que se propone; `null`: prefirió no decirlo.
  const [suya, setSuya] = useState<Tarea | null | undefined>();
  const sugerida = proponer(`${titulo}. ${objetivo}`);
  const tarea = suya === undefined ? sugerida : suya;
  const [suNivel, setSuNivel] = useState<NivelDeTrabajo | null | undefined>();
  const pesado = pesar(`${titulo}. ${objetivo}`);
  const nivel = suNivel === undefined ? pesado : suNivel;
  // Si la persona ya eligió IA, las reglas no eligen.
  const porReglas = !agente && eleccion?.ia === null ? tarea : null;
  const [haria, setHaria] = useState<{ de: string; eleccion: Eleccion } | null>(null);
  const ensayo = `${porReglas} ${nivel}`;
  const [otra, setOtra] = useState<Ia | null>(null);
  const una = eleccion?.ia ?? rivales[0] ?? null;
  const contrarias = rivales.filter((ia) => ia !== una);
  const rival = otra && contrarias.includes(otra) ? otra : (contrarias[0] ?? null);
  const [entorno, setEntorno] = useState<Entorno | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const listo = titulo.trim() !== "" && objetivo.trim() !== "" && (eleccion !== null || agente !== null) && !ocupado;

  useEffect(() => {
    let vivo = true;
    // Si no se puede leer, abrir lo dirá.
    puente.entorno(principal).then((e) => vivo && setEntorno(e), () => {});
    return () => void (vivo = false);
  }, [puente, principal]);

  useEffect(() => {
    if (!porReglas) return;
    let vivo = true;
    // Es un adelanto: si no se puede saber, se abre igual.
    puente.ensayarReparto(proyecto.id, porReglas, nivel).then((dicho) => vivo && setHaria({ de: ensayo, eleccion: dicho }), () => {});
    return () => void (vivo = false);
  }, [puente, proyecto.id, porReglas, nivel, ensayo]);

  async function abrir(e: FormEvent) {
    e.preventDefault();
    if (!listo) return;
    setOcupado(true);
    setError(null);
    try {
      if (pipeline && eleccion) return alIniciado(await puente.iniciarCorrida(pipeline.id, { titulo: titulo.trim(), objetivo, repositorio, modo: eleccion.modo }));
      if (tras && (agente || eleccion)) {
        const envio = agente ? { texto: objetivo, ia: null, modelo: null, esfuerzo: null, modo: agente.ficha.modo } : { ...eleccion!, texto: objetivo, ...(tarea && { tarea }), ...(tarea && nivel && { nivel }) };
        await puente.encadenarHilo(proyecto.id, { titulo: titulo.trim(), repositorio, agente: agente?.id ?? null, envio, despues_de: [tras] });
        return alEncadenado();
      }
      if (agente) {
        // La IA, el modelo y el modo salen de su ficha.
        const envio = { texto: objetivo, ia: null, modelo: null, esfuerzo: null, modo: agente.ficha.modo };
        return alAbierto(await puente.abrirHilo(proyecto.id, { titulo: titulo.trim(), repositorio, agente: agente.id, envio, pull }));
      }
      if (!eleccion) return;
      if (!pull && comparar && una && rival) {
        const { modelo, esfuerzo, modo } = eleccion;
        const ias: [Preferencia, Preferencia] = [
          { ia: una, modelo, esfuerzo },
          { ia: rival, modelo: null, esfuerzo: null },
        ];
        return alComparar(await puente.comparar(proyecto.id, { titulo: titulo.trim(), objetivo, repositorio, ias, modo, tarea: tarea ?? "Implementar", ensaya: null }));
      }
      alAbierto(await puente.abrirHilo(proyecto.id, { titulo: titulo.trim(), repositorio, agente: null, envio: { ...eleccion, texto: objetivo, ...(tarea && { tarea }), ...(tarea && nivel && { nivel }) }, pull }));
    } catch (fallo) {
      setError(explicar(fallo));
      setOcupado(false);
    }
  }

  const sobre = t.en(visible(proyecto.nombre));
  if (entorno && !entorno.git && !proyecto.otros.length)
    return <Pantalla sobre={sobre} dato={t.sinGit} detalle={t.sinGitDetalle} acciones={<Boton onClick={alCancelar}>{t.volver}</Boton>} />;

  const dicha = haria?.de === ensayo ? haria.eleccion : null;
  // Quién, y por qué: su agente, la que eligió la persona o la que dicen las reglas.
  const laIa = agente ? agente.ficha.ia : (eleccion?.ia ?? (porReglas ? (dicha?.tipo === "Trabaja" ? dicha.dato.ia : null) : null));
  const suModelo = eleccion?.ia ? nombreModelo(eleccion.ia, eleccion.modelo) : dicha?.tipo === "Trabaja" && laIa ? nombreModelo(laIa, dicha.dato.modelo) : null;
  const quien = pipeline ? t.loHacePipeline(pipeline.nombre) : agente ? t.loHaceAgente(agente.ficha.nombre, laIa && textos.ias[laIa]) : laIa ? t.loHace(textos.ias[laIa], suModelo) : t.loHaceMalacate;
  const porQue = pipeline
    ? pipeline.detalle
    : agente
      ? textos.agentes.lleva(textos.modos[agente.ficha.modo].nombre)
      : puesto
        ? t.puesto
        : eleccion?.ia
          ? textos.modos[eleccion.modo].detalle
          : dicha && dicha.tipo !== "Trabaja"
            ? textos.quien.sinCuota
            : tarea
              ? t.parece(textos.tareas[tarea], nivel && textos.balance.niveles[nivel].nombre)
              : t.alEmpezar;
  const dos = !agente && !pull && !tras && !pipeline && una && rival;
  return (
    <form onSubmit={(e) => void abrir(e)}>
      <Pantalla sobre={sobre} dato={t.pregunta} detalle={t.detalle} className="abrir">
        <Tarjeta vidrio="denso">
          <textarea className="entrada abrir-objetivo" autoFocus rows={5} aria-label={t.objetivo} value={objetivo} placeholder={t.ejemploObjetivo} onChange={(e) => setObjetivo(e.target.value)} />
          <div className="renglon abrir-quien" role="status">
            {agente ? (
              <span className={`figura-ia ${laIa ? `ia-${laIa}` : ""}`}>
                <FiguraAgente figura={agente.ficha.figura} marca="sinVer" />
              </span>
            ) : laIa ? (
              <FiguraIa ia={laIa} marca="sinVer" />
            ) : (
              <FiguraAgente figura="circulo" />
            )}
            <div className="renglon-texto">
              <strong>{quien}</strong>
              <small>{porQue}</small>
            </div>
            {!pipeline && (
              <Boton aria-expanded={cambiando} onClick={() => setCambiando(!cambiando)}>
                {cambiando ? t.listo : t.cambiar}
              </Boton>
            )}
          </div>
          {cambiando && !pipeline && (
            <div className="casilla abrir-controles">
              {agentes.length > 0 && (
                <Menu
                  etiqueta={textos.agentes.cual}
                  valor={agente ? String(agente.id) : ""}
                  opciones={[
                    { id: "", nombre: textos.agentes.ninguno, detalle: textos.agentes.ningunoDetalle },
                    ...agentes.map(({ id, ficha }) => ({ id: String(id), nombre: ficha.nombre, detalle: textos.tareas[ficha.tarea] })),
                  ]}
                  alElegir={(id) => setCual(id ? Number(id) : null)}
                />
              )}
              {!agente && (
                <Menu
                  etiqueta={t.tarea}
                  valor={tarea ?? ""}
                  opciones={[{ id: "", nombre: t.sinTarea, detalle: t.sinTareaDetalle }, ...TAREAS.map((id) => ({ id, nombre: textos.tareas[id] }))]}
                  alElegir={(id) => setSuya((id || null) as Tarea | null)}
                />
              )}
              {porReglas && (
                <Menu
                  etiqueta={textos.balance.cuanto}
                  valor={nivel ?? ""}
                  opciones={[{ id: "", nombre: textos.balance.normal, detalle: textos.balance.normalDetalle }, ...NIVELES.map((id) => ({ id, ...textos.balance.niveles[id] }))]}
                  alElegir={(id) => setSuNivel((id || null) as NivelDeTrabajo | null)}
                />
              )}
              {!agente && controles}
            </div>
          )}
          {ofrecePull && (
            <Renglon nombre={t.conPull(inicial.pull!)} detalle={t.conPullDetalle}>
              <Interruptor etiqueta={t.conPull(inicial.pull!)} encendido={conPull} alCambiar={() => setConPull(!conPull)} />
            </Renglon>
          )}
          {!eleccion && !agente && <p className="apoyo">{textos.proyectos.sinIa}</p>}
          {!repositorio && !tras && !!entorno?.git?.cambios && <p className="apoyo abrir-aviso">{t.sinGuardar(entorno.git.cambios)}</p>}
          {error && <p role="alert">{error}</p>}
          <div className="tarjeta-pie abrir-pie">
            <Boton type="submit" variante="principal" disabled={!listo}>
              <Play size={16} aria-hidden="true" /> {ocupado ? t.abriendo : tras ? textos.encadenados.encadenar : dos && comparar ? textos.comparar.empezar : t.empezar}
            </Boton>
            <Boton onClick={alCancelar}>{textos.proyectos.cancelar}</Boton>
            <button type="button" className="enlace" aria-expanded={mas} onClick={() => setMas(!mas)}>
              {t.mas} {mas ? <ChevronUp size={16} aria-hidden="true" /> : <ChevronDown size={16} aria-hidden="true" />}
            </button>
          </div>
        </Tarjeta>
        {mas && (
          <Tarjeta titulo={t.mas}>
            <div className="abrir-mas">
              {!pull && !pipeline && anteriores.length > 0 && (
                <Renglon nombre={t.cuando} detalle={tras ? textos.encadenados.nace : undefined}>
                  <Menu
                    etiqueta={textos.encadenados.cuando}
                    valor={String(tras ? cuando : 0)}
                    opciones={[{ id: "0", ...textos.encadenados.ahora }, ...anteriores.map(({ nombre }, i) => ({ id: String(i + 1), nombre: textos.encadenados.cuandoAcabe(nombre) }))]}
                    alElegir={(n) => setCuando(Number(n))}
                  />
                </Renglon>
              )}
              {dos && (
                <Renglon nombre={t.queDos} detalle={comparar ? textos.comparar.cuesta : textos.comparar.cual}>
                  {comparar && <Menu etiqueta={textos.comparar.otra} rotulo={textos.comparar.contra(textos.ias[una], textos.ias[rival])} valor={rival} opciones={contrarias.map((ia) => ({ id: ia, nombre: textos.ias[ia], ia }))} alElegir={(ia) => setOtra(ia as Ia)} />}
                  <Interruptor etiqueta={t.queDos} encendido={comparar} alCambiar={() => setComparar(!comparar)} />
                </Renglon>
              )}
              {!pull && !agente && pipelines.length > 0 && (
                <Renglon nombre={t.seguirPipeline} detalle={pipeline ? pipeline.detalle : undefined}>
                  <Menu
                    etiqueta={t.seguirPipeline}
                    valor={pipeline ? String(pipeline.id) : ""}
                    opciones={[{ id: "", nombre: t.ninguno }, ...pipelines.map((p) => ({ id: String(p.id), nombre: p.nombre, detalle: p.detalle }))]}
                    alElegir={(id) => setPipeline(id ? Number(id) : null)}
                  />
                </Renglon>
              )}
              {proyecto.otros.length > 0 && (
                <Renglon nombre={textos.repositorios.cual}>
                  <Menu
                    etiqueta={textos.repositorios.cual}
                    valor={repositorio ?? ""}
                    opciones={[proyecto.carpeta, ...proyecto.otros].map((c, i) => ({ id: i ? c : "", nombre: c.split(/[\\/]/).at(-1)!, detalle: visible(c) }))}
                    alElegir={(c) => setRepositorio(c || null)}
                  />
                </Renglon>
              )}
              <label className="campo">
                <span>{t.titulo}</span>
                <input type="text" value={titulo} maxLength={80} placeholder={t.ejemploTitulo} onChange={(e) => setTitulo(e.target.value)} />
              </label>
              {preparar}
            </div>
          </Tarjeta>
        )}
      </Pantalla>
    </form>
  );
}
