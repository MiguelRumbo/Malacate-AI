import { Check, Clock, ExternalLink, GitBranchPlus, GitMerge, Minus, RefreshCw, Undo2, Users, X } from "lucide-react";
import { useEffect, useState, type FormEvent, type ReactNode } from "react";
import type { Comentario, EstadoComprobacion, IssueDetalle, Pull, PullDetalle, Repositorio } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Cuenta } from "../../ui/Cuenta";
import { Mas, type Accion } from "../../ui/Mas";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Tarjeta } from "../../ui/Tarjeta";
import { hace } from "../../ui/hora";
import { Respuesta } from "../../ui/Respuesta";
import type { Elegido } from "./EnGitHub";
import { Falta } from "./Falta";
import { citar, comoVa, explicarGitHub, veredicto } from "./palabras";
import "./github.css";

const t = textos.github;

/** Lo que se le pasa a un hilo. `rama`, si ya hay una que trabaja en eso. */
/** `pull`: se puede empezar desde lo que ya trae. `null`: no. */
export type Encargo = { rama: string | null; repositorio: string | null; pull: number | null; titulo: string; texto: string };

type Props = {
  puente: Puente;
  marco: Marco;
  proyecto: number;
  /** Uno del proyecto; `null`, el principal. */
  repositorio: string | null;
  elegido: Elegido;
  /** La persona lo ve en la caja y decide si lo envía. */
  alPasar: (encargo: Encargo) => void;
  alVolver: () => void;
  /** Para encargarlo al hilo que lo hizo, si hay. */
  vigilar?: (pull: Pull) => ReactNode;
};

/** Un pull request o un issue. Se usa con `key` de cuál. */
export function EnDetalle(p: Props) {
  const { puente, marco, proyecto, repositorio, elegido, alVolver } = p;
  const [version, setVersion] = useState(0);
  const { datos: repo, error } = useDetalle<Repositorio>(() => puente.githubRepositorio(proyecto, repositorio), version);
  const releer = () => setVersion((v) => v + 1);
  if (!repo)
    return (
      <Pantalla {...marco} dato={elegido.tipo === "pull" ? textos.vigia.numero(elegido.numero) : t.numeroIssue(elegido.numero)} detalle={error ? undefined : t.leyendo} acciones={<Boton onClick={alVolver}>{t.volver}</Boton>}>
        {!!error && (
          <Tarjeta>
            <Falta error={error} alReintentar={releer} />
          </Tarjeta>
        )}
      </Pantalla>
    );
  const suyo = { ...p, numero: elegido.numero, repo, version, alCambiar: releer };
  return elegido.tipo === "pull" ? <DetallePull {...suyo} /> : <DetalleIssue {...suyo} />;
}

type PropsDetalle = Props & { repo: Repositorio; numero: number; version: number; alCambiar: () => void };

/** Lo que tienen los dos en «Más». */
const comunes = ({ puente, proyecto, repositorio, numero, alCambiar, alVolver }: PropsDetalle): Accion[] => [
  { id: "abrir", nombre: t.abrir, icono: ExternalLink, alElegir: () => void puente.githubAbrir(proyecto, repositorio, numero).catch(() => {}) },
  { id: "leer", nombre: t.actualizar, icono: RefreshCw, alElegir: alCambiar },
  { id: "volver", nombre: t.volver, icono: Undo2, alElegir: alVolver },
];

function useDetalle<T>(pedir: () => Promise<T>, version: number) {
  const [datos, setDatos] = useState<T | null>(null);
  const [error, setError] = useState<unknown>(null);
  useEffect(() => {
    let vivo = true;
    setError(null);
    pedir().then(
      (d) => vivo && setDatos(d),
      (e) => vivo && setError(e),
    );
    return () => void (vivo = false);
    // `pedir` cambia en cada dibujo; lo que cuenta es la versión y la `key` de quien lo usa.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [version]);
  return { datos, error };
}

function useAccion(alCambiar: () => void) {
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);
  /** `true` si salió bien. */
  async function hacer(que: () => Promise<void>) {
    if (ocupado) return false;
    setOcupado(true);
    setError(null);
    try {
      await que();
      alCambiar();
      return true;
    } catch (e) {
      setError(explicarGitHub(e));
      return false;
    } finally {
      setOcupado(false);
    }
  }
  return { ocupado, error, hacer };
}

function DetallePull(p: PropsDetalle) {
  const { puente, marco, proyecto, repositorio, repo, numero, version, alCambiar, alPasar, vigilar } = p;
  const { datos, error } = useDetalle<PullDetalle>(() => puente.githubPull(proyecto, repositorio, numero), version);
  const [abierto, setAbierto] = useState<"unir" | "revision" | null>(null);
  const [quien, setQuien] = useState("");
  const accion = useAccion(alCambiar);
  if (!datos) return <Pantalla {...marco} dato={textos.vigia.numero(numero)} detalle={error ? explicarGitHub(error) : t.leyendo} acciones={<Mas grupos={[comunes(p)]} />} />;
  const { pull, comprobaciones, comentarios, archivos, revisores } = datos;
  const dice = veredicto(pull);
  const enCurso = pull.estado === "Abierto";
  const suma = (cual: "mas" | "menos") => archivos.reduce((n, a) => n + a[cual], 0);

  function pasar() {
    const fallan = comprobaciones.filter((c) => c.estado === "Fallo").map((c) => t.pasar.fallo(c.nombre));
    const dichos = comentarios.filter((c) => c.texto).map(comoCita);
    alPasar({ rama: pull.rama, repositorio, pull: enCurso && !pull.ajeno ? numero : null, titulo: pull.titulo.slice(0, 80), texto: citar(t.pasar.pull(pull.numero), [`# ${pull.titulo}`, ...fallan, ...dichos]) });
  }
  const vigia = enCurso && !pull.ajeno && vigilar?.(pull);

  return (
    <Pantalla
      fija
      {...marco}
      sobre={visible(pull.titulo)}
      dato={dice.titulo}
      detalle={`${t.pullDe(pull.numero, visible(pull.autor))} ${pull.ajeno ? t.ajeno : ""} ${dice.listo ? "" : dice.detalle}`}
      acciones={
        <>
          <Mas grupos={[[enCurso && repo.puede_publicar && { id: "revision", nombre: t.revision.boton, icono: Users, alElegir: () => setAbierto("revision") }], comunes(p)]} />
          {enCurso && pull.veredicto.listo && repo.puede_publicar && (
            <Boton variante="principal" aria-expanded={abierto === "unir"} onClick={() => setAbierto("unir")}>
              <GitMerge size={16} aria-hidden="true" /> {t.unir.boton(visible(pull.base))}
            </Boton>
          )}
        </>
      }
    >
      {abierto === "unir" && pull.veredicto.listo && (
        <Tarjeta vidrio="denso" titulo={t.unir.titulo(visible(pull.base))} role="group" aria-label={t.unir.titulo(visible(pull.base))}>
          <p>{t.unir.confirma(archivos.length, visible(pull.base), repo.nombre)}</p>
          {accion.error && <p role="alert">{accion.error}</p>}
          <div className="tarjeta-pie">
            <Boton
              variante="principal"
              aria-disabled={accion.ocupado}
              onClick={() => void accion.hacer(() => puente.githubUnir(proyecto, repositorio, numero, pull.commit)).then((bien) => bien && setAbierto(null))}
            >
              {accion.ocupado ? t.unir.uniendo : t.unir.si}
            </Boton>
            <Boton onClick={() => setAbierto(null)}>{t.no}</Boton>
          </div>
        </Tarjeta>
      )}
      {abierto === "revision" && (
        <Tarjeta vidrio="denso" titulo={t.revision.boton} nota={t.revision.detalle}>
          <form
            className="github-revision"
            onSubmit={(e) => {
              e.preventDefault();
              if (quien.trim()) void accion.hacer(() => puente.githubPedirRevision(proyecto, repositorio, numero, quien)).then((bien) => bien && setAbierto(null));
            }}
          >
            <input className="entrada" type="text" aria-label={t.revision.quien} value={quien} maxLength={80} placeholder={t.revision.ejemplo} onChange={(e) => setQuien(e.target.value)} />
            <Boton type="submit" variante="principal" disabled={!quien.trim() || accion.ocupado}>
              {t.revision.si}
            </Boton>
            <Boton onClick={() => setAbierto(null)}>{t.no}</Boton>
          </form>
          {accion.error && <p role="alert">{accion.error}</p>}
        </Tarjeta>
      )}
      <div className="lado-a-lado github-pull">
        <Tarjeta vidrio="denso" pie={<Escribir publico={repo.publico} accion={accion} callada={abierto !== null} alPublicar={(texto) => puente.githubComentar(proyecto, repositorio, numero, texto)} />}>
          <div className="recorre github-dicho">
            {datos.cuerpo.trim() ? <Respuesta texto={datos.cuerpo} /> : <p className="apoyo">{t.sinCuerpo}</p>}
            <hr className="linea" />
            <Comentarios comentarios={comentarios} />
          </div>
        </Tarjeta>
        <div className="github-derecha">
          <Tarjeta titulo={resumen(comprobaciones.map((c) => c.estado))} className="recorre">
            <ul className="lista github-checks">
              {comprobaciones.map((c, i) => (
                <li key={i} className={`renglon check-${c.estado}`}>
                  {ICONOS[c.estado]}
                  <span className="renglon-texto">{visible(c.nombre)}</span>
                  <small>{comoVa(c.estado)}</small>
                </li>
              ))}
              {enCurso && revisores.length > 0 && (
                <li className="renglon check-Corre">
                  {ICONOS.Corre}
                  <span className="renglon-texto">{t.revision.titulo}</span>
                  <small>{t.revision.pedida(revisores.map(visible).join(", "))}</small>
                </li>
              )}
            </ul>
            <details className="github-archivos">
              <summary>
                {t.archivos(archivos.length)} <Cuenta mas={suma("mas")} menos={suma("menos")} />
              </summary>
              <ul className="lista">
                {archivos.map((a) => (
                  <li key={a.ruta}>
                    <code>{visible(a.ruta)}</code> <Cuenta {...a} />
                  </li>
                ))}
              </ul>
            </details>
          </Tarjeta>
          {enCurso && (
            <Tarjeta
              titulo={t.pasar.falta}
              pie={
                <Boton className="boton-ancho" onClick={pasar}>
                  <GitBranchPlus size={16} aria-hidden="true" /> {t.pasar.boton}
                </Boton>
              }
            >
              <p>{t.pasar.detalle}</p>
              {vigia}
            </Tarjeta>
          )}
        </div>
      </div>
    </Pantalla>
  );
}

/** Lo peor de las comprobaciones, en pocas palabras. */
function resumen(estados: EstadoComprobacion[]) {
  const r = t.resumen;
  const fallan = estados.filter((e) => e === "Fallo").length;
  return !estados.length ? r.ninguna : fallan ? r.fallan(fallan) : estados.includes("NoArranco") ? r.noArranco : estados.includes("Corre") ? r.corren : estados.includes("Omitida") ? r.omitidas : r.pasa;
}

const ICONOS: Record<EstadoComprobacion, ReactNode> = {
  Paso: <Check size={16} aria-hidden="true" />,
  Fallo: <X size={16} aria-hidden="true" />,
  NoArranco: <X size={16} aria-hidden="true" />,
  Corre: <Clock size={16} aria-hidden="true" />,
  Omitida: <Minus size={16} aria-hidden="true" />,
};

function comoCita(c: Comentario) {
  const donde = c.clase.tipo === "EnLinea" ? ` (${t.enLinea(c.clase.dato.ruta, c.clase.dato.linea)})` : "";
  return `${c.autor}${donde}: ${c.texto}`;
}

function DetalleIssue(p: PropsDetalle) {
  const { puente, marco, proyecto, repositorio, repo, numero, version, alCambiar, alPasar } = p;
  const { datos, error } = useDetalle<IssueDetalle>(() => puente.githubIssue(proyecto, repositorio, numero), version);
  const accion = useAccion(alCambiar);
  if (!datos) return <Pantalla {...marco} dato={t.numeroIssue(numero)} detalle={error ? explicarGitHub(error) : t.leyendo} acciones={<Mas grupos={[comunes(p)]} />} />;
  const { issue, cuerpo, comentarios } = datos;
  return (
    <Pantalla
      fija
      {...marco}
      dato={visible(issue.titulo)}
      detalle={`${t.issueDe(issue.numero, visible(issue.autor))}.`}
      acciones={
        <>
          <Mas grupos={[comunes(p)]} />
          <Boton
            variante="principal"
            onClick={() =>
              alPasar({ rama: null, repositorio, pull: null, titulo: issue.titulo.slice(0, 80), texto: citar(t.pasar.issue(issue.numero), [`# ${issue.titulo}`, cuerpo, ...comentarios.map(comoCita)].filter(Boolean)) })
            }
          >
            <GitBranchPlus size={16} aria-hidden="true" /> {t.pasar.boton}
          </Boton>
        </>
      }
    >
      <Tarjeta vidrio="denso" className="github-issue" pie={<Escribir publico={repo.publico} accion={accion} alPublicar={(texto) => puente.githubComentar(proyecto, repositorio, numero, texto)} />}>
        <div className="recorre github-dicho">
          {cuerpo.trim() ? <Respuesta texto={cuerpo} /> : <p className="apoyo">{t.sinCuerpo}</p>}
          <hr className="linea" />
          <Comentarios comentarios={comentarios} />
        </div>
      </Tarjeta>
    </Pantalla>
  );
}

function Comentarios({ comentarios }: { comentarios: Comentario[] }) {
  return (
    <section className="github-comentarios" aria-label={t.comentarios}>
      {!comentarios.length && <p className="apoyo">{t.sinComentarios}</p>}
      {comentarios.map((c, i) => (
        <div key={i}>
          <strong>{visible(c.autor)}</strong> <small>{hace(c.cuando, Date.now())}</small>{" "}
          {c.clase.tipo === "EnLinea" ? (
            <small>
              <code>{visible(t.enLinea(c.clase.dato.ruta, c.clase.dato.linea))}</code>
            </small>
          ) : (
            c.clase.tipo !== "Comentario" && <small>{t.clases[c.clase.tipo]}</small>
          )}
          {c.texto && <Respuesta texto={c.texto} />}
        </div>
      ))}
    </section>
  );
}

/** `callada`: el error de ahora es de otra cosa. */
function Escribir({ publico, accion, callada = false, alPublicar }: { publico: boolean; accion: ReturnType<typeof useAccion>; callada?: boolean; alPublicar: (texto: string) => Promise<void> }) {
  const [texto, setTexto] = useState("");
  const enviar = (e: FormEvent) => {
    e.preventDefault();
    if (texto.trim()) void accion.hacer(() => alPublicar(texto)).then((bien) => bien && setTexto(""));
  };
  return (
    <form className="github-escribir" onSubmit={enviar}>
      <textarea className="entrada" aria-label={t.escribe} placeholder={t.escribe} rows={texto ? 3 : 1} value={texto} onChange={(e) => setTexto(e.target.value)} />
      {accion.error && !callada && <p role="alert">{accion.error}</p>}
      <div>
        <small>{publico ? t.loVeTodos : t.loVeEquipo}</small>
        {texto.trim() && (
          <Boton type="submit" disabled={accion.ocupado}>
            {t.publicarComentario}
          </Boton>
        )}
      </div>
    </form>
  );
}
