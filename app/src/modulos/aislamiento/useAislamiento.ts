import { useEffect, useState } from "react";
import type { Comprobado, Conector, Proteccion, Proyecto, Restricciones } from "../../contratos";
import type { Puente } from "../../puente";
import { explicarAislamiento, textos } from "../../textos/es";

const t = textos.aislamiento;

/** Hasta dónde alcanza lo que corre en un proyecto. Lo cumple el sistema, no el texto. Se usa con `key` del proyecto. */
export function useAislamiento(puente: Puente, { id }: Proyecto, alCambiar: (proteccion: Proteccion) => void) {
  const [estado, setEstado] = useState<Proteccion | null>(null);
  const [tapados, setTapados] = useState<string[] | null>(null);
  const [conectores, setConectores] = useState<Conector[]>([]);
  const [probado, setProbado] = useState<Comprobado[] | null>(null);
  const [ocupado, setOcupado] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    const si =
      <T,>(poner: (valor: T) => void) =>
      (valor: T) =>
        void (vivo && poner(valor));
    puente.aislamiento(id).then(si(setEstado), (e) => vivo && setError(explicarAislamiento(e)));
    puente.archivosTapados(id).then(si(setTapados), () => vivo && setTapados(null));
    puente.conectores(id).then(si(setConectores), () => undefined);
    return () => void (vivo = false);
  }, [puente, id]);

  /** `true` si salió bien. */
  async function pedir(que: string, accion: () => Promise<void>) {
    if (ocupado) return false;
    setOcupado(que);
    setError(null);
    let bien = true;
    try {
      await accion();
    } catch (e) {
      setError(explicarAislamiento(e));
      bien = false;
    }
    setOcupado(null);
    return bien;
  }

  return {
    estado,
    tapados,
    conectores,
    probado,
    ocupado: ocupado !== null,
    comprobando: ocupado === t.comprobando,
    error,
    pedir,
    /** Cambia solo lo que se le da: lo demás queda como estaba. */
    guardar: (cambio: Partial<Restricciones>) =>
      pedir(t.guardando, async () => {
        const nuevo = await puente.cambiarAislamiento(id, { ...estado!.restricciones, ...cambio });
        setEstado(nuevo);
        setProbado(null);
        alCambiar(nuevo);
        setTapados(await puente.archivosTapados(id).catch(() => null));
      }),
    comprobar: () => pedir(t.comprobando, async () => setProbado(await puente.comprobarAislamiento(id))),
    olvidar: () => setProbado(null),
  };
}

export type AislamientoDelProyecto = ReturnType<typeof useAislamiento>;

/** Lo que se ve primero: cómo está de verdad, no lo que se pidió. */
export function comoEsta({ nivel, soporte }: Proteccion): { dato: string; detalle: string } {
  if (soporte.tipo !== "Real") return { dato: t.sinBloqueo, detalle: t.sinSoporte(soporte.dato) };
  return { dato: nivel === "Abierto" ? t.sinBloqueo : t.niveles[nivel].nombre, detalle: t.como[nivel] };
}
