import { useCallback, useEffect, useState } from "react";
import type { Modo, Proyecto, Regla } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";

/** Lo que un proyecto permite, frena y pregunta. Se usa con `key` del proyecto. */
export function useReglas(puente: Puente, proyecto: Proyecto, alGuardado: (proyecto: Proyecto) => void) {
  const [lista, setLista] = useState<Regla[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);

  const decir = useCallback((e: unknown) => {
    const errores: Record<string, string> = textos.reglas.errores;
    setError(errores[(e as { tipo?: string }).tipo ?? ""] ?? explicar(e));
  }, []);
  const leer = useCallback(() => puente.reglasDePermiso(proyecto.id).then(setLista, decir), [puente, proyecto.id, decir]);
  useEffect(() => void leer(), [leer]);

  /** `true` si salió bien. */
  async function pedir(accion: () => Promise<void>) {
    if (ocupado) return false;
    setOcupado(true);
    setError(null);
    let bien = true;
    try {
      await accion();
    } catch (e) {
      decir(e);
      bien = false;
    }
    setOcupado(false);
    return bien;
  }

  return {
    lista,
    error,
    ocupado,
    cambiarModo: (modo: Modo) => pedir(async () => alGuardado(await puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, modo }))),
    frenar: (texto: string) =>
      pedir(async () => {
        const regla = await puente.agregarFreno(proyecto.id, texto);
        setLista((r) => [...(r ?? []), regla]);
      }),
    quitar: (id: number) =>
      pedir(async () => {
        await puente.quitarRegla(id);
        setLista((r) => r && r.filter((x) => x.id !== id));
      }),
  };
}

export type ReglasDelProyecto = ReturnType<typeof useReglas>;
