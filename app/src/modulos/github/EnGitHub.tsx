import { CircleDot, GitMerge, GitPullRequest, GitPullRequestClosed, RefreshCw } from "lucide-react";
import { useCallback, useEffect, useState, type ReactNode } from "react";
import type { Issue, Pull, Repositorio } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Tarjeta } from "../../ui/Tarjeta";
import { hora } from "../../ui/hora";
import { Falta } from "./Falta";
import { explicarGitHub, veredicto } from "./palabras";
import "./github.css";

const t = textos.github;

export type Elegido = { tipo: "pull" | "issue"; numero: number };

type Props = {
  puente: Puente;
  proyecto: number;
  /** Uno del proyecto; `null`, el principal. */
  repositorio: string | null;
  /** Para elegir otro, si hay varios. */
  otros: ReactNode;
  alElegir: (cual: Elegido) => void;
};

type Leido = { repo: Repositorio; pulls: Pull[]; issues: Issue[]; cuando: number };

/** Los pull requests e issues del proyecto. Se usa con `key` del proyecto y su repositorio. Sale a internet al abrirla y al volver a leer. */
export function EnGitHub({ puente, proyecto, repositorio, otros, alElegir }: Props) {
  const [leido, setLeido] = useState<Leido | null>(null);
  const [error, setError] = useState<unknown>(null);
  const [leyendo, setLeyendo] = useState(false);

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

  return (
    <Tarjeta
      titulo={t.titulo}
      nota={leido && `${leido.repo.nombre}. ${leido.repo.publico ? t.publico : t.privado}`}
      aparte={
        <div className="github-aparte">
          {otros}
          {leido && (
            <Boton className="boton-icono" aria-label={t.actualizar} title={`${t.actualizar}. ${t.leido(hora(leido.cuando / 1000))}`} aria-disabled={leyendo} onClick={() => !leyendo && void leer()}>
              <RefreshCw size={16} aria-hidden="true" />
            </Boton>
          )}
        </div>
      }
    >
      {!leido ? error ? <Falta error={error} alReintentar={() => void leer()} /> : <p role="status">{t.leyendo}</p> : !!error && <p role="alert">{explicarGitHub(error)}</p>}
      {leido && !leido.pulls.length && !leido.issues.length && <p>{t.nada}</p>}
      {leido && (
        <ul className="lista github-lista" aria-label={t.titulo}>
          {leido.pulls.map((p) => {
            const dice = veredicto(p);
            const Icono = { Abierto: GitPullRequest, Unido: GitMerge, Cerrado: GitPullRequestClosed }[p.estado];
            return (
              <li key={`p${p.numero}`}>
                <button type="button" className="renglon" onClick={() => alElegir({ tipo: "pull", numero: p.numero })}>
                  <Icono size={16} aria-hidden="true" />
                  <span className="renglon-texto">
                    <span>{visible(p.titulo)}</span>
                    <small>{textos.vigia.numero(p.numero)}</small>
                  </span>
                  <small className={dice.urge ? "urge" : dice.listo ? "listo" : undefined}>{dice.corto}</small>
                </button>
              </li>
            );
          })}
          {leido.issues.map((i) => (
            <li key={`i${i.numero}`}>
              <button type="button" className="renglon" onClick={() => alElegir({ tipo: "issue", numero: i.numero })}>
                <CircleDot size={16} aria-hidden="true" />
                <span className="renglon-texto">
                  <span>{visible(i.titulo)}</span>
                  <small>{t.issueDe(i.numero, visible(i.autor))}</small>
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </Tarjeta>
  );
}
