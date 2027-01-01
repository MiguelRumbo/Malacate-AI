import { useEffect, useState } from "react";

const CUADROS = 30;
/** Menos de 25 cuadros por segundo, dos veces seguidas. */
const LENTO = 40;
/** Si este equipo no puede con la imagen y el vidrio. Se mide al desplazarse, que es cuando se dibuja todo otra vez: quieta, la
 * ventana siempre parece rápida. Vale hasta cerrar. */
export function useLento(mirar: boolean): boolean {
  const [lento, setLento] = useState(false);
  useEffect(() => {
    if (!mirar) return setLento(false);
    let tiempos: number[] = [];
    let malas = 0;
    let pedido = 0;
    const anotar = (tardo: number) => {
      if (document.visibilityState !== "visible" || tiempos.push(tardo) < CUADROS) return;
      const medio = tiempos.sort((a, b) => a - b)[CUADROS / 2]!;
      tiempos = [];
      malas = medio >= LENTO ? malas + 1 : 0;
      if (malas > 1) setLento(true);
    };
    // De un cuadro al que sigue, no entre dos avisos: una rueda que gira despacio no es un equipo lento.
    const mover = () =>
      (pedido ||= requestAnimationFrame((uno) => {
        pedido = requestAnimationFrame((otro) => {
          pedido = 0;
          anotar(otro - uno);
        });
      }));
    document.addEventListener("scroll", mover, { capture: true, passive: true });
    return () => {
      document.removeEventListener("scroll", mover, { capture: true });
      cancelAnimationFrame(pedido);
    };
  }, [mirar]);
  return lento;
}
