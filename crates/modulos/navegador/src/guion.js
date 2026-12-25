(() => {
  // La página puede ver y cambiar todo esto: lo que se lee de aquí es dato.
  const LARGO = 2000;
  let v = window.__malacateVista;
  if (!v) {
    const caja = document.createElement("malacate-vista");
    const marco = document.createElement("div");
    // `all: initial`: los estilos de la página no la alcanzan.
    marco.style.cssText = "all: initial; position: fixed; z-index: 2147483647; pointer-events: none; box-sizing: border-box; border: 2px solid #AD1441; border-radius: 4px; background: rgba(173, 20, 65, .12); display: none";
    caja.attachShadow({ mode: "closed" }).append(marco);
    v = window.__malacateVista = { senalando: false, elegido: null };
    let bajo = null;
    const deLaPagina = (e) => e.composedPath().find((n) => n instanceof Element && n !== caja) ?? null;
    const pintar = () => {
      if (!v.senalando || !bajo?.isConnected) return void (marco.style.display = "none");
      const r = bajo.getBoundingClientRect();
      Object.assign(marco.style, { display: "block", left: `${r.left - 2}px`, top: `${r.top - 2}px`, width: `${r.width + 4}px`, height: `${r.height + 4}px` });
    };
    const unico = (selector) => {
      try {
        return document.querySelectorAll(selector).length === 1;
      } catch {
        return false;
      }
    };
    const selectorDe = (el) => {
      const partes = [];
      for (let n = el; n instanceof Element && partes.length < 8; n = n.parentElement) {
        const prueba = n.getAttribute("data-testid");
        if (prueba && unico(`[data-testid=${CSS.escape(prueba)}]`)) return [`[data-testid=${CSS.escape(prueba)}]`, ...partes].join(" > ");
        if (n.id && unico(`#${CSS.escape(n.id)}`)) return [`#${CSS.escape(n.id)}`, ...partes].join(" > ");
        const iguales = n.parentElement ? [...n.parentElement.children].filter((h) => h.localName === n.localName) : [n];
        partes.unshift(iguales.length > 1 ? `${n.localName}:nth-of-type(${iguales.indexOf(n) + 1})` : n.localName);
      }
      return partes.join(" > ");
    };
    const nombreDe = (el) => {
      const dicho = el.getAttribute("aria-label") || el.getAttribute("alt") || el.getAttribute("placeholder") || el.innerText || el.getAttribute("title") || "";
      return `${el.localName} ${dicho.trim().replace(/\s+/g, " ")}`.trim();
    };
    v.poner = (si) => {
      v.senalando = si;
      if (si) v.elegido = null;
      document.documentElement.style.cursor = si ? "crosshair" : "";
      if (si && !caja.isConnected) document.documentElement.append(caja);
      pintar();
    };
    // En captura y antes que la página: señalar un botón no lo pulsa.
    for (const que of ["pointerdown", "pointerup", "mousedown", "mouseup", "click", "dblclick", "contextmenu", "submit"])
      window.addEventListener(
        que,
        (e) => {
          if (!v.senalando) return;
          e.preventDefault();
          e.stopImmediatePropagation();
          const el = que === "click" && deLaPagina(e);
          if (!el) return;
          const r = el.getBoundingClientRect();
          v.elegido = { caja: [r.left, r.top, r.width, r.height, innerWidth, innerHeight], pagina: location.href.slice(0, LARGO), selector: selectorDe(el).slice(0, LARGO), nombre: nombreDe(el).slice(0, 200), html: el.outerHTML.slice(0, LARGO) };
          v.poner(false);
        },
        true,
      );
    window.addEventListener("pointermove", (e) => ((bajo = deLaPagina(e)), pintar()), true);
    window.addEventListener("scroll", pintar, true);
    window.addEventListener("keydown", (e) => {
      if (!v.senalando || e.key !== "Escape") return;
      e.preventDefault();
      e.stopImmediatePropagation();
      v.poner(false);
    }, true);
  }
  v.poner(SENALAR);
})();
