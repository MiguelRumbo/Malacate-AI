import type { Cita, ComoFue, Programa, Vez } from "../../contratos";
import { explicar, textos } from "../../textos/es";

const t = textos.agenda;

/** De lunes a domingo, como los cuenta `getDay`. */
export const SEMANA = [1, 2, 3, 4, 5, 6, 0] as const;

export const comoHora = (minutos: number) => `${Math.floor(minutos / 60)}:${String(minutos % 60).padStart(2, "0")}`;
const horaDe = (cuando: number) => comoHora(new Date(cuando).getHours() * 60 + new Date(cuando).getMinutes());

const minuscula = (palabra: string) => palabra.toLowerCase();

/** «Lunes a jueves», «Lunes y viernes» o «Todos los días». */
export function enDias(dias: number[]): string {
  const suyos = SEMANA.flatMap((d, i) => (dias.includes(d) ? [i] : []));
  if (suyos.length === 7) return t.todos;
  const nombres = suyos.map((i, n) => (n ? minuscula(t.dias[SEMANA[i]!]!) : t.dias[SEMANA[i]!]!));
  const seguidos = suyos.length > 2 && suyos.at(-1)! - suyos[0]! === suyos.length - 1;
  if (seguidos) return t.de(nombres[0]!, nombres.at(-1)!);
  return nombres.length < 2 ? (nombres[0] ?? "") : t.y(nombres.slice(0, -1).join(", "), nombres.at(-1)!);
}

const fecha = (dia: Date) => dia.toLocaleDateString("es-MX", { day: "numeric", month: "long" });

/** El día de una fecha escrita `2026-12-28`, a esa hora de este equipo. */
export function delDia(escrita: string, minutos = 0) {
  const [anio = 0, mes = 1, dia = 1] = escrita.split("-").map(Number);
  return new Date(anio, mes - 1, dia, 0, minutos);
}

export const comoFecha = (dia: Date) => `${dia.getFullYear()}-${String(dia.getMonth() + 1).padStart(2, "0")}-${String(dia.getDate()).padStart(2, "0")}`;

export const enPalabras = ({ cuando, hora }: Programa) => `${cuando.tipo === "Dias" ? enDias(cuando.dato) : fecha(delDia(cuando.dato))}, ${comoHora(hora)}`;

/** «hoy 9:00», «ayer 9:00» o «22 de diciembre, 9:00». */
export function dicho(cuando: number, ahora: number) {
  const dias = Math.round((new Date(ahora).setHours(0, 0, 0, 0) - new Date(cuando).setHours(0, 0, 0, 0)) / 86_400_000);
  return dias === 0 ? t.hoy(horaDe(cuando)) : dias === 1 ? t.ayer(horaDe(cuando)) : `${fecha(new Date(cuando))}, ${horaDe(cuando)}`;
}

/** Por qué no empezó. `null`: empezó, y cómo va lo dice su hilo. */
export function porQueNo(como: ComoFue): string | null {
  if (como.tipo === "Empezo") return null;
  if (como.tipo === "Hilo") return t.noPudo(explicar(como.dato));
  if (como.tipo !== "Pipeline") return t.como[como.tipo];
  const errores: Record<string, string> = textos.pipelines.errores;
  return t.noPudo(errores[como.dato.tipo] ?? explicar(como.dato));
}

export type Ocurre = { cita: Cita; minutos: number; vez: Vez | null };
export type Dia = { fecha: Date; citas: Ocurre[] };

/** Hoy y los seis que siguen: lo que ya empezó hoy y lo que va a empezar. */
export function semana(citas: Cita[], ahora: number): Dia[] {
  const hoy = new Date(ahora);
  return Array.from({ length: 7 }, (_, i) => {
    const fecha = new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() + i);
    const suyas = citas.flatMap((cita): Ocurre[] => {
      const { cuando, hora } = cita.programa;
      const pasadas = i ? [] : cita.veces.filter((v) => new Date(v.cuando).toDateString() === fecha.toDateString());
      const hechas = pasadas.map((vez) => ({ cita, vez, minutos: new Date(vez.cuando).getHours() * 60 + new Date(vez.cuando).getMinutes() }));
      const toca = cita.encendida && (cuando.tipo === "Dias" ? cuando.dato.includes(fecha.getDay()) : cuando.dato === comoFecha(fecha));
      const a = new Date(fecha.getFullYear(), fecha.getMonth(), fecha.getDate(), 0, hora).getTime();
      // Llegada la hora sigue ahí hasta que empieza.
      const falta = toca && (a > ahora || a === cita.sigue);
      return falta ? [...hechas, { cita, vez: null, minutos: hora }] : hechas;
    });
    return { fecha, citas: suyas.sort((a, b) => a.minutos - b.minutos || a.cita.id - b.cita.id) };
  });
}
