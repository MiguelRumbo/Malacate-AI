import { useEffect, useRef } from "react";

/** Hace algo ya y otra vez cada rato, sin encimarse. Cambiar `clave` lo empieza de nuevo; `null` lo detiene. */
export function useRepetir(clave: string | null, cada: number, hacer: () => Promise<unknown>) {
  const suyo = useRef(hacer);
  suyo.current = hacer;
  useEffect(() => {
    if (clave === null) return;
    let reloj: ReturnType<typeof setTimeout> | undefined;
    let vivo = true;
    const vuelta = () =>
      void suyo.current().finally(() => {
        if (vivo) reloj = setTimeout(vuelta, cada);
      });
    vuelta();
    return () => {
      vivo = false;
      clearTimeout(reloj);
    };
  }, [clave, cada]);
}
