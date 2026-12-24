import { useId, type ReactNode } from "react";
import "./BloqueGrana.css";

// Caracteres invisibles o que voltean el texto harían que se apruebe algo distinto de lo que se lee.
export const visible = (comando: string) =>
  comando.replace(/(?![\n\t])[\p{Cc}\p{Cf}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}]/gu, (c) => `\\u{${c.codePointAt(0)!.toString(16).toUpperCase()}}`);

type Props = { titulo: string; children?: ReactNode; comando?: string; acciones: ReactNode; nota?: string };

/** El bloque de «te necesita». No toma el foco: aprobar pide una pulsación clara. */
export function BloqueGrana({ titulo, children, comando, acciones, nota }: Props) {
  const id = useId();
  return (
    <section className="grana" aria-labelledby={id}>
      <h2 id={id}>{titulo}</h2>
      {children && <div className="grana-detalle">{children}</div>}
      {comando !== undefined && <pre>{visible(comando)}</pre>}
      <div className="grana-acciones">
        {acciones}
        {nota && <span className="grana-nota">{nota}</span>}
      </div>
    </section>
  );
}
