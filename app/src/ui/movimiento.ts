/** Si la ventana sabe animar y la persona no pidió menos movimiento. Sin esto, todo cambia de golpe y nada se pierde. */
export const seMueve = () => typeof Element.prototype.animate === "function" && !window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;

/** Lo mismo que en `tokens.css`, para lo que se anima desde aquí. */
export const CURVA = "cubic-bezier(0.23, 1, 0.32, 1)";
export const MENU = 170;
export const CAMBIO = 320;

const espera = (ms: number) => new Promise<void>((listo) => setTimeout(listo, ms));

/**
 * «Darkmode wipe»: un telón del color al que se va cruza la ventana, el cambio se hace detrás y el telón sale por el otro lado.
 * No usa `startViewTransition`: en WebKitGTK cierra la ventana (L-0041).
 */
export async function barrer(a: "Clara" | "Oscura", cambiar: () => Promise<void>) {
  const consulta = window.matchMedia?.("(prefers-color-scheme: dark)");
  if (!seMueve() || consulta.matches === (a === "Oscura")) return cambiar();
  const telon = document.createElement("div");
  telon.className = `telon ${a}`;
  document.body.append(telon);
  const cruzar = (de: string, hasta: string) => telon.animate({ clipPath: [de, hasta] }, { duration: CAMBIO, easing: "ease-in-out", fill: "forwards" }).finished;
  try {
    await cruzar("inset(0 100% 0 0)", "inset(0)");
    await cambiar();
    // La ventana tarda un momento en avisar que pasó de claro a oscuro.
    for (let i = 0; consulta.matches !== (a === "Oscura") && i < 30; i++) await espera(16);
    await cruzar("inset(0)", "inset(0 0 0 100%)");
  } finally {
    telon.remove();
  }
}
