import { Ellipsis, type LucideIcon } from "lucide-react";
import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { textos } from "../textos/es";
import { Boton } from "./Boton";

export type Accion = { id: string; nombre: string; detalle?: string; icono?: LucideIcon; apagada?: boolean; /** Es lo que se ve ahora. */ actual?: boolean; alElegir: () => void };
/** `false` en la lista: no se ofrece. */
export type Grupos = (Accion | false | null | undefined)[][];

/** Las acciones, con una línea entre un grupo y otro. `alElegir`: antes de hacerla; solo en un menú, que se cierra. */
export function Acciones({ grupos, alElegir: antes }: { grupos: Grupos; alElegir?: () => void }) {
  const enMenu = antes && { role: "menuitem", tabIndex: -1 };
  return grupos
    .map((g) => g.filter((a): a is Accion => !!a))
    .filter((g) => g.length)
    .map((g, i) => (
      <div key={i} role="group" className="menu-tramo">
        {g.map(({ id, nombre, detalle, icono: Icono, apagada, actual, alElegir }) => (
          <button
            key={id}
            type="button"
            {...enMenu}
            disabled={apagada}
            aria-current={actual ? "page" : undefined}
            onClick={() => {
              antes?.();
              alElegir();
            }}
          >
            {Icono && <Icono size={16} aria-hidden="true" />}
            <span className="menu-texto">
              {nombre}
              {detalle && <small>{detalle}</small>}
            </span>
          </button>
        ))}
      </div>
    ));
}

/** Lo que no es la acción principal, detrás de tres puntos. */
export function Mas({
  etiqueta = textos.menus.mas,
  grupos,
  icono = <Ellipsis size={16} aria-hidden="true" />,
  rotulo,
  variante,
}: {
  etiqueta?: string;
  grupos: Grupos;
  icono?: ReactNode;
  /** Con texto, el botón lo enseña junto al icono: «Agregar». */
  rotulo?: string;
  variante?: "principal";
}) {
  const [abierto, setAbierto] = useState(false);
  const boton = useRef<HTMLButtonElement>(null);
  const lista = useRef<HTMLDivElement>(null);
  const activas = () => [...(lista.current?.querySelectorAll<HTMLButtonElement>("button:enabled") ?? [])];

  useEffect(() => {
    if (abierto) (activas()[0] ?? lista.current)?.focus();
  }, [abierto]);

  if (!grupos.some((g) => g.some(Boolean))) return null;

  function cerrar() {
    setAbierto(false);
    boton.current?.focus();
  }

  function tecla(e: KeyboardEvent) {
    if (!abierto) return;
    if (e.key === "Escape") {
      e.stopPropagation();
      return cerrar();
    }
    const botones = activas();
    const actual = botones.indexOf(document.activeElement as HTMLButtonElement);
    const paso = { ArrowDown: actual + 1, ArrowUp: actual - 1, Home: 0, End: botones.length - 1 }[e.key];
    if (paso === undefined) return;
    e.preventDefault();
    botones[(paso + botones.length) % botones.length]?.focus();
  }

  return (
    <div
      className="menu"
      onKeyDown={tecla}
      // WebKit no enfoca los botones al pulsarlos: el menú se cerraría antes del clic.
      onMouseDown={(e) => e.preventDefault()}
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget)) setAbierto(false);
      }}
    >
      <Boton ref={boton} variante={variante} className={rotulo ? "" : "boton-icono"} aria-haspopup="menu" aria-expanded={abierto} aria-label={rotulo ? undefined : etiqueta} title={rotulo ? undefined : etiqueta} onClick={() => setAbierto(!abierto)}>
        {icono} {rotulo}
      </Boton>
      {abierto && (
        <div ref={lista} tabIndex={-1} className="menu-lista encima a-la-derecha" role="menu" aria-label={etiqueta}>
          <Acciones grupos={grupos} alElegir={cerrar} />
        </div>
      )}
    </div>
  );
}
