import { Check, ChevronDown } from "lucide-react";
import { Fragment, useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import type { Ia } from "../contratos";
import { textos } from "../textos/es";
import "./Menu.css";

export type Opcion = { id: string; nombre: string; detalle?: string; ia?: Ia; apagada?: boolean; grupo?: string };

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
};

export function Menu({ etiqueta, valor, opciones, alElegir, icono, haciaArriba = false, rotulo }: Props) {
  const [abierto, setAbierto] = useState(false);
  const [cabeArriba, setCabeArriba] = useState(true);
  const [busca, setBusca] = useState("");
  const boton = useRef<HTMLButtonElement>(null);
  const lista = useRef<HTMLDivElement>(null);
  const elegida = opciones.find((o) => o.id === valor);
  const larga = opciones.length > MUCHAS;
  const buscado = busca.trim().toLowerCase();
  const vistas = buscado ? opciones.filter((o) => o.nombre.toLowerCase().includes(buscado)) : opciones;
  const activas = () => [...(lista.current?.querySelectorAll<HTMLButtonElement>("button:enabled") ?? [])];

  useLayoutEffect(() => {
    if (!abierto || !lista.current) return setCabeArriba(true);
    let caja = lista.current.parentElement;
    while (caja && !/auto|scroll/.test(getComputedStyle(caja).overflowY)) caja = caja.parentElement;
    if (lista.current.getBoundingClientRect().top < (caja?.getBoundingClientRect().top ?? 0)) setCabeArriba(false);
  }, [abierto]);

  useEffect(() => {
    if (!abierto) return setBusca("");
    const campo = lista.current?.querySelector("input");
    if (campo) return campo.focus();
    const botones = activas();
    (botones.find((b) => b.getAttribute("aria-checked") === "true") ?? botones[0])?.focus();
  }, [abierto]);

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
        aria-label={rotulo ? etiqueta : `${etiqueta}: ${elegida?.nombre ?? valor}`}
        onClick={() => setAbierto(!abierto)}
      >
        {elegida?.ia ? <span className="punto" aria-hidden="true" /> : icono}
        {rotulo ?? elegida?.nombre ?? etiqueta}
        <ChevronDown size={14} aria-hidden="true" />
      </button>
      {abierto && (
        <div ref={lista} className={`menu-lista ${haciaArriba && cabeArriba ? "arriba" : ""}`}>
          {larga && <input type="search" aria-label={`${textos.menus.buscar}: ${etiqueta}`} placeholder={textos.menus.buscar} maxLength={60} value={busca} onChange={(e) => setBusca(e.target.value)} />}
          {vistas.length === 0 && <p role="status">{textos.menus.sinResultados}</p>}
          <div role="menu" aria-label={etiqueta}>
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
                  aria-checked={o.id === valor}
                  tabIndex={-1}
                  disabled={o.apagada}
                  className={o.ia ? `ia-${o.ia}` : undefined}
                  onClick={() => {
                    alElegir(o.id);
                    cerrar();
                  }}
                >
                  {o.ia && <span className="punto" aria-hidden="true" />}
                  <span className="menu-texto">
                    {o.nombre}
                    {o.detalle && <small>{o.detalle}</small>}
                  </span>
                {o.id === valor && <Check size={14} aria-hidden="true" />}
                </button>
              </Fragment>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
