import type { ITheme } from "@xterm/xterm";

/** Los colores de la consola salen de los de la app. */
export function colores(en: Element): ITheme {
  const estilo = getComputedStyle(en);
  const de = (nombre: string) => estilo.getPropertyValue(`--${nombre}`).trim();
  const pares = {
    background: "superficie",
    foreground: "tinta",
    cursor: "tinta",
    cursorAccent: "superficie",
    selectionBackground: "seleccion",
    black: "tinta2",
    red: "grana-texto",
    green: "mas",
    yellow: "claude",
    blue: "codex",
    magenta: "grana",
    cyan: "antigravity",
    white: "tinta2",
    brightBlack: "tinta2",
    brightRed: "grana-texto",
    brightGreen: "mas",
    brightYellow: "claude",
    brightBlue: "codex",
    brightMagenta: "grana-texto",
    brightCyan: "antigravity",
    brightWhite: "tinta",
  };
  return Object.fromEntries(Object.entries(pares).map(([suyo, nuestro]) => [suyo, de(nuestro)]));
}

/** La política de la ventana no admite hojas de estilo escritas en la página, y la consola pone las suyas así. Se pasan a
 * hojas que solo puede crear el código de la app. Devuelve cómo quitarlas. */
export function conEstilos(raiz: HTMLElement): () => void {
  const suyas = new Map<HTMLStyleElement, CSSStyleSheet>();
  const copiar = () => {
    for (const estilo of raiz.querySelectorAll("style")) {
      let hoja = suyas.get(estilo);
      if (!hoja) {
        hoja = new CSSStyleSheet();
        suyas.set(estilo, hoja);
        document.adoptedStyleSheets = [...document.adoptedStyleSheets, hoja];
      }
      hoja.replaceSync(estilo.textContent ?? "");
    }
  };
  const mira = new MutationObserver((cambios) => {
    if (cambios.some(({ target, addedNodes }) => target instanceof HTMLStyleElement || [...addedNodes].some((n) => n instanceof HTMLStyleElement))) copiar();
  });
  mira.observe(raiz, { childList: true, subtree: true });
  return () => {
    mira.disconnect();
    const quitar = new Set(suyas.values());
    document.adoptedStyleSheets = document.adoptedStyleSheets.filter((h) => !quitar.has(h));
  };
}
