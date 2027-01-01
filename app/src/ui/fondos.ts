import type { Fondo, Hora } from "../contratos";

export const HORAS = ["Amanecer", "Dia", "Atardecer", "Noche"] as const satisfies readonly Hora[];
export const CON_IMAGEN = ["Sierra", "Tierra", "Pradera", "Ciudad", "Costa"] as const satisfies readonly Fondo[];
type ConImagen = (typeof CON_IMAGEN)[number];

export type Imagen = {
  grande: string;
  /** Para elegirla en Ajustes. */
  mini: string;
  /** Chica y ya desenfocada: lo que se ve a través del vidrio. */
  vidrio: string;
  vidrioOscuro: string;
  /** Arriba, donde va el título, es oscura: las letras sueltas van en blanco. */
  oscura: boolean;
  /** Para el tema oscuro: se multiplica por sí misma, y qué tanto se tapa. Medido contra las dibujadas a mano. */
  doble: boolean;
  velo: number;
};

const archivos = import.meta.glob<string>("./fondos/*.webp", { eager: true, query: "?url", import: "default" });

/** Oscura arriba, y cuánto apagarla en el tema oscuro: «2×» es multiplicada por sí misma. */
const COMO: Record<ConImagen, readonly [oscura: boolean, doble: boolean, velo: number][]> = {
  Sierra: [[false, true, 38], [false, true, 19], [false, true, 20], [true, false, 23]],
  Tierra: [[true, false, 12], [true, false, 12], [true, false, 13], [true, false, 17]],
  Pradera: [[false, true, 45], [false, true, 51], [false, true, 38], [true, false, 26]],
  Ciudad: [[false, true, 44], [false, true, 46], [false, true, 25], [true, false, 24]],
  Costa: [[true, false, 50], [false, true, 47], [true, false, 54], [true, false, 28]],
};

const una = (cual: ConImagen, hora: number): Imagen => {
  const de = (resto: string) => archivos[`./fondos/${cual.toLowerCase()}${hora}${resto}.webp`]!;
  const [oscura, doble, velo] = COMO[cual][hora]!;
  return { grande: de(""), mini: de("-mini"), vidrio: de("-vidrio"), vidrioOscuro: de("-vidrio-oscuro"), oscura, doble, velo };
};

export const IMAGENES = Object.fromEntries(
  CON_IMAGEN.map((cual) => [cual, Object.fromEntries(HORAS.map((hora, i) => [hora, una(cual, i)]))]),
) as Record<ConImagen, Record<Hora, Imagen>>;

/** Con el reloj del equipo; no pregunta dónde está la persona. */
export function horaDe(cuando: Date): Hora {
  const h = cuando.getHours();
  return h < 5 || h >= 20 ? "Noche" : h < 9 ? "Amanecer" : h < 17 ? "Dia" : "Atardecer";
}
