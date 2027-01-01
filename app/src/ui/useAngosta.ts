import { useEffect, useState } from "react";

const CONSULTA = "(max-width: 1104px)";

/** La ventana no da para la barra completa. */
export function useAngosta() {
  const [angosta, setAngosta] = useState(() => window.matchMedia?.(CONSULTA).matches ?? false);
  useEffect(() => {
    const consulta = window.matchMedia?.(CONSULTA);
    if (!consulta) return;
    const mirar = () => setAngosta(consulta.matches);
    mirar();
    consulta.addEventListener("change", mirar);
    return () => consulta.removeEventListener("change", mirar);
  }, []);
  return angosta;
}
