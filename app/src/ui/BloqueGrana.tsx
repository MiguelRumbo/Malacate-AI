import { createContext, useContext, useId, type ReactNode } from "react";
import "./BloqueGrana.css";
import "./Tarjeta.css";

// Caracteres invisibles o que voltean el texto harían que se apruebe algo distinto de lo que se lee.
export const visible = (comando: string) =>
  comando.replace(/(?![\n\t])[\p{Cc}\p{Cf}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}]/gu, (c) => `\\u{${c.codePointAt(0)!.toString(16).toUpperCase()}}`);

/** Quién lo pide, y cómo se ve: en Inicio es una tarjeta; en su hilo, una franja entre la conversación y la caja. */
export const QuienPide = createContext<{ figura?: ReactNode; quien?: ReactNode; franja?: boolean }>({});

type Props = { titulo: string; children?: ReactNode; comando?: string; acciones: ReactNode; nota?: string };

/** El bloque de «te necesita». No toma el foco: aprobar pide una pulsación clara. */
export function BloqueGrana({ titulo, children, comando, acciones, nota }: Props) {
  const id = useId();
  const { figura, quien, franja } = useContext(QuienPide);
  return (
    <section className={`grana vidrio tarjeta ${franja ? "urge franja" : "medio"}`} aria-labelledby={id}>
      <div className="grana-cabeza">
        {figura}
        <div>
          <h2 id={id}>{titulo}</h2>
          {!franja && quien && <p className="apoyo">{quien}</p>}
          {nota && <p className="apoyo">{nota}</p>}
        </div>
      </div>
      {children && <div className="grana-detalle">{children}</div>}
      {comando !== undefined && (
        <pre className="comando" tabIndex={0}>
          {visible(comando)}
        </pre>
      )}
      <div className="grana-acciones">{acciones}</div>
    </section>
  );
}
