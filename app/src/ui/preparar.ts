/** Lado mayor, en píxeles: las IAs no aprovechan más, y ocupa contexto. */
const LADO = 2000;
const TOPE = 5 * 1024 * 1024;

export const TIPOS = ["image/png", "image/jpeg", "image/webp"];

/** La vuelve a dibujar: así pierde lo que la foto dice de dónde y cuándo se tomó. Falla si no es una imagen. */
export async function preparar(archivo: Blob): Promise<Uint8Array> {
  const mapa = await createImageBitmap(archivo);
  const escala = Math.min(1, LADO / Math.max(mapa.width, mapa.height));
  const lienzo = document.createElement("canvas");
  lienzo.width = Math.max(1, Math.round(mapa.width * escala));
  lienzo.height = Math.max(1, Math.round(mapa.height * escala));
  lienzo.getContext("2d")!.drawImage(mapa, 0, 0, lienzo.width, lienzo.height);
  mapa.close();
  const sacar = (tipo: string, calidad?: number) => new Promise<Blob | null>((listo) => lienzo.toBlob(listo, tipo, calidad));
  const nitida = await sacar("image/png");
  const sale = nitida && nitida.size <= TOPE ? nitida : await sacar("image/jpeg", 0.85);
  if (!sale) throw new Error("sin imagen");
  return new Uint8Array(await sale.arrayBuffer());
}
