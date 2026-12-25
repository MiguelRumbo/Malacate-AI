(() => {
  // La página puede ver y cambiar todo esto: lo que se lee de aquí es dato.
  const v = (window.__malacateIa ??= { elementos: [], avisos: [] });
  const LARGO = 60000;
  const TOPE = 400;
  const llano = (t, n = 160) => String(t ?? "").replace(/\s+/g, " ").trim().slice(0, n);
  const CLASES = { button: "botón", link: "enlace", checkbox: "casilla", radio: "opción", tab: "pestaña", menuitem: "opción de menú", switch: "interruptor", option: "opción", combobox: "lista" };
  const TIPOS = { checkbox: "casilla", radio: "opción", submit: "botón", button: "botón", reset: "botón", image: "botón", password: "contraseña", file: "archivo" };
  const claseDe = (el) => {
    const n = el.localName;
    if (n === "a" && el.hasAttribute("href")) return "enlace";
    if (n === "button" || n === "summary") return "botón";
    if (n === "input") return el.type === "hidden" ? null : (TIPOS[el.type] ?? "campo");
    if (n === "textarea") return "campo";
    if (n === "select") return "lista";
    if (el.isContentEditable && !el.parentElement?.isContentEditable) return "campo";
    return CLASES[el.getAttribute("role")] ?? (el.hasAttribute("onclick") ? "botón" : null);
  };
  // Una etiqueta que envuelve su lista traería también todas las opciones.
  const sinControles = (etiqueta) => {
    const copia = etiqueta.cloneNode(true);
    for (const c of copia.querySelectorAll("select,textarea,button")) c.remove();
    return copia.textContent;
  };
  const nombreDe = (el) => {
    const por = el.getAttribute("aria-labelledby")?.split(/\s+/).map((i) => document.getElementById(i)?.textContent).join(" ");
    const boton = el.localName === "input" && ["submit", "button", "reset"].includes(el.type) ? el.value || "Enviar" : "";
    const suyo = ["input", "textarea", "select"].includes(el.localName) ? "" : el.innerText || el.textContent;
    const dibujo = el.querySelector?.("img[alt],svg title");
    return llano(el.getAttribute("aria-label") || por || [...(el.labels ?? [])].map(sinControles).join(" ") || boton || suyo || el.getAttribute("placeholder") || el.getAttribute("title") || dibujo?.getAttribute("alt") || dibujo?.textContent || el.getAttribute("name"));
  };
  const seVe = (el) => (el.checkVisibility ? el.checkVisibility({ visibilityProperty: true }) : el.getClientRects().length > 0);
  // A dónde lleva de verdad. Un «#» o un «javascript:» es un botón.
  const destinoDe = (el) => {
    if (el.localName !== "a" || !el.hasAttribute("href") || el.hasAttribute("download")) return null;
    try {
      const u = new URL(el.href, location.href);
      return /^https?:$/.test(u.protocol) && u.href.split("#")[0] !== location.href.split("#")[0] ? u.href : null;
    } catch {
      return null;
    }
  };
  const datos = (el) => ({ clase: claseDe(el) ?? "elemento", nombre: nombreDe(el), destino: destinoDe(el), secreto: !!v.claves?.includes(el) || (el.localName === "input" && (el.type === "password" || /one-time-code|cc-(number|csc|exp)/.test(el.autocomplete))) });

  const leer = () => {
    v.elementos = [];
    const salida = [];
    let largo = 0;
    const suma = (t) => {
      largo += t.length;
      if (largo < LARGO) salida.push(t);
    };
    const andar = (nodo) => {
      if (largo >= LARGO) return;
      if (nodo.nodeType === Node.TEXT_NODE) {
        const t = nodo.data.replace(/\s+/g, " ");
        return void (t.trim() && suma(t));
      }
      // Por su número y no por su clase: lo de un marco es de otro mundo.
      if (nodo.nodeType !== Node.ELEMENT_NODE) return;
      if (["script", "style", "noscript", "template", "malacate-vista"].includes(nodo.localName) || !seVe(nodo)) return;
      const clase = claseDe(nodo);
      if (clase && v.elementos.length < TOPE) {
        v.elementos.push(nodo);
        const d = datos(nodo);
        const mas = [];
        if (d.secreto) mas.push(nodo.value ? "llena" : "vacía");
        else if (clase === "lista" && nodo.selectedOptions) mas.push(`elegido: ${llano(nodo.selectedOptions[0]?.text)}`, `opciones: ${[...nodo.options].slice(0, 30).map((o) => llano(o.text, 60)).join(", ")}`);
        else if (clase === "campo") mas.push(`dice: ${llano(nodo.value ?? nodo.innerText)}`);
        if (nodo.checked || nodo.getAttribute("aria-checked") === "true") mas.push("marcada");
        if (nodo.disabled || nodo.getAttribute("aria-disabled") === "true") mas.push("apagado");
        return void suma(` [${v.elementos.length}] ${clase} «${d.nombre}»${mas.length ? ` (${mas.join("; ")})` : ""} `);
      }
      if (nodo.localName === "iframe") {
        let dentro = null;
        try {
          dentro = nodo.contentDocument?.body;
        } catch {}
        return dentro ? andar(dentro) : suma("\n(un marco de otro sitio)\n");
      }
      if (nodo.localName === "img") return void (nodo.alt && suma(` (imagen: ${llano(nodo.alt)}) `));
      const alto = !getComputedStyle(nodo).display.startsWith("inline");
      if (alto) suma("\n");
      const titulo = /^h([1-6])$/.exec(nodo.localName);
      if (titulo) suma("#".repeat(+titulo[1]) + " ");
      for (const h of (nodo.shadowRoot ?? nodo).childNodes) andar(h);
      if (alto) suma("\n");
    };
    if (document.body) andar(document.body);
    return salida.join("").replace(/[ \t]+/g, " ").replace(/ ?\n[ \n]*/g, "\n").trim();
  };

  const cual = (n) => {
    const el = v.elementos[n - 1];
    return el?.isConnected ? el : null;
  };
  const iguales = (el, d) => {
    if (!el) return false;
    const suyo = datos(el);
    return Object.keys(suyo).every((k) => suyo[k] === d[k]);
  };
  const poner = (el, texto) => {
    el.focus();
    if (el.localName === "select") {
      const o = [...el.options].find((o) => llano(o.text) === llano(texto) || o.value === texto);
      if (!o) return "Esa opción no está en la lista";
      el.value = o.value;
    } else if (el.isContentEditable) {
      el.textContent = texto;
    } else {
      // Así React y parecidos se enteran.
      const de = el.localName === "textarea" ? HTMLTextAreaElement : HTMLInputElement;
      Object.getOwnPropertyDescriptor(de.prototype, "value").set.call(el, texto);
    }
    el.dispatchEvent(new Event("input", { bubbles: true }));
    el.dispatchEvent(new Event("change", { bubbles: true }));
    return null;
  };

  const HACER = {
    estado: () => ({ direccion: location.href, titulo: llano(document.title), lista: document.readyState === "complete" }),
    leer: () => ({ direccion: location.href, titulo: llano(document.title), texto: leer(), avisos: v.avisos.splice(0) }),
    describir: ({ numeros }) => ({ elementos: numeros.map((n) => (cual(n) ? datos(cual(n)) : null)) }),
    pulsar: ({ numero, esperado }) => {
      const el = cual(numero);
      if (!iguales(el, esperado)) return { cambio: true };
      if (el.target) el.target = "_self";
      el.scrollIntoView({ block: "center" });
      el.focus?.();
      el.click();
      return {};
    },
    // La que escribió Malacate no se queda puesta: ahí la podría enseñar un «mostrar contraseña».
    vaciar: () => {
      for (const c of v.claves ?? []) if (c.isConnected && c.value) poner(c, "");
      return {};
    },
    escribir: ({ campos, enviar }) => {
      const suyos = campos.map((c) => cual(c.numero));
      if (campos.some((c, i) => !iguales(suyos[i], c.esperado) || c.esperado.secreto)) return { cambio: true };
      for (const [i, c] of campos.entries()) {
        const fallo = poner(suyos[i], c.texto);
        if (fallo) return { fallo };
      }
      if (enviar) {
        const ultimo = suyos.at(-1);
        const tecla = (que) => ultimo.dispatchEvent(new KeyboardEvent(que, { key: "Enter", code: "Enter", keyCode: 13, bubbles: true, cancelable: true }));
        if (tecla("keydown")) ultimo.form?.requestSubmit();
        tecla("keyup");
      }
      return {};
    },
  };
  try {
    return JSON.stringify(HACER["QUE"](DATOS));
  } catch (e) {
    return JSON.stringify({ fallo: llano(e) });
  }
})()
