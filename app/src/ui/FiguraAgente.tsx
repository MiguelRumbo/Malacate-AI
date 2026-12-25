import { figuras, type Cara, type Figura, type Pieza } from "./figuras";
import type { Marca } from "./estados";
import "./FiguraAgente.css";

const CARA: Record<Marca, Cara> = {
  teNecesita: "teNecesita",
  sinVer: "sinVer",
  trabajando: "trabajando",
  pausa: "pausa",
  detenido: "detenido",
  terminado: "sinVer",
  quieto: "quieto",
};

/** Adorno: quien la usa dice el nombre y el estado. Con menos de 20 px solo lleva dos ojos. */
export function FiguraAgente({ figura, marca = "quieto", lado = 52 }: { figura: Figura; marca?: Marca; lado?: number }) {
  const { forma, chica, caras } = figuras[figura];
  const piezas: readonly Pieza[] = caras[CARA[marca]];
  return (
    <svg viewBox="0 0 52 52" width={lado} height={lado} aria-hidden="true">
      <path d={forma} fill="var(--ia, var(--tinta3))" />
      {lado < 20 ? (
        <path d={chica} fill="var(--superficie)" />
      ) : (
        <g key={CARA[marca]} className="agente-cara">
          {piezas.map(([clase, d, grosor], i) =>
            clase === "linea" ? (
              <path key={i} d={d} fill="none" stroke="var(--superficie)" strokeWidth={grosor} strokeLinecap="round" />
            ) : (
              <path key={i} d={d} fill={clase === "ojo" ? "var(--ojo)" : clase === "pupila" ? "var(--pupila)" : "var(--superficie)"} />
            ),
          )}
        </g>
      )}
    </svg>
  );
}
