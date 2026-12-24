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
