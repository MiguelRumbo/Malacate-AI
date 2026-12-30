import { useEffect, useState } from "react";
import type { Vigia } from "../../contratos";
import type { Puente } from "../../puente";

/** Los pull requests encargados a un hilo, de todos los proyectos. */
export function useVigias(puente: Puente) {
  const [vigias, setVigias] = useState<Vigia[]>([]);
  useEffect(() => {
    let vivo = true;
    // Si no se pueden leer, se quedan los de antes.
    const releer = () => void puente.vigias().then((v) => vivo && setVigias(v), () => {});
    const dejar = puente.escuchar((aviso) => {
      if (aviso.tipo === "Agenda") releer();
    });
    releer();
    return () => {
      vivo = false;
      dejar();
    };
  }, [puente]);
  return vigias;
}
