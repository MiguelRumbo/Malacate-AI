import { Check, CircleDot, Clock, ExternalLink, GitMerge, GitPullRequest, GitPullRequestClosed, Minus, RefreshCw, Users, X } from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent, type ReactNode } from "react";
import type { Comentario, EstadoComprobacion, Issue, IssueDetalle, Pull, PullDetalle, Repositorio } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Cuenta } from "../../ui/Cuenta";
import { hora } from "../../ui/hora";
import { Respuesta } from "../../ui/Respuesta";
import { citar, comoVa, explicarGitHub, veredicto } from "./palabras";
import "./github.css";

const t = textos.github;

export type Elegido = { tipo: "pull" | "issue"; numero: number };
/** Lo que se le pasa a un hilo. `rama`, si ya hay una que trabaja en eso. */
/** `pull`: se puede empezar desde lo que ya trae. `null`: no. */
export type Encargo = { rama: string | null; repositorio: string | null; pull: number | null; titulo: string; texto: string };

type Props = {
  puente: Puente;
  proyecto: number;
  /** Uno del proyecto; `null`, el principal. */
  repositorio: string | null;
  /** Para elegir otro, si hay varios. */
  otros: ReactNode;
  elegido: Elegido | null;
  alElegir: (cual: Elegido) => void;
  /** La persona lo ve en la caja y decide si lo envía. */
  alPasar: (encargo: Encargo) => void;
  /** Para encargarlo al hilo que lo hizo, si hay. */
  vigilar?: (pull: Pull) => ReactNode;
};

type Leido = { repo: Repositorio; pulls: Pull[]; issues: Issue[]; cuando: number };

/** Se usa con `key` del proyecto y su repositorio. Sale a internet solo al abrirla, al elegir algo y al pulsar un botón. */
export function GitHub({ puente, proyecto, repositorio, otros, elegido, alElegir, alPasar, vigilar }: Props) {
  const [leido, setLeido] = useState<Leido | null>(null);
  const [error, setError] = useState<unknown>(null);
  const [leyendo, setLeyendo] = useState(false);
  const [version, setVersion] = useState(0);

  const leer = useCallback(async () => {
    setLeyendo(true);
    setError(null);
    try {
      const repo = await puente.githubRepositorio(proyecto, repositorio);
      const [pulls, issues] = await Promise.all([puente.githubPulls(proyecto, repositorio), puente.githubIssues(proyecto, repositorio)]);
      setLeido({ repo, pulls, issues, cuando: Date.now() });
    } catch (e) {
      setError(e);
    }
    setLeyendo(false);
  }, [puente, proyecto, repositorio]);
  useEffect(() => void leer(), [leer]);

  if (!leido)
    return (
      <div className="github-centro">
        {otros}
        {error ? <Falta error={error} alReintentar={() => void leer()} /> : <p>{t.leyendo}</p>}
      </div>
    );
  const { repo, pulls, issues } = leido;
  const primero: Elegido | null = pulls[0] ? { tipo: "pull", numero: pulls[0].numero } : issues[0] ? { tipo: "issue", numero: issues[0].numero } : null;
  const actual = elegido ?? primero;
  const esActual = (tipo: Elegido["tipo"], numero: number) => (actual?.tipo === tipo && actual.numero === numero ? "true" : undefined);
  const alCambiar = () => {
    setVersion((v) => v + 1);
    void leer();
  };
  return (
    <div className="github">
      <aside className="github-lista">
        {otros}
        <div className="github-repo">
          <div>
            <strong>{repo.nombre}</strong>
            <small>{repo.publico ? t.publico : t.privado}</small>
          </div>
          <Boton aria-label={t.actualizar} title={`${t.actualizar}. ${t.leido(hora(leido.cuando / 1000))}`} aria-disabled={leyendo} onClick={() => !leyendo && alCambiar()}>
            <RefreshCw size={15} aria-hidden="true" />
          </Boton>
        </div>
        {!!error && <p role="alert">{explicarGitHub(error)}</p>}
        <h2 id="github-pulls">{t.pulls}</h2>
        {!pulls.length && <p>{t.sinPulls}</p>}
        <ul aria-labelledby="github-pulls">
          {pulls.map((p) => {
            const dice = veredicto(p);
            const Icono = { Abierto: GitPullRequest, Unido: GitMerge, Cerrado: GitPullRequestClosed }[p.estado];
            return (
              <li key={p.numero}>
                <button type="button" className={dice.urge ? "urge" : undefined} aria-current={esActual("pull", p.numero)} onClick={() => alElegir({ tipo: "pull", numero: p.numero })}>
                  <Icono size={16} aria-hidden="true" />
                  <span>{visible(p.titulo)}</span>
                  <small>
                    #{p.numero}, {dice.corto}
                  </small>
                </button>
              </li>
            );
          })}
        </ul>
        <h2 id="github-issues">{t.issues}</h2>
        {!issues.length && <p>{t.sinIssues}</p>}
        <ul aria-labelledby="github-issues">
          {issues.map((i) => (
            <li key={i.numero}>
              <button type="button" aria-current={esActual("issue", i.numero)} onClick={() => alElegir({ tipo: "issue", numero: i.numero })}>
                <CircleDot size={16} aria-hidden="true" />
                <span>{visible(i.titulo)}</span>
                <small>{t.abiertoPor(i.numero, visible(i.autor))}</small>
              </button>
            </li>
          ))}
        </ul>
      </aside>
      <div className="github-detalle">
        {!actual ? (
          <p>{t.nada}</p>
        ) : actual.tipo === "pull" ? (
          <DetallePull key={`p${actual.numero}`} {...{ puente, proyecto, repositorio, repo, version, alCambiar, alPasar, vigilar }} numero={actual.numero} />
        ) : (
          <DetalleIssue key={`i${actual.numero}`} {...{ puente, proyecto, repositorio, repo, version, alCambiar, alPasar }} numero={actual.numero} />
        )}
      </div>
    </div>
  );
}

/** Qué falta para poder usar GitHub y cómo se arregla. */
export function Falta({ error, alReintentar }: { error: unknown; alReintentar: () => void }) {
  const { tipo } = (error ?? {}) as { tipo?: string };
  const como = tipo === "SinPrograma" || tipo === "SinSesion" ? t.falta[tipo] : null;
  return (
    <div role="alert" className="github-falta">
      <h1>{como?.titulo ?? t.falta.titulo}</h1>
      <p>{explicarGitHub(error)}</p>
      {como && <pre>{como.orden}</pre>}
      <Boton onClick={alReintentar}>{textos.fallo.reintentar}</Boton>
    </div>
  );
}

type PropsDetalle = Omit<Props, "elegido" | "alElegir" | "otros"> & { repo: Repositorio; numero: number; version: number; alCambiar: () => void };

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

function DetallePull({ puente, proyecto, repositorio, repo, numero, version, alCambiar, alPasar, vigilar }: PropsDetalle) {
  const { datos, error } = useDetalle<PullDetalle>(() => puente.githubPull(proyecto, repositorio, numero), version);
  const [abierto, setAbierto] = useState<"unir" | "revision" | null>(null);
  const [quien, setQuien] = useState("");
  const accion = useAccion(alCambiar);
  if (!datos) return error ? <p role="alert">{explicarGitHub(error)}</p> : <p>{t.leyendo}</p>;
  const { pull, comprobaciones, comentarios, archivos, revisores } = datos;
  const dice = veredicto(pull);
  const enCurso = pull.estado === "Abierto";
  const suma = (cual: "mas" | "menos") => archivos.reduce((n, a) => n + a[cual], 0);

  function pasar() {
    const fallan = comprobaciones.filter((c) => c.estado === "Fallo").map((c) => t.pasar.fallo(c.nombre));
    const dichos = comentarios.filter((c) => c.texto).map(comoCita);
    alPasar({ rama: pull.rama, repositorio, pull: enCurso && !pull.ajeno ? numero : null, titulo: pull.titulo.slice(0, 80), texto: citar(t.pasar.pull(pull.numero), [`# ${pull.titulo}`, ...fallan, ...dichos]) });
  }

  return (
    <article aria-labelledby="github-titulo">
      <header>
        <strong>{visible(pull.titulo)}</strong>
        <small>
          {t.pullDe(pull.numero, visible(pull.autor), hora(pull.movido / 1000))} <code>{visible(pull.rama)}</code>
          {pull.ajeno && ` ${t.ajeno}`}
        </small>
        <h1 id="github-titulo">{dice.titulo}</h1>
        <p>{dice.detalle}</p>
        <div className="github-acciones">
          {enCurso && pull.veredicto.listo && repo.puede_publicar && (
            <Boton variante="principal" onClick={() => setAbierto(abierto === "unir" ? null : "unir")} aria-expanded={abierto === "unir"}>
              <GitMerge size={16} aria-hidden="true" /> {t.unir.boton(visible(pull.base))}
            </Boton>
          )}
          {enCurso && repo.puede_publicar && (
            <Boton onClick={() => setAbierto(abierto === "revision" ? null : "revision")} aria-expanded={abierto === "revision"}>
              {t.revision.boton}
            </Boton>
          )}
          {enCurso && <Boton onClick={pasar}>{t.pasar.boton}</Boton>}
          <Boton onClick={() => void puente.githubAbrir(proyecto, repositorio, numero).catch(() => {})}>
            <ExternalLink size={15} aria-hidden="true" /> {t.abrir}
          </Boton>
        </div>
        {enCurso && !pull.ajeno && vigilar?.(pull)}
        {abierto === "unir" && pull.veredicto.listo && (
          <div className="github-confirma" role="group" aria-label={t.unir.titulo}>
            <p>{t.unir.confirma(archivos.length, visible(pull.base), repo.nombre)}</p>
            <div>
              <Boton
                variante="principal"
                aria-disabled={accion.ocupado}
                onClick={() => void accion.hacer(() => puente.githubUnir(proyecto, repositorio, numero, pull.commit)).then((bien) => bien && setAbierto(null))}
              >
                {accion.ocupado ? t.unir.uniendo : t.unir.si}
              </Boton>
              <Boton onClick={() => setAbierto(null)}>{t.no}</Boton>
            </div>
          </div>
        )}
        {abierto === "revision" && (
          <form
            className="github-confirma"
            onSubmit={(e) => {
              e.preventDefault();
              if (quien.trim()) void accion.hacer(() => puente.githubPedirRevision(proyecto, repositorio, numero, quien)).then((bien) => bien && setAbierto(null));
            }}
          >
            <label className="campo">
              <span>{t.revision.quien}</span>
              <input type="text" value={quien} maxLength={80} placeholder={t.revision.ejemplo} onChange={(e) => setQuien(e.target.value)} />
            </label>
            <p>{t.revision.detalle}</p>
            <div>
              <Boton type="submit" variante="principal" disabled={!quien.trim() || accion.ocupado}>
                {t.revision.si}
              </Boton>
              <Boton onClick={() => setAbierto(null)}>{t.no}</Boton>
            </div>
          </form>
        )}
        {accion.error && <p role="alert">{accion.error}</p>}
      </header>
      <div className="github-cuerpo">
        <div>
          <section>
            <h2>{t.queCambia}</h2>
            {datos.cuerpo.trim() ? <Respuesta texto={datos.cuerpo} /> : <p>{t.sinCuerpo}</p>}
          </section>
          <details className="github-archivos">
            <summary>
              {t.archivos(archivos.length)} <Cuenta mas={suma("mas")} menos={suma("menos")} />
            </summary>
            <ul>
              {archivos.map((a) => (
                <li key={a.ruta}>
                  <code>{visible(a.ruta)}</code> <Cuenta {...a} />
                </li>
              ))}
            </ul>
          </details>
          <Comentarios comentarios={comentarios} />
          <Escribir publico={repo.publico} accion={accion} alPublicar={(texto) => puente.githubComentar(proyecto, repositorio, numero, texto)} />
        </div>
        <section className="github-checks">
          <h2>{t.comprobaciones}</h2>
          {!comprobaciones.length && !revisores.length && <p>{t.motivos.SinComprobaciones.detalle}</p>}
          <ul>
            {comprobaciones.map((c, i) => (
              <li key={i} className={`check-${c.estado}`}>
                {ICONOS[c.estado]}
                <span>{visible(c.nombre)}</span>
                <small>{comoVa(c.estado)}</small>
              </li>
            ))}
            {enCurso && revisores.length > 0 && (
              <li className="check-Corre">
                {ICONOS.Corre}
                <span>{t.revision.titulo}</span>
                <small>{t.revision.pedida(revisores.map(visible).join(", "))}</small>
              </li>
            )}
          </ul>
        </section>
      </div>
    </article>
  );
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

function DetalleIssue({ puente, proyecto, repositorio, repo, numero, version, alCambiar, alPasar }: PropsDetalle) {
  const { datos, error } = useDetalle<IssueDetalle>(() => puente.githubIssue(proyecto, repositorio, numero), version);
  const accion = useAccion(alCambiar);
  if (!datos) return error ? <p role="alert">{explicarGitHub(error)}</p> : <p>{t.leyendo}</p>;
  const { issue, cuerpo, comentarios } = datos;
  return (
    <article aria-labelledby="github-titulo">
      <header>
        <small>{t.issueDe(issue.numero, visible(issue.autor), hora(issue.movido / 1000))}</small>
        <h1 id="github-titulo">{visible(issue.titulo)}</h1>
        <div className="github-acciones">
          <Boton
            variante="principal"
            onClick={() =>
              alPasar({ rama: null, repositorio, pull: null, titulo: issue.titulo.slice(0, 80), texto: citar(t.pasar.issue(issue.numero), [`# ${issue.titulo}`, cuerpo, ...comentarios.map(comoCita)].filter(Boolean)) })
            }
          >
            {t.pasar.trabajar}
          </Boton>
          <Boton onClick={() => void puente.githubAbrir(proyecto, repositorio, numero).catch(() => {})}>
            <ExternalLink size={15} aria-hidden="true" /> {t.abrir}
          </Boton>
        </div>
      </header>
      <div className="github-cuerpo">
        <div>
          {cuerpo.trim() ? <Respuesta texto={cuerpo} /> : <p>{t.sinCuerpo}</p>}
          <Comentarios comentarios={comentarios} />
          <Escribir publico={repo.publico} accion={accion} alPublicar={(texto) => puente.githubComentar(proyecto, repositorio, numero, texto)} />
        </div>
      </div>
    </article>
  );
}

function Comentarios({ comentarios }: { comentarios: Comentario[] }) {
  return (
    <section className="github-comentarios">
      <h2>{t.comentarios}</h2>
      {!comentarios.length && <p>{t.sinComentarios}</p>}
      {comentarios.map((c, i) => (
        <div key={i}>
          <strong>{visible(c.autor)}</strong> <small>{hora(c.cuando / 1000)}</small>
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

function Escribir({ publico, accion, alPublicar }: { publico: boolean; accion: ReturnType<typeof useAccion>; alPublicar: (texto: string) => Promise<void> }) {
  const [texto, setTexto] = useState("");
  const enviar = (e: FormEvent) => {
    e.preventDefault();
    if (texto.trim()) void accion.hacer(() => alPublicar(texto)).then((bien) => bien && setTexto(""));
  };
  return (
    <form className="github-escribir" onSubmit={enviar}>
      <textarea aria-label={t.escribe} placeholder={t.escribe} rows={3} value={texto} onChange={(e) => setTexto(e.target.value)} />
      {accion.error && <p role="alert">{accion.error}</p>}
      <div>
        <Users size={15} aria-hidden="true" />
        <small>{publico ? t.loVeTodos : t.loVeEquipo}</small>
        <Boton type="submit" disabled={!texto.trim() || accion.ocupado}>
          {t.publicarComentario}
        </Boton>
      </div>
    </form>
  );
}
