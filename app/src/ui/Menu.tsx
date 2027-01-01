import { Check, ChevronDown, ChevronLeft, ChevronRight, type LucideIcon } from "lucide-react";
import { Fragment, useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import type { Ia } from "../contratos";
import { textos } from "../textos/es";
import "./Menu.css";

export type Opcion = { id: string; nombre: string; detalle?: string; ia?: Ia; apagada?: boolean; grupo?: string; icono?: LucideIcon };

/** Con más opciones que estas, se puede buscar. */
const MUCHAS = 20;

type Props = {
  /** Qué se elige; se lee junto al valor. */
  etiqueta: string;
  valor: string;
  opciones: readonly Opcion[];
  alElegir: (id: string) => void;
  icono?: ReactNode;
  /** Si arriba no cabe, abre hacia abajo. */
  haciaArriba?: boolean;
  /** Texto fijo del botón, para un menú que hace algo en vez de enseñar lo elegido. */
  rotulo?: string;
  /** El valor dicho de otra forma: «Claude, Opus, Alto». */
  muestra?: string;
  /** Lo que se cambia menos, detrás del último renglón. Puede tener varias elegidas, una por grupo. */
  otra?: { nombre: string; valores: string[]; opciones: readonly Opcion[]; alElegir: (id: string) => void };
};

export function Menu({ etiqueta, valor, opciones, alElegir, icono, haciaArriba = false, rotulo, muestra, otra }: Props) {
  const [abierto, setAbierto] = useState(false);
  const [cabeArriba, setCabeArriba] = useState(true);
  const [busca, setBusca] = useState("");
  const [enOtra, setEnOtra] = useState(false);
  const boton = useRef<HTMLButtonElement>(null);
  const lista = useRef<HTMLDivElement>(null);
  const elegida = opciones.find((o) => o.id === valor);
  const lasDe = enOtra && otra ? otra : { valores: [valor], opciones, alElegir };
  const larga = lasDe.opciones.length > MUCHAS;
  const buscado = busca.trim().toLowerCase();
  const vistas = buscado ? lasDe.opciones.filter((o) => o.nombre.toLowerCase().includes(buscado)) : lasDe.opciones;
  const activas = () => [...(lista.current?.querySelectorAll<HTMLButtonElement>("button:enabled") ?? [])];

  useLayoutEffect(() => {
    if (!abierto || !lista.current) {
      setEnOtra(false);
      return setCabeArriba(true);
    }
    let caja = lista.current.parentElement;
    while (caja && !/auto|scroll/.test(getComputedStyle(caja).overflowY)) caja = caja.parentElement;
    if (lista.current.getBoundingClientRect().top < (caja?.getBoundingClientRect().top ?? 0)) setCabeArriba(false);
  }, [abierto, enOtra]);

  useEffect(() => {
    setBusca("");
    if (!abierto) return;
    const campo = lista.current?.querySelector("input");
    if (campo) return campo.focus();
    const botones = activas();
    (botones.find((b) => b.getAttribute("aria-checked") === "true") ?? botones[0] ?? lista.current)?.focus();
  }, [abierto, enOtra]);

  function cerrar() {
    setAbierto(false);
    boton.current?.focus();
  }

  function tecla(e: KeyboardEvent) {
    if (!abierto) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        setAbierto(true);
      }
      return;
    }
    if (e.key === "Escape") {
      e.stopPropagation();
      cerrar();
      return;
    }
    const botones = activas();
    const actual = botones.indexOf(document.activeElement as HTMLButtonElement);
    const paso = { ArrowDown: actual + 1, ArrowUp: actual - 1, Home: 0, End: botones.length - 1 }[e.key];
    if (paso === undefined || (e.target instanceof HTMLInputElement && !e.key.startsWith("Arrow"))) return;
    e.preventDefault();
    // De la búsqueda se baja al primer resultado, no a «volver».
    const primero = e.target instanceof HTMLInputElement && e.key === "ArrowDown" ? botones.find((b) => b.role === "menuitemradio") : undefined;
    if (primero) return primero.focus();
    botones[(paso + botones.length) % botones.length]?.focus();
  }

  return (
    <div
      className="menu"
      onKeyDown={tecla}
      // WebKit no enfoca los botones al pulsarlos: el menú perdería el foco y se cerraría antes del clic.
      onMouseDown={(e) => {
        if (!(e.target instanceof HTMLInputElement)) e.preventDefault();
      }}
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget)) setAbierto(false);
      }}
    >
      <button
        ref={boton}
        type="button"
        className={`menu-boton ${elegida?.ia ? `ia-${elegida.ia}` : ""}`}
        aria-haspopup="menu"
        aria-expanded={abierto}
        aria-label={rotulo ? etiqueta : `${etiqueta}: ${muestra ?? elegida?.nombre ?? valor}`}
        onClick={() => setAbierto(!abierto)}
      >
        {elegida?.ia ? <span className="punto" aria-hidden="true" /> : icono}
        <span>{rotulo ?? muestra ?? elegida?.nombre ?? etiqueta}</span>
        <ChevronDown size={16} aria-hidden="true" />
      </button>
      {abierto && (
        <div ref={lista} tabIndex={-1} className={`menu-lista ${haciaArriba && cabeArriba ? "arriba" : ""}`}>
          {larga && <input type="search" aria-label={`${textos.menus.buscar}: ${etiqueta}`} placeholder={textos.menus.buscar} maxLength={60} value={busca} onChange={(e) => setBusca(e.target.value)} />}
          {vistas.length === 0 && <p role="status">{textos.menus.sinResultados}</p>}
          <div role="menu" aria-label={enOtra && otra ? otra.nombre : etiqueta}>
            {enOtra && otra && (
              <button type="button" role="menuitem" tabIndex={-1} className="menu-aparte" onClick={() => setEnOtra(false)}>
                <ChevronLeft size={16} aria-hidden="true" />
                <span className="menu-texto">{etiqueta}</span>
              </button>
            )}
            {vistas.map((o, i) => (
              <Fragment key={o.id}>
                {o.grupo && o.grupo !== vistas[i - 1]?.grupo && (
                  <div role="presentation" className="menu-grupo">
                    {o.grupo}
                  </div>
                )}
                <button
                  type="button"
                  role="menuitemradio"
                  aria-checked={lasDe.valores.includes(o.id)}
                  tabIndex={-1}
                  disabled={o.apagada}
                  className={o.ia ? `ia-${o.ia}` : undefined}
                  onClick={() => {
                    lasDe.alElegir(o.id);
                    cerrar();
                  }}
                >
                  {o.ia ? <span className="punto" aria-hidden="true" /> : o.icono && <o.icono size={16} aria-hidden="true" />}
                  <span className="menu-texto">
                    {o.nombre}
                    {o.detalle && <small>{o.detalle}</small>}
                  </span>
                  {lasDe.valores.includes(o.id) && <Check size={16} aria-hidden="true" />}
                </button>
              </Fragment>
            ))}
            {otra && !enOtra && otra.opciones.length > 0 && (
              <button type="button" role="menuitem" tabIndex={-1} className="menu-aparte" onClick={() => setEnOtra(true)}>
                <span className="menu-texto">{otra.nombre}</span>
                <ChevronRight size={16} aria-hidden="true" />
              </button>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
