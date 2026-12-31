import { useEffect, useState, type FormEvent, type ReactNode } from "react";
import type { Abierto, Agente, Comparacion, Entorno, Envio, Ia, Preferencia, Tras } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";

const t = textos.abrirHilo;

type Props = {
  puente: Puente;
  proyecto: { id: number; nombre: string; carpeta: string; otros: string[] };
  /** El hilo del chat del proyecto: de su carpeta nace la copia. */
  principal: number;
  /** `null` si ninguna IA sirve ahora. */
  eleccion: Omit<Envio, "texto"> | null;
  controles: ReactNode;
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
export function AbrirHilo({ puente, proyecto, principal, eleccion, controles, puesto, inicial, agentes, conAgente = null, rivales, alComparar, alAbierto, anteriores, alEncadenado, alCancelar }: Props) {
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

  async function abrir(e: FormEvent) {
    e.preventDefault();
    if (!listo) return;
    setOcupado(true);
    setError(null);
    try {
      if (tras && (agente || eleccion)) {
        const envio = agente ? { texto: objetivo, ia: null, modelo: null, esfuerzo: null, modo: agente.ficha.modo } : { ...eleccion!, texto: objetivo };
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
        const { modelo, esfuerzo, modo, tarea = "Implementar" } = eleccion;
        const ias: [Preferencia, Preferencia] = [
          { ia: una, modelo, esfuerzo },
          { ia: rival, modelo: null, esfuerzo: null },
        ];
        return alComparar(await puente.comparar(proyecto.id, { titulo: titulo.trim(), objetivo, repositorio, ias, modo, tarea, ensaya: null }));
      }
      alAbierto(await puente.abrirHilo(proyecto.id, { titulo: titulo.trim(), repositorio, agente: null, envio: { ...eleccion, texto: objetivo }, pull }));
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
