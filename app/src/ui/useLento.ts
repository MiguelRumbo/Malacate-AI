import { useEffect, useState } from "react";

const ESPERA = 4000;
const CUADROS = 60;
/** Menos de 20 cuadros por segundo, dos veces seguidas. */
const LENTO = 50;

/** Cuánto tardó el cuadro de en medio. `null`: la ventana no se veía y no dice nada. */
function medir(): Promise<number | null> {
  return new Promise((listo) => {
    const tiempos: number[] = [];
    let antes = performance.now();
    const cuadro = (ahora: number) => {
      if (document.visibilityState !== "visible") return listo(null);
      tiempos.push(ahora - antes);
      antes = ahora;
      if (tiempos.length < CUADROS) requestAnimationFrame(cuadro);
      else listo(tiempos.sort((a, b) => a - b)[CUADROS / 2]!);
    };
    requestAnimationFrame(cuadro);
  });
}

/** Si este equipo no puede con la imagen y el vidrio. Se mide poco después de abrir, y vale hasta cerrar. */
export function useLento(mirar: boolean): boolean {
  const [lento, setLento] = useState(false);
  useEffect(() => {
    if (!mirar) return setLento(false);
    let vivo = true;
    const reloj = setTimeout(async () => {
      const uno = await medir();
      if (!vivo || uno === null || uno < LENTO) return;
      const otro = await medir();
      if (vivo && otro !== null && otro >= LENTO) setLento(true);
    }, ESPERA);
    return () => {
      vivo = false;
      clearTimeout(reloj);
    };
  }, [mirar]);
  return lento;
}
