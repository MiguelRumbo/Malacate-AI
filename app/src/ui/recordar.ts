/** Cómo dejó la persona la pantalla en este equipo. Si no se puede guardar, la app sigue igual. */
export function recordar(clave: string, valor: unknown) {
  try {
    localStorage.setItem(`malacate.${clave}`, JSON.stringify(valor));
  } catch {
    // Lleno o apagado: solo se pierde la comodidad.
  }
}

export function recordado(clave: string): unknown {
  try {
    return JSON.parse(localStorage.getItem(`malacate.${clave}`) ?? "null");
  } catch {
    return null;
  }
}
