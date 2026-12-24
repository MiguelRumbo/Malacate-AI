import { figuras, type Figura } from "./figuras";

/** Adorno: quien la usa dice el nombre. `lado` va en múltiplos de 13 para que no se vea borrosa. */
export function FiguraTejida({ figura, lado = 52 }: { figura: Figura; lado?: 13 | 26 | 39 | 52 }) {
  return (
    <svg viewBox="0 0 13 13" width={lado} height={lado} fill="var(--ia, var(--tinta3))" shapeRendering="crispEdges" aria-hidden="true">
      <path d={figuras[figura].cuerpo} />
      <path d={figuras[figura].labor} opacity={0.5} />
    </svg>
  );
}
