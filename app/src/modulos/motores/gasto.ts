import { useEffect, useRef, useState } from "react";
import type { Ia, Suma, Ventana } from "../../contratos";
import type { Puente } from "../../puente";
import { recordado, recordar } from "../../ui/recordar";
import { informo, tokens } from "../../ui/formato";

/** Las que no tienen un límite propio: lo que se ve es lo que contó Malacate. */
export const SIN_LIMITE: Ia[] = ["OpenCode"];

/** `suma`: lo de este mes en todos los proyectos. `null`: no se sabe. `tope`: en tokens, lo pone la persona. */
export type Gasto = { suma: Suma | null; tope: number | null };
export type Gastos = Partial<Record<Ia, Gasto>>;

const MES = 43_200;
const clave = (ia: Ia) => `tope.${ia}`;

/** De «2.5» o «2,5» millones a tokens. `null`: sin tope. `undefined`: no se entiende. */
export function leerTope(texto: string): number | null | undefined {
  const limpio = texto.trim().replace(",", ".");
  if (!limpio) return null;
  const n = Math.round(Number(limpio) * 1e6);
  return Number.isFinite(n) && n > 0 ? n : undefined;
}

const topeDe = (ia: Ia) => {
  const n = recordado(clave(ia));
  return typeof n === "number" && n > 0 ? n : null;
};

const inicioDeMes = (mas = 0) => {
  const hoy = new Date();
  return new Date(hoy.getFullYear(), hoy.getMonth() + mas, 1).getTime();
};

/** El tope como una ventana, para dibujarlo. `null`: no hay tope o no se sabe el gasto. */
export function delTope({ suma, tope }: Gasto): Ventana | null {
  if (tope === null || !suma || (suma.turnos > 0 && !informo(suma))) return null;
  return { grupo: null, minutos: MES, usado: Math.min(100, (tokens(suma) / tope) * 100), reinicio: inicioDeMes(1) / 1000 };
}

/** Se relee cuando un hilo cambia de estado y al cambiar de mes. */
export function useGastos(puente: Puente) {
  const [sumas, setSumas] = useState<Partial<Record<Ia, Suma | null>>>({});
  const [topes, setTopes] = useState(() => Object.fromEntries(SIN_LIMITE.map((ia) => [ia, topeDe(ia)])) as Partial<Record<Ia, number | null>>);
  const ultima = useRef(0);

  useEffect(() => {
    let reloj: ReturnType<typeof setTimeout> | undefined;
    const leer = () => {
      const esta = ++ultima.current;
      const poner = (de: (ia: Ia) => Suma | null) => esta === ultima.current && setSumas(Object.fromEntries(SIN_LIMITE.map((ia) => [ia, de(ia)])));
      puente.consumo({ proyecto: null, hilo: null, desde: inicioDeMes(), hasta: null }, "Ia").then(
        (i) => poner((ia) => i.filas.find((f) => f.clave === ia)?.suma ?? { ...i.total, turnos: 0, sin_tokens: 0, entrada_nueva: null, cache_leida: null, cache_escrita: null, salida: null, equivalente: 0, sin_precio: 0 }),
        () => poner(() => null),
      );
    };
    // El motor anota el gasto justo después de avisar que el turno acabó.
    const pronto = () => {
      clearTimeout(reloj);
      reloj = setTimeout(leer, 1500);
    };
    const dejar = puente.escuchar((aviso) => {
      if (aviso.tipo === "HiloEstado") pronto();
    });
    leer();
    const deVezEnCuando = setInterval(leer, 10 * 60_000);
    return () => {
      ultima.current++;
      clearTimeout(reloj);
      clearInterval(deVezEnCuando);
      dejar();
    };
  }, [puente]);

  const gastos: Gastos = Object.fromEntries(SIN_LIMITE.map((ia) => [ia, { suma: sumas[ia] ?? null, tope: topes[ia] ?? null }]));
  function ponerTope(ia: Ia, tope: number | null) {
    recordar(clave(ia), tope);
    setTopes((t) => ({ ...t, [ia]: tope }));
  }
  return { gastos, ponerTope };
}
