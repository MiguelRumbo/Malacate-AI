import { figuras, type Cara, type Figura, type Pieza } from "./figuras";
import type { Ia } from "../contratos";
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
export function FiguraAgente({ figura, marca = "quieto", lado = 40 }: { figura: Figura; marca?: Marca; lado?: number }) {
  const { forma, chica, caras } = figuras[figura];
  const piezas: readonly Pieza[] = caras[CARA[marca]];
  return (
    <svg viewBox="0 0 52 52" width={lado} height={lado} className={marca === "trabajando" ? "obra" : undefined} aria-hidden="true">
      <path d={forma} fill="var(--ia, var(--callada))" />
      {lado < 20 ? (
        <path d={chica} fill="var(--ojo)" />
      ) : (
        <g key={CARA[marca]} className="agente-cara">
          {piezas.map(([clase, d, grosor], i) =>
            clase === "linea" ? (
              <path key={i} d={d} fill="none" stroke="var(--pupila)" strokeWidth={grosor} strokeLinecap="round" />
            ) : (
              <path key={i} d={d} fill={clase === "ojo" ? "var(--ojo)" : clase === "pupila" ? "var(--pupila)" : "var(--pupila)"} />
            ),
          )}
        </g>
      )}
    </svg>
  );
}

/** La forma también dice qué IA es, para quien no distingue el color. */
const DE_IA: Record<Ia, Figura> = { Claude: "estrella", Codex: "cuadrado", Antigravity: "triangulo", OpenCode: "gota", Copilot: "hoja" };

export function FiguraIa({ ia, marca, lado }: { ia: Ia; marca?: Marca; lado?: number }) {
  return (
    <span className={`figura-ia ia-${ia}`}>
      <FiguraAgente figura={DE_IA[ia]} marca={marca} lado={lado} />
    </span>
  );
}
