import { useEffect, useState } from "react";

/** La hora actual, al día cada medio minuto: una cuota caduca sin que llegue ningún aviso. */
export function useAhora() {
  const [ahora, setAhora] = useState(Date.now);
  useEffect(() => {
    const reloj = setInterval(() => setAhora(Date.now()), 30_000);
    return () => clearInterval(reloj);
  }, []);
  // Un dibujo por otro motivo tampoco usa una hora vieja.
  return Math.max(ahora, Date.now());
}
