import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { explicarGitHub } from "./palabras";
import "./github.css";

const t = textos.github;

/** Qué falta para poder usar GitHub y cómo se arregla. */
export function Falta({ error, alReintentar }: { error: unknown; alReintentar: () => void }) {
  const { tipo } = (error ?? {}) as { tipo?: string };
  // No es un fallo: hay proyectos que no viven en GitHub.
  if (tipo === "SinRemoto") return <p className="apoyo">{explicarGitHub(error)}</p>;
  const como = tipo === "SinPrograma" || tipo === "SinSesion" ? t.falta[tipo] : null;
  return (
    <div role="alert" className="github-falta">
      <strong>{como?.titulo ?? t.falta.titulo}</strong>
      <p>{explicarGitHub(error)}</p>
      {como && <pre className="comando">{como.orden}</pre>}
      <Boton onClick={alReintentar}>{textos.fallo.reintentar}</Boton>
    </div>
  );
}
