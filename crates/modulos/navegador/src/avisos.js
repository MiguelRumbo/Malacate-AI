// Una ventana de aviso detendría la página hasta que alguien la cierre. Se guarda lo que dijo y se contesta sola.
(() => {
  const v = (window.__malacateIa ??= { elementos: [], avisos: [] });
  const propio = /(^|\.)localhost$|^127\.0\.0\.1$|^\[::1\]$/.test(location.hostname);
  const anotar = (que, dice) => void (v.avisos.length < 20 && v.avisos.push(`${que}: ${String(dice ?? "").slice(0, 300)}`));
  window.alert = (dice) => anotar("Aviso", dice);
  // Fuera de este equipo la respuesta segura es que no.
  window.confirm = (dice) => (anotar(propio ? "Preguntó y se contestó que sí" : "Preguntó y se contestó que no", dice), propio);
  window.prompt = (dice) => (anotar("Pidió un dato y no se le dio", dice), null);
})();
