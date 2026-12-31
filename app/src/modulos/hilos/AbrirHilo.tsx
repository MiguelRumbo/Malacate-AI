import { useEffect, useState, type FormEvent, type ReactNode } from "react";
import type { Abierto, Agente, Comparacion, Eleccion, Entorno, Envio, Ia, NivelDeTrabajo, Preferencia, Tarea, Tras } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";

const t = textos.abrirHilo;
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
  quienLoHaria: (eleccion: Eleccion) => ReactNode;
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
  /** Quedó esperando a otro. */
  alEncadenado: () => void;
  alCancelar: () => void;
};

/** Se usa con `key` del proyecto. */
export function AbrirHilo({ puente, proyecto, principal, eleccion, controles, proponer, pesar, quienLoHaria, puesto, inicial, agentes, conAgente = null, rivales, alComparar, alAbierto, anteriores, alEncadenado, alCancelar }: Props) {
  const [titulo, setTitulo] = useState(inicial?.titulo ?? "");
  const [objetivo, setObjetivo] = useState(inicial?.objetivo ?? "");
  const [repositorio, setRepositorio] = useState<string | null>(inicial?.repositorio ?? null);
  const [conPull, setConPull] = useState(true);
  // Solo existe en el repositorio de donde vino.
  const ofrecePull = !!inicial?.pull && repositorio === (inicial.repositorio ?? null);
  const pull = ofrecePull && conPull ? inicial.pull! : undefined;
  const [cuando, setCuando] = useState(0);
  const tras = pull ? undefined : anteriores[cuando - 1]?.tras;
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

  if (entorno && !entorno.git && !proyecto.otros.length)
    return (
      <div className="proyectos-centro">
        <h1>{t.sinGit}</h1>
        <p>{t.sinGitDetalle}</p>
        <Boton onClick={alCancelar}>{t.volver}</Boton>
      </div>
    );
  return (
    <form className="proyectos-nuevo" aria-labelledby="abrir-hilo-titulo" onSubmit={(e) => void abrir(e)}>
      <h1 id="abrir-hilo-titulo">{t.abrir}</h1>
      <p>{t.detalle(proyecto.nombre)}</p>
      <label className="campo">
        <span>{t.titulo}</span>
        <input type="text" value={titulo} maxLength={80} placeholder={t.ejemploTitulo} onChange={(e) => setTitulo(e.target.value)} />
      </label>
      <label className="campo">
        <span>{t.objetivo}</span>
        <textarea rows={5} value={objetivo} placeholder={t.ejemploObjetivo} onChange={(e) => setObjetivo(e.target.value)} />
      </label>
      {proyecto.otros.length > 0 && (
        <div className="campo">
          <span>{textos.repositorios.cual}</span>
          <Menu
            etiqueta={textos.repositorios.cual}
            valor={repositorio ?? ""}
            opciones={[proyecto.carpeta, ...proyecto.otros].map((c, i) => ({ id: i ? c : "", nombre: c.split(/[\\/]/).at(-1)!, detalle: visible(c) }))}
            alElegir={(c) => setRepositorio(c || null)}
          />
        </div>
      )}
      {agentes.length > 0 && (
        <div className="campo">
          <span>{textos.agentes.cual}</span>
          <Menu
            etiqueta={textos.agentes.cual}
            valor={agente ? String(agente.id) : ""}
            opciones={[
              { id: "", nombre: textos.agentes.ninguno, detalle: textos.agentes.ningunoDetalle },
              ...agentes.map(({ id, ficha }) => ({ id: String(id), nombre: ficha.nombre, detalle: textos.tareas[ficha.tarea] })),
            ]}
            alElegir={(id) => setCual(id ? Number(id) : null)}
          />
          {agente && <small>{textos.agentes.lleva(textos.modos[agente.ficha.modo].nombre, agente.ficha.ia && textos.ias[agente.ficha.ia])}</small>}
        </div>
      )}
      {!agente && (
        <div className="campo">
          <span>{textos.quien.tarea}</span>
          <Menu
            etiqueta={textos.quien.tarea}
            valor={tarea ?? ""}
            opciones={[{ id: "", nombre: t.sinTarea, detalle: t.sinTareaDetalle }, ...TAREAS.map((id) => ({ id, nombre: textos.tareas[id] }))]}
            alElegir={(id) => setSuya((id || null) as Tarea | null)}
          />
          {suya === undefined && sugerida && <small>{t.sugerida}</small>}
        </div>
      )}
      {porReglas && (
        <div className="campo">
          <span>{textos.balance.cuanto}</span>
          <Menu
            etiqueta={textos.balance.cuanto}
            valor={nivel ?? ""}
            opciones={[{ id: "", nombre: textos.balance.normal, detalle: textos.balance.normalDetalle }, ...NIVELES.map((id) => ({ id, ...textos.balance.niveles[id] }))]}
            alElegir={(id) => setSuNivel((id || null) as NivelDeTrabajo | null)}
          />
          {suNivel === undefined && pesado && <small>{textos.balance.pesado}</small>}
          {haria?.de === ensayo && (
            <div className="abrir-haria" role="status">
              {quienLoHaria(haria.eleccion)}
            </div>
          )}
        </div>
      )}
      {controles && !agente && <div className="abrir-controles">{controles}</div>}
      {puesto && !agente && <p>{t.puesto}</p>}
      {ofrecePull && (
        <label className="opcion">
          <input type="checkbox" checked={conPull} onChange={(e) => setConPull(e.target.checked)} />
          <span>
            {t.conPull(inicial.pull!)}
            <small>{t.conPullDetalle}</small>
          </span>
        </label>
      )}
      {!pull && anteriores.length > 0 && (
        <div className="campo">
          <span>{textos.encadenados.cuando}</span>
          <Menu
            etiqueta={textos.encadenados.cuando}
            valor={String(tras ? cuando : 0)}
            opciones={[{ id: "0", ...textos.encadenados.ahora }, ...anteriores.map(({ nombre }, i) => ({ id: String(i + 1), nombre: textos.encadenados.cuandoAcabe(nombre) }))]}
            alElegir={(n) => setCuando(Number(n))}
          />
          {tras && <small>{textos.encadenados.nace}</small>}
        </div>
      )}
      {!agente && !pull && !tras && una && rival && (
        <div className="abrir-comparar">
          <label className="opcion">
            <input type="checkbox" checked={comparar} onChange={(e) => setComparar(e.target.checked)} />
            {textos.comparar.cual}
          </label>
          {comparar && (
            <>
              <div>
                {textos.comparar.contra(textos.ias[una])}
                <Menu etiqueta={textos.comparar.otra} valor={rival} opciones={contrarias.map((ia) => ({ id: ia, nombre: textos.ias[ia], ia }))} alElegir={(ia) => setOtra(ia as Ia)} />
              </div>
              <p>{textos.comparar.cuesta}</p>
            </>
          )}
        </div>
      )}
      {!eleccion && !agente && <p>{textos.proyectos.sinIa}</p>}
      {!repositorio && !tras && !!entorno?.git?.cambios && <p className="abrir-aviso">{t.sinGuardar(entorno.git.cambios)}</p>}
      {error && <p role="alert">{error}</p>}
      <div className="campo-acciones">
        <Boton type="submit" variante="principal" disabled={!listo}>
          {ocupado ? t.abriendo : tras ? textos.encadenados.encadenar : !agente && !pull && comparar && rival ? textos.comparar.empezar : t.empezar}
        </Boton>
        <Boton onClick={alCancelar}>{textos.proyectos.cancelar}</Boton>
      </div>
    </form>
  );
}
