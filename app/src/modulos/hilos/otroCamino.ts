const NUMERO = / \(\d+\)$/;

/** «Pago (2)», «Pago (3)»…: el nombre queda delante, que es lo que se alcanza a leer en la lista. */
export function otroCamino(titulo: string, usados: string[]): string {
  const base = titulo.replace(NUMERO, "").slice(0, 70);
  let n = 2;
  while (usados.includes(`${base} (${n})`)) n++;
  return `${base} (${n})`;
}
