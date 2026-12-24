import { useCallback, useEffect, useRef, useState } from "react";
import type { EnCola, Evento } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar } from "../../textos/es";

const PAGINA = 200;

/** Une por `numero`, que ordena la conversación: nada se repite ni se descoloca. */
function unir(antes: Evento[], nuevos: Evento[]): Evento[] {
  if (nuevos.length === 1 && nuevos[0]!.numero > (antes.at(-1)?.numero ?? -Infinity)) return [...antes, nuevos[0]!];
  const porNumero = new Map(antes.map((e) => [e.numero, e]));
  for (const e of nuevos) if (!porNumero.has(e.numero)) porNumero.set(e.numero, e);
  return [...porNumero.values()].sort((a, b) => a.numero - b.numero);
}

/** La historia y la cola de un hilo. Se usa en un componente con `key` del hilo. */
export function useHilo(puente: Puente, hilo: number) {
  const [eventos, setEventos] = useState<Evento[]>([]);
  const [cola, setCola] = useState<EnCola[]>([]);
  const [cargado, setCargado] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [quedan, setQuedan] = useState(false);
  const [falloAnteriores, setFalloAnteriores] = useState(false);
  const [intento, setIntento] = useState(0);
  const pidiendo = useRef(false);
  const vivo = useRef(true);
  const pedidaCola = useRef(0);

  const releerCola = useCallback(async () => {
    const mia = ++pedidaCola.current;
    const lista = await puente.cola(hilo);
    // Una respuesta atrasada no pisa a una más nueva.
    if (vivo.current && mia === pedidaCola.current) setCola(lista);
  }, [puente, hilo]);

  useEffect(() => {
    vivo.current = true;
    setError(null);
    const fallo = (e: unknown) => {
      if (vivo.current) setError(explicar(e));
    };
    // Primero escuchar: lo que pase mientras llega la historia no se pierde.
    const dejar = puente.escuchar((aviso) => {
      if (aviso.tipo === "HiloEvento" && aviso.dato.hilo === hilo) setEventos((antes) => unir(antes, [aviso.dato.evento]));
      if (aviso.tipo === "HiloCola" && aviso.dato.hilo === hilo) void releerCola().catch(fallo);
    });
    Promise.all([puente.historia(hilo, null, PAGINA), releerCola()])
      .then(([historia]) => {
        if (!vivo.current) return;
        setEventos((antes) => unir(antes, historia));
        setQuedan(historia.length === PAGINA);
        setCargado(true);
      })
      .catch(fallo);
    return () => {
      vivo.current = false;
      dejar();
    };
  }, [puente, hilo, releerCola, intento]);

  const primero = eventos[0]?.numero;
  const cargarAnteriores = useCallback(async () => {
    if (pidiendo.current || primero === undefined) return;
    pidiendo.current = true;
    setFalloAnteriores(false);
    try {
      const pagina = await puente.historia(hilo, primero, PAGINA);
      if (!vivo.current) return;
      setEventos((antes) => unir(antes, pagina));
      setQuedan(pagina.length === PAGINA);
    } catch {
      if (vivo.current) setFalloAnteriores(true);
    } finally {
      pidiendo.current = false;
    }
  }, [puente, hilo, primero]);

  const reintentar = useCallback(() => setIntento((n) => n + 1), []);
  return { eventos, cola, cargado, error, reintentar, quedan, falloAnteriores, cargarAnteriores, releerCola };
}
