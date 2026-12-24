import { memo } from "react";
import Markdown, { type Components } from "react-markdown";
import remarkGfm from "remark-gfm";
import { textos } from "../textos/es";
import "./Respuesta.css";

// Lo que escribe una IA es dato: nada navega ni se carga de fuera. Sin HTML crudo
// (react-markdown lo deja como texto) y sin direcciones `javascript:` (las vacía él).
const piezas: Components = {
  a({ href, children, node }) {
    const hijo = node?.children[0];
    const yaLaMuestra = hijo?.type === "text" && (href === hijo.value || href === `mailto:${hijo.value}`);
    // Las notas al pie enlazan dentro de la propia respuesta: no hay dirección que enseñar.
    if (!href || href.startsWith("#") || yaLaMuestra) return <span>{children}</span>;
    return (
      <span>
        {children} <span className="direccion">({href})</span>
      </span>
    );
  },
  img({ src, alt }) {
    return (
      <span className="direccion">
        [{textos.respuesta.imagen}: {alt} {typeof src === "string" && src}]
      </span>
    );
  },
};

/** Leer Markdown es lo más caro de la conversación: solo se repite si cambió el texto. */
export const Respuesta = memo(function Respuesta({ texto }: { texto: string }) {
  return (
    <div className="respuesta">
      <Markdown remarkPlugins={[remarkGfm]} components={piezas}>
        {texto}
      </Markdown>
    </div>
  );
});
