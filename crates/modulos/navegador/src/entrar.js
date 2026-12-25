(() => {
  // Aparte de `pagina.js`: aquí pasa una contraseña, y lo primero es saber que la página sigue siendo la misma.
  const d = DATOS;
  if (location.origin !== d.origen) return JSON.stringify({ cambio: true });
  const v = (window.__malacateIa ??= { elementos: [], avisos: [] });
  const llano = (t) => String(t ?? "").replace(/\s+/g, " ").trim().slice(0, 80);
  const usable = (el) => (el.checkVisibility ? el.checkVisibility({ visibilityProperty: true }) : el.getClientRects().length > 0) && !el.disabled && !el.readOnly;
  const nombre = (el) => llano(el.getAttribute("aria-label") || el.labels?.[0]?.textContent || el.placeholder || el.name || el.type);
  const poner = (el, texto) => {
    el.focus();
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(el, texto);
    el.dispatchEvent(new Event("input", { bubbles: true }));
    el.dispatchEvent(new Event("change", { bubbles: true }));
  };
  const buscar = () => {
    const campos = [...document.querySelectorAll("input")].filter(usable);
    const claves = campos.filter((c) => c.type === "password");
    if (claves.length > 1 || claves.some((c) => c.autocomplete === "new-password")) return { por: "Parece un registro o un cambio de contraseña. Eso lo hace la persona." };
    const clave = claves[0] ?? null;
    const deUsuario = campos.filter((c) => ["text", "email", "tel"].includes(c.type) && (!clave || c.form === clave.form) && !/one-time-code|cc-/.test(c.autocomplete));
    const suena = (c) => /username|email/.test(c.autocomplete) || c.type === "email" || /user|usuario|login|e-?mail|correo/i.test(`${c.name} ${c.id} ${nombre(c)}`);
    const antes = clave ? deUsuario.filter((c) => c.compareDocumentPosition(clave) & Node.DOCUMENT_POSITION_FOLLOWING) : [];
    const usuario = deUsuario.find(suena) ?? antes.at(-1) ?? null;
    if (!clave && !usuario) return { por: "Aquí no se ve dónde entrar. Abre primero la página de entrada." };
    const forma = (clave ?? usuario).form;
    // El botón más cercano, sin contar «Entrar con Google» y parecidos.
    let caja = forma ?? (clave ?? usuario).parentElement;
    const botones = () => [...caja.querySelectorAll("button,input[type=submit],[role=button]")].filter((b) => usable(b) && b.type !== "reset");
    while (!forma && caja.parentElement && !botones().length) caja = caja.parentElement;
    const dice = (b) => llano(b.innerText || b.value || b.getAttribute("aria-label"));
    const entra = (b) => /entrar|inicia|acced|ingres|contin|siguiente|enviar|log ?in|sign ?in|next|submit/i.test(dice(b));
    const ajeno = (b) => /google|apple|facebook|github|microsoft|passkey/i.test(dice(b));
    const propios = botones().filter((b) => !ajeno(b));
    const boton = propios.find((b) => b.type === "submit" && entra(b)) ?? propios.find(entra) ?? (forma ? (propios.find((b) => b.type === "submit") ?? null) : null);
    const va = boton?.getAttribute("formaction") ?? forma?.getAttribute("action");
    if (va && new URL(va, document.baseURI).origin !== location.origin) return { por: "Ese formulario se envía a otro sitio. Por seguridad, ahí entra la persona." };
    return { clave, usuario, forma, boton };
  };
  try {
    const s = buscar();
    if (s.por) return JSON.stringify({ por: s.por });
    const visto = { usuario: s.usuario && nombre(s.usuario), clave: !!s.clave };
    if (d.hacer === "buscar") return JSON.stringify(visto);
    if (visto.usuario !== d.visto.usuario || visto.clave !== d.visto.clave) return JSON.stringify({ cambio: true });
    // Con GET iría en la dirección, a la vista y al historial del sitio.
    if (s.forma && s.clave) s.forma.setAttribute("method", "post");
    if (s.boton?.getAttribute("formmethod")) s.boton.setAttribute("formmethod", "post");
    if (s.usuario) poner(s.usuario, d.usuario);
    if (s.clave) {
      (v.claves ??= []).push(s.clave);
      // La página pudo mostrarla al escribir el usuario.
      if (s.clave.type !== "password") return JSON.stringify({ cambio: true });
      poner(s.clave, d.clave);
    }
    const ultimo = s.clave ?? s.usuario;
    if (s.boton) s.boton.click();
    else if (s.forma) s.forma.requestSubmit();
    else for (const que of ["keydown", "keyup"]) ultimo.dispatchEvent(new KeyboardEvent(que, { key: "Enter", code: "Enter", keyCode: 13, bubbles: true }));
    return JSON.stringify(visto);
  } catch (e) {
    return JSON.stringify({ fallo: llano(e) });
  }
})()
