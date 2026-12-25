import type { Suma } from "../../contratos";
import { textos } from "../../textos/es";

const t = textos.consumo;
type Medida = Pick<Suma, "turnos" | "sin_tokens" | "entrada_nueva" | "cache_leida" | "cache_escrita" | "salida" | "equivalente" | "sin_precio" | "estimado">;
export const numero = (n: number, decimales = 0) => n.toLocaleString("es-MX", { minimumFractionDigits: decimales, maximumFractionDigits: decimales });

export const cifra = (n: number) => (n >= 999_500 ? `${numero(n / 1e6, 1)} M` : n >= 10_000 ? `${numero(Math.round(n / 1000))} mil` : numero(n));

/** Recibe millonésimas de dólar. */
export const usd = (micro: number) => (micro !== 0 && Math.abs(micro) < 5000 ? "menos de 0.01 USD" : `${numero(micro / 1e6, 2)} USD`);

export const duracion = (ms: number) => (ms <= 0 ? t.nada : textos.nudo.duracion(Math.floor(ms / 60_000)));

/** Si ningún turno informó tokens, no hay nada que sumar: no es cero. */
export const informo = (s: Medida) => s.turnos > s.sin_tokens;
export const entrada = (s: Medida) => (s.entrada_nueva ?? 0) + (s.cache_leida ?? 0) + (s.cache_escrita ?? 0);
export const tokens = (s: Medida) => entrada(s) + (s.salida ?? 0);
export const dato = (s: Medida, n: number | null) => (informo(s) && n !== null ? cifra(n) : t.sinDato);

export const conPrecio = (s: Medida) => informo(s) && (s.equivalente !== 0 || s.turnos - s.sin_tokens > s.sin_precio);

export function dinero(s: Medida) {
  if (!informo(s)) return t.sinDato;
  if (!conPrecio(s)) return t.sinPrecio;
  return s.estimado ? t.estimado(usd(s.equivalente)) : usd(s.equivalente);
}

/** De lo anterior a Malacate no se sabe cuánto tardó. */
export const tiempo = (s: Suma, ms: number) => (s.anteriores > 0 && s.anteriores === s.turnos ? t.sinDato : duracion(ms));

/** De `2026-12-23`, sin pasar por la hora universal. */
export function fecha(dia: string, mas: Intl.DateTimeFormatOptions = { day: "numeric", month: "long", year: "numeric" }) {
  const [a, m, d] = dia.split("-").map(Number);
  return new Date(a!, m! - 1, d).toLocaleDateString("es-MX", mas);
}
