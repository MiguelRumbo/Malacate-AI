import { WrapText } from "lucide-react";
import { useState, type ReactNode } from "react";
import type { ClaseLinea, Detalle, Linea } from "../contratos";
import { textos } from "../textos/es";
import { visible } from "./BloqueGrana";
import { Boton } from "./Boton";
import { recordado, recordar } from "./recordar";
import "./Codigo.css";

const t = textos.cambios;
/** Más líneas de una vez traban la ventana. */
const DE_UNA_VEZ = 1000;
const SIGNO: Record<ClaseLinea, string> = { Igual: " ", Mas: "+", Menos: "−" };

export const numeroDe = (l: Linea) => l.ahora ?? l.antes ?? 0;
export type Senalada = Pick<Linea, "clase"> & { numero: number };
const misma = (l: Linea, s: Senalada) => numeroDe(l) === s.numero && (l.clase === "Menos") === (s.clase === "Menos");

/** Si las líneas largas bajan de renglón. Vale para todos los archivos y se recuerda. */
export function useAjuste() {
  const [ajustar, setAjustar] = useState(recordado("ajustarLineas") !== false);
  const boton = (
    <Boton
      aria-pressed={ajustar}
      title={t.ajustarDetalle}
      onClick={() => {
        setAjustar(!ajustar);
        recordar("ajustarLineas", !ajustar);
      }}
    >
      <WrapText size={14} aria-hidden="true" /> {t.ajustar}
    </Boton>
  );
  return { ajustar, boton };
}

type Props = {
  detalle: Detalle;
  /** Sin esto, las líneas solo se leen. */
  alSenalar?: (linea: Linea) => void;
  ajustar?: boolean;
  senalada?: Senalada | null;
  /** Lo que va debajo de la línea señalada. */
  children?: ReactNode;
};

/** Las líneas de un archivo. Es texto del repositorio: nunca se interpreta. */
export function Codigo({ detalle, alSenalar, ajustar = true, senalada = null, children }: Props) {
  const [cuantas, setCuantas] = useState(DE_UNA_VEZ);
  if (detalle.tipo === "Binario") return <p>{t.binario}</p>;
  if (detalle.tipo === "MuyGrande") return <p>{t.muyGrande(Math.round(detalle.dato.bytes / 1024 / 1024))}</p>;
  if (detalle.tipo === "Enlace")
    return (
      <p>
        {t.enlace} <code>{visible(detalle.dato)}</code>
      </p>
    );
  const total = detalle.dato.reduce((n, tramo) => n + tramo.length, 0);
  if (!total) return <p>{t.sinLineas}</p>;
  let quedan = cuantas;
  return (
    <div className={ajustar ? "codigo ajustada" : "codigo"}>
      {detalle.dato.map((tramo, i) => {
        const suyas = tramo.slice(0, quedan);
        quedan -= suyas.length;
        if (!suyas.length) return null;
        return (
          <div key={i} className="codigo-tramo">
            {suyas.map((l) => {
              const n = numeroDe(l);
              const elegida = senalada && misma(l, senalada);
              return (
                <div key={`${l.clase} ${n}`}>
                  <div className={`codigo-linea ${l.clase} ${elegida ? "elegida" : ""}`}>
                    {alSenalar ? (
                      <button type="button" aria-label={(l.clase === "Menos" ? t.comentarQuitada : t.comentar)(n)} title={t.comentar(n)} onClick={() => alSenalar(l)}>
                        {n}
                      </button>
                    ) : (
                      <span>{n}</span>
                    )}
                    <span aria-hidden="true">{SIGNO[l.clase]}</span>
                    <code>{visible(l.texto)}</code>
                  </div>
                  {elegida && children}
                </div>
              );
            })}
          </div>
        );
      })}
      {total > cuantas && <Boton onClick={() => setCuantas(cuantas + DE_UNA_VEZ)}>{t.masLineas(total - cuantas)}</Boton>}
    </div>
  );
}
