import type { PointerEvent } from "react";
import { MENU, seMueve } from "./movimiento";

/**
 * «Drag lift»: el renglón que se toma por su asa se levanta, los demás le abren lugar y al soltarlo baja al suyo. Los que se
 * mueven llevan `data-mueve` y son hermanos. Con el teclado se usan «Subir» y «Bajar».
 */
export const levantar = (i: number, alMover: (de: number, a: number) => void) => (e: PointerEvent<HTMLElement>) => {
  const asa = e.currentTarget;
  const suyo = asa.closest<HTMLElement>("[data-mueve]");
  if (!suyo || e.button !== 0) return;
  e.preventDefault();
  asa.setPointerCapture(e.pointerId);
  const todos = [...suyo.parentElement!.children].filter((n): n is HTMLElement => n instanceof HTMLElement && n.dataset.mueve !== undefined);
  const cajas = todos.map((n) => n.getBoundingClientRect());
  const alto = cajas.length > 1 ? Math.abs(cajas[i === 0 ? 1 : i]!.top - cajas[i === 0 ? 0 : i - 1]!.top) : 0;
  const centro = cajas[i]!.top + cajas[i]!.height / 2;
  const desde = e.clientY;
  let a = i;
  suyo.classList.add("levantado");
  todos.forEach((n) => n !== suyo && n.classList.add("hace-lugar"));

  const mover = (m: globalThis.PointerEvent) => {
    const va = m.clientY - desde;
    suyo.style.transform = `translateY(${va}px)`;
    a = cajas.findIndex((c, n) => (n === cajas.length - 1 || centro + va < c.bottom));
    todos.forEach((n, x) => {
      if (n !== suyo) n.style.transform = x > i && x <= a ? `translateY(${-alto}px)` : x < i && x >= a ? `translateY(${alto}px)` : "";
    });
  };
  const soltar = (m: globalThis.PointerEvent) => {
    asa.removeEventListener("pointermove", mover);
    asa.removeEventListener("pointerup", soltar);
    asa.removeEventListener("pointercancel", soltar);
    if (m.type === "pointercancel") a = i;
    suyo.classList.add("baja");
    suyo.style.transform = `translateY(${cajas[a]!.top - cajas[i]!.top}px)`;
    setTimeout(
      () => {
        todos.forEach((n) => {
          n.classList.remove("levantado", "baja", "hace-lugar");
          n.style.transform = "";
        });
        if (a !== i) alMover(i, a);
      },
      seMueve() ? MENU : 0,
    );
  };
  asa.addEventListener("pointermove", mover);
  asa.addEventListener("pointerup", soltar);
  asa.addEventListener("pointercancel", soltar);
};

/** La misma lista con uno en otro lugar. */
export function enOtroLugar<T>(lista: readonly T[], de: number, a: number): T[] {
  const nueva = [...lista];
  nueva.splice(a, 0, ...nueva.splice(de, 1));
  return nueva;
}
