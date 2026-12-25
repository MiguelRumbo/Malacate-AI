import { textos } from "../textos/es";

/** «18:40»; si no es hoy, con el día. */
export function hora(segundos: number) {
  const cuando = new Date(segundos * 1000);
  return cuando.toLocaleString("es-MX", {
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
    ...(!esHoy(segundos) && { day: "numeric", month: "long" }),
  });
}

export const esHoy = (segundos: number) => new Date(segundos * 1000).toDateString() === new Date().toDateString();

/** «9 min», «3 h», «ayer» o «16 dic». Los dos en milisegundos. */
export function hace(cuando: number, ahora: number) {
  const min = Math.floor((ahora - cuando) / 60_000);
  const t = textos.tiempo;
  if (min < 1) return t.ahora;
  if (min < 60) return t.minutos(min);
  const dias = Math.round((new Date(ahora).setHours(0, 0, 0, 0) - new Date(cuando).setHours(0, 0, 0, 0)) / 86_400_000);
  if (dias === 0 || min < 240) return t.horas(Math.floor(min / 60));
  if (dias === 1) return t.ayer;
  return new Date(cuando).toLocaleDateString("es-MX", { day: "numeric", month: "short" });
}
