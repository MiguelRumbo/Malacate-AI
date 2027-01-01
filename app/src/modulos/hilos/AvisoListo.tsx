import { X } from "lucide-react";
import { useEffect, useRef, useState, type PointerEvent, type ReactNode } from "react";
import type { Hilo } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { CURVA, MENU, seMueve } from "../../ui/movimiento";
import "./AvisoListo.css";

const DURA = 6000;
/** Los de más atrás esperan sin verse. */
const A_LA_VISTA = 3;
/** Cuánto hay que deslizarlo para quitarlo. */
const LEJOS = 96;

export type Listo = { hilo: Hilo; nombre: string; figura: ReactNode };

/** Hilos que acabaron mientras la persona veía otra cosa. «Toast stack»: uno encima de otro, el más nuevo al frente; al señalarlos se abren. */
export function AvisosListos({ listos, alAbrir, alCerrar }: { listos: Listo[]; alAbrir: (hilo: Hilo) => void; alCerrar: (hilo: number) => void }) {
  const [encima, setEncima] = useState(false);
  if (!listos.length) return null;
  const vistos = listos.slice(-A_LA_VISTA);
  return (
    <div
      className={`avisos-listos ${encima ? "abiertos" : ""}`}
      style={{ "--cuantos": vistos.length } as React.CSSProperties}
      role="status"
      onPointerEnter={() => setEncima(true)}
      onPointerLeave={() => setEncima(false)}
      onFocus={() => setEncima(true)}
      onBlur={() => setEncima(false)}
    >
      {vistos.map((l, i) => (
        <AvisoListo key={l.hilo.id} {...l} atras={vistos.length - 1 - i} quieto={encima} alAbrir={() => alAbrir(l.hilo)} alCerrar={() => alCerrar(l.hilo.id)} />
      ))}
    </div>
  );
}

function AvisoListo({ hilo, nombre, figura, atras, quieto, alAbrir, alCerrar }: Listo & { atras: number; quieto: boolean; alAbrir: () => void; alCerrar: () => void }) {
  const caja = useRef<HTMLDivElement>(null);
  const irse = (hacia = 0) => {
    const nodo = caja.current;
    if (!nodo || !seMueve()) return alCerrar();
    nodo.style.pointerEvents = "none";
    void nodo
      .animate([{ translate: `${hacia}px 0` }, { translate: `${hacia + LEJOS}px 0`, opacity: 0 }], { duration: MENU, easing: CURVA, fill: "forwards" })
      .finished.then(alCerrar, alCerrar);
  };
  useEffect(() => {
    if (quieto) return;
    const reloj = setTimeout(irse, DURA);
    return () => clearTimeout(reloj);
    // `irse` cambia en cada dibujo de la app: no debe volver a empezar la cuenta.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [quieto]);

  // «Swipe actions»: deslizarlo a la derecha lo quita; si no llega, regresa.
  const tomar = (e: PointerEvent<HTMLDivElement>) => {
    const nodo = e.currentTarget;
    if (e.button !== 0 || (e.target as Element).closest("button")) return;
    nodo.setPointerCapture(e.pointerId);
    nodo.classList.add("se-desliza");
    const va = (m: globalThis.PointerEvent) => Math.max(0, m.clientX - e.clientX);
    const mover = (m: globalThis.PointerEvent) => {
      nodo.style.translate = `${va(m)}px 0`;
      nodo.style.opacity = String(1 - Math.min(0.6, va(m) / 400));
    };
    const soltar = (m: globalThis.PointerEvent) => {
      nodo.removeEventListener("pointermove", mover);
      nodo.removeEventListener("pointerup", soltar);
      nodo.removeEventListener("pointercancel", soltar);
      nodo.classList.remove("se-desliza");
      if (m.type === "pointerup" && va(m) >= LEJOS) return irse(va(m));
      nodo.style.translate = nodo.style.opacity = "";
    };
    nodo.addEventListener("pointermove", mover);
    nodo.addEventListener("pointerup", soltar);
    nodo.addEventListener("pointercancel", soltar);
  };

  return (
    <div ref={caja} className="aviso-listo encima" style={{ "--atras": atras } as React.CSSProperties} onPointerDown={tomar}>
      {figura}
      <div>
        <strong>{textos.avisoListo.titulo(nombre)}</strong>
        {hilo.ia && <small>{textos.avisoListo.detalle(textos.ias[hilo.ia])}</small>}
      </div>
      <Boton onClick={alAbrir}>{textos.avisoListo.abrir}</Boton>
      <Boton className="boton-icono boton-liso" aria-label={textos.avisoListo.cerrar} title={textos.avisoListo.cerrar} onClick={() => irse()}>
        <X size={16} aria-hidden="true" />
      </Boton>
    </div>
  );
}
