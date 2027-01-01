import { Children, cloneElement, useLayoutEffect, useRef, useState, type HTMLAttributes, type ReactElement, type ReactNode, type RefAttributes } from "react";
import { CURVA, MENU, seMueve } from "./movimiento";

type Hijo = ReactElement<HTMLAttributes<HTMLElement> & RefAttributes<HTMLElement>>;
/** El que se va, y detrás de quién estaba. */
type Ido = { hijo: Hijo; tras: string | null };

const lista = (hijos: ReactNode) => Children.toArray(hijos) as Hijo[];

/** «Delete collapse»: lo que sale de una lista se pliega y los demás suben, en vez de desaparecer. Sus hijos directos son
 * elementos con `key`, como un `<li>`. */
export function Pliega({ children }: { children: ReactNode }) {
  const ahora = lista(children);
  const claves = ahora.map((h) => h.key!);
  const [vistas, setVistas] = useState(claves);
  const [idos, setIdos] = useState<Ido[]>([]);
  const ultimos = useRef(ahora);
  useLayoutEffect(() => void (ultimos.current = ahora));

  if (claves.join() !== vistas.join()) {
    setVistas(claves);
    const siguen = new Set(claves);
    const van = seMueve() ? vistas.flatMap((c, i) => (siguen.has(c) ? [] : ultimos.current.filter((h) => h.key === c).map((hijo) => ({ hijo, tras: vistas[i - 1] ?? null })))) : [];
    setIdos([...idos.filter((x) => !siguen.has(x.hijo.key!)), ...van]);
  }

  const plegar = (clave: string) => (nodo: HTMLElement | null) => {
    if (!nodo || nodo.dataset.pliega) return;
    nodo.dataset.pliega = "";
    nodo.style.overflow = "hidden";
    const hueco = parseFloat(getComputedStyle(nodo.parentElement!).rowGap) || 0;
    nodo
      .animate([{ height: `${nodo.offsetHeight}px`, marginBottom: 0, opacity: 1 }, { height: 0, minHeight: 0, paddingBlock: 0, marginBottom: `${-hueco}px`, opacity: 0 }], { duration: MENU, easing: CURVA })
      .finished.catch(() => {})
      .then(() => {
        nodo.style.overflow = "";
        delete nodo.dataset.pliega;
        setIdos((todos) => todos.filter((x) => x.hijo.key !== clave));
      });
  };

  const salida = [...ahora];
  for (const { hijo, tras } of idos) {
    const donde = tras === null ? 0 : salida.findIndex((h) => h.key === tras) + 1;
    salida.splice(donde, 0, cloneElement(hijo, { ref: plegar(hijo.key!), inert: true, "aria-hidden": true }));
  }
  return <>{salida}</>;
}
