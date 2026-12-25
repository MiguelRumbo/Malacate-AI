import { useEffect, useState } from "react";
import type { Hilo } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";

/** En qué rama está su copia. La ruta de la copia, solo al pasar el cursor. Se usa con `key` del hilo. */
export function RamaDelHilo({ puente, hilo }: { puente: Puente; hilo: Hilo }) {
  const [rama, setRama] = useState<string | null>(null);
  const estado = hilo.estado.tipo;
  useEffect(() => {
    let vivo = true;
    puente.entorno(hilo.id).then((e) => vivo && setRama(e.git?.rama ?? null), () => {});
    return () => void (vivo = false);
  }, [puente, hilo.id, estado]);
  return <code title={`${textos.trabajo.enSuCopia}: ${visible(hilo.copia ?? "")}`}>{visible(rama ?? textos.entorno.sinRama)}</code>;
}
